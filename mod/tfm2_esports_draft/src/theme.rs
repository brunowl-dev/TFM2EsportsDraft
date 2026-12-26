//! Visuais (themes.tsv, a mesma tabela que o seletor mostra). O jogador escolhe no exe, que grava `theme=<id>` em
//! %APPDATA%\TFM2EsportsDraft\config.ini. Lido a cada draft novo: trocar com a tela aberta exigiria remover nós com
//! imagem de mod, e isso apaga as outras (ver `board::set_art`).

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::LazyLock;

/// Vetor por lado: azul = 0, vermelho = 1. Degradê: de cima para baixo. Cores sem a transparência, fora `sep`.
#[derive(Debug)]
pub struct Theme {
    pub id: &'static str,
    /// Fontes do nome dos jogadores e das siglas dos times.
    pub font: &'static str,
    pub title: &'static str,
    /// Nomes em maiúsculas.
    pub upper: bool,
    pub size: u32,
    /// Símbolo da rota logo acima do nome, e não no meio do cartão.
    pub low_icon: bool,
    pub color: [&'static str; 2],
    pub card: [[&'static str; 2]; 2],
    /// Quanto os cartões perto do centro se aproximam da cor do painel (0 a 1).
    pub fade: f32,
    pub panel: [&'static str; 2],
    pub sep: [&'static str; 2],
    /// Cor do tempo; None = a do lado da vez.
    pub line: Option<&'static str>,
    pub ban: [&'static str; 2],
    pub stripes: bool,
}

pub static THEMES: LazyLock<Vec<Theme>> = LazyLock::new(|| include_str!("themes.tsv").lines().skip(1).filter_map(parse).collect());
static CURRENT: AtomicUsize = AtomicUsize::new(0);

/// None = coluna faltando ou cor inválida.
fn parse(line: &'static str) -> Option<Theme> {
    let c: [&'static str; 22] = line.split('\t').collect::<Vec<_>>().try_into().ok()?;
    let color = |c: &'static str, len: usize| (c.len() == len && c.starts_with('#') && c[1..].chars().all(|x| x.is_ascii_hexdigit())).then_some(c);
    let rgb = |i: usize| color(c[i], 7);
    Some(Theme {
        id: c[0],
        font: c[2],
        title: c[3],
        upper: c[4] == "1",
        size: c[5].parse().ok()?,
        low_icon: c[6] == "low",
        color: [rgb(7)?, rgb(8)?],
        card: [[rgb(9)?, rgb(10)?], [rgb(11)?, rgb(12)?]],
        fade: c[13].parse().ok()?,
        panel: [rgb(14)?, rgb(15)?],
        sep: [color(c[16], 9)?, color(c[17], 9)?],
        line: if c[18] == "side" { None } else { Some(rgb(18)?) },
        ban: [rgb(19)?, rgb(20)?],
        stripes: c[21] == "1",
    })
}

pub fn current() -> &'static Theme {
    &THEMES[CURRENT.load(Ordering::Relaxed)]
}

/// Sem escolha, ou com um id que não existe, vale o primeiro da tabela.
fn chosen(config: &str) -> usize {
    let id = config.lines().filter_map(|l| l.trim_start_matches('\u{feff}').split_once('=')).find(|(k, _)| k.trim() == "theme").map_or("", |(_, v)| v.trim());
    THEMES.iter().position(|t| t.id == id).unwrap_or(0)
}

pub fn load() {
    let config = std::fs::read_to_string(crate::data_dir().join("config.ini")).unwrap_or_default();
    CURRENT.store(chosen(&config), Ordering::Relaxed);
    crate::log_line(&format!("visual: {}", current().id));
}

/// Fonte do mod, para depois de um estilo do jogo.
pub fn font(name: &str) -> String {
    format!(r#"font: "asset/{}/font/set/{name}";"#, crate::MOD_ID)
}

/// Cor entre `a` (k = 0) e `b` (k = 1).
pub fn mix(a: &str, b: &str, k: f32) -> String {
    let part = |c: &str, i: usize| u8::from_str_radix(&c[i..i + 2], 16).unwrap_or(0) as f32;
    [1, 3, 5].iter().fold("#".to_string(), |out, &i| format!("{out}{:02x}", (part(a, i) + (part(b, i) - part(a, i)) * k).round() as u8))
}

/// Para os testes passarem por todos.
#[cfg(test)]
pub fn choose(i: usize) {
    CURRENT.store(i, Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_row_is_valid() {
        assert_eq!(THEMES.len(), include_str!("themes.tsv").lines().count() - 1);
        for t in THEMES.iter() {
            let logo = format!("{}/ui/logo_{}.png", env!("CARGO_MANIFEST_DIR"), t.id);
            assert_eq!(std::path::Path::new(&logo).exists(), t.id != "broadcast", "{logo}");
            for f in [t.font, t.title] {
                let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("font");
                assert!(root.join(format!("{f}.ttf")).exists() && root.join(format!("set/{f}.font_set")).exists(), "{f}");
            }
        }
    }

    #[test]
    fn unknown_theme_is_the_first() {
        assert_eq!(THEMES[chosen("theme=lck\r\n")].id, "lck");
        assert_eq!(THEMES[chosen("\u{feff}theme = msi")].id, "msi");
        assert_eq!((chosen(""), chosen("theme=nada")), (0, 0));
    }

    #[test]
    fn mix_goes_from_one_to_the_other() {
        assert_eq!((mix("#102030", "#ffffff", 0.0), mix("#102030", "#ffffff", 1.0)), ("#102030".into(), "#ffffff".into()));
    }
}

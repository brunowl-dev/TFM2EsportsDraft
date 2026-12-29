//! Visuais (themes.tsv, a mesma tabela que o seletor mostra). O jogador escolhe no exe, que grava `theme=<id>` em
//! %APPDATA%\TFM2EsportsDraft\config.ini. Lido a cada draft novo: trocar com a tela aberta exigiria remover nós com
//! imagem de mod, e isso apaga as outras (ver `board::set_art`).

use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, RwLock};

use crate::logos::{rgb, Rgb};

/// Vetor por lado: azul = 0, vermelho = 1. Degradê: de cima para baixo. Cores sem a transparência, fora `sep`.
#[derive(Clone, Copy, Debug)]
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
    /// Nome em pé, na borda de fora do cartão, com o símbolo ao lado.
    pub vertical: bool,
    pub color: [&'static str; 2],
    /// Cor de cada time, nas vitórias da série: a do logo, ou a do lado se não foi lida.
    pub team: [&'static str; 2],
    /// Cor das vitórias no placar da série, à escolha do jogador (`score`): branco, a do time ou azul e vermelho.
    pub score: [&'static str; 2],
    pub card: [[&'static str; 2]; 2],
    /// Quanto os cartões perto do centro se aproximam da cor do painel (0 a 1).
    pub fade: f32,
    pub panel: [&'static str; 2],
    pub sep: [&'static str; 2],
    /// Cor do tempo; None = a do lado da vez.
    pub line: Option<&'static str>,
    pub ban: [&'static str; 2],
    pub stripes: bool,
    /// Idioma da liga (`ko`, `zh-hans`, `pt-BR`), se o jogador o ligou; vazio = inglês, e os campeões no do jogo: ver `lang`.
    pub lang: &'static str,
    /// Sem a maestria sobre a arte de quem já escolheu (`mastery=0`).
    pub hide_mastery: bool,
    /// Logos dos times em branco no placar (`white=1`): ver `logos::white`.
    pub white_logos: bool,
}

impl Theme {
    /// O tamanho `size` da letra, ou o da fonte 8-bit.
    pub fn px(&self, size: u32, pixel: u32) -> u32 {
        if self.font == PIXEL { pixel } else { size }
    }

    /// Fonte e tamanho das letras miúdas.
    pub fn small(&self, size: u32) -> String {
        format!("{} size: {};", font(if self.font == PIXEL { PIXEL_SMALL } else { self.font }), self.px(size, 12))
    }

    /// Quanto o cartão alarga: o da escolha nas transmissões de nome em pé, e o da vez na LPL (medidos nos vídeos).
    pub fn grow(&self) -> f32 {
        if self.vertical { 160.0 } else if self.id == "lpl" { 136.0 } else { 0.0 }
    }

    /// O placar da série é um número, e não um retângulo por vitória (visto no vídeo).
    pub fn digits(&self) -> bool {
        self.id == "lck"
    }

    /// A escolha aparece no próprio cartão; nos outros visuais, a arte cobre o lado inteiro.
    pub fn in_card(&self) -> bool {
        self.vertical || self.id == "lck"
    }

    fn pixelated(&self) -> Theme {
        Theme { font: PIXEL, title: PIXEL, size: 16, ..*self }
    }

    /// Sempre azul e vermelho (`teams=sides`): as cores do visual padrão. Nele e nos do jogador, que têm as
    /// cores que ele escolheu, só as vitórias mudam.
    fn sided(&self) -> Theme {
        self.dyed(THEMES[0].color.map(rgb), self.id != THEMES[0].id && !is_user(self.id))
    }

    /// Com as cores dos times: nas vitórias, sempre; no resto, só onde a transmissão também usa, ou em `all`.
    fn dyed(&self, colors: [Rgb; 2], all: bool) -> Theme {
        let team = colors.map(|[r, g, b]| leak(format!("#{r:02x}{g:02x}{b:02x}")));
        if !all && !TEAM_COLORS.contains(&self.id) {
            return Theme { team, ..*self };
        }
        // Na LEC, quem tem a cor do time é o cartão inteiro, e os bans são escuros. Escurecido, para o nome branco aparecer.
        let filled = self.id == "lec";
        let shade = |s: usize, k: f32| {
            let light = colors[s].iter().all(|&v| v > 140);
            leak(mix(team[s], "#000000", if light { k + 0.2 } else { k }))
        };
        Theme {
            team,
            color: team,
            card: if filled { [0, 1].map(|s| [shade(s, 0.4), shade(s, 0.5)]) } else { self.card },
            sep: [0, 1].map(|s| leak(format!("{}{}", team[s], &self.sep[s][7..]))),
            ban: if filled { self.ban } else { team.map(|c| leak(soft(c))) },
            ..*self
        }
    }
}

/// Como nas transmissões.
const WHITE: &str = "#f4f4f4";

pub static THEMES: LazyLock<Vec<Theme>> = LazyLock::new(|| include_str!("themes.tsv").lines().skip(1).filter_map(parse).collect());
static CURRENT: RwLock<Option<&'static Theme>> = RwLock::new(None);
/// Logos dos visuais do jogador que já existiam quando o jogo abriu: é quando ele carrega as imagens.
static USER_LOGOS: LazyLock<HashSet<String>> = LazyLock::new(|| {
    let table = custom_table();
    let dir = std::path::Path::new(table.lines().next().unwrap_or_default());
    let ids = table.lines().skip(1).filter_map(|l| l.split('\t').next()).filter(|id| is_user(id));
    ids.filter(|id| dir.join(format!("logo_{id}.png")).exists()).map(String::from).collect()
});
/// Transmissões com as cores dos times, e não uma fixa por lado (vistas nas referências).
const TEAM_COLORS: [&str; 4] = ["lec", "lcs", "lcp", "cblol"];
/// Fundo do placar de cada transmissão: textura fixa e luz do lado da vez (vistos nas referências). As outras têm só o degradê.
const BACKDROPS: [(&str, Option<&str>, Option<&str>); 6] = [
    ("cblol", None, Some("glow_edge")),
    ("lcs", None, Some("glow_edge")),
    ("lec", None, Some("glow_corner")),
    ("lcp", Some("dust"), None),
    ("lck", Some("nebula"), None),
    ("msi", Some("cracks"), None),
];

/// (textura, luz): nomes das imagens em `ui/`.
pub fn backdrop() -> (Option<&'static str>, Option<&'static str>) {
    BACKDROPS.iter().find(|b| b.0 == current().id).map_or((None, None), |b| (b.1, b.2))
}

/// Luz e sombra das nuvens da LEC sobre os cartões da cor `c`: fogo nas cores quentes, água nas outras.
pub fn flow(c: &str) -> [String; 2] {
    let [r, _, b] = rgb(c);
    let warm = r as i32 > b as i32 + 60;
    [mix(c, if warm { "#ffd030" } else { "#ffffff" }, 0.45), mix(c, if warm { "#6a0808" } else { "#000000" }, 0.7)]
}

/// Mais escura, para não brilhar mais que as artes e os textos: as claras, bastante.
pub fn soft(c: &str) -> String {
    mix(c, "#000000", if rgb(c).iter().all(|&v| v > 140) { 0.4 } else { 0.15 })
}

/// Fontes que o mod leva.
const FONTS: [&str; 4] = ["barlow", "barlow_condensed", "bebas_neue", "encode_expanded"];
/// Fonte 8-bit, que o jogador liga por cima de qualquer visual. Só fica nítida em múltiplos de 8.
pub const PIXEL: &str = "press_start";
/// Para as letras miúdas da 8-bit, que é larga. Só fica nítida em múltiplos de 12.
pub const PIXEL_SMALL: &str = "fusion_pixel_12";
/// Prefixo dos visuais criados no seletor.
const USER: &str = "user_";

/// Umas dezenas de bytes por draft, até o jogo fechar.
fn leak(s: String) -> &'static str {
    s.leak()
}

fn is_user(id: &str) -> bool {
    id.strip_prefix(USER).is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
}

/// Gravada pelo seletor: a primeira linha é a pasta das logos; as outras, no formato do themes.tsv.
fn custom_table() -> String {
    std::fs::read_to_string(crate::data_dir().join("custom.tsv")).unwrap_or_default()
}

/// No `init`: ver `USER_LOGOS`.
pub fn start() {
    crate::log_line(&format!("visuais do jogador com logo: {}", USER_LOGOS.len()));
}

/// None = coluna faltando ou cor inválida.
fn parse(line: &'static str) -> Option<Theme> {
    let c: [&'static str; 22] = line.split('\t').collect::<Vec<_>>().try_into().ok()?;
    let color = |c: &'static str, len: usize| (c.len() == len && c.starts_with('#') && c[1..].chars().all(|x| x.is_ascii_hexdigit())).then_some(c);
    let rgb = |i: usize| color(c[i], 7);
    if !FONTS.contains(&c[2]) || !FONTS.contains(&c[3]) {
        return None;
    }
    Some(Theme {
        id: c[0],
        font: c[2],
        title: c[3],
        upper: c[4] == "1",
        size: c[5].parse().ok()?,
        low_icon: c[6] == "low",
        vertical: c[6] == "side",
        color: [rgb(7)?, rgb(8)?],
        team: [rgb(7)?, rgb(8)?],
        score: [WHITE; 2],
        card: [[rgb(9)?, rgb(10)?], [rgb(11)?, rgb(12)?]],
        fade: c[13].parse().ok()?,
        panel: [rgb(14)?, rgb(15)?],
        sep: [color(c[16], 9)?, color(c[17], 9)?],
        line: if c[18] == "side" { None } else { Some(rgb(18)?) },
        ban: [rgb(19)?, rgb(20)?],
        stripes: c[21] == "1",
        lang: "",
        hide_mastery: false,
        white_logos: false,
    })
}

pub fn current() -> &'static Theme {
    CURRENT.read().ok().and_then(|t| *t).unwrap_or(&THEMES[0])
}

/// Imagem da liga, ou do jogador. None = o visual não tem.
pub fn logo() -> Option<String> {
    let id = current().id;
    (id != THEMES[0].id && (!is_user(id) || USER_LOGOS.contains(id))).then(|| format!("asset/{}/ui/logo_{id}", crate::MOD_ID))
}

fn value<'a>(config: &'a str, key: &str) -> &'a str {
    config.lines().filter_map(|l| l.trim_start_matches('\u{feff}').split_once('=')).find(|(k, _)| k.trim() == key).map_or("", |(_, v)| v.trim())
}

/// Combina com qualquer `teams`. Na v0.15.0 era um dos valores dele: vale até o jogador mexer na caixa.
fn white_logos(config: &str) -> bool {
    match value(config, "white") {
        "" => value(config, "teams") == "white",
        v => v == "1",
    }
}

/// Sem escolha, ou com um id que não existe, vale o primeiro da tabela.
fn chosen(config: &str, custom: &str) -> &'static Theme {
    let id = value(config, "theme");
    if is_user(id) {
        // A linha fica na memória até o jogo fechar: umas centenas de bytes por draft.
        let row = custom.lines().skip(1).find(|l| l.split('\t').next() == Some(id)).map(|l| &*l.to_string().leak());
        return row.and_then(parse).map_or(&THEMES[0], |t| Box::leak(Box::new(t)));
    }
    THEMES.iter().find(|t| t.id == id).unwrap_or(&THEMES[0])
}

/// `teams` = cor de cada time, dadas as do visual: ver `logos::pair`.
pub fn load(teams: impl Fn([Rgb; 2]) -> Option<[Rgb; 2]>) {
    let config = std::fs::read_to_string(crate::data_dir().join("config.ini")).unwrap_or_default();
    if let Ok(mut now) = CURRENT.write() {
        let mut theme = *chosen(&config, &custom_table());
        if value(&config, "pixel") == "1" {
            theme = theme.pixelated();
        }
        if value(&config, "local") == "1" {
            theme.lang = crate::lang::of(theme.id);
        }
        theme.hide_mastery = value(&config, "mastery") == "0";
        theme.white_logos = white_logos(&config);
        let mode = value(&config, "teams");
        let chosen = teams(theme.color.map(rgb));
        // A cor do time vale aqui também quando o resto do visual usa outra.
        theme.score = match value(&config, "score") {
            "team" => chosen.map_or(theme.team, |c| c.map(|[r, g, b]| leak(format!("#{r:02x}{g:02x}{b:02x}")))),
            "sides" => THEMES[0].color,
            _ => [WHITE; 2],
        };
        if mode == "sides" {
            theme = theme.sided();
        } else if mode == "league" {
            // As da tabela já são as da transmissão: azul-claro e laranja na LEC, por exemplo.
        } else if let Some(colors) = chosen {
            theme = theme.dyed(colors, false);
        }
        *now = Some(Box::leak(Box::new(theme)));
    }
    crate::log_line(&format!("visual: {} ({}) idioma {:?} times {:?} placar {:?} sem maestria {} logos brancas {}", current().id, current().font, current().lang, current().team, current().score, current().hide_mastery, current().white_logos));
}

/// Fonte do mod, para depois de um estilo do jogo.
pub fn font(name: &str) -> String {
    format!(r#"font: "asset/{}/font/set/{name}";"#, crate::MOD_ID)
}

/// Larguras das letras das fontes giradas, em milésimos do tamanho: ver tools/make_vertical_fonts.py.
static WIDTHS: LazyLock<HashMap<(&'static str, char), f32>> = LazyLock::new(|| {
    let row = |l: &'static str| {
        let mut c = l.split('\t');
        Some(((c.next()?, char::from_u32(c.next()?.parse().ok()?)?), c.next()?.parse::<f32>().ok()? / 1000.0))
    };
    include_str!("vertical.tsv").lines().filter_map(row).collect()
});

/// Largura de cada letra, em relação ao tamanho. None = a fonte girada não tem alguma (outro alfabeto).
pub fn widths(font: &'static str, text: &str) -> Option<Vec<f32>> {
    text.chars().map(|c| WIDTHS.get(&(font, c)).copied()).collect()
}

/// Cor entre `a` (k = 0) e `b` (k = 1).
pub fn mix(a: &str, b: &str, k: f32) -> String {
    let part = |c: &str, i: usize| u8::from_str_radix(&c[i..i + 2], 16).unwrap_or(0) as f32;
    [1, 3, 5].iter().fold("#".to_string(), |out, &i| format!("{out}{:02x}", (part(a, i) + (part(b, i) - part(a, i)) * k).round() as u8))
}

/// Para os testes passarem por todos.
#[cfg(test)]
pub fn choose(i: usize, pixel: bool, local: bool) {
    let theme = THEMES[i];
    let lang = if local { crate::lang::of(theme.id) } else { "" };
    *CURRENT.write().unwrap() = Some(Box::leak(Box::new(Theme { lang, ..if pixel { theme.pixelated() } else { theme } })));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_row_is_valid() {
        assert_eq!(THEMES.len(), include_str!("themes.tsv").lines().count() - 1);
        for f in [PIXEL, "press_start_vertical", PIXEL_SMALL] {
            let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("font");
            assert!(root.join(format!("{f}.ttf")).exists() && root.join(format!("set/{f}.font_set")).exists(), "{f}");
        }
        for t in THEMES.iter() {
            let logo = format!("{}/ui/logo_{}.png", env!("CARGO_MANIFEST_DIR"), t.id);
            assert_eq!(std::path::Path::new(&logo).exists(), t.id != "broadcast", "{logo}");
            let vertical = format!("{}_vertical", t.font);
            for f in [t.font, t.title].into_iter().chain(t.vertical.then_some(vertical.as_str())) {
                let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("font");
                assert!(root.join(format!("{f}.ttf")).exists() && root.join(format!("set/{f}.font_set")).exists(), "{f}");
            }
        }
    }

    #[test]
    fn always_blue_and_red() {
        let sides = THEMES[0].color;
        for t in THEMES.iter().map(Theme::sided) {
            assert_eq!((t.color, t.team), (sides, sides), "{}", t.id);
        }
        let own = Theme { id: "user_1", color: ["#111111", "#222222"], ..THEMES[1] }.sided();
        assert_eq!((own.color, own.team), (["#111111", "#222222"], sides));
    }

    #[test]
    fn team_colors_follow_the_broadcast() {
        let by = |id: &str| THEMES.iter().find(|t| t.id == id).unwrap().dyed([[236, 238, 244], [237, 37, 109]], false);
        let (cblol, msi) = (by("cblol"), by("msi"));
        assert_eq!((cblol.color, cblol.team), (["#eceef4", "#ed256d"], ["#eceef4", "#ed256d"]));
        assert_eq!(cblol.sep, ["#eceef4b0", "#ed256db0"]);
        assert!(cblol.ban.iter().all(|c| c.len() == 7));
        let lec = by("lec");
        assert_eq!((lec.card[1][0], lec.ban), ("#8e1641", ["#17182e", "#17182e"]));
        assert!(rgb(lec.card[0][0]).iter().all(|&v| v < 110));
        assert_eq!((msi.color, msi.team[1]), (["#2f93f5", "#e8323a"], "#ed256d"));
        for id in TEAM_COLORS.into_iter().chain(BACKDROPS.map(|b| b.0)) {
            assert!(THEMES.iter().any(|t| t.id == id));
        }
    }

    #[test]
    fn fire_only_on_warm_colors() {
        assert_eq!(flow("#ff7a2e"), ["#ffa12f", "#972a13"]);
        assert_eq!(flow("#1fd6bd")[1], "#094039");
    }

    #[test]
    fn white_logos_with_any_colors() {
        for (config, on) in [("", false), ("teams=league\nwhite=1", true), ("teams=white", true), ("teams=white\nwhite=0", false)] {
            assert_eq!(white_logos(config), on, "{config}");
        }
    }

    #[test]
    fn unknown_theme_is_the_first() {
        let id = |config| chosen(config, "").id;
        assert_eq!((id("theme=lck\r\n"), id("\u{feff}theme = msi")), ("lck", "msi"));
        assert_eq!((value("theme=lck\r\npixel=1\r\n", "pixel"), value("theme=lck", "pixel")), ("1", ""));
        assert_eq!((id(""), id("theme=nada"), id("theme=user_1")), ("broadcast", "broadcast", "broadcast"));
    }

    #[test]
    fn custom_theme_comes_from_the_players_table() {
        let row = include_str!("themes.tsv").lines().find(|l| l.starts_with("lck")).unwrap().replacen("lck", "user_2", 1);
        let table = format!("C:\\mod\\ui\r\n{row}\r\n");
        assert_eq!(chosen("theme=user_2", &table).id, "user_2");
        assert_eq!(chosen("theme=user_3", &table).id, "broadcast");
        // Linha estragada: fonte que não existe.
        assert_eq!(chosen("theme=user_2", &table.replace("encode_expanded", "arial")).id, "broadcast");
        assert!(is_user("user_12") && !is_user("user_") && !is_user("user_../x") && !is_user("lck"));
    }

    /// Confere o que o seletor gravou nesta máquina: `cargo test players_table -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn reads_the_players_table() {
        let table = custom_table();
        for id in table.lines().skip(1).filter_map(|l| l.split('\t').next()) {
            println!("{:?} logo={}", chosen(&format!("theme={id}"), &table), USER_LOGOS.contains(id));
        }
    }

    #[test]
    fn vertical_letters_have_width() {
        for t in THEMES.iter().flat_map(|t| [*t, t.pixelated()]).filter(|t| t.vertical) {
            assert_eq!(widths(t.font, "Faker é 1").map(|w| w.len()), Some(9));
            assert_eq!(widths(t.font, "페이커"), None);
        }
    }

    #[test]
    fn mix_goes_from_one_to_the_other() {
        assert_eq!((mix("#102030", "#ffffff", 0.0), mix("#102030", "#ffffff", 1.0)), ("#102030".into(), "#ffffff".into()));
    }
}

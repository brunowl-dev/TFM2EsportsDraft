//! Idioma da liga: com a opção ligada no seletor (`local=1`), as nossas palavras saem em coreano na LCK, chinês na LPL
//! e português no CBLOL. Os nomes dos campeões são sempre os do jogo (pedido do autor). Os torneios internacionais e as outras ligas ficam em inglês.

use crate::theme::{self, PIXEL, PIXEL_SMALL};

/// Visual e idioma. O seletor repete a lista (`Phase`, em TFM2DraftPicker.cs).
const LEAGUES: [(&str, &str); 3] = [("lck", "ko"), ("lpl", "zh-hans"), ("cblol", "pt-BR")];
/// Inglês, coreano, chinês e português. O coreano e o chinês são os termos do próprio jogo.
const WORDS: [[&str; 4]; 6] = [
    ["BAN PHASE", "금지 단계", "禁用阶段", "FASE DE BANS"],
    ["PICK PHASE", "선택 단계", "选择阶段", "FASE DE PICKS"],
    ["SWAP PHASE", "스왑 단계", "交换阶段", "FASE DE TROCAS"],
    ["BANNED", "금지", "禁用", "BANIDO"],
    ["SWAP", "스왑", "交换", "TROCA"],
    ["SERIES BAN", "시리즈 금지", "系列赛禁用", "BANS DA SÉRIE"],
];

pub fn of(theme: &str) -> &'static str {
    LEAGUES.iter().find(|l| l.0 == theme).map_or("", |l| l.1)
}

/// Coluna do idioma em uso, depois da primeira.
fn column() -> Option<usize> {
    LEAGUES.iter().position(|l| l.1 == theme::current().lang).map(|i| i + 1)
}

pub fn say(english: &'static str) -> &'static str {
    let words = WORDS.iter().find(|w| w[0] == english);
    column().zip(words).map_or(english, |(c, w)| w[c])
}

/// Fonte e tamanho de um texto que pode ser traduzido: as do visual não têm coreano nem chinês.
pub fn font(name: &str, size: u32, pixel: u32) -> String {
    let th = theme::current();
    match th.lang {
        "ko" => format!("{} size: {size};", theme::font("korean")),
        "zh-hans" => format!("{} size: {size};", theme::font("chinese")),
        _ => format!("{} size: {};", theme::font(name), th.px(size, pixel)),
    }
}

/// O mesmo para as letras miúdas.
pub fn small(size: u32) -> String {
    let name = theme::current().font;
    font(if name == PIXEL { PIXEL_SMALL } else { name }, size, 12)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_three_leagues_have_a_language() {
        assert_eq!(["lck", "lpl", "cblol"].map(of), ["ko", "zh-hans", "pt-BR"]);
        assert_eq!(["msi", "worlds", "lec", "broadcast", "user_1"].map(of), [""; 5]);
        for (id, _) in LEAGUES {
            assert!(theme::THEMES.iter().any(|t| t.id == id));
        }
        // Na 8-bit cada letra tem 16 px, e a fase cabe em 240.
        assert!(WORDS.iter().all(|w| w[0].len() * 16 < 240 && w[3].len() * 16 < 240));
    }

    #[test]
    fn the_translated_fonts_exist() {
        for f in ["korean", "chinese"] {
            assert!(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("font/set/{f}.font_set")).exists());
        }
    }
}

//! Os bonecos sentados do palco, com a aparência de cada jogador no save. O jogo os pinta com um shader
//! que a API não oferece; aqui as peças (players.txt, de tools/extract_players.py) são compostas e viram
//! retângulos de cor.

use std::collections::{BTreeMap, HashMap};
use std::sync::LazyLock;

use mod_api_stable::{RecordKindV1, StableClient};

type Pixels = Vec<(i32, i32, u32)>;

static PARTS: LazyLock<HashMap<&str, Pixels>> = LazyLock::new(|| {
    include_str!("players.txt")
        .lines()
        .filter_map(|l| {
            let (name, pixels) = l.split_once('\t')?;
            let pixel = |p: &str| {
                let mut v = p.split(',');
                Some((v.next()?.parse().ok()?, v.next()?.parse().ok()?, u32::from_str_radix(v.next()?, 16).ok()?))
            };
            Some((name, pixels.split(' ').filter_map(pixel).collect()))
        })
        .collect()
});

/// Paleta do jogo: base, sombra e brilho de cada cor de cabelo.
const HAIR: [[u32; 3]; 16] = [
    [0x505050, 0x252424, 0x757575], [0xfdfffe, 0xc5d1ce, 0xffffff], [0xfee6e6, 0xc5a8ac, 0xfff5f5], [0xc2bee1, 0x9199b6, 0xdbd8f0],
    [0xe5d091, 0xab8e64, 0xf5e5b5], [0x90664d, 0x5a372c, 0xb08a6f], [0x643b5b, 0x331e36, 0x865e7d], [0x6389c8, 0x444d96, 0x89ade0],
    [0x548b6c, 0x2c5047, 0x78b090], [0xc65648, 0x862929, 0xe07e72], [0xaf93a1, 0x6e5667, 0xd0b8c5], [0x832d3a, 0x4c162b, 0xa85262],
    [0xe4df8b, 0x95a55c, 0xf2edb5], [0xd18b67, 0x9e5447, 0xe8b08f], [0x2d3d32, 0x101814, 0x4d6356], [0x97d7e0, 0x6489a1, 0xb8ecf2],
];
/// Base e sombra de cada cor de roupa.
const CLOTHES: [[u32; 2]; 16] = [
    [0x595452, 0x312c2c], [0xfef7ed, 0xcabcb4], [0xa00004, 0x690020], [0xfdc2b4, 0xbe7e7c], [0x39ceb1, 0x218893], [0x0396db, 0x004ca2],
    [0xffe96f, 0xb9a344], [0xc6c6bc, 0x939188], [0x020094, 0x001952], [0x9b84de, 0x6267ae], [0x47009a, 0x0d0046], [0xa2de30, 0x4faa1e],
    [0x22a38d, 0x126370], [0x026515, 0x002d17], [0xe44605, 0xa11600], [0xf33407, 0xae1000],
];
/// Última linha da cabeça no sprite: dali para cima, tudo desce 1 pixel quando o boneco respira.
const CHIN: i32 = 30;
/// Coluna do sprite que fica no centro da cadeira, e altura do sprite no palco (medidos no print da cena).
const CENTER: i32 = 28;
const TOP: i32 = 130;
/// Cada pixel do palco tem 4 da tela.
const SCALE: i32 = 4;

/// Números das peças no registro do jogador. Peça que não existe (0) = sem ela.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Look {
    hair: i64,
    hair_color: i64,
    tattoo: i64,
    glasses: i64,
    necklace: i64,
    top: i64,
    pants: i64,
    boots: i64,
}

pub fn look(ctx: &StableClient<'_>, athlete: usize) -> Look {
    let get = |field: &str| ctx.record_get_i64(RecordKindV1::Athlete, athlete, &format!("face.{field}")).unwrap_or(0);
    Look {
        hair: get("hair"),
        hair_color: get("hair_color"),
        tattoo: get("face_tattoo"),
        glasses: get("glasses"),
        necklace: get("necklace"),
        top: get("top_color"),
        pants: get("pants_color"),
        boots: get("boots_color"),
    }
}

fn paint(color: u32, look: &Look) -> u32 {
    let (group, slot, tone) = (color >> 16, (color >> 8) & 0xff, (color & 0xff) as usize);
    let cloth = |i: i64| CLOTHES[i.rem_euclid(16) as usize][tone.min(1)];
    match (group, slot) {
        (1, 0) => cloth(look.top),
        (2, 0) => HAIR[look.hair_color.rem_euclid(16) as usize][tone.min(2)],
        (0, 1) => cloth(look.pants),
        (0, 2) => cloth(look.boots),
        _ => color,
    }
}

/// Pixels do corpo e da cabeça, já pintados.
fn compose(look: &Look) -> [BTreeMap<(i32, i32), u32>; 2] {
    let mut out = [BTreeMap::new(), BTreeMap::new()];
    let names = [
        "body0".to_string(),
        format!("hair{}", look.hair),
        format!("tattoo{}", look.tattoo),
        format!("glasses{}", look.glasses),
        format!("necklace{}", look.necklace),
    ];
    for name in &names {
        let on_head = name.starts_with("hair") || name.starts_with("tattoo") || name.starts_with("glasses");
        for &(x, y, color) in PARTS.get(name.as_str()).into_iter().flatten() {
            // As chaves (01xxxx...) são quase pretas; o preto puro é o contorno.
            out[usize::from(on_head || (name == "body0" && y <= CHIN))].insert((y, x), paint(color, look));
        }
    }
    out
}

/// Junta pixels iguais em retângulos (x, y, largura, altura, cor): menos nós para o jogo desenhar.
pub fn rects(pixels: &BTreeMap<(i32, i32), u32>) -> Vec<(i32, i32, i32, i32, u32)> {
    let mut left = pixels.clone();
    let mut out = Vec::new();
    while let Some((&(y, x), &color)) = left.iter().next() {
        let w = (1..).take_while(|i| left.get(&(y, x + i)) == Some(&color)).count() as i32 + 1;
        let same = |row: i32| (0..w).all(|i| left.get(&(row, x + i)) == Some(&color));
        let h = (1..).take_while(|i| same(y + i)).count() as i32 + 1;
        for dy in 0..h {
            for dx in 0..w {
                left.remove(&(y + dy, x + dx));
            }
        }
        out.push((x, y, w, h, color));
    }
    out
}

/// Nó do boneco. `chair` é o centro da cadeira em pixels do palco; o time azul olha para a esquerda.
pub fn source(id: &str, look: &Look, chair: i32, mirror: bool) -> String {
    let mut src = format!("{id}:empty {{ width: 1920px; height: 1080px; ignore_event: true; ");
    for (name, pixels) in ["body", "head"].iter().zip(compose(look)) {
        src += &format!("#{name}:empty {{ width: 1920px; height: 1080px; ignore_event: true; ");
        for (i, (x, y, w, h, color)) in rects(&pixels).into_iter().enumerate() {
            let x = if mirror { chair + CENTER - x - w + 1 } else { chair - CENTER + x };
            src += &format!(
                "#p{i}:color {{ x: {}px; y: {}px; width: {}px; height: {}px; color: #{color:06x}ff; ignore_event: true; }} ",
                x * SCALE,
                (TOP + y) * SCALE,
                w * SCALE,
                h * SCALE
            );
        }
        src += "} ";
    }
    src + "}"
}

/// Quanto a cabeça desce ao respirar.
pub const BREATH: i32 = SCALE;

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: Look = Look { hair: 11, hair_color: 3, tattoo: 0, glasses: 1, necklace: 1, top: 9, pants: 13, boots: 1 };

    #[test]
    fn every_part_is_there() {
        for (name, n) in [("hair", 13), ("tattoo", 6), ("glasses", 6), ("necklace", 6)] {
            assert!((1..=n).all(|i| PARTS.contains_key(format!("{name}{i}").as_str())), "{name}");
        }
        assert!(PARTS["body0"].len() > 200);
    }

    #[test]
    fn no_key_color_is_left() {
        for hair in 0..=13 {
            let look = Look { hair, ..SAMPLE };
            for color in compose(&look).iter().flat_map(|p| p.values()) {
                let key = *color != 0 && (color >> 16) <= 2 && (color >> 8) & 0xff <= 2 && color & 0xff <= 2;
                assert!(!key, "cabelo {hair}: {color:06x}");
            }
        }
    }

    #[test]
    fn rects_cover_the_same_pixels() {
        for pixels in compose(&SAMPLE) {
            let mut back = BTreeMap::new();
            let r = rects(&pixels);
            for &(x, y, w, h, c) in &r {
                for dy in 0..h {
                    for dx in 0..w {
                        assert_eq!(back.insert((y + dy, x + dx), c), None);
                    }
                }
            }
            assert_eq!(back, pixels);
            assert!(r.len() < pixels.len() * 2 / 3, "{} de {}", r.len(), pixels.len());
        }
    }

    /// Desenha todos os cabelos em um PPM, para olhar: `cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn preview() {
        let (w, h) = (14 * 24usize, 56usize);
        let mut img = vec![0x40u8; w * h * 3];
        for i in 0..14 {
            let n = i as i64;
            let look = Look { hair: n, hair_color: n, tattoo: 0, glasses: n % 7, necklace: n % 7, top: n + 1, pants: n + 4, boots: n };
            for (row, mirror) in [(0, false), (1, true)] {
                for (&(y, x), &c) in compose(&look).iter().flatten() {
                    let x = if mirror { CENTER - x } else { x - CENTER } + 12 + i * 24;
                    let at = ((y - 14 + row * 28) as usize * w + x as usize) * 3;
                    img[at..at + 3].copy_from_slice(&c.to_be_bytes()[1..]);
                }
            }
        }
        let mut out = format!("P6 {w} {h} 255\n").into_bytes();
        out.extend(img);
        std::fs::write(std::env::temp_dir().join("tfm2_players.ppm"), out).unwrap();
    }
}

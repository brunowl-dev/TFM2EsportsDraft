//! Onde está o rosto em uma ilustração que não conhecemos: o jogador pode usar qualquer pacote de arte.
//!
//! A imagem vira uma grade pequena, e cada janela dela ganha uma nota pela cor, contraste e detalhe dentro e em volta.
//! Os pesos (`focus.txt`) foram ajustados nos rostos medidos em `art.rs`. Conferido em um pacote de outro estilo, que não
//! entrou no ajuste (84 artes): erro mediano de 2% da largura, e 95% dos rostos dentro do cartão; no meio, eram 11%.

use crate::logos::decode;

/// Centro do rosto (0 a 1) e a proporção da imagem (largura / altura).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Focus {
    pub x: f32,
    /// None = não procurado: o rosto fica no alto.
    pub y: Option<f32>,
    pub aspect: f32,
}

/// Células no lado menor da grade, e amostras por célula em cada eixo.
const SHORT: usize = 59;
const SUB: usize = 3;
/// Luz, vermelho-verde, amarelo-azul, cor, contraste nos dois eixos, tom de pele e escuro.
const K: usize = 8;
const SKIN: usize = 6;
/// Por medida: dentro, acima, abaixo, dos lados, em volta e a variação dentro. No fim, altura, tamanho e distância do meio.
const FEATURES: usize = K * 6 + 4;
/// Metade do lado das janelas, em células.
const RADII: [f32; 3] = [5.0, 7.0, 9.5];
/// Quanto as janelas vizinhas somam no mesmo rosto, em fração da largura.
const SPREAD: f32 = 0.08;
/// Cor por trás das partes transparentes: a do cartão escuro.
const BEHIND: f32 = 0.08;

type Cell = [f32; K];

/// None quando não é um PNG que dê para ler, ou é pequeno demais.
pub fn find(png: &[u8]) -> Option<Focus> {
    let (width, pixels) = decode(png)?;
    let height = pixels.len() / width.max(1);
    if width.min(height) < SHORT * SUB {
        return None;
    }
    let (w, cells) = grid(width, height, &pixels);
    let (x, y) = best(w, &cells);
    Some(Focus { x, y: Some(y), aspect: width as f32 / height as f32 })
}

/// Largura da grade e as células, já comparadas com a média da imagem.
fn grid(width: usize, height: usize, pixels: &[[u8; 4]]) -> (usize, Vec<Cell>) {
    let scale = SHORT as f32 / width.min(height) as f32;
    let [w, h] = [width, height].map(|v| (v as f32 * scale).round() as usize);
    let (fw, fh) = (w * SUB, h * SUB);
    let mut fine = vec![[0f32; 4]; fw * fh];
    for (i, p) in pixels.iter().enumerate() {
        let (x, y) = (i % width, i / width);
        let sum = &mut fine[y * fh / height * fw + x * fw / width];
        let a = p[3] as f32 / 255.0;
        for k in 0..3 {
            sum[k] += p[k] as f32 / 255.0 * a + BEHIND * (1.0 - a);
        }
        sum[3] += 1.0;
    }
    let fine: Vec<[f32; 3]> = fine
        .iter()
        .map(|s| {
            let [r, g, b] = [s[0], s[1], s[2]].map(|v| v / s[3].max(1.0));
            [0.299 * r + 0.587 * g + 0.114 * b, r - g, (r + g) / 2.0 - b]
        })
        .collect();
    let mut cells = vec![[0f32; K]; w * h];
    for y in 0..fh {
        for x in 0..fw {
            let c @ [light, red, yellow] = fine[y * fw + x];
            let right = fine[y * fw + (x + 1).min(fw - 1)];
            let below = fine[(y + 1).min(fh - 1) * fw + x];
            let ramp = |v: f32| v.clamp(0.0, 1.0);
            let skin = ramp((red - 0.05) * 8.0) * ramp((0.42 - red) * 8.0) * ramp((light - 0.35) * 5.0) * ramp((yellow - 0.02) * 8.0) * ramp((0.45 - yellow) * 8.0);
            let dark = if light < 0.2 { 1.0 } else { 0.0 };
            let values = [light, red, yellow, red.hypot(yellow), (right[0] - c[0]).abs(), (below[0] - c[0]).abs(), skin, dark];
            for (sum, v) in cells[y / SUB * w + x / SUB].iter_mut().zip(values) {
                *sum += v / (SUB * SUB) as f32;
            }
        }
    }
    let n = cells.len() as f32;
    for k in (0..K).filter(|k| *k != SKIN) {
        let mean = cells.iter().map(|c| c[k]).sum::<f32>() / n;
        let spread = (cells.iter().map(|c| (c[k] - mean).powi(2)).sum::<f32>() / n).sqrt().max(0.02);
        cells.iter_mut().for_each(|c| c[k] = (c[k] - mean) / spread);
    }
    (w, cells)
}

/// Somas acumuladas: a média de qualquer retângulo sai de quatro cantos.
struct Sums {
    w: usize,
    h: usize,
    sums: Vec<[f64; K]>,
}

impl Sums {
    fn new(w: usize, cells: &[Cell], value: impl Fn(f32) -> f32) -> Self {
        let h = cells.len() / w;
        let mut sums = vec![[0f64; K]; (w + 1) * (h + 1)];
        for (i, cell) in cells.iter().enumerate() {
            let at = (i / w + 1) * (w + 1) + i % w + 1;
            for k in 0..K {
                sums[at][k] = value(cell[k]) as f64 + sums[at - 1][k] + sums[at - w - 1][k] - sums[at - w - 2][k];
            }
        }
        Sums { w, h, sums }
    }

    /// Média no retângulo, só com o que está na imagem.
    fn mean(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> Cell {
        let at = |v: f32, max: usize| (v.round().max(0.0) as usize).min(max);
        let (x0, y0, x1, y1) = (at(x0, self.w), at(y0, self.h), at(x1, self.w), at(y1, self.h));
        let n = (x1.saturating_sub(x0) * y1.saturating_sub(y0)) as f64;
        if n == 0.0 {
            return [0.0; K];
        }
        let corner = |x: usize, y: usize| &self.sums[y * (self.w + 1) + x];
        std::array::from_fn(|k| ((corner(x1, y1)[k] - corner(x1, y0)[k] - corner(x0, y1)[k] + corner(x0, y0)[k]) / n) as f32)
    }
}

fn weights() -> [f32; FEATURES] {
    let mut all = include_str!("focus.txt").split_whitespace().filter_map(|n| n.parse().ok());
    std::array::from_fn(|_| all.next().unwrap_or(0.0))
}

fn best(w: usize, cells: &[Cell]) -> (f32, f32) {
    let weights = weights();
    let (sums, squares) = (Sums::new(w, cells, |v| v), Sums::new(w, cells, |v| v * v));
    let (width, height) = (w as f32, sums.h as f32);
    let mut windows = Vec::new();
    for (size, r) in RADII.into_iter().enumerate() {
        let mut y = r;
        while y < height * 0.75 {
            let mut x = r;
            while x <= width - r {
                let inside = sums.mean(x - r, y - r, x + r, y + r);
                let square = squares.mean(x - r, y - r, x + r, y + r);
                let above = sums.mean(x - r, y - 2.0 * r, x + r, y - r);
                let below = sums.mean(x - r, y + r, x + r, y + 2.2 * r);
                let left = sums.mean(x - 2.2 * r, y - r, x - r, y + r);
                let right = sums.mean(x + r, y - r, x + 2.2 * r, y + r);
                let around = sums.mean(x - 3.0 * r, y - 3.0 * r, x + 3.0 * r, y + 3.0 * r);
                let (px, py) = (x / width, y / height);
                let mut score = 0.0;
                for k in 0..K {
                    let values = [inside[k], above[k], below[k], (left[k] + right[k]) / 2.0, around[k], (square[k] - inside[k] * inside[k]).max(0.0).sqrt()];
                    score += values.iter().enumerate().map(|(i, v)| v * weights[i * K + k]).sum::<f32>();
                }
                let place = [py - 0.3, (py - 0.3).powi(2) * 10.0, size as f32 - 1.0, (px - 0.5).powi(2) * 10.0];
                score += place.iter().zip(&weights[K * 6..]).map(|(v, w)| v * w).sum::<f32>();
                windows.push((px, py, score));
                x += 2.0;
            }
            y += 2.0;
        }
    }
    // Não a melhor janela sozinha: a região onde as boas se juntam.
    let top = windows.iter().map(|w| w.2).fold(f32::MIN, f32::max);
    let near = |x: f32, px: f32, score: f32| (score - top).exp() * (-((px - x) / SPREAD).powi(2) / 2.0).exp();
    let total = |x: f32| windows.iter().map(|w| near(x, w.0, w.2)).sum::<f32>();
    let (x, sum) = (0..=100).map(|x| x as f32 / 100.0).map(|x| (x, total(x))).fold((0.5, 0.0), |a, b| if b.1 > a.1 { b } else { a });
    if sum <= 0.0 {
        return (0.5, 0.3);
    }
    (x, windows.iter().map(|w| near(x, w.0, w.2) * w.1).sum::<f32>() / sum)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(w: u32, h: u32, pixel: impl Fn(u32, u32) -> [u8; 4]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut e = png::Encoder::new(&mut out, w, h);
        e.set_color(png::ColorType::Rgba);
        let data: Vec<u8> = (0..w * h).flat_map(|i| pixel(i % w, i / w)).collect();
        e.write_header().unwrap().write_image_data(&data).unwrap();
        out
    }

    /// Cabeça clara com cabelo e olhos, sobre fundo transparente, em imagens deitada, quadrada e em pé.
    #[test]
    fn follows_the_head_in_any_shape() {
        for (w, h) in [(600, 366), (300, 300), (300, 600)] {
            for face in [0.3, 0.7] {
                let (cx, cy, r) = (w as f32 * face, h as f32 * 0.3, 40.0);
                let found = find(&png(w, h, |x, y| {
                    let (dx, dy) = (x as f32 - cx, y as f32 - cy);
                    let d = dx.hypot(dy);
                    if d < r && dy > -10.0 {
                        if dy.abs() < 8.0 && (dx.abs() - 16.0).abs() < 6.0 { [20, 20, 40, 255] } else { [240, 190, 160, 255] }
                    } else if d < r * 1.3 && dy < 10.0 {
                        [120, 40, 30, 255]
                    } else if dy > r && dx.abs() < r * 1.5 {
                        [60, 70, 130, 255]
                    } else {
                        [0; 4]
                    }
                }))
                .unwrap();
                assert!((found.x - face).abs() < 0.12, "{w}x{h} em {face}: {found:?}");
                assert_eq!(found.aspect, w as f32 / h as f32);
            }
        }
    }

    #[test]
    fn survives_bad_images() {
        assert_eq!(weights().iter().filter(|w| **w != 0.0).count(), FEATURES);
        assert_eq!(find(b"nada"), None);
        assert_eq!(find(&png(20, 20, |_, _| [0; 4])), None);
        // Lisa ou vazia: qualquer lugar serve, desde que seja um número.
        for c in [[0; 4], [255; 4]] {
            let f = find(&png(200, 200, |_, _| c)).unwrap();
            assert!((0.0..=1.0).contains(&f.x) && f.y.is_some_and(|y| (0.0..=1.0).contains(&y)));
        }
    }
}

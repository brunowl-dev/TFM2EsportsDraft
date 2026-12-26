//! O palco da cena de entrada, remontado com as imagens do próprio jogo. Fica dentro do fundo da tela
//! do draft: aparece quando a lista de campeões sai da frente, e nunca cobre botões nem avisos.

use mod_api_stable::{RecordKindV1, StableClient};

use crate::{log_line, players, SIDES};

const ROOT: &str = "main.background.dr_stage";
/// Camadas de 480x270, ampliadas 4x. A cor é a transparência das luzes.
const BACK: [(&str, &str); 3] =
    [("sketch", "#ffffffff"), ("top_back_light", "#ffffff30"), ("top_front_light", "#ffffff30")];
/// Fachos coloridos: pulsam, cada um no seu ritmo (segundos por ciclo).
const CONES: [(&str, f32); 4] = [("light", 5.0), ("light_copy", 6.0), ("light_copy2", 7.0), ("light_copy3", 8.0)];
/// Centro da primeira cadeira de cada lado e distância entre elas, em pixels do palco (imagem `chairs`).
const CHAIRS: [i32; 2] = [42, 333];
const CHAIR_GAP: i32 = 26;
/// Centro x, centro y e lado do logo do time: telão e bandeiras (medidos no print da cena).
const LOGOS: [[(f32, f32, f32); 4]; 2] = [
    [(782.0, 475.0, 112.0), (48.0, 402.0, 40.0), (148.0, 433.0, 40.0), (425.0, 449.0, 56.0)],
    [(1134.0, 475.0, 112.0), (1867.0, 402.0, 40.0), (1767.0, 433.0, 40.0), (1490.0, 449.0, 56.0)],
];

fn layer((name, color): (&str, &str)) -> String {
    format!(
        r##"#{name}:image {{ width: 1920px; height: 1080px; source: "asset/base/sprite/stadium/{name}"; color: {color}; sample_linear: false; ignore_event: true; }} "##
    )
}

fn image(id: &str, cx: f32, cy: f32, size: f32) -> String {
    format!(
        "#{id}:image {{ x: {}px; y: {}px; width: {size}px; height: {size}px; sample_linear: false; visible: false; ignore_event: true; }} ",
        cx - size / 2.0,
        cy - size / 2.0
    )
}

pub fn spawn(ctx: &mut StableClient<'_>) {
    let mut src = String::from("dr_stage:empty { width: 1920px; height: 1080px; visible: false; ignore_event: true; ");
    src.extend(BACK.map(layer));
    for (s, side) in SIDES.iter().enumerate() {
        for (i, (x, y, size)) in LOGOS[s].into_iter().enumerate() {
            src += &image(&format!("logo_{side}_{i}"), x, y, size);
        }
        src += &format!(
            r##"#team_{side}:label {{ @"asset/base/style/main#bold_label"; x: {}px; y: 532px; width: 240px; height: 30px; size: 20; color: #22242eff; align_x: Center; align_y: Center; text: ""; ignore_event: true; }} "##,
            LOGOS[s][0].0 - 120.0
        );
    }
    src += r##"#vs:label { @"asset/base/style/main#bold_label"; x: 898px; y: 455px; width: 120px; height: 40px; size: 28; color: #22242eff; align_x: Center; align_y: Center; text: "VS"; ignore_event: true; } "##;
    src += &layer(("chairs", "#ffffffff"));
    // Os jogadores entram aqui depois, entre as cadeiras e as mesas: ver `fill`.
    src += "#seats:empty { width: 1920px; height: 1080px; ignore_event: true; } ";
    src += &layer(("desk", "#ffffffff"));
    src += &layer(("light_bars", "#ffffff40"));
    src.extend(CONES.map(|(name, _)| layer((name, "#ffffff30"))));
    src += "}";
    log_line(&format!("palco: {}", ctx.ui_spawn_source("main.background", &src)));
}

pub fn show(ctx: &mut StableClient<'_>, visible: bool) {
    ctx.ui_set_visible(ROOT, visible);
}

/// Logos, nomes e bonecos. false = os textos do jogo ainda não estão prontos.
pub fn fill(ctx: &mut StableClient<'_>, labels: &[Vec<String>; 2]) -> bool {
    let names = SIDES.map(|side| ctx.ui_text(&format!("main.bottom.{side}_side.name")).unwrap_or_default());
    if names.iter().chain(labels.iter().flatten()).any(|n| n.trim().is_empty()) || labels.iter().any(Vec::is_empty) {
        return false;
    }
    let ids = teams(ctx, &names);
    let roster = rosters(ctx, ids);
    let mut rects = 0;
    for (s, side) in SIDES.iter().enumerate() {
        ctx.ui_set_text(&format!("{ROOT}.team_{side}"), names[s].trim());
        let logo = ids[s].and_then(|id| ctx.record_get_string(RecordKindV1::Team, id, "logo"));
        for i in 0..LOGOS[s].len() {
            let path = format!("{ROOT}.logo_{side}_{i}");
            let ok = logo.as_ref().is_some_and(|l| ctx.ui_set_team_logo(&path, l));
            ctx.ui_set_visible(&path, ok);
        }
        for (i, label) in labels[s].iter().enumerate().take(5) {
            let id = player_of(label, &roster[s]);
            let look = id.map(|id| players::look(ctx, id)).unwrap_or_default();
            let chair = CHAIRS[s] + CHAIR_GAP * i as i32;
            let source = players::source(&format!("p_{side}_{i}"), &look, chair, s == 0);
            rects += source.matches(":color").count();
            let ok = ctx.ui_spawn_source(&format!("{ROOT}.seats"), &source);
            let face = id.and_then(|id| ctx.record_get_json(RecordKindV1::Athlete, id, "face"));
            log_line(&format!("palco {side} {i}: {label:?} ok={ok} {look:?} face={face:?}"));
        }
        log_line(&format!("palco {side}: time={:?} {:?} logo={logo:?}", names[s], ids[s]));
    }
    log_line(&format!("bonecos: {rects} retangulos"));
    true
}

/// Um quadro da animação: `t` são os segundos desde que o draft abriu.
pub fn animate(ctx: &mut StableClient<'_>, t: f32, last: f32) {
    for (name, period) in CONES {
        let alpha = |t: f32| (0x30 as f32 + 24.0 * (t * std::f32::consts::TAU / period).sin()) as u8;
        if alpha(t) != alpha(last) {
            ctx.ui_set_properties(&format!("{ROOT}.{name}"), &format!("color: #ffffff{:02x};", alpha(t)));
        }
    }
    for (s, side) in SIDES.iter().enumerate() {
        for i in 0..5 {
            // Mesmo ritmo do jogo (0,3 s por quadro), com cada um começando em um momento.
            let down = |t: f32| (t / 0.3 + (i * 3 + s * 2) as f32 * 0.37) as u32 % 2;
            if down(t) != down(last) {
                let y = down(t) as i32 * players::BREATH;
                ctx.ui_set_properties(&format!("{ROOT}.seats.p_{side}_{i}.head"), &format!("y: {y}px;"));
            }
        }
    }
}

/// Jogadores de cada time: id e nome no save.
fn rosters(ctx: &StableClient<'_>, ids: [Option<usize>; 2]) -> [Vec<(usize, String)>; 2] {
    let mut roster: [Vec<(usize, String)>; 2] = Default::default();
    for id in ctx.athlete_ids() {
        let Some(team) = ctx.record_get_i64(RecordKindV1::Athlete, id, "contract.InContract.team_id") else { continue };
        for (s, t) in ids.iter().enumerate() {
            if t.is_some_and(|t| t as i64 == team) {
                roster[s].push((id, ctx.athlete_name(id).unwrap_or_default().trim().to_string()));
            }
        }
    }
    roster
}

/// O jogo corta os nomes compridos ("BrokenBl..."): o começo que sobrou.
pub fn cut(name: &str) -> Option<&str> {
    name.trim().strip_suffix("...").or_else(|| name.trim().strip_suffix('…')).map(str::trim_end).filter(|n| !n.is_empty())
}

/// Troca os nomes cortados pelos inteiros, que estão no save.
pub fn full_names(ctx: &StableClient<'_>, s: usize, names: &[String]) -> Vec<String> {
    if !names.iter().any(|n| cut(n).is_some()) {
        return names.to_vec();
    }
    let teams_on_screen = SIDES.map(|side| ctx.ui_text(&format!("main.bottom.{side}_side.name")).unwrap_or_default());
    let roster = rosters(ctx, teams(ctx, &teams_on_screen)).into_iter().nth(s).unwrap_or_default();
    names.iter().map(|n| {
        let id = cut(n).and_then(|_| player_of(n, &roster));
        id.and_then(|id| roster.iter().find(|r| r.0 == id)).map_or_else(|| n.clone(), |r| r.1.clone())
    }).collect()
}

/// Id de cada time pelo nome que está no placar.
pub fn teams(ctx: &StableClient<'_>, names: &[String; 2]) -> [Option<usize>; 2] {
    let all: Vec<(usize, String)> =
        ctx.team_ids().into_iter().filter_map(|id| Some((id, ctx.team_name(id)?.trim().to_string()))).collect();
    [0, 1].map(|s| team_of(&names[s], &all))
}

/// O texto pode ter liga e seed depois do nome ("T1 LCK #3").
fn team_of(text: &str, teams: &[(usize, String)]) -> Option<usize> {
    let whole = |n: &str| {
        !n.is_empty() && text.trim().strip_prefix(n).is_some_and(|r| r.is_empty() || r.starts_with(char::is_whitespace))
    };
    teams.iter().filter(|(_, n)| whole(n)).max_by_key(|(_, n)| n.len()).map(|(id, _)| *id)
}

/// O texto pode ter a sigla do EsportsNames antes do nome ("GEN Kiin").
fn player_of(label: &str, roster: &[(usize, String)]) -> Option<usize> {
    if let Some(start) = cut(label) {
        // Com ou sem a sigla. Dois com o mesmo começo: não dá para saber.
        let starts = [Some(start), start.split_once(' ').map(|(_, n)| n)];
        return starts.into_iter().flatten().find_map(|start| {
            let mut found = roster.iter().filter(|(_, n)| n.starts_with(start));
            found.next().filter(|_| found.next().is_none()).map(|(id, _)| *id)
        });
    }
    let whole = |n: &str| {
        !n.is_empty() && label.trim().strip_suffix(n).is_some_and(|r| r.is_empty() || r.ends_with(char::is_whitespace))
    };
    roster.iter().filter(|(_, n)| whole(n)).max_by_key(|(_, n)| n.len()).map(|(id, _)| *id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_whole_names() {
        let teams = vec![(1, "T1".to_string()), (2, "T1 Academy".to_string())];
        assert_eq!(team_of("T1 LCK #3", &teams), Some(1));
        assert_eq!(team_of("T1 Academy", &teams), Some(2));
        assert_eq!(team_of("T10", &teams), None);
        let roster = vec![(7, "Kiin".to_string()), (8, "in".to_string())];
        assert_eq!(player_of("GEN Kiin", &roster), Some(7));
        assert_eq!(player_of("Kiin", &roster), Some(7));
        assert_eq!(player_of("Akiin", &roster), None);
        // G2 na v0.12.0: o jogo cortou o nome, e o EsportsNames não pôs a sigla.
        let g2 = vec![(1, "BrokenBlade".to_string()), (2, "Hans Sama".to_string()), (3, "Hans Zwei".to_string())];
        assert_eq!((player_of("BrokenBl...", &g2), player_of("G2 Broken…", &g2)), (Some(1), Some(1)));
        assert_eq!((player_of("Hans...", &g2), player_of("...", &g2)), (None, None));
    }
}

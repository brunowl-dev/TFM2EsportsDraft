//! Vitórias de cada time na série em andamento. O jogo só mostra os quadrados, e a API não diz a cor deles: vale o placar
//! da tela de resultado do mapa anterior, que aparece até nas exibições. Sem ele (jogo reaberto no meio da série), o save.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use mod_api_stable::{ClientSceneKindV1, RecordKindV1, StableClient};

use crate::{log_line, stage, SIDES};

/// Placar da série na última tela de resultado: time e mapas vencidos, azul e vermelho.
static RESULT: Mutex<Option<[(String, usize); 2]>> = Mutex::new(None);

/// Campeões de um mapa, na ordem das rotas.
pub type Lineup = [Option<String>; 5];
/// Um mapa jogado: time e campeões de cada lado.
type Map = [(String, Lineup); 2];

/// Os mapas anteriores da série em andamento, para o "Series Ban" do Fearless. As exibições não os guardam no save.
static PLAYED: Mutex<Vec<Map>> = Mutex::new(Vec::new());

/// Ao fim de cada draft.
pub fn remember(map: Map) {
    log_line(&format!("serie: escalacao guardada {map:?}"));
    PLAYED.lock().unwrap_or_else(|e| e.into_inner()).push(map);
}

/// Mapas anteriores entre os dois times, cada um com os campeões da esquerda e da direita de agora.
pub fn played(teams: &[String; 2]) -> Vec<[Lineup; 2]> {
    PLAYED.lock().unwrap_or_else(|e| e.into_inner()).iter().filter_map(|map| by_side(map, teams)).collect()
}

/// Os times podem trocar de lado entre os mapas.
fn by_side(map: &Map, teams: &[String; 2]) -> Option<[Lineup; 2]> {
    let of = |team: &String| map.iter().find(|(t, _)| t == team).map(|(_, c)| c.clone());
    Some([of(&teams[0])?, of(&teams[1])?])
}

/// Chamar a cada quadro: guarda o placar enquanto a tela de resultado está aberta.
pub fn watch_result(ctx: &StableClient<'_>) {
    const HEADER: &str = "main.contents.header";
    let mut result = RESULT.lock().unwrap_or_else(|e| e.into_inner());
    // Fora das partidas: a série acabou ou foi abandonada, e o placar dela não vale para a próxima.
    if result.is_some() && matches!(ctx.client_scene_kind(), Some(ClientSceneKindV1::Main | ClientSceneKindV1::InGame)) {
        log_line("serie: placar esquecido, fora da partida");
        *result = None;
    }
    if matches!(ctx.client_scene_kind(), Some(ClientSceneKindV1::Main | ClientSceneKindV1::InGame)) {
        PLAYED.lock().unwrap_or_else(|e| e.into_inner()).clear();
    }
    if !ctx.ui_exists(&format!("{HEADER}.blue_set")) {
        return;
    }
    let text = |node: String| ctx.ui_text(&format!("{HEADER}.{node}")).unwrap_or_default().trim().to_string();
    let [blue, red] = SIDES.map(|side| Some((text(format!("{side}_team")), text(format!("{side}_set")).parse().ok()?)));
    let now = blue.zip(red).map(|(b, r)| [b, r]);
    if now.is_some() && *result != now {
        log_line(&format!("serie: tela de resultado {now:?}"));
        *result = now;
    }
}

/// Vitórias de `teams` (esquerda e direita) pela tela de resultado. `need` = quadrados na tela, um por vitória necessária.
pub fn from_screen(ctx: &StableClient<'_>, teams: [usize; 2], need: usize) -> Option<[usize; 2]> {
    let result = RESULT.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let [blue, red] = result?;
    let ids = stage::teams(ctx, &[blue.0, red.0]);
    from_result([(ids[0]?, blue.1), (ids[1]?, red.1)], teams, need)
}

/// None = placar de outros times, ou de uma série que já acabou.
fn from_result([blue, red]: [(usize, usize); 2], teams: [usize; 2], need: usize) -> Option<[usize; 2]> {
    // Os times podem trocar de lado entre os mapas.
    let wins = if [blue.0, red.0] == teams {
        [blue.1, red.1]
    } else if [red.0, blue.0] == teams {
        [red.1, blue.1]
    } else {
        return None;
    };
    (wins[0].max(wins[1]) < need).then_some(wins)
}

/// Mapa já jogado: time azul, time vermelho e se o azul venceu.
type Game = (usize, Option<usize>, bool);

/// Quanto a busca no save pode gastar em cada quadro.
pub const SLICE: Duration = Duration::from_millis(1);

/// Vitórias de cada time e os campeões dos mapas já jogados.
pub type Running = ([usize; 2], Vec<[Lineup; 2]>);

/// Busca no save, um pouco por quadro: a API só atende dentro do quadro, então não dá para usar outra thread.
pub struct Search {
    teams: [usize; 2],
    /// Partidas a olhar, de trás para a frente.
    left: Vec<(RecordKindV1, usize)>,
    total: usize,
    listed: Duration,
    spent: Duration,
}

impl Search {
    pub fn new(ctx: &StableClient<'_>, teams: [usize; 2]) -> Self {
        let start = Instant::now();
        // O fim da lista sai primeiro: as partidas do save, das mais novas para as mais antigas, e depois os treinos.
        let left: Vec<_> = [RecordKindV1::MatchPractice, RecordKindV1::MatchNormal].into_iter().flat_map(|kind| ctx.record_ids(kind).into_iter().map(move |id| (kind, id))).collect();
        Search { teams, total: left.len(), left, listed: start.elapsed(), spent: Duration::ZERO }
    }

    /// None = ainda procurando. Some(None) = nenhuma série em andamento entre os dois (primeiro mapa), ou o save ainda não chegou.
    pub fn step(&mut self, ctx: &StableClient<'_>) -> Option<Option<Running>> {
        let start = Instant::now();
        let mut found = None;
        while found.is_none() && start.elapsed() < SLICE {
            let Some((kind, id)) = self.left.pop() else { break };
            found = series_of(ctx, kind, id, self.teams);
        }
        self.spent += start.elapsed();
        if found.is_none() && !self.left.is_empty() {
            return None;
        }
        log_line(&format!("serie: save {found:?}, {} de {} partidas, listar {:?}, procurar {:?}", self.total - self.left.len(), self.total, self.listed, self.spent));
        Some(found)
    }
}

fn series_of(ctx: &StableClient<'_>, kind: RecordKindV1, id: usize, teams: [usize; 2]) -> Option<Running> {
    let replays = ids(&ctx.record_get_json(kind, id, "replays").unwrap_or_default());
    if replays.is_empty() {
        return None;
    }
    let need = ctx.record_get_i64(kind, id, "need_win")?;
    let games: Option<Vec<Game>> = replays.iter().map(|&r| {
        let team = |side: &str| ctx.record_get_i64(RecordKindV1::MatchReplay, r, side).map(|t| t as usize);
        let blue = team("blue_team_id").filter(|t| teams.contains(t))?;
        let won = ctx.record_get_json(RecordKindV1::MatchReplay, r, "blue_team_win")?;
        Some((blue, team("red_team_id"), won.trim() == "true"))
    }).collect();
    let games = games?;
    let wins = tally(need as usize, teams, &games)?;
    let maps = replays.iter().zip(&games).map(|(&r, game)| {
        let side = |name: &str| lineup(&ctx.record_get_json(RecordKindV1::MatchReplay, r, name).unwrap_or_default());
        let (blue, red) = (side("blue_team"), side("red_team"));
        if game.0 == teams[0] { [blue, red] } else { [red, blue] }
    });
    Some((wins, maps.collect()))
}

/// Campeões de um time em um registro de partida: a lista de jogadores, cada um com `champion` e `position`.
fn lineup(json: &str) -> Lineup {
    let mut out = Lineup::default();
    for player in json.split("\"champion\":").skip(1) {
        let champ = player.split('"').nth(1).filter(|c| !c.is_empty());
        let lane = player.split_once("\"position\":").and_then(|(_, r)| r.split('"').nth(1));
        let Some(i) = lane.and_then(|l| ["Top", "Jungle", "Mid", "Bottom", "Support"].iter().position(|p| *p == l)) else { continue };
        out[i] = champ.map(String::from);
    }
    out
}

/// None = série de outros times, ou já decidida.
fn tally(need: usize, teams: [usize; 2], games: &[Game]) -> Option<[usize; 2]> {
    let mut wins = [0; 2];
    for &(blue, red, blue_won) in games {
        if !teams.contains(&blue) || red.is_some_and(|r| !teams.contains(&r)) {
            return None;
        }
        // Os times podem trocar de lado entre os mapas.
        wins[usize::from((blue == teams[0]) != blue_won)] += 1;
    }
    (wins[0].max(wins[1]) < need).then_some(wins)
}

/// "[12, 15]" = 12, 15.
pub fn ids(json: &str) -> Vec<usize> {
    json.split(|c: char| !c.is_ascii_digit()).filter_map(|n| n.parse().ok()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_only_the_running_series_of_both_teams() {
        // Caso do print: a FX (44) venceu o primeiro mapa como azul e agora está no vermelho.
        assert_eq!(tally(2, [107, 44], &[(44, Some(107), true)]), Some([0, 1]));
        assert_eq!(tally(3, [1, 2], &[(1, Some(2), true), (2, None, true), (2, Some(1), false)]), Some([2, 1]));
        assert_eq!(tally(1, [107, 44], &[(44, Some(107), true)]), None);
        assert_eq!(tally(2, [107, 44], &[(44, Some(3), true)]), None);
        assert_eq!(ids("[3340,3341]"), [3340, 3341]);
    }

    #[test]
    fn earlier_maps_follow_the_team_not_the_side() {
        let json = r#"[{"champion":"demon","position":"Jungle","statistics":{"champion_detail":{"demon":{"wins":1}}}},{"champion":"hammerer","id":0,"position":"Top"}]"#;
        let blue = lineup(json);
        assert_eq!((blue[0].as_deref(), blue[1].as_deref(), blue[2].as_deref()), (Some("hammerer"), Some("demon"), None));
        let map = [("GEN".to_string(), blue.clone()), ("T1".to_string(), Lineup::default())];
        let teams = ["T1", "GEN"].map(String::from);
        assert_eq!(by_side(&map, &teams), Some([Lineup::default(), blue]));
        assert_eq!(by_side(&map, &["T1".into(), "KT".into()]), None);
    }

    #[test]
    fn result_screen_counts_after_the_teams_swap_sides() {
        // Exibição da v0.12.1: a G2 (20) venceu como azul, e no 2º mapa a KC (21) está na esquerda.
        let score = [(20, 1), (21, 0)];
        assert_eq!(from_result(score, [21, 20], 2), Some([0, 1]));
        assert_eq!(from_result(score, [20, 21], 2), Some([1, 0]));
        assert_eq!(from_result(score, [20, 22], 2), None);
        assert_eq!(from_result(score, [20, 21], 1), None);
    }
}

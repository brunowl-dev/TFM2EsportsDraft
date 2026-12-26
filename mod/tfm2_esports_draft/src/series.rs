//! Vitórias de cada time na série em andamento, lidas do save. O jogo só mostra os quadrados, e a API não diz a cor deles.

use mod_api_stable::{RecordKindV1, StableClient};

use crate::log_line;

/// Mapa já jogado: time azul, time vermelho e se o azul venceu.
type Game = (usize, Option<usize>, bool);

/// None = nenhuma série em andamento entre os dois (primeiro mapa), ou o save ainda não chegou.
pub fn wins(ctx: &StableClient<'_>, teams: [usize; 2]) -> Option<[usize; 2]> {
    for kind in [RecordKindV1::MatchNormal, RecordKindV1::MatchPractice] {
        for id in ctx.record_ids(kind).into_iter().rev() {
            let replays = ids(&ctx.record_get_json(kind, id, "replays").unwrap_or_default());
            if replays.is_empty() {
                continue;
            }
            let Some(need) = ctx.record_get_i64(kind, id, "need_win") else { continue };
            let games: Option<Vec<Game>> = replays.into_iter().map(|r| {
                let team = |side: &str| ctx.record_get_i64(RecordKindV1::MatchReplay, r, side).map(|t| t as usize);
                let blue = team("blue_team_id").filter(|t| teams.contains(t))?;
                let won = ctx.record_get_json(RecordKindV1::MatchReplay, r, "blue_team_win")?;
                Some((blue, team("red_team_id"), won.trim() == "true"))
            }).collect();
            if let Some(wins) = games.and_then(|g| tally(need as usize, teams, &g)) {
                log_line(&format!("serie: {kind:?} {id}, vitorias {wins:?} de {need}"));
                return Some(wins);
            }
        }
    }
    None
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
fn ids(json: &str) -> Vec<usize> {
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
}

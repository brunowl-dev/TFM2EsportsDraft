//! Números de cada campeão na competição que está sendo jogada (pedido do autor), como as transmissões mostram a cada escolha:
//! taxas de escolha e de vitória ou, em um draft Fearless, a presença só nas partidas Fearless. Lido do save, aos poucos, ao abrir
//! o draft. Fora de uma competição (exibição, treino), não há números.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use mod_api_stable::{RecordKindV1, StableClient};

use crate::{log_line, series};

/// Partidas da competição que entram na conta, das mais novas para as mais antigas.
const GAMES: usize = 300;
/// Com menos que isto, completa com a edição anterior ou, em Fearless, usa as partidas de todos os modos.
const ENOUGH: usize = 10;
/// Quanto a leitura pode gastar em cada quadro.
const SLICE: Duration = Duration::from_millis(1);

#[derive(Default, Clone, Copy, Debug, PartialEq)]
struct Count {
    /// Partidas em que foi escolhido ou banido.
    present: usize,
    picked: usize,
    won: usize,
    /// Partidas em que o Fearless já o tinha tirado dos dois times.
    out: usize,
}

/// Uma partida: banidos, escolhas de cada lado e se o azul venceu.
struct Game {
    style: String,
    bans: Vec<String>,
    picks: [Vec<String>; 2],
    blue_won: bool,
}

impl Game {
    fn fearless(&self) -> bool {
        self.style.starts_with("Fearless")
    }
}

#[derive(Default)]
struct Table {
    games: usize,
    champs: HashMap<String, Count>,
}

/// O que aparece no cartão.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    /// Número grande e o rótulo dele, e depois o pequeno.
    pub main: (String, &'static str),
    pub second: (String, &'static str),
    pub record: String,
    pub win: String,
}

impl Table {
    /// Os mapas de uma série, na ordem. `fearless` = só interessam os desse modo.
    fn add(&mut self, series: &[Game], fearless: bool) {
        let mut used: Vec<&String> = Vec::new();
        for game in series.iter().filter(|g| !fearless || g.fearless()) {
            self.games += 1;
            let picks = || game.picks.iter().flatten();
            // No Fearless simples o adversário ainda pode escolher; no "Hard", ninguém.
            if fearless && game.style == "FearlessHard" {
                for champ in &used {
                    self.champs.entry(champ.to_string()).or_default().out += 1;
                }
            }
            for (s, team) in game.picks.iter().enumerate() {
                for champ in team {
                    let c = self.champs.entry(champ.clone()).or_default();
                    c.present += 1;
                    c.picked += 1;
                    c.won += usize::from((s == 0) == game.blue_won);
                }
            }
            for champ in game.bans.iter().filter(|b| !picks().any(|p| p == *b)) {
                self.champs.entry(champ.clone()).or_default().present += 1;
            }
            used.extend(picks());
        }
    }

    fn line(&self, champ: &str, fearless: bool) -> Option<Line> {
        if self.games == 0 {
            return None;
        }
        let c = self.champs.get(champ).copied().unwrap_or_default();
        let of = |n: usize, total: usize| format!("{:.1}%", 100.0 * n as f32 / total.max(1) as f32);
        let open = self.games - c.out;
        let (pick, win) = (of(c.picked, open), if c.picked == 0 { "-".into() } else { of(c.won, c.picked) });
        Some(Line {
            main: if fearless { (of(c.present, open), "Fearless PB%") } else { (pick.clone(), "Pick rate") },
            second: if fearless { (pick, "Pick") } else { (win.clone(), "Win rate") },
            record: format!("{}W - {}L", c.won, c.picked - c.won),
            win,
        })
    }
}

/// Uma liga ou torneio, com as edições (splits) da mais antiga para a mais nova.
struct Cup {
    name: String,
    kind: RecordKindV1,
    editions: Vec<usize>,
}

/// Partida ainda não decidida que pode ser a de agora: os times que já se sabe quais são, a data e a edição (`cups`, `editions`).
struct Open {
    teams: [Option<usize>; 2],
    date: String,
    at: (usize, usize),
}

/// Procura a competição da partida em andamento.
struct Find {
    pair: [usize; 2],
    cups: Vec<Cup>,
    /// Edições a abrir, e as partidas delas a olhar.
    editions: Vec<(usize, usize)>,
    left: Vec<((usize, usize), usize)>,
    matches: HashMap<(usize, usize), Vec<usize>>,
    /// Quais dos dois times já apareceram em cada edição.
    seen: HashMap<(usize, usize), [bool; 2]>,
    open: Vec<Open>,
}

impl Find {
    fn new(ctx: &StableClient<'_>, pair: [usize; 2]) -> Self {
        let mut cups = Vec::new();
        for (cup, kind) in [(RecordKindV1::League, RecordKindV1::LeagueCompetition), (RecordKindV1::Tournament, RecordKindV1::TournamentCompetition)] {
            for id in ctx.record_ids(cup) {
                let get = |path: &str| ctx.record_get_json(cup, id, path).unwrap_or_default();
                cups.push(Cup { name: get("name"), kind, editions: series::ids(&get("competitions")) });
            }
        }
        let editions = cups.iter().enumerate().flat_map(|(c, cup)| (0..cup.editions.len()).map(move |e| (c, e))).collect();
        Find { pair, cups, editions, left: Vec::new(), matches: HashMap::new(), seen: HashMap::new(), open: Vec::new() }
    }

    /// Um registro por vez. false = acabou.
    fn step(&mut self, ctx: &StableClient<'_>) -> bool {
        if let Some(at) = self.editions.pop() {
            let cup = &self.cups[at.0];
            let ids: Vec<usize> = ["matches", "playoffs", "promotion_series", "group_matches", "tournament_matches"].iter()
                .flat_map(|list| series::ids(&ctx.record_get_json(cup.kind, cup.editions[at.1], list).unwrap_or_default())).collect();
            self.left.extend(ids.iter().map(|&id| (at, id)));
            self.matches.insert(at, ids);
            return true;
        }
        let Some((at, id)) = self.left.pop() else { return false };
        let get = |id: usize, path: &str| ctx.record_get_json(RecordKindV1::MatchNormal, id, path).unwrap_or_default();
        let teams = ["team1", "team2"].map(|side| {
            let json = get(id, side);
            let n = series::ids(&json).first().copied()?;
            // No mata-mata, o time vem de outra partida, ou da posição na tabela (essa não dá para saber daqui).
            match names(&json).first()?.as_str() {
                "Normal" => Some(n),
                "WinnerOf" => series::ids(&get(n, "running_state.End.winner")).first().copied(),
                "LoserOf" => series::ids(&get(n, "running_state.End.loser")).first().copied(),
                _ => None,
            }
        });
        for (seen, team) in self.seen.entry(at).or_default().iter_mut().zip(self.pair) {
            *seen |= teams.contains(&Some(team));
        }
        let running = get(id, "running_state");
        if !running.is_empty() && !running.contains("End") {
            self.open.push(Open { teams, date: get(id, "date"), at });
        }
        true
    }

    /// Edição da próxima partida entre os dois. Com time ainda desconhecido, só onde os dois já jogaram.
    fn current(&self) -> Option<(usize, usize)> {
        let unknown = |o: &Open| o.teams.iter().filter(|t| t.is_none()).count();
        self.open.iter()
            .filter(|o| o.teams.iter().flatten().all(|t| self.pair.contains(t)))
            .filter(|o| unknown(o) == 0 || self.seen.get(&o.at) == Some(&[true; 2]))
            .min_by_key(|o| (unknown(o), &o.date))
            .map(|o| o.at)
    }
}

/// Primeiro acha a competição, depois as partidas jogadas nela, e lê as mais novas.
#[derive(Default)]
pub struct Stats {
    find: Option<Find>,
    cup: String,
    /// Partidas das edições ainda não lidas: a última é a de agora.
    editions: Vec<Vec<usize>>,
    matches: Vec<usize>,
    /// Registros de cada partida jogada.
    played: Vec<Vec<usize>>,
    /// Todas as partidas, e só as de Fearless.
    all: Table,
    fearless: Table,
    /// O modo da partida mais nova. É uma opção do save inteiro, e a API não a mostra.
    latest: Option<bool>,
    spent: Duration,
    ready: bool,
}

impl Stats {
    /// A cada quadro, até terminar. `pair` = os dois times do draft.
    pub fn step(&mut self, ctx: &StableClient<'_>, pair: [usize; 2]) {
        if self.ready {
            return;
        }
        let start = Instant::now();
        if self.cup.is_empty() && self.find.is_none() {
            self.find = Some(Find::new(ctx, pair));
        }
        while start.elapsed() < SLICE && !self.ready {
            if let Some(find) = &mut self.find {
                if find.step(ctx) {
                    continue;
                }
                self.cup = "nenhuma".into();
                if let Some((c, e)) = find.current() {
                    self.cup = format!("{} edicao {}", find.cups[c].name, e + 1);
                    self.editions = (0..=e).filter_map(|e| find.matches.remove(&(c, e))).collect();
                }
                self.find = None;
            } else if let Some(id) = self.matches.pop() {
                let replays = series::ids(&ctx.record_get_json(RecordKindV1::MatchNormal, id, "replays").unwrap_or_default());
                if !replays.is_empty() {
                    self.played.push(replays);
                }
                if self.matches.is_empty() {
                    // O número da partida segue o calendário; o do registro, a ordem em que foi jogada.
                    self.played.sort();
                }
            } else if let Some(replays) = self.played.pop().filter(|_| self.all.games < GAMES) {
                let series: Vec<Game> = replays.into_iter().filter_map(|r| read(ctx, r)).collect();
                self.latest = self.latest.or(series.last().map(Game::fearless));
                self.all.add(&series, false);
                self.fearless.add(&series, true);
            } else if let Some(matches) = self.editions.pop().filter(|_| self.all.games < ENOUGH) {
                // Começo de split: completa com a edição anterior da mesma competição.
                self.matches = matches;
            } else {
                self.ready = true;
            }
        }
        self.spent += start.elapsed();
        if self.ready {
            log_line(&format!("numeros: competicao {}, {} partidas ({} fearless), {} campeoes, a mais nova fearless {:?}, em {:?}", self.cup, self.all.games, self.fearless.games, self.all.champs.len(), self.latest, self.spent));
        }
    }

    /// O save joga em Fearless, pela última partida.
    pub fn plays_fearless(&self) -> bool {
        self.latest == Some(true)
    }

    /// `fearless` = o modo do draft em andamento. Com poucas partidas nele, valem as taxas de todas, se houver outras.
    pub fn line(&self, champ: &str, fearless: bool) -> Option<Line> {
        if !self.ready {
            return None;
        }
        let enough = self.fearless.games >= ENOUGH || self.fearless.games == self.all.games;
        if fearless && enough { self.fearless.line(champ, true) } else { self.all.line(champ, false) }
    }
}

fn read(ctx: &StableClient<'_>, id: usize) -> Option<Game> {
    let get = |path: &str| ctx.record_get_json(RecordKindV1::MatchReplay, id, path);
    let list = |path: &str| get(path).map(|json| names(&json)).unwrap_or_default();
    Some(Game {
        style: names(&get("banpick_style").unwrap_or_default()).pop().unwrap_or_default(),
        bans: [list("blue_ban"), list("red_ban")].concat(),
        picks: [list("blue_picks"), list("red_picks")],
        blue_won: get("blue_team_win")?.trim() == "true",
    })
}

/// Textos de uma lista JSON. Os ids dos campeões não têm aspas.
fn names(json: &str) -> Vec<String> {
    json.split('"').skip(1).step_by(2).map(String::from).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(style: &str, bans: &str, blue: &str, red: &str, blue_won: bool) -> Game {
        let list = |s: &str| s.split_whitespace().map(String::from).collect();
        Game { style: style.into(), bans: list(bans), picks: [list(blue), list(red)], blue_won }
    }

    #[test]
    fn counts_presence_picks_and_wins() {
        let mut t = Table::default();
        for i in 0..10 {
            t.add(&[game("Classic", "c", "a", "b", i < 7)], false);
        }
        let line = |champ| t.line(champ, false).unwrap();
        let text = |s: &str| s.to_string();
        assert_eq!((line("a").main, line("a").second), ((text("100.0%"), "Pick rate"), (text("70.0%"), "Win rate")));
        assert_eq!((line("a").record.as_str(), line("a").win.as_str()), ("7W - 3L", "70.0%"));
        // Só banido.
        assert_eq!((line("c").main.0.as_str(), line("c").win.as_str()), ("0.0%", "-"));
        assert_eq!(t.line("c", true).unwrap().main, (text("100.0%"), "Fearless PB%"));
        assert_eq!(line("nada").main.0, "0.0%");
        assert_eq!(Table::default().line("a", false), None);
        assert_eq!(names(r#"["ice_mage","demon"]"#), ["ice_mage", "demon"]);
    }

    #[test]
    fn finds_the_competition_of_the_match() {
        let open = |teams, date: &str, at| Open { teams, date: date.into(), at };
        let mut find = Find { pair: [1, 2], cups: vec![], editions: vec![], left: vec![], matches: HashMap::new(), seen: HashMap::new(), open: vec![] };
        // Outros times, ou um adversário que não é este.
        find.open = vec![open([Some(3), Some(4)], "2027-01-01", (0, 0)), open([Some(1), Some(3)], "2027-01-01", (0, 0))];
        assert_eq!(find.current(), None);
        // A mais próxima entre os dois, em qualquer ordem.
        find.open.push(open([Some(2), Some(1)], "2027-03-01", (1, 0)));
        find.open.push(open([Some(1), Some(2)], "2027-02-01", (2, 1)));
        assert_eq!(find.current(), Some((2, 1)));
        // Mata-mata com time desconhecido: só vale onde os dois já jogaram.
        find.open = vec![open([None, None], "2027-01-01", (3, 0)), open([Some(1), None], "2027-04-01", (4, 0))];
        find.seen.insert((3, 0), [true, false]);
        assert_eq!(find.current(), None);
        find.seen.insert((4, 0), [true, true]);
        assert_eq!(find.current(), Some((4, 0)));
    }

    #[test]
    fn fearless_ignores_games_where_it_was_out() {
        for (style, presence) in [("FearlessHard", "100.0%"), ("Fearless", "50.0%")] {
            let mut t = Table::default();
            for _ in 0..5 {
                t.add(&[game(style, "", "a", "b", true), game(style, "", "c", "d", true), game("Classic", "", "e", "f", true)], true);
            }
            assert_eq!((t.games, t.line("a", true).unwrap().main.0.as_str()), (10, presence), "{style}");
        }
    }

    #[test]
    fn numbers_follow_the_mode_of_the_draft() {
        let mut stats = Stats { ready: true, ..Stats::default() };
        let classic = || game("Classic", "", "a", "b", true);
        let label = |s: &Stats, fearless| s.line("a", fearless).unwrap().main.1;
        for _ in 0..10 {
            stats.all.add(&[classic()], false);
            stats.fearless.add(&[classic()], true);
        }
        // Começo da primeira temporada: poucas partidas, mas já valem (save do autor, com 5).
        let mut new = Stats { ready: true, ..Stats::default() };
        assert_eq!(new.line("a", false), None);
        new.all.add(&[classic()], false);
        assert_eq!((label(&new, false), label(&new, true)), ("Pick rate", "Pick rate"));
        let mut new = Stats { ready: true, ..Stats::default() };
        new.all.add(&[game("Fearless", "", "a", "b", true)], false);
        new.fearless.add(&[game("Fearless", "", "a", "b", true)], true);
        assert_eq!((label(&new, false), label(&new, true)), ("Pick rate", "Fearless PB%"));
        // Save que nunca jogou Fearless: as taxas comuns, até em um draft Fearless.
        assert_eq!((label(&stats, false), label(&stats, true)), ("Pick rate", "Pick rate"));
        for _ in 0..10 {
            stats.fearless.add(&[game("Fearless", "", "a", "b", true)], true);
        }
        assert_eq!((label(&stats, false), label(&stats, true)), ("Pick rate", "Fearless PB%"));
    }
}

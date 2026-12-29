//! TFM2 Esports Draft: tela de escolha e banimento no estilo das transmissões de LoL.
//!
//! `board` cuida dos cartões e da lista de campeões; `stage`, do palco; `players`, dos bonecos; `art`, das
//! artes instaladas; `theme`, dos visuais; `lang`, do idioma da liga; aqui fica o ciclo da tela. O que acontece vai para %APPDATA%\TFM2EsportsDraft\mod.log.

mod art;
mod board;
mod focus;
mod lang;
mod logos;
mod players;
mod series;
mod stage;
mod stats;
mod theme;

use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use mod_api_stable::{
    declare_stable_mod, RecordKindV1, StableClient, StableExtension, StableHost, StableMod, UiEventKindV1,
};

const MOD_ID: &str = "tfm2_esports_draft";
const SIDES: [&str; 2] = ["blue", "red"];
/// A API não tem uma cena própria para o draft: ele é reconhecido por este nó. Só `main` não serve,
/// porque outras telas podem usar o mesmo nome.
const DRAFT: &str = "main.bottom.blue_side.bans";
/// Nó nosso: se sumiu, o jogo montou uma tela nova.
const MARKER: &str = "main.background.dr_stage";
const REFRESH: Duration = Duration::from_millis(500);
/// Escolhas, bans e turno: rápido, para o destaque abrir junto com a cartinha do jogo.
const CHECK: Duration = Duration::from_millis(30);
/// Na troca: espaçado, para perceber quando o desenho parou de virar.
const CHECK_SWAP: Duration = Duration::from_millis(100);
/// Um botão para cada modo: nó, texto e se leva ao palco.
const BUTTONS: [(&str, &str, bool); 2] = [("dr_to_stage", "View Stage", true), ("dr_to_list", "View Champion List", false)];
const GRID: &str = "main.champions.contents";
/// Avisos de tela cheia: os botões, criados depois deles, ficariam por cima.
const OVERLAYS: [&str; 3] = ["main.swap", "main.fade", "main.phase_indicator"];
/// Também é de tela cheia, mas dura o draft inteiro: esconde os botões, não o destaque das escolhas.
const COACH: &str = "main.coach_delegation_indicator";
/// Moldura que o jogo acende em volta da grade só na vez de quem joga.
const MY_TURN: &str = "main.player_turn_highlight";

/// true = palco; false = lista de campeões.
static STAGE: AtomicBool = AtomicBool::new(false);

fn init(_host: &StableHost) -> StableMod {
    let log = data_dir().join("mod.log");
    if log.metadata().is_ok_and(|m| m.len() > LOG_MAX) {
        let _ = std::fs::rename(&log, data_dir().join("mod.old.log"));
    }
    log_line(&format!("==== init: v{}", env!("CARGO_PKG_VERSION")));
    let art = art::find();
    log_line(&format!("artes instaladas: {}", art.len()));
    theme::start();
    let mut decl = StableMod::new(MOD_ID);
    decl.set_extension(Client { art, st: Mutex::default() });
    decl
}

declare_stable_mod!(init);

fn data_dir() -> PathBuf {
    std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_default().join("TFM2EsportsDraft")
}

/// Acima disto, ao abrir o jogo, o log vira `mod.old.log`.
const LOG_MAX: u64 = 1 << 20;

/// O arquivo fica aberto: abrir a cada linha custava caro ao montar a tela, que escreve dezenas delas.
fn log_line(msg: &str) {
    static LOG: Mutex<Option<File>> = Mutex::new(None);
    let mut log = LOG.lock().unwrap_or_else(|e| e.into_inner());
    if log.is_none() {
        let dir = data_dir();
        let _ = std::fs::create_dir_all(&dir);
        *log = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("mod.log")).ok();
    }
    if let Some(f) = log.as_mut() {
        let _ = f.write_all(format!("{msg}\n").as_bytes());
    }
}

fn set(ctx: &mut StableClient<'_>, path: &str, props: &str) {
    if !ctx.ui_set_properties(path, props) {
        log_line(&format!("recusado {path}: {props}"));
    }
}

struct Splash {
    show: board::Show,
    champ: String,
    start: f32,
    /// O nó só é criado quando começa.
    open: bool,
    /// A arte já está no cartão, por baixo do destaque.
    placed: bool,
}

/// Escolha que se mostra no próprio cartão: ver `Theme::in_card`.
struct Reveal {
    card: usize,
    champ: String,
    start: f32,
    numbers: bool,
}

/// Tempo que o mod gasta em um draft: vai para o log no fim dele.
#[derive(Default)]
struct Cost {
    frames: u32,
    /// O primeiro quadro, que monta a tela.
    build: Duration,
    total: Duration,
    worst: Duration,
    /// Quadros do jogo inteiro (não só do mod) que passaram de 25 ms: no draft todo, e com um destaque na tela. E o pior de cada.
    slow: [u32; 2],
    gap: [Duration; 2],
    last: Option<Instant>,
}

impl Cost {
    fn add(&mut self, spent: Duration) {
        if self.frames == 0 {
            self.build = spent;
        } else {
            self.total += spent;
            self.worst = self.worst.max(spent);
        }
        self.frames += 1;
    }

    /// Intervalo entre os quadros: é ele que o jogador vê travar, também quando a culpa é da leitura de uma imagem.
    fn pace(&mut self, now: Instant, moving: bool) {
        let gap = self.last.replace(now).map_or(Duration::ZERO, |last| now - last);
        // O quadro que monta a tela é medido à parte.
        if self.frames > 1 && gap > Duration::from_millis(25) {
            self.slow[0] += 1;
            self.slow[1] += u32::from(moving);
            for worst in &mut self.gap[..=usize::from(moving)] {
                *worst = gap.max(*worst);
            }
        }
    }

    fn report(&self) -> String {
        let mean = self.total / (self.frames - 1).max(1);
        format!("desempenho: montar {:?}, depois {} quadros, media {mean:?}, pior {:?}; quadros do jogo acima de 25 ms: {}, {} em animacao, pior {:?}, em animacao {:?}", self.build, self.frames - 1, self.worst, self.slow[0], self.slow[1], self.gap[0], self.gap[1])
    }
}

#[derive(Default)]
struct State {
    cost: Cost,
    /// Já avisou no log que esta versão da tela não é suportada.
    unsupported: bool,
    opened: Option<Instant>,
    /// Segundos desde a abertura, no quadro anterior.
    last: f32,
    intro_done: bool,
    checked: Option<Instant>,
    refreshed: Option<Instant>,
    /// Modo que está na tela; None = ainda não aplicado.
    stage: Option<bool>,
    /// O mesmo para os botões; dentro, None = escondidos por um aviso.
    buttons: Option<Option<bool>>,
    my_turn: bool,
    /// Elencos dos dois times, e quantos bonecos já estão no palco.
    rosters: Option<stage::Rosters>,
    seated: usize,
    slots: [Vec<String>; 2],
    names: [Vec<String>; 2],
    /// Os mesmos, sem o corte do jogo: ver `stage::full_names`.
    full: [Vec<String>; 2],
    /// Cartões preenchidos e o campeão de cada um, se já identificado.
    done: [Vec<bool>; 2],
    champs: [Vec<Option<String>>; 2],
    /// Na troca, onde achamos que está cada campeão enquanto o jogo esconde: começa na ordem das escolhas.
    order: [Vec<Option<String>>; 2],
    /// Tamanho do desenho de cada campeão escolhido: ver `board::icon_size`.
    sizes: [Vec<(String, (f32, f32))>; 2],
    step: String,
    /// Lado da vez e cartões que escolhem agora.
    active: Option<usize>,
    turn: [Vec<bool>; 2],
    /// Posição na tela do quadrado de ban da vez.
    ban_turn: Option<f32>,
    /// Linha do turno no quadro anterior: ver `board::animate_line`.
    line: Option<(f32, f32)>,
    /// O tempo do turno já apareceu: só para o log.
    timed: bool,
    /// Cronômetro na tela: ver `board::clock`.
    clock: Option<String>,
    /// Campeões banidos na última olhada; None = ainda não olhou.
    bans: Option<Vec<String>>,
    /// Destaques de cada lado, na ordem: o primeiro está em andamento.
    splash: [Vec<Splash>; 2],
    /// Escolha que cada lado mostra agora no cartão.
    reveal: [Option<Reveal>; 2],
    /// Cartão cujos números estão apagando porque o lado já escolheu de novo, e desde quando.
    leaving: [Option<(usize, f32)>; 2],
    /// Quanto cada cartão está aberto (0 a 1), e as larguras que estão na tela: ver `board::widths`.
    open: [[f32; 5]; 2],
    widths: [[f32; 5]; 2],
    /// Os dois times no save, e o histórico dos campeões na competição deles.
    pair: Option<[usize; 2]>,
    stats: stats::Stats,
    /// Nomes dos times, para guardar a escalação deste mapa.
    teams: [String; 2],
    /// Campeões dos mapas anteriores, e se a faixa "Series Ban" já está na tela.
    maps: Vec<[series::Lineup; 2]>,
    series: bool,
    /// Cartões brilhando: lado, cartão e o segundo em que começou.
    locks: Vec<(usize, usize, f32)>,
    /// Tamanho do desenho de cada cartão na última olhada, durante a troca.
    seen: [[(f32, f32); 5]; 2],
    swap: bool,
    /// Cartão selecionado na troca, em cada lado, e desde quando.
    selected: [Option<(usize, f32)>; 2],
    /// Não dá mais para saber qual é qual entre dois campeões do mesmo tamanho: ver `champ_at`.
    lost: [bool; 2],
    /// Seleção que terminou em um deles, desde quando: se nada mudar de tamanho, podem ter trocado entre si.
    doubt: [Option<(usize, f32)>; 2],
    /// Cartão sob o mouse e o nome no painel do jogo, na última olhada.
    hover: Option<(usize, usize, String)>,
    /// Cartões que mudaram pelo nome e ainda não foram redesenhados.
    redraw: Vec<(usize, usize)>,
    swap_rows: usize,
    /// Vitórias na série, e quantas vezes já procurou: ver `series`.
    wins: Option<[usize; 2]>,
    wins_tries: usize,
    /// Placar que já está na tela: vitórias necessárias e as de cada time.
    sets: Option<(usize, [usize; 2])>,
    search: Option<series::Search>,
    /// Campeões da grade: reler os 80 nomes a cada olhada custava mais que a olhada.
    grid: Vec<String>,
    /// Quantos registros de posição já foram para o log nesta tela.
    dumps: u32,
}

struct Client {
    art: art::Art,
    st: Mutex<State>,
}

impl StableExtension for Client {
    fn post_update(&self, ctx: &mut StableClient<'_>, _dt_micros: u64) {
        let start = Instant::now();
        logos::watch(ctx);
        series::watch_result(ctx);
        let mut st = self.st.lock().unwrap_or_else(|e| e.into_inner());
        if !ctx.ui_exists(DRAFT) {
            if st.cost.frames > 0 {
                log_line(&std::mem::take(&mut st.cost).report());
                remember_map(&mut st);
            }
            return;
        }
        self.frame(ctx, &mut st);
        st.cost.add(start.elapsed());
        let moving = (0..2).any(|s| st.reveal[s].is_some() || !st.splash[s].is_empty());
        st.cost.pace(start, moving);
    }
}

impl Client {
    fn frame(&self, ctx: &mut StableClient<'_>, st: &mut State) {
        if !ctx.ui_exists(MARKER) {
            // Largura 0 = primeiro quadro: o jogo ainda não calculou o layout.
            if ctx.ui_node_rect("main.bottom").map_or(true, |r| r.2 <= 0.0) {
                return;
            }
            if !board::supported(ctx) {
                if !st.unsupported {
                    log_line(&format!("tela nao suportada: {:?}", ctx.ui_node_rect("main.champions_bg")));
                }
                st.unsupported = true;
                return;
            }
            log_line("---- draft novo");
            let names = SIDES.map(|side| ctx.ui_text(&format!("main.bottom.{side}_side.name")).unwrap_or_default());
            let ids = stage::teams(ctx, &names);
            let teams = ids.map(|id| ctx.team_name(id?));
            let emblems = ids.map(|id| ctx.record_get_string(RecordKindV1::Team, id?, "logo"));
            theme::load(|default| logos::pair(&logos::chosen(), &teams, &emblems, default));
            stage::spawn(ctx);
            if !ctx.ui_exists(MARKER) {
                return;
            }
            // A tela pode ser remontada no meio do mesmo mapa: aí ele ainda não acabou, e nada é guardado.
            *st = State { opened: Some(Instant::now()), maps: series::played(&names), teams: names, ..State::default() };
            board::build(ctx);
            if theme::current().white_logos {
                for (s, logo) in emblems.iter().enumerate() {
                    board::set_white_logo(ctx, s, logo.as_deref());
                }
            }
            spawn_buttons(ctx);
        }
        let t = st.opened.map_or(0.0, |o| o.elapsed().as_secs_f32());
        if !st.swap && ctx.ui_visible("main.swap") == Some(true) {
            (0..2).for_each(|s| self.stop_reveal(ctx, st, s));
            start_swap(ctx, st, t);
        }
        // O tempo corre: quando a vez chega, a lista volta. Só nesse instante, para o botão continuar valendo.
        let my_turn = ctx.ui_visible(MY_TURN) == Some(true) && ctx.ui_visible(COACH) != Some(true);
        if my_turn != st.my_turn {
            st.my_turn = my_turn;
            log_line(&format!("minha vez: {my_turn}"));
            if my_turn {
                STAGE.store(false, Ordering::Relaxed);
            }
        }
        // Na troca, só a tela de troca.
        let stage = STAGE.load(Ordering::Relaxed) && !st.swap;
        if st.stage != Some(stage) {
            st.stage = Some(stage);
            stage::show(ctx, stage);
            board::place_list(ctx, stage);
            // Já neste quadro: os bonecos só são montados quando o palco aparece.
            st.refreshed = None;
        }
        // Logo ao abrir, para o amarelo do jogo não aparecer. Em três momentos, porque a cópia do save às vezes chega
        // atrasada. A busca nele é aos poucos: de uma vez, travava o jogo por meio segundo (log da v0.12.4).
        let retry = st.wins.is_none() && st.search.is_none() && [0.0, 4.0, 10.0].get(st.wins_tries).is_some_and(|&at| t >= at);
        let need = if retry { board::need_wins(ctx) } else { 0 };
        if need > 0 {
            st.wins_tries += 1;
            let names = SIDES.map(|side| ctx.ui_text(&format!("main.bottom.{side}_side.name")).unwrap_or_default());
            let teams = stage::teams(ctx, &names);
            if let [Some(a), Some(b)] = teams {
                st.pair = Some([a, b]);
                st.wins = series::from_screen(ctx, [a, b], need);
                // Em série de um mapa não há vitória anterior.
                if st.wins.is_none() && need > 1 {
                    st.search = Some(series::Search::new(ctx, [a, b]));
                }
            }
            log_line(&format!("serie: times {teams:?} vitorias {:?}", st.wins));
        }
        if let Some(found) = st.search.as_mut().and_then(|s| s.step(ctx)) {
            st.search = None;
            if let Some((wins, maps)) = found {
                st.wins = Some(wins);
                if st.maps.is_empty() {
                    st.maps = maps;
                }
            }
        }
        if st.rosters.is_none() {
            st.rosters = stage::Rosters::new(ctx);
        }
        if st.rosters.as_mut().is_some_and(|r| r.step(ctx)) && st.names.iter().flatten().any(|n| stage::cut(n).is_some()) {
            // Reescreve os nomes, agora inteiros.
            st.names = Default::default();
            st.refreshed = None;
        }
        if let Some(rosters) = st.rosters.as_ref().filter(|r| stage && r.ready() && st.seated < stage::SEATS) {
            if st.names.iter().all(|side| !side.is_empty() && side.iter().all(|n| !n.is_empty())) {
                stage::seat(ctx, &st.names, rosters, st.seated);
                st.seated += 1;
            }
        }
        if let Some(pair) = st.pair {
            st.stats.step(ctx, pair);
        }
        // Times conhecidos e nada achado: ninguém venceu ainda.
        let wins = st.wins.or((st.pair.is_some() && st.search.is_none()).then_some([0, 0]));
        board::hold_sets(ctx, wins, &mut st.sets);
        let covered = OVERLAYS.iter().any(|n| ctx.ui_visible(n) == Some(true));
        let shown = (!covered && ctx.ui_visible(COACH) != Some(true)).then_some(stage);
        if st.buttons != Some(shown) {
            st.buttons = Some(shown);
            for (node, _, to_stage) in BUTTONS {
                ctx.ui_set_visible(&format!("main.{node}"), shown == Some(!to_stage));
            }
        }
        if due(&mut st.refreshed, REFRESH) {
            self.refresh(ctx, st, stage);
        }
        if due(&mut st.checked, if st.swap { CHECK_SWAP } else { CHECK }) {
            if st.swap {
                self.follow_swap(ctx, st, t);
            } else {
                // Antes do turno: quem baniu é quem estava na vez até agora.
                self.update_bans(ctx, st, t);
                self.update_cards(ctx, st, t);
                update_turn(ctx, st);
            }
        }
        if st.swap {
            for s in 0..2 {
                let selected = board::swap_selected(ctx, s);
                if selected != st.selected[s].map(|(i, _)| i) {
                    log_line(&format!("selecionado {}: {selected:?}", SIDES[s]));
                    board::set_selected(ctx, s, selected);
                    if let (None, Some((i, _))) = (selected, st.selected[s]) {
                        st.doubt[s] = has_twin(&st.sizes[s], st.champs[s][i].as_deref()).then_some((i, t));
                    }
                    st.selected[s] = selected.map(|i| (i, t));
                }
                if let Some((i, since)) = st.selected[s] {
                    board::animate_selected(ctx, s, i, t - since);
                }
            }
        }
        (0..2).for_each(|s| self.animate_cards(ctx, st, s, t));
        for (s, slots) in st.slots.iter().enumerate() {
            for (i, (slot, champ)) in slots.iter().zip(&st.champs[s]).take(5).enumerate() {
                board::hold_guess(ctx, s, i, slot, champ.as_ref().is_some_and(|c| self.art_of(c).is_some()), st.swap, st.widths[s][i], st.reveal[s].as_ref().is_some_and(|r| r.numbers && r.card == i));
            }
        }
        for s in 0..2 {
            board::hold_slots(ctx, &st.slots[s], &st.widths[s], st.reveal[s].is_some());
        }
        board::hold_hints(ctx);
        board::hold_patch(ctx);
        board::hold_buttons(ctx, st.swap, st.series);
        animate(ctx, st, t, stage, covered);
        st.last = t;
    }
}

/// Fim do draft: a escalação final vai para o "Series Ban" do próximo mapa.
fn remember_map(st: &mut State) {
    // Quem o jogo escondeu até o fim entra pelo palpite.
    let side = |s: usize| (st.teams[s].clone(), std::array::from_fn(|i| {
        st.champs[s].get(i).cloned().flatten().or_else(|| st.order[s].get(i).cloned().flatten())
    }));
    let map: [(String, series::Lineup); 2] = [side(0), side(1)];
    // Um draft abandonado no meio não conta. Um ou outro campeão pode ter ficado sem identificar.
    if st.swap && map.iter().flat_map(|m| &m.1).flatten().count() >= 8 {
        series::remember(map);
    }
}

fn due(last: &mut Option<Instant>, every: Duration) -> bool {
    let now = last.map_or(true, |t| t.elapsed() >= every);
    if now {
        *last = Some(Instant::now());
    }
    now
}

/// Só mexe no que está em movimento: parado, o draft não custa quase nada.
fn animate(ctx: &mut StableClient<'_>, st: &mut State, t: f32, stage: bool, covered: bool) {
    if !st.intro_done {
        board::intro(ctx, t);
        st.intro_done = t >= board::INTRO;
    }
    if stage {
        board::hold_list(ctx);
        stage::animate(ctx, t, st.last);
    }
    board::animate_turn(ctx, t, st.active, &st.turn);
    let left = board::time_left(ctx).filter(|_| !st.swap);
    if left.is_some() != st.timed {
        st.timed = left.is_some();
        log_line(&format!("tempo do turno: {left:?}"));
    }
    let clock = board::clock(ctx);
    if clock != st.clock {
        if clock.is_none() || st.clock.is_none() {
            log_line(&format!("cronometro: {clock:?}"));
        }
        board::set_clock(ctx, clock.as_deref());
        st.clock = clock;
    }
    board::animate_line(ctx, &mut st.line, left, st.active, t - st.last);
    for s in 0..2 {
        // Um por vez: o seguinte, ao começar, encerra o que estava em andamento.
        while st.splash[s].get(1).is_some_and(|next| t >= next.start) {
            finish_splash(ctx, st, s, t);
        }
        let Some(splash) = st.splash[s].first_mut().filter(|p| t >= p.start) else { continue };
        let since = t - splash.start;
        if !splash.open {
            let player = splash.show.card.map_or("", |i| st.full[s].get(i).map_or("", |n| n.trim()));
            splash.open = board::start_splash(ctx, &splash.show, &splash.champ, player);
            if !splash.open {
                finish_splash(ctx, st, s, t);
                continue;
            }
        }
        // Já no começo: se um aviso esconder o destaque, o cartão não fica vazio.
        if !splash.placed {
            splash.placed = true;
            if let Some(i) = splash.show.card {
                board::set_art(ctx, s, i, &st.slots[s][i], Some(&splash.show.art));
            }
        }
        if since >= splash.show.length() {
            finish_splash(ctx, st, s, t);
            continue;
        }
        board::animate_splash(ctx, &splash.show, since);
        board::show_splash(ctx, &splash.show, !covered);
    }
    for &(s, i, start) in st.locks.iter().filter(|l| t >= l.2) {
        board::animate_lock(ctx, s, i, (t - start).min(board::LOCK));
    }
    st.locks.retain(|l| t - l.2 < board::LOCK);
}

/// Encerra o primeiro destaque do lado, se houver: a arte fica no cartão, que brilha.
fn finish_splash(ctx: &mut StableClient<'_>, st: &mut State, s: usize, t: f32) {
    if st.splash[s].is_empty() {
        return;
    }
    let splash = st.splash[s].remove(0);
    board::show_splash(ctx, &splash.show, false);
    let Some(i) = splash.show.card else { return };
    if let Some(slot) = st.slots[s].get(i).filter(|_| !splash.placed) {
        board::set_art(ctx, s, i, slot, Some(&splash.show.art));
    }
    st.locks.push((s, i, t));
}

/// Campeões que o jogo marca na grade com o número da escolha do lado: posição (a partir de 0) e campeão. `swap` =
/// na troca a grade está coberta, mas o texto continua lá: vale mesmo se o jogo a der como escondida.
fn numbered(ctx: &StableClient<'_>, side: &str, swap: bool) -> Vec<(usize, String)> {
    let number = |champ: &String| {
        let badge = format!("{GRID}.{champ}.{side}");
        badge_slot(&ctx.ui_text(&format!("{badge}.text")).unwrap_or_default()).filter(|&i| i < 5 && (swap || ctx.ui_visible(&badge) == Some(true)))
    };
    ctx.ui_child_names(GRID).into_iter().filter_map(|c| Some((number(&c)?, c))).collect()
}

/// Completa a ordem das escolhas com os que faltam.
fn fill_order(order: &mut [Option<String>], picks: Vec<(usize, String)>) {
    for (i, champ) in picks {
        if order.get(i).is_some_and(Option::is_none) && !order.iter().flatten().any(|c| *c == champ) {
            order[i] = Some(champ);
        }
    }
}

/// Tamanho do desenho no cartão, da tabela de tools/unique_sizes.py.
fn table_size(champ: &str) -> Option<(f32, f32)> {
    let line = include_str!("sizes.tsv").lines().find(|l| l.split('\t').next() == Some(champ))?;
    let mut n = line.split('\t').skip(1).map(|v| v.parse().ok());
    Some((n.next()??, n.next()??))
}

fn champ_name(ctx: &StableClient<'_>, champ: &str) -> String {
    ctx.ui_text(&format!("{GRID}.{champ}.name")).unwrap_or_default().trim().to_string()
}

fn spawn_buttons(ctx: &mut StableClient<'_>) {
    for (node, text, to_stage) in BUTTONS {
        let source = format!(
            r##"{node}:color_icon_button {{
  @"asset/base/style/main#secondary_button";
  x: 840px; y: 778px; width: 240px; height: 40px; visible: false;
  text: {{ font: "asset/base/font/set/bold"; text: "{text}"; align_x: Center; align_y: Center; size: 16; }}
}}"##
        );
        let ok = ctx.ui_spawn_source("main", &source)
            && ctx.ui_register_path_events(&format!("main.{node}"), move |ctx| {
                if ctx.ui_current_event().is_some_and(|e| e.kind == Some(UiEventKindV1::Click)) {
                    STAGE.store(to_stage, Ordering::Relaxed);
                }
            });
        log_line(&format!("botao {node}: {ok}"));
    }
}

/// De quem é a vez, pelos marcadores do próprio jogo nos bans e nas escolhas.
fn update_turn(ctx: &mut StableClient<'_>, st: &mut State) {
    let on = |path: String| ctx.ui_visible(&path) == Some(true);
    let turn = [0, 1].map(|s| st.slots[s].iter().map(|n| on(format!("{n}.in_turn"))).collect::<Vec<_>>());
    let bans = [0, 1].map(|s| board::ban_turn(ctx, s));
    let active = (0..2).find(|&s| turn[s].contains(&true) || bans[s].is_some());
    // Durante a entrada os bans ainda estão andando.
    let ban = active.and_then(|s| bans[s]).filter(|_| st.intro_done);
    if active != st.active || turn != st.turn || ban != st.ban_turn {
        board::set_turn(ctx, active, &turn, ban);
        (st.active, st.turn, st.ban_turn) = (active, turn, ban);
    }
}

/// A API devolve o texto do jogo sem preencher os números ("Ban Phase ({Step}/{Total})"): só a fase serve.
fn phase(step: &str) -> &'static str {
    let step = step.to_lowercase();
    ["swap", "ban", "pick"].iter().position(|p| {
        // "banpick" é o nome da tela, não da fase.
        step.replace("banpick", "").contains(p)
    }).map_or("", |i| ["SWAP PHASE", "BAN PHASE", "PICK PHASE"][i])
}

fn start_swap(ctx: &mut StableClient<'_>, st: &mut State, t: f32) {
    st.swap = true;
    board::set_turn(ctx, None, &[vec![false; 5], vec![false; 5]], None);
    (st.active, st.turn, st.ban_turn, st.dumps) = (None, Default::default(), None, 0);
    for s in 0..2 {
        while !st.splash[s].is_empty() {
            finish_splash(ctx, st, s, t);
        }
        // Sem animação: a tela de troca já cobriu tudo. Em 0, `animate_cards` escreve as larguras de novo.
        (st.open[s], st.widths[s]) = ([0.0; 5], [0.0; 5]);
    }
    board::move_tools(ctx);
    board::hide_series(ctx);
    st.order = st.champs.clone();
    log_line(&format!("troca: tamanhos={:?}", st.sizes));
}

impl Client {
    fn refresh(&self, ctx: &mut StableClient<'_>, st: &mut State, stage: bool) {
        board::place_list(ctx, stage);
        // Relidos por `update_bans`: um filtro pode trocar os campeões sem mudar quantos são.
        st.grid.clear();
        board::fit_bans(ctx, st.intro_done);
        let step = if st.swap { "swap".into() } else { ctx.ui_text("main.header.step").unwrap_or_default() };
        if step != st.step {
            log_line(&format!("fase: {step:?}"));
            board::set_step(ctx, lang::say(phase(&step)));
            st.step = step;
        }
        for (s, side) in SIDES.iter().enumerate() {
            let slots = board::slots(ctx, side);
            // Cartão com a altura do jogo = recriado.
            let reset = slots.first().and_then(|n| ctx.ui_node_rect(n)).is_some_and(|r| r.3 > 0.0 && r.3 < 200.0);
            if slots != st.slots[s] || reset {
                board::style_slots(ctx, s, &slots);
                st.names[s] = vec![String::new(); slots.len()];
                st.done[s] = vec![false; slots.len()];
                st.champs[s] = vec![None; slots.len()];
                st.slots[s] = slots;
            }
            let names: Vec<String> = st.slots[s].iter().take(5).map(|n| ctx.ui_text(&format!("{n}.wait.name")).unwrap_or_default().trim().to_string()).collect();
            if names != st.names[s] {
                let tag = board::team_tag(&names);
                st.full[s] = stage::full_names(&names, s, st.rosters.as_ref());
                for (i, name) in st.full[s].iter().enumerate() {
                    let short = tag.and_then(|t| name.strip_prefix(t)).map_or(name.as_str(), str::trim);
                    board::set_name(ctx, s, i, short);
                }
                let team = ctx.ui_text(&format!("main.bottom.{side}_side.name")).unwrap_or_default();
                board::set_tag(ctx, s, tag.unwrap_or(team.trim()));
                st.names[s] = names;
            }
        }
        if st.swap && st.swap_rows == 0 {
            st.swap_rows = board::shrink_swap(ctx);
        }
        // O modo de draft não está na API: o Fearless marca na grade quem já saiu.
        if !st.series && !st.maps.is_empty() {
            let out = |c: &String| ["fearless_x", "fearless_icon"].iter().any(|n| ctx.ui_visible(&format!("{GRID}.{c}.{n}")) == Some(true));
            if st.maps.iter().flatten().flatten().flatten().any(out) {
                st.series = true;
                board::set_series(ctx, &st.maps, &|c| self.art_of(c).map(String::from));
            }
        }
        // Dois registros: logo depois de montar e com o layout já calculado.
        if st.dumps < 2 {
            st.dumps += 1;
            dump(ctx, st);
        }
    }

    fn update_cards(&self, ctx: &mut StableClient<'_>, st: &mut State, t: f32) {
        for (s, side) in SIDES.iter().enumerate() {
            for i in 0..st.slots[s].len().min(5) {
                let done = ctx.ui_visible(&format!("{}.done", st.slots[s][i])) == Some(true);
                if done != st.done[s][i] {
                    st.done[s][i] = done;
                    st.champs[s][i] = None;
                    // Escolha desfeita no meio do destaque.
                    if let Some(k) = st.splash[s].iter().position(|p| p.show.card == Some(i)) {
                        let splash = st.splash[s].remove(k);
                        board::show_splash(ctx, &splash.show, false);
                    }
                    if st.reveal[s].as_ref().is_some_and(|r| r.card == i) {
                        self.stop_reveal(ctx, st, s);
                    }
                    board::set_pick(ctx, s, i, done, "");
                    board::set_art(ctx, s, i, &st.slots[s][i], None);
                }
                if let (Some(champ), Some(size)) = (&st.champs[s][i], board::icon_size(ctx, &st.slots[s][i])) {
                    if !st.sizes[s].iter().any(|(c, _)| c == champ) {
                        // Pode separar dois do mesmo tamanho: ver se a posição do desenho muda com o campeão.
                        let rect = |n: &str| ctx.ui_node_rect(&format!("{}{n}", st.slots[s][i]));
                        log_line(&format!("desenho {champ}: {:?} em {:?}", rect(".done.champion.icon"), rect(".done.champion")));
                    }
                    st.sizes[s].retain(|(c, _)| c != champ);
                    st.sizes[s].push((champ.clone(), size));
                }
            }
            // Só varre a grade quando falta identificar alguém.
            if !st.done[s].iter().zip(&st.champs[s]).any(|(d, c)| *d && c.is_none()) {
                continue;
            }
            for (i, champ) in numbered(ctx, side, false) {
                if st.done[s].get(i) != Some(&true) || st.champs[s][i].is_some() {
                    continue;
                }
                log_line(&format!("escolha {side} {i}: {champ}"));
                let name = champ_name(ctx, &champ);
                board::set_pick(ctx, s, i, true, &name);
                let art = self.art_of(&champ);
                // Dos mapas anteriores, a grade diz se é Fearless (`series`). No primeiro só dá para supor o modo do save; série de um
                // mapa não tem Fearless.
                let fearless = st.series || st.maps.is_empty() && st.stats.plays_fearless() && board::need_wins(ctx) > 1;
                let line = st.stats.line(&champ, fearless);
                if theme::current().in_card() {
                    let old = st.reveal[s].take_if(|r| r.numbers && theme::current().vertical && t - r.start > board::NUMBERS);
                    self.stop_reveal(ctx, st, s);
                    st.leaving[s] = old.map(|r| (r.card, t));
                    if art.is_some() {
                        board::set_art(ctx, s, i, &st.slots[s][i], art);
                    }
                    if let Some(line) = &line {
                        board::set_numbers(ctx, s, i, &name, line);
                    }
                    st.locks.push((s, i, t + board::LAND));
                    st.reveal[s] = Some(Reveal { card: i, champ: champ.clone(), start: t, numbers: line.is_some() });
                    // A arte nova nasce com a largura normal.
                    st.widths[s] = [0.0; 5];
                } else if let Some(art) = art {
                    board::show_native(ctx, &st.slots[s][i], false);
                    st.splash[s].push(Splash { show: board::Show { side: s, card: Some(i), art: art.to_string(), line }, champ: name, start: t, open: false, placed: false });
                } else {
                    // Sem arte: o cartão brilha quando a cartinha do jogo sai da tela.
                    st.locks.push((s, i, t + board::LAND));
                }
                st.champs[s][i] = Some(champ);
            }
        }
    }

    fn update_bans(&self, ctx: &mut StableClient<'_>, st: &mut State, t: f32) {
        if ctx.ui_child_count(GRID) != Some(st.grid.len()) {
            st.grid = ctx.ui_child_names(GRID);
        }
        let banned: Vec<String> = st.grid.iter().filter(|champ| ctx.ui_visible(&format!("{GRID}.{champ}.ban")) == Some(true)).cloned().collect();
        let Some(before) = st.bans.replace(banned.clone()) else { return };
        // Mais de um de uma vez = "Finish Ban/Pick Now": não dá para saber de quem é cada um.
        let (Some(champ), Some(s)) = (only_new(&before, &banned), st.active) else { return };
        let art = self.art_of(champ);
        log_line(&format!("ban {}: {champ} arte={}", SIDES[s], art.is_some()));
        let Some(art) = art else { return };
        if let Some(x) = st.ban_turn {
            board::set_ban_art(ctx, x, art);
        }
        let show = board::Show { side: s, card: None, art: art.to_string(), line: None };
        st.splash[s].push(Splash { show, champ: champ_name(ctx, champ), start: t, open: false, placed: true });
    }

    /// A escolha que o lado mostrava no cartão termina.
    fn stop_reveal(&self, ctx: &mut StableClient<'_>, st: &mut State, s: usize) {
        if let Some(old) = st.reveal[s].take() {
            board::end_reveal(ctx, s, old.card, self.art_of(&old.champ));
        }
        if let Some((i, _)) = st.leaving[s].take() {
            board::end_reveal(ctx, s, i, None);
        }
    }

    /// Abre e fecha os cartões: o da escolha que se mostra, ou, na LPL, o da vez.
    fn animate_cards(&self, ctx: &mut StableClient<'_>, st: &mut State, s: usize, t: f32) {
        if let Some((i, since)) = st.leaving[s] {
            if board::fade_numbers(ctx, s, i, t - since) {
                board::end_reveal(ctx, s, i, None);
                st.leaving[s] = None;
            }
        }
        let mut wide = None;
        if let Some(r) = &st.reveal[s] {
            let since = t - r.start;
            if since >= board::reveal_end(r.numbers) {
                self.stop_reveal(ctx, st, s);
            } else {
                board::animate_reveal(ctx, s, r.card, self.art_of(&r.champ), since, r.numbers);
                wide = (since >= board::REVEAL).then_some(r.card);
            }
        } else if theme::current().id == "lpl" && st.active == Some(s) && st.intro_done {
            // Com dois escolhendo ao mesmo tempo, nenhum abre.
            let mut on = (0..5).filter(|&i| st.turn[s].get(i) == Some(&true));
            wide = on.next().filter(|_| on.next().is_none());
        }
        let step = (t - st.last).max(0.0) / board::GROW_TIME;
        for (i, open) in st.open[s].iter_mut().enumerate() {
            *open = if wide == Some(i) { (*open + step).min(1.0) } else { (*open - step).max(0.0) };
        }
        let widths = board::widths(&st.open[s]);
        if widths != st.widths[s] {
            let arts = std::array::from_fn(|i| st.champs[s].get(i).and_then(|c| self.art_of(c.as_ref()?)));
            board::place_cards(ctx, s, &widths, &arts);
            st.widths[s] = widths;
        }
    }

    fn art_of(&self, champ: &str) -> Option<&str> {
        self.art.get(&champ.to_lowercase()).map(String::as_str)
    }

    /// Na troca, os campeões mudam de cartão, e a API não diz qual foi para onde.
    fn follow_swap(&self, ctx: &mut StableClient<'_>, st: &mut State, t: f32) {
        read_hover(ctx, st);
        for s in 0..2 {
            // A última escolha pode chegar junto com a troca, antes de `update_cards` registrá-la.
            if st.order[s].contains(&None) {
                fill_order(&mut st.order[s], numbered(ctx, SIDES[s], true));
            }
            for champ in st.order[s].iter().flatten() {
                if !st.sizes[s].iter().any(|(c, _)| c == champ) {
                    let Some(size) = table_size(champ) else { continue };
                    log_line(&format!("tamanho pela tabela: {champ} {size:?}"));
                    st.sizes[s].push((champ.clone(), size));
                }
            }
            // O jogo esconde a ordem do adversário ("?") até ele confirmar.
            let guesses: Vec<_> = st.slots[s].iter().map(|slot| {
                board::toolbox_guess(ctx, slot).and_then(|(text, size)| champ_by_guess(&st.sizes[s], &text, size))
            }).collect();
            // Guardado: se os palpites sumirem, os cartões não voltam atrás.
            let expected = arrange(&st.order[s], &guesses);
            st.order[s] = expected.clone();
            // Nos saves o jogo não esconde a ordem, e a arte contradizia a etiqueta: com etiqueta, vale o palpite.
            let guessing = st.slots[s].iter().any(|slot| board::guess_shown(ctx, slot));
            let mut moved = 0;
            for i in 0..st.slots[s].len().min(5) {
                let Some(size) = board::icon_size(ctx, &st.slots[s][i]) else { continue };
                // O jogo estreita o desenho enquanto vira o cartão: espera parar.
                if std::mem::replace(&mut st.seen[s][i], size) != size {
                    continue;
                }
                let hidden = guessing || !st.sizes[s].iter().any(|(_, k)| same_size(*k, size));
                st.lost[s] |= hidden;
                let champ = if hidden { expected.get(i).cloned().flatten() } else { champ_at(&st.sizes[s], &st.champs[s], i, size, st.lost[s]) };
                let redraw = st.redraw.contains(&(s, i));
                if champ == st.champs[s][i] && !redraw {
                    continue;
                }
                st.redraw.retain(|r| *r != (s, i));
                log_line(&format!("troca {} {i}: {champ:?} {size:?}", SIDES[s]));
                let name = champ.as_ref().map(|c| champ_name(ctx, c)).unwrap_or_default();
                board::set_pick(ctx, s, i, true, &name);
                board::set_art(ctx, s, i, &st.slots[s][i], champ.as_ref().and_then(|c| self.art_of(c)));
                st.champs[s][i] = champ;
                st.locks.push((s, i, t));
                moved += 1;
                if st.doubt[s].is_some_and(|(k, _)| k == i) {
                    st.doubt[s] = None;
                }
            }
            // Mais de dois de uma vez = o técnico arrumou o time. Um segundo parado = trocaram entre si, ou desistiu.
            st.lost[s] |= moved > 2 || st.doubt[s].is_some_and(|(_, since)| t - since > 1.0);
        }
    }
}

/// Com o mouse no cartão, o jogo abre um painel com o nome do campeão: é a única certeza entre dois do mesmo
/// tamanho. Sabendo um, o outro sai por eliminação (`champ_at`).
fn read_hover(ctx: &StableClient<'_>, st: &mut State) {
    let now = board::hovered(ctx, &st.slots);
    let changed = std::mem::replace(&mut st.hover, now.clone()) != now;
    // O painel pode mudar um instante depois do cartão: só vale quando repete.
    let Some((s, i, name)) = now else { return };
    if changed {
        log_line(&format!("mouse em {} {i}: {name:?}", SIDES[s]));
        return;
    }
    let Some(size) = board::icon_size(ctx, &st.slots[s][i]) else { return };
    let known = st.sizes[s].iter().find(|(c, k)| same_size(*k, size) && champ_name(ctx, c) == name);
    let Some(champ) = known.map(|(c, _)| c.clone()) else { return };
    if st.champs[s][i].as_ref() == Some(&champ) || !has_twin(&st.sizes[s], Some(&champ)) {
        return;
    }
    log_line(&format!("pelo nome {} {i}: {champ}", SIDES[s]));
    let changed = settle(&mut st.champs[s], i, champ);
    st.redraw.extend(changed.into_iter().map(|k| (s, k)));
    st.lost[s] = false;
    st.doubt[s] = None;
}

/// O cartão `i` é mesmo de `champ`: quem o tinha por engano volta a ser desconhecido. Devolve os que mudaram.
fn settle(champs: &mut [Option<String>], i: usize, champ: String) -> Vec<usize> {
    let mut changed: Vec<usize> = (0..champs.len()).filter(|&k| champs[k].as_ref() == Some(&champ)).collect();
    for &k in &changed {
        champs[k] = None;
    }
    champs[i] = Some(champ);
    changed.push(i);
    changed
}

/// O campeão do cartão `i`, pelo tamanho do desenho. Dois do mesmo tamanho: o que já estava ali ou o que sobrou,
/// e None quando não dá para saber (`lost`): o cartão fica com o desenho do jogo, que está certo.
fn champ_at(sizes: &[(String, (f32, f32))], champs: &[Option<String>], i: usize, size: (f32, f32), lost: bool) -> Option<String> {
    let same: Vec<&String> = sizes.iter().filter(|(_, s)| same_size(*s, size)).map(|(c, _)| c).collect();
    if same.len() < 2 || lost {
        return same.first().filter(|_| same.len() == 1).map(|c| c.to_string());
    }
    if let Some(champ) = champs[i].as_ref().filter(|c| same.contains(c)) {
        return Some(champ.clone());
    }
    let mut free = same.into_iter().filter(|c| !champs.iter().flatten().any(|k| k == *c));
    free.next().filter(|_| free.next().is_none()).cloned()
}

fn has_twin(sizes: &[(String, (f32, f32))], champ: Option<&str>) -> bool {
    let size = sizes.iter().find(|(c, _)| Some(c.as_str()) == champ).map(|(_, s)| *s);
    size.is_some_and(|size| sizes.iter().filter(|(_, s)| same_size(*s, size)).count() > 1)
}

/// O único campeão que entrou na lista desde a última olhada.
fn only_new<'a>(before: &[String], now: &'a [String]) -> Option<&'a String> {
    let mut new = now.iter().filter(|c| !before.contains(c));
    new.next().filter(|_| new.next().is_none())
}

/// O número na grade é a ordem da escolha, e os cartões se enchem nessa ordem.
fn badge_slot(text: &str) -> Option<usize> {
    text.trim().parse::<usize>().ok()?.checked_sub(1)
}

/// Folga pequena: `tools/unique_sizes.py` separa os campeões por 0,15 px na tela.
fn same_size(a: (f32, f32), b: (f32, f32)) -> bool {
    (a.0 - b.0).abs() < 0.05 && (a.1 - b.1).abs() < 0.05
}

/// None se dois campeões do time têm o mesmo tamanho.
fn champ_by_size(sizes: &[(String, (f32, f32))], size: (f32, f32)) -> Option<String> {
    let mut same = sizes.iter().filter(|(_, s)| same_size(*s, size));
    match (same.next(), same.next()) {
        (Some((champ, _)), None) => Some(champ.clone()),
        _ => None,
    }
}

/// Campeões do adversário enquanto a troca dele está escondida: cada palpite no seu cartão, e o resto na ordem
/// das escolhas. Sem palpite nenhum, nada muda.
fn arrange(order: &[Option<String>], guesses: &[Option<String>]) -> Vec<Option<String>> {
    let mut left: Vec<&String> = order.iter().flatten().collect();
    let mut out: Vec<Option<String>> = guesses.iter().map(|guess| {
        let k = left.iter().position(|c| Some(*c) == guess.as_ref())?;
        Some(left.remove(k).clone())
    }).collect();
    let mut left = left.into_iter();
    for empty in out.iter_mut().filter(|c| c.is_none()) {
        *empty = left.next().cloned();
    }
    out
}

/// O Toolbox escreve o nome no idioma do jogo, ou só a rota. Em inglês, o nome é o id do campeão com espaços;
/// senão, vale o tamanho do desenho.
fn champ_by_guess(sizes: &[(String, (f32, f32))], text: &str, size: (f32, f32)) -> Option<String> {
    let id = text.trim().to_lowercase().replace([' ', '-'], "_");
    let named = sizes.iter().find(|(c, _)| c.to_lowercase() == id).map(|(c, _)| c.clone());
    named.or_else(|| champ_by_size(sizes, size))
}

/// Posições reais, para conferir o layout pelo log.
fn dump(ctx: &StableClient<'_>, st: &State) {
    let mut nodes: Vec<String> = ["main.champions", "main.champion_info", "main.champion_info.skill1", "main.champion_info.ult",
        "main.timer_area", "main.bottom", "main.bottom.blue_side.bans", "main.bottom.red_side.bans", "main.swap",
        "main.swap.blue_table", "main.swap.red_table", "main.swap.bottom", "main.blue_picks", "main.red_picks", MARKER]
        .map(String::from)
        .to_vec();
    nodes.extend(st.slots.iter().flatten().cloned());
    for (s, side) in SIDES.iter().enumerate() {
        for root in (0..5).map(|i| board::art_root(s, i)) {
            nodes.extend(ctx.ui_child_names(&root).iter().map(|n| format!("{root}.{n}")));
        }
        // Para separar dois campeões do mesmo tamanho na troca.
        nodes.extend((0..5).map(|i| format!("main.swap.{side}_table.swap_slot_{i}.data.champion.icon")));
    }
    log_line(&format!("posicoes (cena {:?}):", ctx.client_scene_kind()));
    for n in nodes {
        log_line(&format!("  {n}: visivel={:?} rect={:?}", ctx.ui_visible(&n), ctx.ui_node_rect(&n)));
    }
    // Botões de outros mods, que os cartões podem cobrir.
    for name in ctx.ui_child_names("main.bottom") {
        log_line(&format!("  main.bottom.{name}: {:?}", ctx.ui_node_rect(&format!("main.bottom.{name}"))));
    }
    for node in ["", ".skill1", ".skill1.data", ".ult"].map(|n| format!("main.champion_info{n}")) {
        log_line(&format!("  {node}: filhos={:?}", ctx.ui_child_names(&node)));
    }
    for side in SIDES {
        for table in [format!("main.bottom.{side}_side.bans"), format!("main.swap.{side}_table")] {
            log_line(&format!("  {table}: filhos={:?}", ctx.ui_child_names(&table)));
        }
        for champ in st.champs.iter().flatten().flatten() {
            let text = ctx.ui_text(&format!("{GRID}.{champ}.{side}.text"));
            log_line(&format!("  {champ} {side}: texto={text:?}"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_the_swap_only_when_certain() {
        let sizes = vec![("a".to_string(), (129.0, 153.0)), ("b".to_string(), (93.0, 147.0)), ("c".to_string(), (93.0, 147.0))];
        assert_eq!(champ_by_size(&sizes, (129.0, 153.0)).as_deref(), Some("a"));
        assert_eq!(champ_by_size(&sizes, (93.0, 147.0)), None);
        assert_eq!(champ_by_size(&sizes, (50.0, 50.0)), None);
        assert!(!same_size((87.0, 153.0), (87.15, 153.0)));
    }

    #[test]
    fn twins_are_followed_until_lost() {
        let twin = (93.0, 147.0);
        let sizes = vec![("a".to_string(), (129.0, 153.0)), ("b".to_string(), twin), ("c".to_string(), twin)];
        let on = |names: [&str; 3]| names.map(|n| (!n.is_empty()).then(|| n.to_string())).to_vec();
        // Parados, continuam onde estavam.
        assert_eq!(champ_at(&sizes, &on(["a", "b", "c"]), 1, twin, false).as_deref(), Some("b"));
        // "a" trocou com "b": o cartão 1 já é "a", e no 0 só pode ser "b".
        assert_eq!(champ_at(&sizes, &on(["a", "a", "c"]), 0, twin, false).as_deref(), Some("b"));
        // Ainda não dá para saber, e depois de perder a conta também não.
        assert_eq!(champ_at(&sizes, &on(["a", "", ""]), 1, twin, false), None);
        assert_eq!(champ_at(&sizes, &on(["a", "b", "c"]), 1, twin, true), None);
        assert_eq!(champ_at(&sizes, &on(["a", "b", "c"]), 1, (129.0, 153.0), true).as_deref(), Some("a"));
        assert!(has_twin(&sizes, Some("b")) && !has_twin(&sizes, Some("a")) && !has_twin(&sizes, None));
    }

    #[test]
    fn a_name_settles_both_twins() {
        let twin = (93.0, 147.0);
        let sizes = vec![("a".to_string(), (129.0, 153.0)), ("b".to_string(), twin), ("c".to_string(), twin)];
        let some = |c: &str| Some(c.to_string());
        // Os dois desconhecidos, e um deles seguido errado.
        for mut champs in [vec![None, some("a"), None], vec![some("c"), some("a"), some("b")]] {
            // Quem mudou é redesenhado, também o que perdeu o campeão.
            let lost = champs[0].is_some();
            assert_eq!(settle(&mut champs, 2, "c".to_string()), if lost { vec![0, 2] } else { vec![2] });
            assert_eq!(champ_at(&sizes, &champs, 2, twin, false), some("c"));
            assert_eq!(champ_at(&sizes, &champs, 0, twin, false), some("b"));
        }
    }

    #[test]
    fn toolbox_guess_uses_name_then_size() {
        let sizes = vec![("dual_blader".to_string(), (129.0, 165.0)), ("gladiator".to_string(), (99.0, 171.0)), ("magic_knight".to_string(), (99.0, 171.0))];
        assert_eq!(champ_by_guess(&sizes, "Gladiator", (99.0, 171.0)).as_deref(), Some("gladiator"));
        assert_eq!(champ_by_guess(&sizes, "Mid", (129.0, 165.0)).as_deref(), Some("dual_blader"));
        assert_eq!(champ_by_guess(&sizes, "Mid", (99.0, 171.0)), None);
    }

    #[test]
    fn hidden_swap_keeps_the_picks_on_screen() {
        let some = |names: &[&str]| names.iter().map(|n| (!n.is_empty()).then(|| n.to_string())).collect::<Vec<_>>();
        let order = some(&["a", "b", "c"]);
        assert_eq!(arrange(&order, &some(&["", "", ""])), order);
        assert_eq!(arrange(&order, &some(&["c", "", ""])), some(&["c", "a", "b"]));
        assert_eq!(arrange(&order, &some(&["c", "c", "x"])), some(&["c", "a", "b"]));
        // Palpites que somem não desfazem o que já foi arrumado.
        let arranged = arrange(&order, &some(&["c", "", ""]));
        assert_eq!(arrange(&arranged, &some(&["", "", ""])), arranged);
    }

    #[test]
    fn one_ban_at_a_time() {
        let list = |names: &[&str]| names.iter().map(|n| n.to_string()).collect::<Vec<_>>();
        assert_eq!(only_new(&list(&["a"]), &list(&["a", "b"])).map(String::as_str), Some("b"));
        assert_eq!(only_new(&list(&["a"]), &list(&["a"])), None);
        assert_eq!(only_new(&list(&[]), &list(&["a", "b"])), None);
    }

    /// Partida do autor na v0.8.0: a Witch, última escolha, chegou junto com a troca, e o cartão dela virou outra Archer.
    #[test]
    fn last_pick_is_recognized_after_the_swap() {
        let some = |c: &str| Some(c.to_string());
        let mut order = vec![some("clockmaker"), some("spellbreaker"), some("gladiator"), some("archer"), None];
        fill_order(&mut order, vec![(3, "archer".into()), (4, "witch".into())]);
        assert_eq!(order[4], some("witch"));
        let sizes: Vec<_> = order.iter().flatten().map(|c| (c.clone(), table_size(c).unwrap())).collect();
        // O que o log mostrou no cartão 2 e nos que já tinham sido vistos.
        assert_eq!(champ_by_size(&sizes, (137.0, 177.0)), some("witch"));
        assert_eq!(champ_by_size(&sizes, (99.0, 135.0)), some("archer"));
        assert_eq!(champ_by_size(&sizes, (137.0, 135.0)), some("spellbreaker"));
        assert!(same_size(table_size("magic_knight").unwrap(), (99.149994, 171.0)));
        // O desenho "?" não pode parecer nenhum campeão.
        assert_eq!(champ_by_size(&sizes, (115.02936, 134.0)), None);
    }

    #[test]
    fn badge_number_is_the_card() {
        assert_eq!(badge_slot("1"), Some(0));
        assert_eq!(badge_slot("0"), None);
        assert_eq!(badge_slot(""), None);
    }

    #[test]
    fn phase_comes_from_key_or_text() {
        assert_eq!(phase("#asset/base/text/ui?banpick.ban_phase"), "BAN PHASE");
        assert_eq!(phase("#asset/base/text/ui?banpick.pick_phase"), "PICK PHASE");
        assert_eq!(phase("Pick Phase ({Step}/{Total})"), "PICK PHASE");
        assert_eq!(phase("swap"), "SWAP PHASE");
        assert_eq!(phase(""), "");
    }
}

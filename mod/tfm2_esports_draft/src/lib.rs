//! TFM2 Esports Draft: tela de escolha e banimento no estilo das transmissões de LoL.
//!
//! `board` cuida dos cartões e da lista de campeões; `stage`, do palco; `players`, dos bonecos; `art`, das
//! artes instaladas; aqui fica o ciclo da tela. O que acontece vai para %APPDATA%\TFM2EsportsDraft\mod.log.

mod art;
mod board;
mod players;
mod stage;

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
    log_line(&format!("==== init: v{}", env!("CARGO_PKG_VERSION")));
    let art = art::find();
    log_line(&format!("artes instaladas: {}", art.len()));
    let mut decl = StableMod::new(MOD_ID);
    decl.set_extension(Client { art, st: Mutex::default() });
    decl
}

declare_stable_mod!(init);

fn log_line(msg: &str) {
    let dir = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_default().join("TFM2EsportsDraft");
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("mod.log")) {
        let _ = writeln!(f, "{msg}");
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

#[derive(Default)]
struct State {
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
    filled: bool,
    slots: [Vec<String>; 2],
    names: [Vec<String>; 2],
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
    /// Campeões banidos na última olhada; None = ainda não olhou.
    bans: Option<Vec<String>>,
    /// Destaques de cada lado, na ordem: o primeiro está em andamento.
    splash: [Vec<Splash>; 2],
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
    /// Busca do nome no log, quando o adversário mostra a ordem: 0 = não fez, 1 = fez, 2 = conferiu.
    probe: u8,
    /// O time escondeu a ordem inteira ("?"): é o adversário.
    veiled: [bool; 2],
    refreshed_probe: Option<Instant>,
    probe_waited: bool,
    swap_rows: usize,
    /// Quantos registros de posição já foram para o log nesta tela.
    dumps: u32,
}

struct Client {
    art: art::Art,
    st: Mutex<State>,
}

impl StableExtension for Client {
    fn post_update(&self, ctx: &mut StableClient<'_>, _dt_micros: u64) {
        if !ctx.ui_exists(DRAFT) {
            return;
        }
        let mut st = self.st.lock().unwrap_or_else(|e| e.into_inner());
        let st = &mut *st;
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
            stage::spawn(ctx);
            if !ctx.ui_exists(MARKER) {
                return;
            }
            *st = State { opened: Some(Instant::now()), ..State::default() };
            board::build(ctx);
            spawn_buttons(ctx);
        }
        let t = st.opened.map_or(0.0, |o| o.elapsed().as_secs_f32());
        if !st.swap && ctx.ui_visible("main.swap") == Some(true) {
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
        }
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
        if st.probe == 1 && due(&mut st.refreshed_probe, REFRESH) {
            // O primeiro `due` passa na hora: a conferência fica para o seguinte, com o layout já refeito.
            if st.probe_waited {
                st.probe = 2;
                log_line("busca, depois de `auto`:");
                log_icons(ctx, st);
            }
            st.probe_waited = true;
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
            for (s, slots) in st.slots.iter().enumerate() {
                for (slot, champ) in slots.iter().zip(&st.champs[s]) {
                    board::hold_guess(ctx, slot, champ.as_ref().is_some_and(|c| self.art_of(c).is_some()));
                }
            }
        }
        for slots in &st.slots {
            board::hold_slots(ctx, slots);
        }
        board::hold_hints(ctx);
        board::hold_buttons(ctx, st.swap);
        animate(ctx, st, t, stage, covered);
        st.last = t;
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
    for s in 0..2 {
        // Um por vez: o seguinte, ao começar, encerra o que estava em andamento.
        while st.splash[s].get(1).is_some_and(|next| t >= next.start) {
            finish_splash(ctx, st, s, t);
        }
        let Some(splash) = st.splash[s].first_mut().filter(|p| t >= p.start) else { continue };
        let since = t - splash.start;
        if !splash.open {
            let player = splash.show.card.map_or("", |i| st.names[s][i].trim());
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
    let active = (0..2).find(|&s| {
        let bans = format!("main.bottom.{}_side.bans", SIDES[s]);
        turn[s].contains(&true)
            || ctx.ui_child_names(&bans).iter().any(|b| on(format!("{bans}.{b}")) && on(format!("{bans}.{b}.in_turn")))
    });
    if active != st.active || turn != st.turn {
        board::set_turn(ctx, active, &turn);
        (st.active, st.turn) = (active, turn);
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
    board::set_turn(ctx, None, &[vec![false; 5], vec![false; 5]]);
    (st.active, st.turn, st.dumps) = (None, Default::default(), 0);
    for s in 0..2 {
        while !st.splash[s].is_empty() {
            finish_splash(ctx, st, s, t);
        }
    }
    board::move_tools(ctx);
    st.order = st.champs.clone();
    log_line(&format!("troca: tamanhos={:?}", st.sizes));
}

impl Client {
    fn refresh(&self, ctx: &mut StableClient<'_>, st: &mut State, stage: bool) {
        board::place_list(ctx, stage);
        board::fit_red_bans(ctx);
        let step = if st.swap { "swap".into() } else { ctx.ui_text("main.header.step").unwrap_or_default() };
        if step != st.step {
            log_line(&format!("fase: {step:?}"));
            board::set_step(ctx, phase(&step));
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
            for i in 0..st.slots[s].len().min(5) {
                let name = ctx.ui_text(&format!("{}.wait.name", st.slots[s][i])).unwrap_or_default();
                if name != st.names[s][i] {
                    board::set_name(ctx, s, i, name.trim());
                    st.names[s][i] = name;
                }
            }
        }
        if !st.filled {
            st.filled = stage::fill(ctx, &st.names);
        }
        if st.swap && st.swap_rows == 0 {
            st.swap_rows = board::shrink_swap(ctx);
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
            for champ in ctx.ui_child_names(GRID) {
                let badge = format!("{GRID}.{champ}.{side}");
                if ctx.ui_visible(&badge) != Some(true) {
                    continue;
                }
                let text = ctx.ui_text(&format!("{badge}.text")).unwrap_or_default();
                let Some(i) = badge_slot(&text).filter(|&i| i < 5 && st.done[s].get(i) == Some(&true) && st.champs[s][i].is_none()) else { continue };
                log_line(&format!("escolha {side} {i}: {champ}"));
                let name = champ_name(ctx, &champ);
                board::set_pick(ctx, s, i, true, &name);
                let art = self.art_of(&champ);
                if let Some(art) = art {
                    board::show_native(ctx, &st.slots[s][i], false);
                    st.splash[s].push(Splash { show: board::Show { side: s, card: Some(i), art: art.to_string() }, champ: name, start: t, open: false, placed: false });
                } else {
                    // Sem arte: o cartão brilha quando a cartinha do jogo sai da tela.
                    st.locks.push((s, i, t + board::LAND));
                }
                st.champs[s][i] = Some(champ);
            }
        }
    }

    fn update_bans(&self, ctx: &mut StableClient<'_>, st: &mut State, t: f32) {
        let mut banned = ctx.ui_child_names(GRID);
        banned.retain(|champ| ctx.ui_visible(&format!("{GRID}.{champ}.ban")) == Some(true));
        let Some(before) = st.bans.replace(banned.clone()) else { return };
        // Mais de um de uma vez = "Finish Ban/Pick Now": não dá para saber de quem é cada um.
        let (Some(champ), Some(s)) = (only_new(&before, &banned), st.active) else { return };
        let art = self.art_of(champ);
        log_line(&format!("ban {}: {champ} arte={}", SIDES[s], art.is_some()));
        let Some(art) = art else { return };
        let show = board::Show { side: s, card: None, art: art.to_string() };
        st.splash[s].push(Splash { show, champ: champ_name(ctx, champ), start: t, open: false, placed: true });
    }

    fn art_of(&self, champ: &str) -> Option<&str> {
        self.art.get(&champ.to_lowercase()).map(String::as_str)
    }

    /// Na troca, os campeões mudam de cartão, e a API não diz qual foi para onde.
    fn follow_swap(&self, ctx: &mut StableClient<'_>, st: &mut State, t: f32) {
        // A busca mexe no tamanho dos desenhos: nada mais a seguir por ele.
        if st.probe > 0 {
            return;
        }
        for s in 0..2 {
            // O jogo esconde a ordem do adversário ("?") até ele confirmar.
            let guesses: Vec<_> = st.slots[s].iter().map(|slot| {
                board::toolbox_guess(ctx, slot).and_then(|(text, size)| champ_by_guess(&st.sizes[s], &text, size))
            }).collect();
            // Guardado: se os palpites sumirem, os cartões não voltam atrás.
            let expected = arrange(&st.order[s], &guesses);
            st.order[s] = expected.clone();
            let (mut moved, mut veiled, mut known) = (0, 0, 0);
            for i in 0..st.slots[s].len().min(5) {
                let Some(size) = board::icon_size(ctx, &st.slots[s][i]) else { continue };
                // O jogo estreita o desenho enquanto vira o cartão: espera parar.
                if std::mem::replace(&mut st.seen[s][i], size) != size {
                    continue;
                }
                let hidden = !st.sizes[s].iter().any(|(_, k)| same_size(*k, size));
                st.lost[s] |= hidden;
                veiled += usize::from(hidden);
                known += usize::from(!hidden);
                let champ = if hidden { expected.get(i).cloned().flatten() } else { champ_at(&st.sizes[s], &st.champs[s], i, size, st.lost[s]) };
                if champ == st.champs[s][i] {
                    continue;
                }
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
            st.veiled[s] |= veiled == 5;
            // Só depois de todos os cartões pararem.
            if st.probe == 0 && moved == 0 && known == 5 && st.veiled[s] {
                st.probe = 1;
                find_names(ctx, st, s);
            }
            // Mais de dois de uma vez = o técnico arrumou o time. Um segundo parado = trocaram entre si, ou desistiu.
            st.lost[s] |= moved > 2 || st.doubt[s].is_some_and(|(_, since)| t - since > 1.0);
        }
    }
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

fn same_size(a: (f32, f32), b: (f32, f32)) -> bool {
    (a.0 - b.0).abs() < 0.5 && (a.1 - b.1).abs() < 0.5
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

const AUTO: &str = "dr_auto";

/// Retângulos dos desenhos dos dois times: do nó e do conteúdo.
fn log_icons(ctx: &StableClient<'_>, st: &State) {
    for slot in st.slots.iter().flatten() {
        let icon = format!("{slot}.done.champion.icon");
        log_line(&format!("  {icon}: {:?} conteudo={:?}", ctx.ui_node_rect(&icon), ctx.ui_contents_rect(&icon)));
    }
    let auto = format!("main.{AUTO}");
    log_line(&format!("  controle: {:?} conteudo={:?}", ctx.ui_node_rect(&auto), ctx.ui_contents_rect(&auto)));
}

/// Todo texto que houver dentro de um nó.
fn log_texts(ctx: &StableClient<'_>, node: &str) {
    if let Some(text) = ctx.ui_text(node).filter(|t| !t.trim().is_empty()) {
        log_line(&format!("  {node} [{:?}]: {text:?}", ctx.ui_visible(node)));
    }
    for child in ctx.ui_child_names(node) {
        log_texts(ctx, &format!("{node}.{child}"));
    }
}

/// Trechos de `doc` em volta de cada vez que `name` aparece.
fn mentions(doc: &str, name: &str) -> Vec<String> {
    let chars = |s: &str, n: usize| s.chars().take(n).collect::<String>();
    doc.match_indices(name).take(3).map(|(at, _)| {
        let before: String = doc[..at].chars().rev().take(160).collect::<Vec<_>>().into_iter().rev().collect();
        before + &chars(&doc[at..], 160)
    }).collect()
}

/// Procura, só lendo, onde o jogo diz qual campeão ficou com quem: textos da tela e registros da partida.
/// Também testa se o desenho com tamanho automático fica do tamanho da folha, que é de cada campeão.
fn find_names(ctx: &mut StableClient<'_>, st: &State, s: usize) {
    log_line(&format!("busca do nome: {:?}", st.champs[s]));
    for slot in st.slots.iter().flatten() {
        log_texts(ctx, slot);
    }
    for side in SIDES {
        log_texts(ctx, &format!("main.swap.{side}_table"));
    }
    // Se o cartão mostrar o domínio do jogador com o campeão, a ficha dele diz qual é.
    for id in ctx.athlete_ids() {
        let name = ctx.athlete_name(id).unwrap_or_default().trim().to_string();
        if name.is_empty() || !st.names[s].iter().any(|n| n.trim().ends_with(&name)) {
            continue;
        }
        let doc = ctx.record_get_json(RecordKindV1::Athlete, id, "").unwrap_or_default();
        for (champ, _) in &st.sizes[s] {
            log_line(&format!("  ficha {name} {champ}: {:?}", mentions(&doc, champ)));
        }
    }
    use RecordKindV1::*;
    for kind in [Match, MatchPractice, MatchNormal, MatchReplay, SoloRankMatch, MatchSoloRank] {
        let ids = ctx.record_ids(kind);
        log_line(&format!("  registros {kind:?}: {} {:?}", ids.len(), ids.last()));
        let Some(doc) = ids.iter().max().and_then(|&id| ctx.record_get_json(kind, id, "")) else { continue };
        log_line(&format!("    {} letras: {}", doc.len(), doc.chars().take(300).collect::<String>()));
        for (name, _) in &st.sizes[s] {
            for text in mentions(&doc, name) {
                log_line(&format!("    {name}: {text}"));
            }
        }
    }
    log_icons(ctx, st);
    for (i, (slot, _)) in st.slots[s].iter().zip(&st.champs[s]).enumerate().filter(|(_, (_, c))| c.is_some()) {
        let props = ["width: auto; height: auto;", "width: auto;"][i % 2];
        let ok = ctx.ui_set_properties(&format!("{slot}.done.champion.icon"), props);
        log_line(&format!("  auto {slot}: {props} {ok}"));
    }
    // Controle: uma folha conhecida (1264x52), em um nó que o jogo não reescreve.
    let source = format!(r##"{AUTO}:image {{ x: -9000px; width: auto; height: auto; source: "asset/base/aseprite_resources/champions/nightmare#sheet"; ignore_event: true; }}"##);
    log_line(&format!("  controle: {}", ctx.ui_spawn_source("main", &source)));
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
    fn mentions_are_cut_around_the_name() {
        let doc = format!("{}\"nightmare\":ç{}", "á".repeat(300), "x".repeat(300));
        let found = mentions(&doc, "nightmare");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].chars().count(), 320);
        assert!(mentions(&doc, "ice_mage").is_empty());
    }

    #[test]
    fn one_ban_at_a_time() {
        let list = |names: &[&str]| names.iter().map(|n| n.to_string()).collect::<Vec<_>>();
        assert_eq!(only_new(&list(&["a"]), &list(&["a", "b"])).map(String::as_str), Some("b"));
        assert_eq!(only_new(&list(&["a"]), &list(&["a"])), None);
        assert_eq!(only_new(&list(&[]), &list(&["a", "b"])), None);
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

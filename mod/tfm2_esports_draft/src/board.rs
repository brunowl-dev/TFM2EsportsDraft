//! A parte de baixo da transmissão (cartões, bans e placar) e o lugar da lista de campeões.
//!
//! Os cartões são nossos e ficam atrás dos do jogo, que continuam no lugar, transparentes: é deles que vêm
//! as dicas de proficiência e o desenho do campeão para quem não tem arte instalada.

use mod_api_stable::StableClient;

use crate::focus::Focus;
use crate::theme::{self, font, mix};
use crate::{art, lang, log_line, set, stage, MOD_ID, SIDES};

/// Topo dos cartões: como nas transmissões, e 20 px abaixo do fim do palco.
const TOP: f32 = 830.0;
const CARD_W: f32 = 160.0;
const CARD_H: f32 = 250.0;
const ROW_W: f32 = CARD_W * 5.0;
const TEXT: &str = "#e8e8e8ff";
const GOLD: &str = "#e8c878ff";
const BOARD: &str = "main.bottom.dr_board";
const LANES: [&str; 5] = ["top", "jungle", "mid", "bottom", "support"];
/// Para esconder sem brigar com o jogo, que religa a visibilidade dos nós dele.
const AWAY: f32 = 5000.0;

// Tempos das animações, em segundos.
pub const INTRO: f32 = 1.6;
const OPEN: f32 = 0.25;
/// Tempo aberto. A escolha acompanha a cartinha do jogo: começa a fechar quando ela sai (0,5 s) e termina quando
/// a tela volta a clarear (0,95 s, medido em vídeo).
const HOLD_PICK: f32 = 0.35;
const HOLD_BAN: f32 = 0.9;
const CLOSE: f32 = 0.35;
/// Quanto dura a cartinha que o jogo mostra no centro (medido em vídeo).
pub const LAND: f32 = 0.5;
/// Brilho do cartão que acabou de receber um campeão.
pub const LOCK: f32 = 0.5;
/// Quanto sobe o cartão selecionado na troca.
const LIFT: f32 = 12.0;
/// Onde fica o tempo do turno, que o jogo encolhe.
const TIMER: &str = "main.timer_area.timer_bar_bg.timer_bar";
const TIMER_W: f32 = 220.0;
/// Reflexo que atravessa a arte: três faixas sobrepostas (posição, largura, opacidade).
const SWEEP: [(f32, f32, &str); 3] = [(0.0, 120.0, "18"), (25.0, 70.0, "20"), (50.0, 20.0, "40")];
/// Faixas do sombreado atrás do nome, no destaque.
const SHADES: usize = 10;
/// Altura do destaque na pilha da tela: acima do escurecimento que o jogo faz a cada escolha e ban.
const SPLASH_Z: i32 = 4000;
const BAN: &str = "#ff3b4bff";
/// Texto de cima no destaque de um ban, no lugar do nome do jogador.
const BANNED: &str = "BANNED";

/// Tudo que sai da frente para mostrar o palco, com o y original. true = o jogo reescreve a posição a cada
/// quadro, então é preciso insistir.
const LIST: [(&str, f32, bool); 14] = [
    ("prev_champion_category", 60.0, false),
    ("champion_category", 60.0, true),
    ("next_champion_category", 60.0, false),
    ("prev_champion_position", 60.0, false),
    ("champion_position", 60.0, true),
    ("next_champion_position", 60.0, false),
    ("champion_search", 60.0, true),
    ("champion_search_clear", 60.0, true),
    ("champion_tier_filter", 60.0, true),
    ("champions_bg", 110.0, false),
    ("champions", 110.0, false),
    ("champion_pool_wait_overlay", 110.0, false),
    ("player_turn_highlight", 107.0, false),
    ("champion_info", 690.0, false),
];

/// As posições acima valem para `layout` e `layout_d`. O `layout_c` (interface grande) tem outra grade.
pub fn supported(ctx: &StableClient<'_>) -> bool {
    ctx.ui_node_rect("main.champions_bg").is_some_and(|r| (r.2 - 1300.0).abs() < 1.0 && (r.3 - 570.0).abs() < 1.0)
}

/// Rápido no começo e suave no fim.
fn ease(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

/// Lento nas duas pontas.
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Opacidade (0 a 1) no formato das cores do jogo.
fn hex(alpha: f32) -> String {
    format!("{:02x}", (alpha.clamp(0.0, 1.0) * 255.0) as u8)
}

fn paint(ctx: &mut StableClient<'_>, path: &str, color: &str, alpha: f32) {
    ctx.ui_set_properties(path, &format!("color: {}{};", &color[..7], hex(alpha)));
}

fn card_x(s: usize, i: usize) -> f32 {
    CARD_W * i as f32 + if s == 0 { 0.0 } else { 1920.0 - ROW_W }
}

fn card(s: usize, i: usize) -> String {
    format!("{BOARD}.c_{}_{i}", SIDES[s])
}

/// Cor do lado, sem a transparência.
fn color(s: usize) -> &'static str {
    theme::current().color[s]
}

/// Retângulo em degradê, de cima para baixo. O jogo usa uma cor quase transparente por baixo: copiado dele.
fn gradient(id: &str, place: &str, top: &str, bottom: &str) -> String {
    format!("#{id}:color {{ {place} color: {}01; gradient_top: {top}; gradient_bottom: {bottom}; ignore_event: true; }} ", &bottom[..7])
}

/// Cor dos brilhos de uma escolha: a do lado, e dourado no visual padrão.
fn accent(s: usize) -> &'static str {
    if theme::current().id == "broadcast" { GOLD } else { color(s) }
}

/// Canto do símbolo da rota no cartão.
fn icon_at(s: usize) -> (f32, f32) {
    let th = theme::current();
    match (th.vertical, th.low_icon) {
        (true, _) => ([42.0, 78.0][s], 198.0),
        (_, true) => (60.0, 130.0),
        _ => (60.0, 88.0),
    }
}

/// Letras de um nome em pé, no máximo.
const LETTERS: usize = 16;
/// Onde o nome em pé começa (embaixo) e a altura que ele pode ocupar.
const NAME_BOTTOM: f32 = 240.0;
const NAME_LENGTH: f32 = 180.0;

/// Tamanho da letra e topo de cada label do nome em pé: a caixa tem a altura da letra, com a base embaixo. None = fica
/// deitado, por ser longo demais ou de outro alfabeto.
fn vertical_name(name: &str) -> Option<(u32, Vec<f32>)> {
    let th = theme::current();
    let widths = theme::widths(th.font, name).filter(|w| th.vertical && !w.is_empty() && w.len() <= LETTERS)?;
    let size = (th.size as f32).min(NAME_LENGTH / widths.iter().sum::<f32>()).floor();
    let mut y = NAME_BOTTOM - size;
    let tops = widths.iter().map(|w| {
        let top = y.round();
        y -= w * size;
        top
    });
    Some((size as u32, tops.collect()))
}

fn card_source(s: usize, i: usize) -> String {
    let (th, side, color) = (theme::current(), SIDES[s], color(s));
    let full = "width: 100%; height: 100%;";
    let [top, bottom] = th.card[s];
    // Uma imagem de 800 px atravessa os cinco cartões, e cada um mostra o seu pedaço.
    let across = |id: &str, file: &str, color: &str| {
        format!(r##"#{id}:image {{ {full} source: "asset/{MOD_ID}/ui/{file}"; rect: {{ x: {:.6}; y: 0.000000; w: 0.200000; h: 1.000000; }} color: {color}; ignore_event: true; }} "##, i as f32 / 5.0)
    };
    // Os cartões perto do centro chegam à cor do placar.
    let mut wash = if th.id == "lec" { across("fog", "fog", "#ffffff28") } else { String::new() };
    if th.fade > 0.0 {
        wash += &across("fade", &format!("fade_{side}"), &format!("{}{}", th.panel[1], hex(th.fade)));
    }
    // Embaixo do cartão, no CBLOL, a mesma linha das divisórias.
    if th.id == "cblol" {
        wash += &format!("#base:color {{ y: 249px; width: 100%; height: 1px; color: {}; ignore_event: true; }} ", th.sep[s]);
    }
    let stripes = if th.stripes {
        format!(r##"#stripes:image {{ {full} source: "asset/{MOD_ID}/ui/stripes"; color: {color}12; ignore_event: true; }}"##)
    } else {
        String::new()
    };
    let frame = |id: &str| {
        format!("#{id}:color {{ width: 100%; height: 100%; color: #ffffff00; stroke: 2; back_color: #00000000; ignore_event: true; }} ")
    };
    // Os textos deitados param 34 px antes do fim: ali o Lane Rules põe o botão "Details", do lado de dentro do cartão.
    let (names, rule) = if th.vertical {
        // O nome do campeão fica deitado: o jogo só o entrega como uma chave, que a própria label traduz.
        // Nos vermelhos, na mesma margem do "Details" do Lane Rules, que fica embaixo.
        let at = ["x: 44px; align_x: Left;", "x: 10px; align_x: Left;"][s];
        let letters: String = (0..LETTERS)
            .map(|n| format!(r##"#l{n}:label {{ @"asset/base/style/main#bold_label"; {} width: 44px; height: 30px; size: 20; color: #ffffffff; align_x: Left; align_y: Center; text: ""; ignore_event: true; }} "##, font(&format!("{}_vertical", th.font))))
            .collect();
        (
            format!(r##"#champ:label {{ @"asset/base/style/main#label"; {} {at} y: 190px; width: 112px; height: 22px; color: #ffffffc0; align_y: Center; text: ""; ignore_event: true; }}
  #name:label {{ @"asset/base/style/main#bold_label"; {} x: 4px; y: 160px; width: 152px; height: 30px; size: 18; color: #ffffffff; align_x: Center; align_y: Center; text: ""; ignore_event: true; }}
  #letters:empty {{ x: {}px; {full} ignore_event: true; {letters} }}"##, th.small(14), font(th.font), [6, 153 - th.size * 115 / 100][s]),
            String::new(),
        )
    } else {
        (
            format!(r##"#champ:label {{ @"asset/base/style/main#label"; {} x: 4px; y: 160px; width: 152px; height: 22px; color: #ffffffc0; align_x: Center; align_y: Center; text: ""; ignore_event: true; }}
  #name:label {{ @"asset/base/style/main#bold_label"; {} x: 4px; y: 180px; width: 152px; height: 30px; size: {}; color: #ffffffff; align_x: Center; align_y: Center; text: ""; ignore_event: true; }}"##, th.small(14), font(th.font), th.size),
            format!("#rule:color {{ x: 64px; y: 212px; width: 32px; height: 2px; color: {color}ff; ignore_event: true; }}"),
        )
    };
    format!(
        r##"#c_{side}_{i}:empty {{
  x: {x}px; y: {CARD_H}px; width: {CARD_W}px; height: {CARD_H}px; ignore_event: true;
  #bg:color {{ {full} color: {bottom}ff; ignore_event: true; }}
  {back}
  {wash}
  {stripes}
  {fill}
  #glow:color {{ {full} color: {color}00; ignore_event: true; }}
  #ring:color {{ x: {ix}px; y: {iy}px; width: 40px; height: 40px; color: #ffffff00; stroke: 2; back_color: #00000000; rounding: Uniform {{ rounding: 8; }} ignore_event: true; }}
  #pos:image {{ x: {ix}px; y: {iy}px; width: 40px; height: 40px; source: "asset/base/ui/icons/{lane}"; color: #ffffff70; ignore_event: true; }}
  #art:empty {{ {full} ignore_event: true; }}
  #picked:empty {{
    {full} visible: false; ignore_event: true;
    {shade}
    {rule}
  }}
  {names}
  #edge:color {{ {edge} width: 1px; color: {sep}; ignore_event: true; }}
  #top:color {{ width: 100%; height: 4px; color: {color}ff; ignore_event: true; }}
  {turn_frame}
  #flash:color {{ {full} color: #ffffff00; ignore_event: true; }}
  #scan:color {{ width: 100%; height: 3px; color: #ffffff00; ignore_event: true; }}
  {lock_frame}
  #dim:color {{ {full} color: #00000000; ignore_event: true; }}
  #sel:empty {{
    {full} visible: false; ignore_event: true;
    #glow:color {{ {full} color: #ffffff00; ignore_event: true; }}
    #frame:color {{ {full} color: {GOLD}; stroke: 4; back_color: #00000000; ignore_event: true; }}
    #tag:color {{ x: 50px; y: 0px; width: 60px; height: 24px; color: {GOLD}; ignore_event: true; }}
    #text:label {{ @"asset/base/style/main#bold_label"; {name_font} x: 50px; y: 0px; width: 60px; height: 24px; color: #14161fff; align_x: Center; align_y: Center; text: "{swap}"; ignore_event: true; }}
  }}
}} "##,
        x = card_x(s, i),
        ix = icon_at(s).0,
        iy = icon_at(s).1,
        back = gradient("back", full, &format!("{top}ff"), &format!("{bottom}ff")),
        fill = gradient("fill", &format!("{full} visible: false;"), &format!("{color}10"), &format!("{color}c0")),
        // Com o nome em pé, escurece também o lado dele: sobre uma arte clara, sumia.
        shade = if th.vertical {
            format!(r##"#shade:image {{ {full} source: "asset/{MOD_ID}/ui/shade_{side}"; color: #ffffffff; ignore_event: true; }}"##)
        } else {
            gradient("shade", "y: 90px; width: 100%; height: 160px;", "#00000000", "#000000d8")
        },
        lane = LANES[i],
        name_font = lang::small(14),
        swap = lang::say("SWAP"),
        // Divisória do lado de dentro, como nas transmissões: inteira nas de nome em pé.
        edge = format!("x: {}px; {}", if s == 0 { 159 } else { 0 }, if th.vertical { "y: 0px; height: 250px;" } else { "y: 10px; height: 230px;" }),
        sep = th.sep[s],
        turn_frame = frame("turn"),
        lock_frame = frame("lock"),
    )
}

/// Largura do fundo de `n` bans.
fn strip_w(n: usize) -> f32 {
    n as f32 * 58.0 + 4.0
}

fn board_source() -> String {
    let th = theme::current();
    let mut src = String::from("dr_board:empty { width: 1920px; height: 250px; ignore_event: true; ");
    for s in 0..2 {
        src.extend((0..5).map(|i| card_source(s, i)));
    }
    // A linha do turno: na frente das bordas e atrás do reflexo.
    src += "#timer:color { y: -5px; width: 0px; height: 5px; color: #ffffffff; visible: false; ignore_event: true; } ";
    // Artes dos banidos: por cima dos quadrados do jogo e atrás dos riscos.
    src += "#banned:empty { y: -60px; width: 1920px; height: 54px; ignore_event: true; } ";
    for (s, side) in SIDES.iter().enumerate() {
        let (x, c) = ((1920.0 - ROW_W) * s as f32, color(s));
        // Por cima dos bans do jogo: o ban da vez acende e o risco fica, como nas transmissões.
        src += &gradient(&format!("ban_{side}"), "y: -60px; width: 54px; height: 54px; visible: false;", &format!("{c}ff"), &format!("{}ff", mix(c, "#ffffff", 0.65)));
        for i in 0..5 {
            src += &format!(r##"#slash_{side}_{i}:image {{ y: -60px; width: 54px; height: 54px; source: "asset/{MOD_ID}/ui/slash"; color: #ffffffa0; visible: false; ignore_event: true; }} "##);
        }
        src += &format!(
            r##"#line_{side}:color {{ x: {x}px; y: -2px; width: {ROW_W}px; height: 2px; color: {c}60; ignore_event: true; }}
#glint_{side}:color {{ x: {x}px; y: -3px; width: 140px; height: 3px; color: #ffffffff; visible: false; ignore_event: true; }}
#tag_{side}:label {{ @"asset/base/style/main#bold_label"; {title} x: {tx}px; y: 136px; width: 116px; height: 44px; size: 36; color: #ffffffff; align_x: Center; align_y: Center; text: ""; ignore_event: true; }}
#arrow_{side}:label {{ @"asset/base/style/main#bold_label"; {title} x: {ax}px; y: 208px; width: 40px; height: 30px; size: {small}; color: {c}ff; align_x: Center; align_y: Center; text: "{t}"; visible: false; ignore_event: true; }} "##,
            title = font(th.title),
            small = th.px(20, 16),
            tx = [810, 994][s],
            ax = [806, 1074][s],
            t = ["<<", ">>"][s],
        );
    }
    // Entre as logos dos times.
    if let Some(logo) = theme::logo() {
        src += &format!(r##"#logo:image {{ x: 928px; y: 52px; width: 64px; height: 64px; source: "{logo}"; color: #ffffffff; ignore_event: true; }} "##);
    }
    src += &format!(
        r##"#rule:color {{ x: 830px; y: 204px; width: 260px; height: 1px; color: #ffffff30; ignore_event: true; }}
#clock:label {{ @"asset/base/style/main#bold_label"; {title} x: 926px; y: 136px; width: 68px; height: 44px; size: 32; color: {GOLD}; align_x: Center; align_y: Center; text: ""; visible: false; ignore_event: true; }}
#step:label {{ @"asset/base/style/main#bold_label"; {step} x: 840px; y: 208px; width: 240px; height: 30px; color: {TEXT}; align_x: Center; align_y: Center; text: ""; ignore_event: true; }} }}"##,
        step = lang::font(th.title, 20, 16),
        title = font(th.title),
    );
    src
}

/// O fundo do placar. Fica em `main.background`, logo atrás de `main.bottom`: dentro dele, taparia as logos do jogo.
const PANEL: &str = "main.background.dr_panel";

fn panel_source() -> String {
    let th = theme::current();
    let (texture, light) = theme::backdrop();
    let image = |id: &str, file: &str, color: &str, visible: bool| {
        format!(r##"#{id}:image {{ x: 800px; y: 0px; width: 320px; height: {CARD_H}px; source: "asset/{MOD_ID}/ui/{file}"; color: {color}; visible: {visible}; ignore_event: true; }} "##)
    };
    let mut inside = texture.map(|t| image("texture", t, "#ffffffff", true)).unwrap_or_default();
    if let Some(light) = light {
        for (s, side) in SIDES.iter().enumerate() {
            inside += &image(&format!("light_{side}"), &format!("{light}_{side}"), &format!("{}ff", theme::soft(color(s))), false);
        }
    }
    // Os cartões tapam as laterais: o degradê aparece só no placar.
    format!(
        "dr_panel:color {{ y: {}px; width: 1920px; height: {CARD_H}px; color: {}ff; gradient_top: {}ff; gradient_bottom: {}ff; ignore_event: true; {inside} }}",
        TOP + CARD_H + 60.0, th.panel[1], th.panel[0], th.panel[1],
    )
}

pub fn build(ctx: &mut StableClient<'_>) {
    let th = theme::current();
    // Começa abaixo da tela: ver `intro`.
    set(ctx, "main.bottom", &format!("height: {CARD_H}px; y: {}px;", CARD_H + 60.0));
    if ctx.ui_spawn_source("main.background", &panel_source()) {
        set(ctx, "main.bottom", "color: #00000000;");
    } else {
        log_line("fundo do placar: false");
        set(ctx, "main.bottom", &format!("color: {}ff; gradient_top: {}ff; gradient_bottom: {}ff;", th.panel[1], th.panel[0], th.panel[1]));
    }
    // Atrás dos bans, que são nós do jogo e ficam na frente de `main.background`.
    for (s, side) in SIDES.iter().enumerate() {
        let src = format!("dr_strip_{side}:color {{ y: {}px; width: 0px; height: 61px; color: {}e8; visible: false; ignore_event: true; }}", TOP - 64.0, th.card[s][0]);
        if !ctx.ui_spawn_source("main.background", &src) {
            log_line(&format!("fundo dos bans {side}: false"));
        }
    }
    log_line(&format!("cartoes: {}", ctx.ui_spawn_source("main.bottom", &board_source())));

    // Placar da série no meio (x de 800 a 1120).
    let label = format!("color: {TEXT}; align_x: Center; align_y: Center; {}", th.small(16));
    set(ctx, "main.bottom.matchup", &format!("y: 8px; width: 310px; height: 30px; {label}"));
    // A logo da liga ocupa o lugar das espadas, e o "Bo1" desce para o meio das siglas.
    let (vs, need_win) = if theme::logo().is_none() { (70.0, 98.0) } else { (AWAY, NEED_WIN) };
    set(ctx, "main.bottom.vs", &format!("y: {vs}px;"));
    set(ctx, "main.bottom.need_win", &format!("y: {need_win}px; {label}"));
    for (s, side) in SIDES.iter().enumerate() {
        // Os nós do lado vermelho são ancorados à direita: o x dele é o do azul, negativo.
        let k = if s == 0 { 1.0 } else { -1.0 };
        let root = format!("main.bottom.{side}_side");
        set(ctx, &format!("{root}.icon_slot"), &format!("x: {}px; y: 42px; width: 84px; height: 84px; color: #00000000;", -48.0 * k));
        set(ctx, &format!("{root}.icon_slot.icon"), "width: 80px; height: 80px;");
        // No lugar dele, a sigla: ver `set_tag`.
        set(ctx, &format!("{root}.name"), &format!("y: {AWAY}px;"));
        set(ctx, &format!("{root}.sets"), "y: 180px;");
        set(ctx, &format!("{root}.bans"), &format!("x: {}px; y: -60px;", 4.0 * k));
        // Ferramentas do técnico: ao lado dos bans, senão ficariam em cima dos cartões.
        set(ctx, &format!("main.{side}_coach_dialogue_tools"), &format!("x: {}px; y: {}px;", 300.0 * k, -(CARD_H + 14.0)));
    }
    set(ctx, "main.bottom.red_side.tools_panel", "x: -520px; y: -50px;");
    set(ctx, "main.blue_pool", "anchor_y: 0; pivot_y: 0; y: 700px;");
    set(ctx, "main.red_pool", "anchor_y: 0; pivot_y: 0; y: 700px;");
    // Habilidades nas laterais, onde ficavam as escolhas. A grade e os filtros não saem do lugar: o jogo e o
    // Lane Lock contam com isso.
    for (skill, x, y) in [("skill1", -300, -630), ("skill2", -300, -310), ("ult", 1310, -630)] {
        let root = format!("main.champion_info.{skill}");
        set(ctx, &root, &format!("x: {x}px; y: {y}px; width: 290px; height: 310px;"));
        set(ctx, &format!("{root}.data"), "width: 270px; height: 290px;");
        set(ctx, &format!("{root}.data.icon_slot"), "width: 270px; height: 76px;");
        // O nome vai para a linha de baixo: ao lado do ícone não cabe.
        set(ctx, &format!("{root}.data.icon_slot.name"), "x: 0px; y: 44px; width: 270px; height: 30px;");
        set(ctx, &format!("{root}.data.bar"), "width: 270px; y: 80px;");
        set(ctx, &format!("{root}.data.desc"), "width: 270px; y: 90px; height: 200px;");
    }
    // Troca: de 910 px para 760, para caber acima dos cartões.
    set(ctx, "main.swap", "height: 760px;");
    for side in SIDES {
        set(ctx, &format!("main.swap.{side}_table"), "height: 345px;");
    }
    set(ctx, "main.swap.bottom", "height: 50px;");
    for node in ["coach", "confirm", "swap_waiting", "strategy_waiting"] {
        set(ctx, &format!("main.swap.bottom.{node}"), "height: 50px;");
    }
}

/// Entrada: o placar sobe, os cartões vêm em escada do centro para as pontas, com a borda acesa, e os bans
/// chegam por último. `t` em segundos.
pub fn intro(ctx: &mut StableClient<'_>, t: f32) {
    let left = |t: f32, from: f32| (from * (1.0 - ease(t))).round();
    let y = left(t / 0.45, CARD_H + 60.0);
    ctx.ui_set_properties("main.bottom", &format!("y: {y}px;"));
    ctx.ui_set_properties(PANEL, &format!("y: {}px;", TOP + y));
    for s in 0..2 {
        for i in 0..5 {
            let from_center = if s == 0 { 4 - i } else { i } as f32;
            let t = t - 0.15 - from_center * 0.09;
            ctx.ui_set_properties(&card(s, i), &format!("y: {}px;", left(t / 0.6, CARD_H)));
            paint(ctx, &format!("{}.top", card(s, i)), color(s), 1.0 - smooth((t - 0.4) / 0.5));
        }
        let k = if s == 0 { 1.0 } else { -1.0 };
        ctx.ui_set_properties(&format!("main.bottom.{}_side.bans", SIDES[s]), &format!("x: {}px;", k * (4.0 - left((t - 0.7) / 0.6, 320.0))));
    }
}

/// Na troca, as ferramentas do técnico ficariam atrás dos botões: vão para a lateral, acima dos bans.
pub fn move_tools(ctx: &mut StableClient<'_>) {
    for (side, x) in [("blue", 4), ("red", -4)] {
        set(ctx, &format!("main.{side}_coach_dialogue_tools"), &format!("x: {x}px; y: {}px;", -(CARD_H + 146.0)));
    }
}

/// O que o jogo põe em `main.bottom`; o resto é de outros mods.
const BOTTOM: [&str; 5] = ["matchup", "blue_side", "red_side", "vs", "need_win"];

/// Botões de outros mods que ficavam na faixa de baixo, onde agora estão os cartões: "Advanced Stats"
/// (Drafter's Toolbox) e "Matchups / Synergy" (Lane Rules). Vão para os lados do nosso botão; na troca, para as
/// laterais.
pub fn hold_buttons(ctx: &mut StableClient<'_>, swap: bool) {
    for name in ctx.ui_child_names("main.bottom") {
        if BOTTOM.contains(&name.as_str()) || name.starts_with("dr_") || name == "drafters_toolkit_roles" {
            continue;
        }
        let path = format!("main.bottom.{name}");
        // Só o que tem tamanho de botão: uma janela aberta por ele fica onde está.
        let Some(r) = ctx.ui_node_rect(&path).filter(|r| r.2 > 0.0 && r.2 <= 200.0 && r.3 <= 50.0) else { continue };
        let left = name == "drafters_toolkit_adv_button";
        let (x, y) = match (left, swap) {
            (true, false) => (480.0, 778.0),
            (true, true) => (4.0, 600.0),
            (false, false) => (1440.0 - r.2, 778.0),
            (false, true) => (1916.0 - r.2, 600.0),
        };
        ctx.ui_set_properties(&path, &format!("anchor_x: 0; pivot_x: 0; anchor_y: 0; pivot_y: 0; x: {x}px; y: {}px;", y - TOP));
    }
}

/// Palpite do Toolbox no cartão do adversário: a porcentagem sai de cima do nome e, se já mostramos a nossa
/// arte (`art`), o desenho dele sai da frente. A etiqueta já diz o campeão: o nosso nome dá lugar a ela.
pub fn hold_guess(ctx: &mut StableClient<'_>, s: usize, i: usize, slot: &str, art: bool, swap: bool) {
    let root = format!("{slot}.{GUESS}");
    // Nas escolhas a etiqueta diz a rota; só na troca ela repete o nome do campeão.
    if swap {
        let labelled = guess_shown(ctx, slot);
        ctx.ui_set_visible(&format!("{}.champ", card(s, i)), !labelled);
    }
    if !ctx.ui_exists(&root) {
        return;
    }
    ctx.ui_set_properties(&format!("{root}.pill"), "x: 6px; width: 148px;");
    // Com o nome em pé, a etiqueta passaria por cima dele: vai para o topo do cartão.
    if let Some(r) = ctx.ui_node_rect(&root).filter(|_| theme::current().vertical) {
        ctx.ui_set_properties(&format!("{root}.pill"), &format!("anchor_y: 0; pivot_y: 0; y: {}px;", TOP + 6.0 - r.1));
    }
    ctx.ui_set_properties(&format!("{root}.pill.chance"), "x: 110px;");
    if art {
        // `cover` é a caixa escura que tapa o desenho do jogo: sobre a nossa arte, era um buraco.
        for node in ["face", "cover"] {
            ctx.ui_set_properties(&format!("{root}.{node}"), &format!("y: {AWAY}px;"));
        }
    }
}

/// As dicas e o aviso de mensagem do técnico: o jogo os põe onde as ferramentas ficavam na tela dele.
pub fn hold_hints(ctx: &mut StableClient<'_>) {
    for (node, height, width) in [("coach_dialogue_button_tooltip", 30.0, 180.0), ("coach_dialogue_toast", 118.0, 520.0)] {
        let path = format!("main.{node}");
        if ctx.ui_visible(&path) != Some(true) {
            continue;
        }
        let tools = SIDES.map(|side| format!("main.{side}_coach_dialogue_tools"));
        let Some(r) = tools.iter().find(|t| ctx.ui_visible(t) == Some(true)).and_then(|t| ctx.ui_node_rect(t)) else { continue };
        let x = r.0.min(1916.0 - width);
        ctx.ui_set_properties(&path, &format!("anchor_x: 0; anchor_y: 0; pivot_x: 0; pivot_y: 0; x: {x}px; y: {}px;", r.1 - height - 8.0));
    }
}

/// Mostra ou esconde a lista. Só mexe no que não está no lugar, fora o que o jogo reescreve.
pub fn place_list(ctx: &mut StableClient<'_>, stage: bool) {
    for (node, y, _) in LIST {
        let y = if stage { y + AWAY } else { y };
        let path = format!("main.{node}");
        if ctx.ui_node_rect(&path).map_or(true, |r| (r.1 - y).abs() >= 1.0) {
            set(ctx, &path, &format!("y: {y}px;"));
        }
    }
}

/// A cada quadro com o palco na tela.
pub fn hold_list(ctx: &mut StableClient<'_>) {
    for (node, y, _) in LIST.iter().filter(|n| n.2) {
        ctx.ui_set_properties(&format!("main.{node}"), &format!("y: {}px;", y + AWAY));
    }
}

/// Linhas da tabela de troca, que o jogo cria só naquela fase. Devolve quantas ajustou.
pub fn shrink_swap(ctx: &mut StableClient<'_>) -> usize {
    let mut rows = 0;
    for side in SIDES {
        let table = format!("main.swap.{side}_table");
        for row in ctx.ui_child_names(&table).iter().filter(|n| !n.starts_with("header")) {
            set(ctx, &format!("{table}.{row}"), "height: 60px;");
            // O conteúdo continua com 70 px: centraliza.
            set(ctx, &format!("{table}.{row}.data"), "height: 70px; y: -5px;");
            rows += 1;
        }
    }
    rows
}

/// Bans na fase: os vermelhos encostam na ponta direita (a largura acompanha quantos o jogo mostra), e o fundo e os
/// riscos vão junto. `ready` = a entrada acabou e eles estão parados.
pub fn fit_bans(ctx: &mut StableClient<'_>, ready: bool) {
    for (s, side) in SIDES.iter().enumerate() {
        let root = format!("main.bottom.{side}_side.bans");
        let shown: Vec<String> = ctx.ui_child_names(&root).into_iter().filter(|n| ctx.ui_visible(&format!("{root}.{n}")) == Some(true)).collect();
        let width = (shown.len() * 58).saturating_sub(4) as f32;
        if s == 1 && !shown.is_empty() && ctx.ui_node_rect(&root).is_some_and(|r| (r.2 - width).abs() >= 1.0) {
            set(ctx, &root, &format!("width: {width}px;"));
            // Os quadrados só chegam ao lugar no quadro seguinte.
            continue;
        }
        for name in &shown {
            let slot = format!("{root}.{name}");
            // O símbolo pequeno ainda à vista = quadrado que o jogo acabou de criar.
            if ctx.ui_node_rect(&format!("{slot}.ban_icon")).is_some_and(|r| r.1 < AWAY / 2.0) {
                let square = "rounding: Uniform { rounding: 0; }";
                set(ctx, &slot, &format!("color: {}ff; {square}", theme::current().ban[s]));
                set(ctx, &format!("{slot}.ban_icon"), &format!("y: {AWAY}px;"));
                set(ctx, &format!("{slot}.in_turn"), &format!("color: {}ff; stroke: 2; {square}", color(s)));
                set(ctx, &format!("{slot}.later_phase"), square);
            }
        }
        if !ready {
            continue;
        }
        let w = if shown.is_empty() { 0.0 } else { strip_w(shown.len()) };
        ctx.ui_set_properties(&format!("main.background.dr_strip_{side}"), &format!("x: {}px; width: {w}px;", if s == 0 { 0.0 } else { 1920.0 - w }));
        ctx.ui_set_visible(&format!("main.background.dr_strip_{side}"), w > 0.0);
        for i in 0..5 {
            let slash = format!("{BOARD}.slash_{side}_{i}");
            let rect = shown.get(i).and_then(|n| ctx.ui_node_rect(&format!("{root}.{n}")));
            if let Some(r) = rect {
                ctx.ui_set_properties(&slash, &format!("x: {}px;", r.0));
            }
            ctx.ui_set_visible(&slash, rect.is_some());
        }
    }
}

/// Quadrado do ban da vez: a posição dele na tela.
pub fn ban_turn(ctx: &StableClient<'_>, s: usize) -> Option<f32> {
    let root = format!("main.bottom.{}_side.bans", SIDES[s]);
    let on = |path: &str| ctx.ui_visible(path) == Some(true);
    let slot = ctx.ui_child_names(&root).into_iter().map(|n| format!("{root}.{n}")).find(|n| on(n) && on(&format!("{n}.in_turn")))?;
    Some(ctx.ui_node_rect(&slot).map_or(0.0, |r| r.0))
}

/// Tempo que resta no turno (0 a 1), pela barra do jogo. None = sem tempo correndo.
pub fn time_left(ctx: &StableClient<'_>) -> Option<f32> {
    if ctx.ui_visible("main.timer_area") != Some(true) {
        return None;
    }
    ctx.ui_node_rect(TIMER).map(|r| (r.2 / TIMER_W).clamp(0.0, 1.0))
}

/// "Bo1" entre as siglas, nos visuais com logo.
const NEED_WIN: f32 = 148.0;

/// Texto do cronômetro do jogo (": 30"), o do turno ou o de confirmar a escolha. None = sem tempo correndo.
pub fn clock(ctx: &StableClient<'_>) -> Option<String> {
    let on = |n: &&str| ctx.ui_visible(n) == Some(true);
    let root = ["main.timer_area", "main.header.pending_pick.timer"].into_iter().find(on)?;
    clock_text(&ctx.ui_text(&format!("{root}.timer_text"))?)
}

fn clock_text(raw: &str) -> Option<String> {
    let t = raw.trim_matches([':', ' ']);
    let t = t.strip_prefix("00:").or(t.strip_prefix("0:")).unwrap_or(t);
    (!t.is_empty() && t.len() <= 5 && t.chars().all(|c| c.is_ascii_digit() || c == ':')).then(|| t.to_string())
}

/// Cronômetro entre as siglas dos times, dourado para não parecer parte delas. Nos visuais com logo, o "Bo1" desce para dar lugar a ele.
pub fn set_clock(ctx: &mut StableClient<'_>, text: Option<&str>) {
    let (th, path) = (theme::current(), format!("{BOARD}.clock"));
    if let Some(t) = text {
        let size = if t.len() <= 2 { th.px(38, 24) } else { th.px(22, 16) };
        set(ctx, &path, &format!("size: {size};"));
        ctx.ui_set_text(&path, t);
    }
    ctx.ui_set_visible(&path, text.is_some());
    if theme::logo().is_some() {
        set(ctx, "main.bottom.need_win", &format!("y: {}px;", if text.is_some() { 180.0 } else { NEED_WIN }));
    }
}

/// Linha sobre os cartões, na cor do lado da vez. Com tempo correndo, ela se fecha no centro; sem, fica sobre o lado
/// da vez. Devolve onde deve estar: posição e largura.
fn line_target(left: Option<f32>, s: usize) -> (f32, f32) {
    match left {
        Some(left) => (960.0 * (1.0 - left), 1920.0 * left),
        None => (960.0 * s as f32, 960.0),
    }
}

/// `line` = posição e largura no quadro anterior: ela desliza de um lado para o outro. `dt` em segundos.
pub fn animate_line(ctx: &mut StableClient<'_>, line: &mut Option<(f32, f32)>, left: Option<f32>, active: Option<usize>, dt: f32) {
    let path = format!("{BOARD}.timer");
    let Some(s) = active else {
        if line.take().is_some() {
            ctx.ui_set_visible(&path, false);
        }
        return;
    };
    let to = line_target(left, s);
    let from = *line.get_or_insert(to);
    let k = 1.0 - (-10.0 * dt.max(0.0)).exp();
    let now = (from.0 + (to.0 - from.0) * k, from.1 + (to.1 - from.1) * k);
    *line = Some(now);
    ctx.ui_set_properties(&path, &format!("x: {}px; width: {}px; color: {}ff;", now.0.round(), now.1.round(), theme::current().line.unwrap_or(color(s))));
    ctx.ui_set_visible(&path, true);
}

/// Meio da sigla de cada time, a partir da borda da tela do lado dele.
const TAG_X: f32 = 868.0;

/// Vitórias necessárias na série: uma por quadrado.
pub fn need_wins(ctx: &StableClient<'_>) -> usize {
    let root = "main.bottom.blue_side.sets";
    ctx.ui_child_names(root).iter().filter(|n| ctx.ui_visible(&format!("{root}.{n}")) == Some(true)).count()
}

/// Quadrados da série: no meio, embaixo da sigla, e as vitórias (`wins`) na cor do time, da esquerda para a direita. Sem
/// `wins`, ficam as cores do jogo.
pub fn hold_sets(ctx: &mut StableClient<'_>, wins: Option<[usize; 2]>) {
    for (s, side) in SIDES.iter().enumerate() {
        let root = format!("main.bottom.{side}_side.sets");
        let squares: Vec<String> = ctx.ui_child_names(&root).into_iter().map(|n| format!("{root}.{n}")).filter(|n| ctx.ui_visible(n) == Some(true)).collect();
        let n = squares.len();
        if n == 0 {
            continue;
        }
        let x = TAG_X - (n as f32 * 18.0 - 2.0) / 2.0;
        ctx.ui_set_properties(&root, &format!("x: {}px;", if s == 0 { x } else { -x }));
        let Some(wins) = wins else { continue };
        for (i, square) in squares.iter().enumerate() {
            let fill = if i < wins[s] { theme::current().team[s] } else { "#4a4c56" };
            ctx.ui_set_properties(square, &format!("color: {fill}ff;"));
        }
    }
}

/// Mudanças do patch que o Toolbox escreve em cada habilidade ("80% → 64%"): ele conta com o painel de 427 px do jogo, e
/// o nosso tem 290. Ele as recria a cada campeão, sempre largas.
pub fn hold_patch(ctx: &mut StableClient<'_>) {
    const PATCH: &str = "drafters_toolkit_patch";
    for skill in ["skill1", "skill2", "ult"] {
        for parent in ["", ".data"] {
            let root = format!("main.champion_info.{skill}{parent}.{PATCH}");
            if !ctx.ui_node_rect(&root).is_some_and(|r| r.2 > 270.0) {
                continue;
            }
            ctx.ui_set_properties(&root, "width: 270px;");
            for row in ctx.ui_child_names(&root).iter().filter(|n| n.starts_with("row")) {
                ctx.ui_set_properties(&format!("{root}.{row}.value"), "anchor_x: 1; pivot_x: 1; x: -6px; align_x: Right;");
            }
        }
    }
}

pub fn slots(ctx: &StableClient<'_>, side: &str) -> Vec<String> {
    let root = format!("main.{side}_picks");
    ctx.ui_child_names(&root).into_iter().map(|n| format!("{root}.{n}")).collect()
}

/// Põe os cartões do jogo em fileira sobre os nossos, só com a proficiência e o campeão à mostra.
pub fn style_slots(ctx: &mut StableClient<'_>, s: usize, slots: &[String]) {
    set(
        ctx,
        &format!("main.{}_picks", SIDES[s]),
        &format!("y: {TOP}px; width: {ROW_W}px; height: {CARD_H}px; child_type: LeftToRight {{ spacing: 0px; }}"),
    );
    let size = format!("width: {CARD_W}px; height: {CARD_H}px;");
    for slot in slots {
        set(
            ctx,
            slot,
            &format!("anchor_x: 0; pivot_x: 0; x: 0px; {size} {CLEAR}"),
        );
        for state in ["wait", "in_turn", "done"] {
            let root = format!("{slot}.{state}");
            set(ctx, &root, &format!("x: 0px; {size}"));
            for node in ["bar", "position", "name"] {
                set(ctx, &format!("{root}.{node}"), &format!("y: {AWAY}px;"));
            }
        }
        for node in ["in_turn.turn_outline", "done.center", "done.proficiency_badge_title"] {
            set(ctx, &format!("{slot}.{node}"), &format!("y: {AWAY}px;"));
        }
        set(ctx, &format!("{slot}.done.champion"), "x: 11px; y: 6px;");
        set(ctx, &format!("{slot}.draft_turn"), "x: 4px; y: 40px; width: 152px;");
        set(ctx, &format!("{slot}.draft_turn.text"), "width: 136px;");
    }
}

/// O bônus de maestria ("+0%") tem uns 60 px de largura: no meio do cartão.
const BADGE_X: f32 = (CARD_W - 60.0) / 2.0;

/// Fundo transparente do cartão do jogo.
const CLEAR: &str = "btn: { color: #00000000; stroke: 1; back_color: #00000000; rounding: Uniform { rounding: 0; } }";

/// O jogo devolve a cada quadro a largura original dos cartões, e eles sairiam da tela. Também repinta o fundo
/// de quem escolhe e de quem já escolheu, o que cobriria a arte.
pub fn hold_slots(ctx: &mut StableClient<'_>, slots: &[String]) {
    for slot in slots {
        ctx.ui_set_properties(slot, &format!("width: {CARD_W}px; {CLEAR}"));
        // Com maestria (nos saves, não nas exibições), ele também devolve estes ao lugar do cartão de 300 px.
        let Some(state) = ["wait", "in_turn", "done"].into_iter().find(|n| ctx.ui_visible(&format!("{slot}.{n}")) == Some(true)) else { continue };
        for node in ["position", "name", "proficiency_badge_title"] {
            if node != "proficiency_badge_title" || state == "done" {
                ctx.ui_set_properties(&format!("{slot}.{state}.{node}"), &format!("y: {AWAY}px;"));
            }
        }
        // Os campeões preferidos no topo, ou abaixo da etiqueta do Toolbox quando ela está lá (ver `hold_guess`).
        let pill = theme::current().vertical && ctx.ui_visible(&format!("{slot}.{GUESS}")) == Some(true);
        ctx.ui_set_properties(&format!("{slot}.{state}.proficiency_top"), &format!("x: 18px; y: {}px;", if pill { 40 } else { 8 }));
        if state == "done" {
            ctx.ui_set_properties(&format!("{slot}.done.proficiency_badge"), &format!("x: {BADGE_X}px; y: 42px;"));
        }
    }
}

/// Tamanho do desenho do campeão no cartão do jogo: muda com o campeão, e é por ele que seguimos a troca.
pub fn icon_size(ctx: &StableClient<'_>, slot: &str) -> Option<(f32, f32)> {
    ctx.ui_node_rect(&format!("{slot}.done.champion.icon")).map(|r| (r.2, r.3)).filter(|r| r.0 > 0.0)
}

/// Lado e cartão sob o mouse, com o nome do campeão no painel que o jogo abre.
pub fn hovered(ctx: &StableClient<'_>, slots: &[Vec<String>; 2]) -> Option<(usize, usize, String)> {
    const PANEL: &str = "main.champion_info_tooltip";
    if ctx.ui_visible(PANEL) != Some(true) {
        return None;
    }
    let name = ctx.ui_text(&format!("{PANEL}.header.name")).map(|n| n.trim().to_string()).filter(|n| !n.is_empty())?;
    let mut open = (0..2).flat_map(|s| (0..slots[s].len().min(5)).map(move |i| (s, i)))
        .filter(|&(s, i)| ctx.ui_visible(&format!("{}.popup", slots[s][i])) == Some(true));
    let (s, i) = open.next()?;
    open.next().is_none().then_some((s, i, name))
}

/// Nó em que o Drafter's Toolbox desenha o palpite dele no cartão do adversário.
const GUESS: &str = "drafters_toolkit_read";

/// A etiqueta do palpite está à vista.
pub fn guess_shown(ctx: &StableClient<'_>, slot: &str) -> bool {
    let root = format!("{slot}.{GUESS}");
    [&root, &format!("{root}.pill")].iter().all(|n| ctx.ui_visible(n) == Some(true))
}

/// O palpite do Toolbox: nome escrito e tamanho do desenho. Antes de o adversário confirmar a troca, o jogo só
/// mostra "?".
pub fn toolbox_guess(ctx: &StableClient<'_>, slot: &str) -> Option<(String, (f32, f32))> {
    let root = format!("{slot}.{GUESS}");
    let size = ctx.ui_node_rect(&format!("{root}.face.icon")).map(|r| (r.2, r.3))?;
    Some((ctx.ui_text(&format!("{root}.pill.lane")).unwrap_or_default(), size))
}

/// Recorte da arte para um quadro de largura `w`: posição e tamanho da imagem, indo do cartão em pé (w = 160) à
/// arte aberta (w = 800) sem salto. A imagem pode ter qualquer proporção: sempre cobre o quadro, sem esticar.
fn art_rect(w: f32, face: Focus) -> (f32, f32, f32, f32) {
    let k = ((w - CARD_W) / (ROW_W - CARD_W)).clamp(0.0, 1.0);
    let [closed, open] = [CARD_W, ROW_W].map(|w| w.max(CARD_H * face.aspect));
    let iw = closed + (open - closed) * k;
    let ih = iw / face.aspect;
    // Rosto um pouco acima do meio. Sem saber a altura dele, corta quase tudo embaixo, porque costuma ficar no alto.
    let y = match face.y {
        Some(y) => (CARD_H * 0.42 - y * ih).clamp((CARD_H - ih).min(0.0), 0.0),
        None => -(ih - CARD_H).max(0.0) * 0.08,
    };
    ((w / 2.0 - face.x * iw).clamp((w - iw).min(0.0), 0.0), y, iw, ih)
}

/// Pedaço da imagem que aparece no quadro de largura `w`, em frações dela: é assim que o jogo recorta.
/// (Recortar com `scroll_view` não serve: só as últimas criadas apareciam.)
fn crop(w: f32, (x, y, iw, ih): (f32, f32, f32, f32)) -> String {
    format!("rect: {{ x: {:.6}; y: {:.6}; w: {:.6}; h: {:.6}; }}", (-x / iw).max(0.0), (-y / ih).max(0.0), (w / iw).min(1.0), (CARD_H / ih).min(1.0))
}

/// Quadrado em volta do rosto, em frações da imagem: 330 px em uma de 1140x696.
fn face_rect(face: Focus) -> (f32, f32, f32, f32) {
    let side = 330.0 / 696.0 * face.aspect.min(1.0);
    let (w, h) = (side / face.aspect, side);
    let top = face.y.map_or(0.05, |y| (y - h / 2.0).clamp(0.0, 1.0 - h));
    ((face.x - w / 2.0).clamp(0.0, 1.0 - w), top, w, h)
}

/// O rosto em um quadrado de 54 px, para os bans.
fn face_source(id: &str, x: f32, source: &str) -> String {
    let (left, top, w, h) = face_rect(art::face(source));
    format!(r##"{id}:image {{ x: {x}px; width: 54px; height: 54px; source: "{source}"; rect: {{ x: {left:.6}; y: {top:.6}; w: {w:.6}; h: {h:.6}; }} color: #d0d0d0ff; ignore_event: true; }}"##)
}

/// Arte do banido sobre o quadrado do jogo que está em `x`. Nunca é removida: ver `set_art`.
pub fn set_ban_art(ctx: &mut StableClient<'_>, x: f32, art: &str) {
    let (root, id) = (format!("{BOARD}.banned"), format!("b_{}", art_key(art)));
    let ok = ctx.ui_exists(&format!("{root}.{id}")) || ctx.ui_spawn_source(&root, &face_source(&id, x, art));
    log_line(&format!("arte do ban em {x}: {art} ok={ok}"));
}

fn art_source(id: &str, w: f32, source: &str) -> String {
    let rect = crop(w, art_rect(w, art::face(source)));
    format!(r##"{id}:image {{ width: {w}px; height: {CARD_H}px; source: "{source}"; {rect} ignore_event: true; }}"##)
}

/// Texto e símbolo do cartão.
pub fn set_pick(ctx: &mut StableClient<'_>, s: usize, i: usize, done: bool, champ: &str) {
    let card = card(s, i);
    ctx.ui_set_visible(&format!("{card}.pos"), !done);
    ctx.ui_set_visible(&format!("{card}.picked"), done);
    ctx.ui_set_text(&format!("{card}.champ"), champ);
}

/// Nome de nó para uma arte: o do arquivo, só com o que cabe em um caminho.
fn art_key(art: &str) -> String {
    let file = art.rsplit('/').next().unwrap_or_default();
    file.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' }).collect()
}

/// Imagem do cartão. Sem `art`, aparece o campeão desenhado pelo jogo, que fica por cima do nosso.
///
/// Uma imagem por campeão, só escondida quando sai: remover um nó com imagem de mod apaga todas as outras da
/// tela (visto em vídeo). Nunca usar `ui_remove_node` nelas.
pub fn set_art(ctx: &mut StableClient<'_>, s: usize, i: usize, slot: &str, art: Option<&str>) {
    let root = art_root(s, i);
    let wanted = art.map(|a| format!("p_{}", art_key(a)));
    for name in ctx.ui_child_names(&root) {
        ctx.ui_set_visible(&format!("{root}.{name}"), wanted.as_ref() == Some(&name));
    }
    let ok = match (art, &wanted) {
        (Some(a), Some(id)) => ctx.ui_exists(&format!("{root}.{id}")) || ctx.ui_spawn_source(&root, &art_source(id, CARD_W, a)),
        _ => false,
    };
    if art.is_some() {
        log_line(&format!("arte {slot}: {art:?} ok={ok}"));
    }
    show_native(ctx, slot, !ok);
}

/// O campeão desenhado pelo jogo.
pub fn show_native(ctx: &mut StableClient<'_>, slot: &str, visible: bool) {
    set(ctx, &format!("{slot}.done.champion"), &format!("y: {}px;", if visible { 6.0 } else { AWAY }));
}

/// Onde ficam as imagens do cartão.
pub fn art_root(s: usize, i: usize) -> String {
    format!("{}.art", card(s, i))
}

/// Tag do time, se os cinco nomes começam com a mesma palavra ("T1 Faker"): é o que faz o EsportsNames.
pub fn team_tag(names: &[String]) -> Option<&str> {
    // O nome que o jogo cortou pode estar sem ela: o EsportsNames não o reconhece.
    let whole: Vec<&String> = names.iter().filter(|n| stage::cut(n).is_none()).collect();
    let mut tags = whole.iter().map(|n| n.trim().split_once(' ').map(|(tag, _)| tag));
    let first = tags.next()??;
    (whole.len() > 1 && tags.all(|t| t == Some(first))).then_some(first)
}

/// Tamanho da letra para o texto caber: `size` até `fits` letras, e menor na proporção daí em diante.
fn fit_size(size: u32, fits: usize, text: &str) -> u32 {
    size * fits as u32 / (text.chars().count().max(fits) as u32)
}

pub fn set_name(ctx: &mut StableClient<'_>, s: usize, i: usize, name: &str) {
    let (th, path) = (theme::current(), format!("{}.name", card(s, i)));
    let name = if th.upper { name.to_uppercase() } else { name.to_string() };
    if th.vertical {
        let letters = format!("{}.letters", card(s, i));
        let vertical = vertical_name(&name);
        for n in 0..LETTERS {
            let letter = name.chars().nth(n).filter(|_| vertical.is_some());
            if let (Some((size, tops)), Some(_)) = (&vertical, letter) {
                set(ctx, &format!("{letters}.l{n}"), &format!("y: {}px; height: {size}px; size: {size};", tops[n]));
            }
            ctx.ui_set_text(&format!("{letters}.l{n}"), &letter.map(String::from).unwrap_or_default());
        }
        if vertical.is_some() {
            ctx.ui_set_text(&path, "");
            return;
        }
    }
    // 152 px: uns 0,62 do tamanho por letra, a mais larga das fontes (0,8 na expandida).
    let em = if th.font == theme::PIXEL { 1.0 } else if th.font == "encode_expanded" { 0.8 } else if th.font == "barlow_condensed" { 0.48 } else { 0.66 };
    set(ctx, &path, &format!("size: {};", fit_size(th.size, (152.0 / (th.size as f32 * em)) as usize, &name)));
    ctx.ui_set_text(&path, &name);
}

/// Sigla do time no placar, ou o nome dele, que pode ser longo.
pub fn set_tag(ctx: &mut StableClient<'_>, s: usize, tag: &str) {
    let path = format!("{BOARD}.tag_{}", SIDES[s]);
    let title = theme::current().title;
    // 116 px. Nome por extenso não cabe na fonte larga.
    let (title, size) = match (title, tag.chars().count()) {
        (theme::PIXEL, ..=3) => (title, 32),
        (theme::PIXEL, 4) => (title, 24),
        (theme::PIXEL, ..=7) => (title, 16),
        (theme::PIXEL, _) => (theme::PIXEL_SMALL, fit_size(12, 16, tag)),
        ("encode_expanded", ..=8) => (title, fit_size(36, 4, tag)),
        ("encode_expanded", _) => ("barlow_condensed", fit_size(36, 6, tag)),
        _ => (title, fit_size(36, 6, tag)),
    };
    set(ctx, &path, &format!("size: {size}; {}", font(title)));
    ctx.ui_set_text(&path, tag);
}

pub fn set_step(ctx: &mut StableClient<'_>, text: &str) {
    ctx.ui_set_text(&format!("{BOARD}.step"), text);
}

/// O cartão da vez acende de cima para baixo e um anel sai do símbolo; o reflexo corre pela borda do lado.
/// `turn` diz quem escolhe agora.
pub fn animate_turn(ctx: &mut StableClient<'_>, t: f32, active: Option<usize>, turn: &[Vec<bool>; 2]) {
    let pulse = 0.5 + 0.5 * (t * std::f32::consts::TAU / 1.6).sin();
    for s in 0..2 {
        for (i, _) in turn[s].iter().enumerate().filter(|(_, on)| **on) {
            let card = card(s, i);
            paint(ctx, &format!("{card}.glow"), color(s), 0.05 + 0.2 * pulse);
            paint(ctx, &format!("{card}.turn"), color(s), 0.7 + 0.3 * pulse);
            let k = (t / 1.6).fract();
            let grow = (30.0 * ease(k)).round();
            ctx.ui_set_properties(
                &format!("{card}.ring"),
                &format!("x: {}px; y: {}px; width: {w}px; height: {w}px; color: #ffffff{};", icon_at(s).0 - grow, icon_at(s).1 - grow, hex(0.7 * (1.0 - k)), w = 40.0 + grow * 2.0),
            );
        }
    }
    let Some(s) = active else { return };
    if theme::backdrop().1.is_some() {
        paint(ctx, &format!("{PANEL}.light_{}", SIDES[s]), &theme::soft(color(s)), 0.7 + 0.3 * pulse);
    }
    // Do placar para a ponta da tela, a cada 2 s.
    let k = smooth((t / 2.0).fract());
    let x = if s == 0 { ROW_W - 140.0 - k * ROW_W } else { 1920.0 - ROW_W + k * ROW_W };
    ctx.ui_set_properties(&format!("{BOARD}.glint_{}", SIDES[s]), &format!("x: {}px;", x.round()));
    let push = (6.0 * pulse).round();
    let x = if s == 0 { 806.0 - push } else { 1074.0 + push };
    ctx.ui_set_properties(&format!("{BOARD}.arrow_{}", SIDES[s]), &format!("x: {x}px;"));
}

/// Quando a vez muda.
pub fn set_turn(ctx: &mut StableClient<'_>, active: Option<usize>, turn: &[Vec<bool>; 2], ban: Option<f32>) {
    for (s, side) in SIDES.iter().enumerate() {
        let on = active == Some(s);
        for i in 0..5 {
            ctx.ui_set_visible(&format!("{}.fill", card(s, i)), turn[s].get(i) == Some(&true));
        }
        let square = format!("{BOARD}.ban_{side}");
        if let Some(x) = ban.filter(|_| on) {
            ctx.ui_set_properties(&square, &format!("x: {x}px;"));
        }
        ctx.ui_set_visible(&square, on && ban.is_some());
        for i in (0..5).filter(|&i| turn[s].get(i) != Some(&true)) {
            let card = card(s, i);
            for node in ["glow", "turn", "ring"] {
                paint(ctx, &format!("{card}.{node}"), color(s), 0.0);
            }
        }
        ctx.ui_set_visible(&format!("{BOARD}.glint_{side}"), on);
        if theme::backdrop().1.is_some() {
            ctx.ui_set_visible(&format!("{PANEL}.light_{side}"), on);
        }
        ctx.ui_set_visible(&format!("{BOARD}.arrow_{side}"), on);
        paint(ctx, &format!("{BOARD}.line_{side}"), color(s), if on { 1.0 } else { 0.38 });
    }
    paint(ctx, &format!("{BOARD}.step"), active.map_or(TEXT, color), 1.0);
}

/// Cartão selecionado na troca. O jogo pinta o fundo do cartão dele, que deixamos transparente, e uma linha da
/// tabela: é nela que lemos a seleção.
pub fn swap_selected(ctx: &StableClient<'_>, s: usize) -> Option<usize> {
    let on = |i: &usize| ctx.ui_visible(&format!("main.swap.{}_table.swap_slot_{i}.selected", SIDES[s])) == Some(true);
    let mut rows = (0..5).filter(on);
    match (rows.next(), rows.next()) {
        (Some(i), None) => Some(i),
        _ => None,
    }
}

/// Quando a seleção muda: os outros cartões do time escurecem.
pub fn set_selected(ctx: &mut StableClient<'_>, s: usize, selected: Option<usize>) {
    for i in 0..5 {
        let card = card(s, i);
        ctx.ui_set_properties(&card, "y: 0px;");
        ctx.ui_set_visible(&format!("{card}.sel"), selected == Some(i));
        paint(ctx, &format!("{card}.dim"), "#000000", if selected.is_some_and(|k| k != i) { 0.55 } else { 0.0 });
    }
}

/// O selecionado sobe e pulsa em dourado. `t` = segundos desde o clique.
pub fn animate_selected(ctx: &mut StableClient<'_>, s: usize, i: usize, t: f32) {
    let card = card(s, i);
    ctx.ui_set_properties(&card, &format!("y: {}px;", -(LIFT * ease(t / 0.15)).round()));
    let pulse = 0.5 + 0.5 * (t * std::f32::consts::TAU / 0.9).cos();
    paint(ctx, &format!("{card}.sel.glow"), GOLD, 0.08 + 0.17 * pulse);
}

/// Campeão confirmado: clarão dourado, moldura e uma linha que desce. Em `t` = LOCK tudo já está apagado.
pub fn animate_lock(ctx: &mut StableClient<'_>, s: usize, i: usize, t: f32) {
    let card = card(s, i);
    paint(ctx, &format!("{card}.flash"), accent(s), 0.5 * (1.0 - ease(t / 0.3)));
    paint(ctx, &format!("{card}.lock"), accent(s), 1.0 - smooth((t - 0.15) / (LOCK - 0.15)));
    let k = smooth(t / 0.4);
    ctx.ui_set_properties(&format!("{card}.scan"), &format!("y: {}px; color: #ffffff{};", (k * (CARD_H - 3.0)).round(), hex(0.8 * (1.0 - k))));
}

/// O que um destaque mostra: a escolha do cartão `card`, ou um ban do lado se for None.
#[derive(Clone)]
pub struct Show {
    pub side: usize,
    pub card: Option<usize>,
    pub art: String,
}

impl Show {
    /// Um nó por cartão e campeão. No fim é só escondido: ver `set_art`.
    fn id(&self) -> String {
        let place = self.card.map_or("ban".to_string(), |i| i.to_string());
        format!("dr_splash_{}_{place}_{}", SIDES[self.side], art_key(&self.art))
    }

    fn path(&self) -> String {
        format!("main.{}", self.id())
    }

    /// Segundo em que começa a fechar.
    fn place(&self) -> f32 {
        OPEN + if self.card.is_some() { HOLD_PICK } else { HOLD_BAN }
    }

    /// Duração total.
    pub fn length(&self) -> f32 {
        self.place() + CLOSE
    }

    /// Posição e largura com a arte aberta em `open` (0 a 1). A escolha sai do cartão; o ban, da ponta da tela.
    fn frame(&self, open: f32) -> (f32, f32) {
        let s = self.side;
        let Some(i) = self.card else {
            let w = (ROW_W * open).round().max(1.0);
            return (if s == 0 { 0.0 } else { 1920.0 - w }, w);
        };
        // Nas pontas da fileira, abre só para o lado que tem espaço.
        let x = card_x(s, i) + (card_x(s, 0) - card_x(s, i)) * open;
        (x.round(), (CARD_W + (ROW_W - CARD_W) * open).round())
    }
}

/// Prepara o destaque da escolha; `animate_splash` faz o resto. Só para quem tem arte.
pub fn start_splash(ctx: &mut StableClient<'_>, show: &Show, champ: &str, player: &str) -> bool {
    let source = splash_source(show, champ, player);
    let ok = ctx.ui_exists(&show.path())
        || ctx.ui_spawn_source("main", &raise(&source))
        || ctx.ui_spawn_source("main", &source);
    log_line(&format!("destaque {champ:?}: {ok}"));
    ok
}

/// Põe cada peça acima do escurecimento do jogo: a altura não passa de um nó para os filhos.
fn raise(source: &str) -> String {
    let z = format!(" z: {SPLASH_Z};");
    [":color {", ":image {", "#bold_label\";"].iter().fold(source.to_string(), |src, at| src.replace(at, &format!("{at}{z}")))
}

fn splash_source(show: &Show, champ: &str, player: &str) -> String {
    let (th, s, ban) = (theme::current(), show.side, show.card.is_none());
    let (accent, player) = if ban { (BAN, lang::say(BANNED)) } else { (accent(s), player) };
    // No ban, a cópia cinza cobre a colorida conforme a linha passa.
    let grey = art_source("grey", CARD_W, &show.art).replace("ignore_event", "shader: { name: \"asset/base/shader/greyscale\"; } ignore_event");
    let cut = if ban {
        format!("#{grey} #veil:color {{ width: 0px; height: 100%; color: #40000840; ignore_event: true; }} #cut:color {{ width: 6px; height: 100%; color: #ffffff00; ignore_event: true; }}")
    } else {
        String::new()
    };
    let mark = if ban {
        r##"#mark:image { width: 96px; height: 96px; source: "asset/base/ui/icons/ban"; color: #ffffff00; ignore_event: true; }"##
    } else {
        ""
    };
    let align = ["Left", "Right"][s];
    let quoted = |t: &str| t.replace(['"', '\\'], "");
    let shades: String = (0..SHADES)
        .map(|b| format!("#s{b}:color {{ x: {}px; width: 48px; height: 100%; color: #00000000; ignore_event: true; }} ", if s == 0 { b * 48 } else { 752 - b * 48 }))
        .collect();
    let sweep: String = SWEEP
        .iter()
        .enumerate()
        .map(|(b, (_, _, a))| format!("#w{b}:color {{ width: 0px; height: 100%; color: #ffffff{a}; ignore_event: true; }} "))
        .collect();
    format!(
        r##"{id}:empty {{
  y: {TOP}px; width: {ROW_W}px; height: {CARD_H}px; visible: false; ignore_event: true;
  #bg:color {{ width: 100%; height: 100%; color: {tint}; ignore_event: true; }}
  #{pic}
  {cut}
  {sweep}
  #text:empty {{
    width: {ROW_W}px; height: {CARD_H}px; visible: false; ignore_event: true;
    {shades}
    #player:label {{ @"asset/base/style/main#bold_label"; {player_font} y: 78px; width: 400px; height: 26px; color: #ffffff00; align_x: {align}; align_y: Center; text: "{player}"; ignore_event: true; }}
    #champ:label {{ @"asset/base/style/main#bold_label"; {champ_font} y: 104px; width: 400px; height: 56px; color: #ffffff00; align_x: {align}; align_y: Center; text: "{champ}"; ignore_event: true; }}
    #rule:color {{ y: 166px; width: 0px; height: 3px; color: {accent}ff; ignore_event: true; }}
    {mark}
  }}
  #flash:color {{ width: 100%; height: 100%; color: #ffffff00; ignore_event: true; }}
  #frame:color {{ width: 100%; height: 100%; color: #ffffff00; stroke: 2; back_color: #00000000; ignore_event: true; }}
}}"##,
        id = show.id(),
        // O nome do jogador não é traduzido.
        player_font = if ban { lang::font(th.title, 18, 16) } else { format!("{} size: {};", font(th.title), th.px(18, 16)) },
        // 16 letras em 400 px.
        champ_font = format!("{} size: {};", font(th.title), th.px(50, 24)),
        tint = format!("{}ff", theme::current().card[s][1]),
        pic = art_source("pic", CARD_W, &show.art),
        accent = &accent[..7],
        champ = quoted(champ),
        player = quoted(player),
    )
}

/// Quanto a arte está aberta em `t` segundos: 0 = do tamanho do cartão, 1 = sobre os cinco.
fn splash_open(t: f32, place: f32) -> f32 {
    if t < place { ease(t / OPEN) } else { 1.0 - smooth((t - place) / CLOSE) }
}

/// Posição e tamanho da imagem no quadro de largura `w`, com o zoom que assenta enquanto ela fica aberta.
fn splash_image(w: f32, face: Focus, t: f32, place: f32) -> (f32, f32, f32, f32) {
    let (x, y, iw, ih) = art_rect(w, face);
    let zoom = 1.0 + 0.1 * (1.0 - ease(t / place));
    let (cx, cy) = (w / 2.0, CARD_H / 2.0);
    (cx + (x - cx) * zoom, cy + (y - cy) * zoom, iw * zoom, ih * zoom)
}

/// Um quadro do destaque: a arte cobre os cinco cartões. A da escolha encolhe de volta para o dela; a do ban
/// perde a cor e se recolhe para a ponta.
pub fn animate_splash(ctx: &mut StableClient<'_>, show: &Show, t: f32) {
    let (s, root, face, ban) = (show.side, show.path(), art::face(&show.art), show.card.is_none());
    let accent = if ban { BAN } else { accent(s) };
    let open = splash_open(t, show.place());
    let close = ((t - show.place()) / CLOSE).clamp(0.0, 1.0);
    // A escolha encolhe até o cartão, que já tem a mesma arte: some só no fim, para o nome aparecer sem salto.
    let alpha = if ban { 1.0 } else { 1.0 - smooth((close - 0.75) / 0.25) };
    let (x, w) = show.frame(open);
    ctx.ui_set_properties(&root, &format!("x: {x}px; width: {w}px;"));
    paint(ctx, &format!("{root}.bg"), theme::current().card[s][1], alpha);
    let image = splash_image(w, face, t, show.place());
    ctx.ui_set_properties(&format!("{root}.pic"), &format!("width: {w}px; color: #ffffff{}; {}", hex(alpha), crop(w, image)));
    if ban {
        // A linha corta a arte da esquerda para a direita e leva a cor embora.
        let k = smooth((t - 0.2) / 0.3);
        let grey = (w * k).round().max(1.0);
        ctx.ui_set_properties(&format!("{root}.grey"), &format!("width: {grey}px; {}", crop(grey, image)));
        ctx.ui_set_properties(&format!("{root}.veil"), &format!("width: {grey}px;"));
        ctx.ui_set_properties(&format!("{root}.cut"), &format!("x: {}px; color: {}{};", (grey - 6.0).max(0.0), &BAN[..7], hex(if k > 0.0 && k < 1.0 { 1.0 } else { 0.0 })));
    }
    // Reflexo que atravessa a arte logo depois de abrir.
    let sweep = -200.0 + 1100.0 * smooth((t - 0.15) / 0.6);
    for (b, (dx, width, _)) in SWEEP.iter().enumerate() {
        let (from, to) = ((sweep + dx).clamp(0.0, w), (sweep + dx + width).clamp(0.0, w));
        ctx.ui_set_properties(&format!("{root}.w{b}"), &format!("x: {}px; width: {}px;", from.round(), (to - from).round()));
    }
    paint(ctx, &format!("{root}.flash"), "#ffffff", 0.7 * (1.0 - ease(t / 0.25)));
    paint(ctx, &format!("{root}.frame"), accent, 0.9);

    // Texto: entra deslizando, um depois do outro, e sai antes de a arte fechar.
    let out = smooth(close / 0.45);
    let enter = |delay: f32| ease((t - 0.12 - delay) / 0.25) * (1.0 - out);
    let dir = if s == 0 { -1.0 } else { 1.0 };
    let at = |k: f32| ([28.0, 372.0][s] + dir * 60.0 * (1.0 - k)).round();
    let text = format!("{root}.text");
    ctx.ui_set_visible(&text, t > 0.12 && out < 1.0);
    for b in 0..SHADES {
        paint(ctx, &format!("{text}.s{b}"), "#000000", 0.75 * (1.0 - b as f32 / SHADES as f32) * enter(0.0));
    }
    for (node, color, delay) in [("player", if ban { &BAN[..7] } else { color(s) }, 0.0), ("champ", "#ffffff", 0.05)] {
        let k = enter(delay);
        ctx.ui_set_properties(&format!("{text}.{node}"), &format!("x: {}px; color: {color}{};", at(k), hex(k)));
    }
    if ban {
        // Cai do tamanho maior para o final, do lado oposto ao texto.
        let k = enter(0.2);
        let size = (96.0 + 60.0 * (1.0 - k)).round();
        ctx.ui_set_properties(&format!("{text}.mark"), &format!("x: {}px; y: {}px; width: {size}px; height: {size}px; color: {}{};", [720.0, 80.0][s] - size / 2.0, 125.0 - size / 2.0, &BAN[..7], hex(k)));
    }
    let rule = (180.0 * enter(0.1)).round();
    ctx.ui_set_properties(&format!("{text}.rule"), &format!("x: {}px; width: {rule}px;", if s == 0 { 28.0 } else { 772.0 - rule }));
}

pub fn show_splash(ctx: &mut StableClient<'_>, show: &Show, visible: bool) {
    ctx.ui_set_visible(&show.path(), visible);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn art_always_covers_the_frame() {
        for face in faces() {
            let (x, y, w, h) = face_rect(face);
            assert!(x >= 0.0 && y >= 0.0 && x + w <= 1.0001 && y + h <= 1.0001, "{face:?}");
            assert!((w * face.aspect - h).abs() < 0.001, "ban esticado: {face:?}");
            for w in 160..=800 {
                let w = w as f32;
                let (x, y, iw, ih) = art_rect(w, face);
                assert!(x <= 0.0 && x + iw >= w - 0.01, "largura {w}: {x} {iw}");
                assert!(y <= 0.0 && y + ih >= CARD_H - 0.01, "largura {w}: {y} {ih}");
                assert!((iw / ih - face.aspect).abs() < 0.001);
            }
        }
        // As artes medidas continuam onde estavam.
        let (x, y, iw, ih) = art_rect(CARD_W, Focus { x: 0.64, y: None, aspect: 1140.0 / 696.0 });
        assert!((iw - 410.0).abs() < 1.0 && (ih - CARD_H).abs() < 1.0 && (x + 182.4).abs() < 1.0 && y.abs() < 0.1);
    }

    /// Como as artes de uma pasta ficam nos cartões e nos bans, para conferir a olho:
    /// DIR=<pasta> OUT=<folha.png> cargo test --release crops_of_a_folder -- --ignored --nocapture
    #[test]
    #[ignore]
    fn crops_of_a_folder() {
        let [dir, out] = ["DIR", "OUT"].map(|v| std::env::var(v).unwrap());
        let mut files: Vec<_> = std::fs::read_dir(dir).unwrap().flatten().map(|f| f.path()).collect();
        files.retain(|f| f.extension().is_some_and(|e| e == "png"));
        files.sort();
        const COLS: usize = 14;
        let (cw, ch) = (84, 160);
        let (width, height) = (COLS * cw, files.len().div_ceil(COLS) * ch);
        let mut sheet = vec![0u8; width * height * 3];
        for (i, file) in files.iter().enumerate() {
            let data = std::fs::read(file).unwrap();
            let Some(face) = crate::focus::find(&data) else { println!("{file:?}: sem leitura"); continue };
            println!("{}\t{:.0}\t{:.0}", file.file_stem().unwrap().to_string_lossy(), face.x * 100.0, face.y.unwrap() * 100.0);
            let (w, pixels) = crate::logos::decode(&data).unwrap();
            let h = pixels.len() / w;
            let (x, y, iw, ih) = art_rect(CARD_W, face);
            let card = (-x / iw, -y / ih, CARD_W / iw, CARD_H / ih);
            for ((fx, fy, fw, fh), (ox, oy, dw, dh)) in [(card, (0, 0, 80, 125)), (face_rect(face), (25, 127, 30, 30))] {
                for (px, py) in (0..dh).flat_map(|py| (0..dw).map(move |px| (px, py))) {
                    let at = |f: f32, len: f32, p: usize, d: usize, n: usize| (((f + len * (p as f32 + 0.5) / d as f32) * n as f32) as usize).min(n - 1);
                    let c = pixels[at(fy, fh, py, dh, h) * w + at(fx, fw, px, dw, w)];
                    let to = ((i / COLS * ch + oy + py) * width + i % COLS * cw + ox + px) * 3;
                    sheet[to..to + 3].copy_from_slice(&c[..3]);
                }
            }
        }
        let mut e = png::Encoder::new(std::fs::File::create(out).unwrap(), width as u32, height as u32);
        e.set_color(png::ColorType::Rgb);
        e.write_header().unwrap().write_image_data(&sheet).unwrap();
    }

    /// De uma faixa larga a um retrato em pé.
    fn faces() -> Vec<Focus> {
        let xs = [0.0, 0.2, 0.5, 0.75, 1.0].into_iter();
        xs.flat_map(|x| [None, Some(0.0), Some(0.3), Some(1.0)].map(|y| (x, y)))
            .flat_map(|(x, y)| [3.0, 1140.0 / 696.0, 1.0, 0.64, 0.46].map(|aspect| Focus { x, y, aspect }))
            .collect()
    }

    #[test]
    fn splash_opens_holds_and_closes() {
        for card in [Some(2), None] {
            let show = Show { side: 0, card, art: String::new() };
            let place = show.place();
            assert_eq!(splash_open(0.0, place), 0.0);
            assert_eq!(splash_open(OPEN + 0.1, place), 1.0);
            assert_eq!(splash_open(place, place), 1.0);
            assert!(splash_open(show.length(), place) < 0.001);
            for f in 0..=150 {
                let t = f as f32 / 100.0;
                let w = CARD_W + (ROW_W - CARD_W) * splash_open(t, place);
                let (x, y, iw, ih) = splash_image(w, Focus { x: 0.2, y: None, aspect: 1140.0 / 696.0 }, t, place);
                assert!(x <= 0.01 && x + iw >= w - 0.01 && y <= 0.01 && y + ih >= CARD_H - 0.01, "t {t}");
            }
        }
    }

    #[test]
    fn sources_are_well_formed() {
        let pick = Show { side: 1, card: Some(3), art: "asset/a/b".into() };
        let ban = Show { card: None, ..pick.clone() };
        let splash = |show| splash_source(show, "Panda \"x\"", "T1 Faker");
        let mut all = Vec::new();
        for (t, pixel, local) in (0..theme::THEMES.len()).flat_map(|t| [(t, false, false), (t, true, false), (t, false, true), (t, true, true)]) {
            theme::choose(t, pixel, local);
            // Todo nome em pé cabe no cartão, do primeiro ao último.
            for name in ["Faker", "WWWWWWWWWWWWWWWW"] {
                let tops = vertical_name(name);
                assert_eq!(tops.is_some(), theme::current().vertical);
                assert!(tops.map_or(true, |(size, y)| y[0] + size as f32 <= NAME_BOTTOM && y[y.len() - 1] > 50.0));
            }
            assert!(vertical_name("페이커").is_none() && vertical_name("").is_none());
            println!("@@@ {} {:?}", theme::current().id, vertical_name("GUMAYUSI"));
            all.extend([board_source(), panel_source(), face_source("b_x", 4.0, "asset/a/b"), splash(&pick), splash(&ban), raise(&splash(&ban))]);
            // Para a prévia fora do jogo: `cargo test -- --nocapture`.
            println!("@@ {}{}{}\n{}", theme::current().id, if pixel { "+8bit" } else { "" }, if local { "+local" } else { "" }, board_source() + "\n" + &panel_source());
        }
        for src in all {
            let mut depth = 0;
            for c in src.chars() {
                depth += match c { '{' => 1, '}' => -1, _ => 0 };
                assert!(depth >= 0, "{src}");
            }
            assert_eq!(depth, 0, "{src}");
            assert_eq!(src.matches('"').count() % 2, 0, "{src}");
            // Cor sem a transparência faz o jogo recusar o nó inteiro (visto na v0.8.0).
            for word in src.split(|c: char| c.is_whitespace() || c == ';').filter(|w| w.starts_with('#') && !w.contains(':') && !w.contains('{')) {
                assert!(word.len() == 9 && word[1..].chars().all(|c| c.is_ascii_hexdigit()), "{word} em {src}");
            }
        }
    }

    #[test]
    fn splash_never_leaves_its_side() {
        for side in 0..2 {
            for card in [None, Some(0), Some(2), Some(4)] {
                for k in 0..=20 {
                    let (x, w) = Show { side, card, art: String::new() }.frame(k as f32 / 20.0);
                    assert!(x >= card_x(side, 0) && x + w <= card_x(side, 0) + ROW_W + 1.0, "{side} {card:?} {k}: {x} {w}");
                }
            }
        }
    }

    #[test]
    fn tag_only_when_the_whole_team_has_it() {
        let team = |names: [&str; 3]| names.map(String::from);
        assert_eq!(team_tag(&team(["T1 Faker", "T1 Oner", "T1 Keria"])), Some("T1"));
        assert_eq!(team_tag(&team(["Faker", "Oner", "Keria"])), None);
        assert_eq!(team_tag(&team(["T1 Faker", "GEN Canyon", "T1 Keria"])), None);
        assert_eq!(team_tag(&team(["BrokenBl...", "G2 Hans Sama", "G2 Caps"])), Some("G2"));
        assert_eq!(team_tag(&team(["BrokenBl...", "SkewMond", "Caps"])), None);
        assert_eq!(team_tag(&[]), None);
    }

    #[test]
    fn line_covers_the_side_or_closes_in_the_middle() {
        assert_eq!((line_target(None, 0), line_target(None, 1)), ((0.0, 960.0), (960.0, 960.0)));
        assert_eq!((line_target(Some(1.0), 0), line_target(Some(0.0), 1)), ((0.0, 1920.0), (960.0, 0.0)));
    }

    #[test]
    fn clock_shows_only_the_time() {
        let t = |raw| clock_text(raw);
        assert_eq!((t(": 30").as_deref(), t("00:09").as_deref(), t("1:05").as_deref()), (Some("30"), Some("09"), Some("1:05")));
        assert_eq!((t(""), t(": "), t("#asset/base/text/ui?x")), (None, None, None));
    }

    #[test]
    fn long_text_shrinks() {
        assert_eq!((fit_size(24, 10, "Faker"), fit_size(24, 10, "ABCDEFGHIJKLMNOPQRST")), (24, 12));
    }

    #[test]
    fn art_key_fits_in_a_path() {
        assert_eq!(art_key("asset/x.y/BanPickIllust/Dual Blader.v2"), "dual_blader_v2");
    }

    #[test]
    fn rows_do_not_reach_the_score() {
        assert_eq!(card_x(0, 4) + CARD_W, 800.0);
        assert_eq!(card_x(1, 0), 1120.0);
        assert_eq!(card_x(1, 4) + CARD_W, 1920.0);
    }
}

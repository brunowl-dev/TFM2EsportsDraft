"""Imagens da página do Workshop: previews/<visual>.jpg, previews/visuais.jpg e a capa, mod/tfm2_esports_draft/preview.png.
São montagens, e não prints do jogo: os nós que o mod cria (impressos pelo teste `sources_are_well_formed`), desenhados em HTML com
as imagens, fontes e medidas do mod. As logos dos times vêm do save (%APPDATA%/TFM2EsportsDraft/teams), os ícones de rota, do
bundle do jogo, e as artes, do pacote do autor (../PixelIllustrations), que não vai no mod.

Uso: python tools/make_previews.py   (depois de abrir um save com o mod, que grava as logos)
"""
import base64
import html
import mmap
import os
import re
import struct
import subprocess
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MOD = ROOT / "mod/tfm2_esports_draft"
ART = ROOT.parent / "PixelIllustrations/mod/pixel_illustrations_complete/BanPickIllust"
DATA = Path(os.environ["APPDATA"]) / "TFM2EsportsDraft"
BUNDLE = r"C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2\bundle.game_data"
EDGE = r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"
TEAM_COLORS = ("lec", "lcs", "lcp", "cblol")
WORDS = {"lck": "선택 단계", "lpl": "选择阶段", "cblol": "FASE DE PICKS"}
ROSTERS = {
    "Gen.G": ("GEN", "Kiin Canyon Chovy Ruler Duro"), "T1": ("T1", "Doran Oner Faker Peyz Keria"),
    "Bilibili Gaming": ("BLG", "Bin Beichuan Knight Elk ON"), "Top Esports": ("TES", "369 Kanavi Creme JackeyLove Hang"),
    "G2 Esports": ("G2", "BrokenBlade SkewMond Caps HansSama Labrov"), "Fnatic": ("FNC", "Oscarinin Razork Humanoid Upset Mikyx"),
    "FURIA": ("FUR", "Guigo Tatu Tutsz Ayu JoJo"), "paiN Gaming": ("PNG", "Wizer Cariok Roamer TitaN Kuri"),
}
# Visual, times, textos em inglês e na língua da liga ("+local") ou fonte 8-bit ("+8bit").
SCENES = [("worlds", "T1", "Bilibili Gaming"), ("lck+local", "Gen.G", "T1"), ("lpl+local", "Bilibili Gaming", "Top Esports"),
          ("lec", "G2 Esports", "Fnatic"), ("cblol+local", "FURIA", "paiN Gaming"), ("msi", "Gen.G", "Bilibili Gaming"),
          ("worlds+8bit", "T1", "Gen.G")]
PICKS = (("knight", "ninja", "ice_mage", "archer", None), ("gladiator", "nightmare", "pyromancer", None, None))
BANS = (("gunner", "monk", "vampire", "druid", "hunter"), ("astrologer", "lancer", "priest", "bard", "oni"))


def uri(data, kind="image/png"):
    return f"data:{kind};base64,{base64.b64encode(data).decode()}"


def mix(a, b, k):
    return "#" + "".join(f"{round(int(a[i:i + 2], 16) + (int(b[i:i + 2], 16) - int(a[i:i + 2], 16)) * k):02x}" for i in (1, 3, 5))


def light(c):
    return all(int(c[i:i + 2], 16) > 140 for i in (1, 3, 5))


def soft(c):
    return mix(c, "#000000", .4 if light(c) else .15)


def rows(path):
    return [l.split("\t") for l in path.read_text(encoding="utf-8-sig").splitlines() if l.strip()]


head, *body = rows(MOD / "src/themes.tsv")
themes = {r[0]: dict(zip(head, r)) for r in body}
teams = {r[0]: (r[1], uri((DATA / f"teams/{r[2]}.png").read_bytes())) for r in rows(DATA / "teams.tsv") if r[0] in ROSTERS}
names = {r[0]: r[1:] for r in rows(MOD / "src/names.tsv")}
letters = {(r[0], chr(int(r[1]))): int(r[2]) / 1000 for r in rows(MOD / "src/vertical.tsv")}
faces = re.search(r'FACES: &str = "([^"]*)"', (MOD / "src/art.rs").read_text(encoding="utf8"))[1].split()
faces = {k: int(v) / 100 for k, v in zip(faces[::2], faces[1::2])}
icons = {}
with open(BUNDLE, "rb") as f, mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ) as m:
    for lane in ("top", "jungle", "mid", "bottom", "support"):
        path = f"asset/base/ui/icons/{lane}".encode()
        at = m.find(struct.pack("<I", len(path)) + path) + 4 + len(path)
        icons[lane] = uri(m[at + 4:at + 4 + struct.unpack("<I", m[at:at + 4])[0]], "image/svg+xml")


def parse(s, i=0):
    """Nós da linguagem de tela do jogo: (id, tipo, propriedades, filhos)."""
    props, out = {}, []
    node = re.compile(r"\s*#?(\w+):(\w+)\s*\{")
    prop = re.compile(r'\s*(?:@"[^"]*";|(\w+):\s*(\{[^}]*\}|\w+ \{[^}]*\}|"[^"]*"|[^;{}]*);?)')
    while True:
        end = re.compile(r"\s*\}").match(s, i)
        if end or not s[i:].strip():
            return props, out, end.end() if end else len(s)
        if m := node.match(s, i):
            p, children, i = parse(s, m.end())
            out.append((m[1], m[2], p, children))
            continue
        m = prop.match(s, i)
        assert m and m.end() > i, s[i:i + 80]
        if m[1]:
            props[m[1]] = m[2].strip('"')
        i = m.end()


def image(src, p, w, h):
    c = p.get("color", "#ffffffff")
    r = {k: float(v) for k, v in re.findall(r"(\w): ([\d.]+)", p.get("rect", "x: 0; y: 0; w: 1; h: 1;"))}
    where = f"{-r['x'] * w / r['w']}px {-r['y'] * h / r['h']}px/{w / r['w']}px {h / r['h']}px no-repeat"
    if c[:7] == "#ffffff":
        return f"background:url({src}) {where};opacity:{int(c[7:], 16) / 255};"
    return f"background:{c};-webkit-mask:url({src}) {where};"


def draw(node, full_w, full_h, path, change):
    id, kind, p, children = node
    path = f"{path}.{id}" if path else id
    p = {**p, **change.get(path, {})}
    if p.get("visible") == "false":
        return ""

    def size(k, full):
        v = p.get(k, "100%")
        return full * float(v[:-1]) / 100 if v.endswith("%") else float(v.replace("px", ""))
    w, h = size("width", full_w), size("height", full_h)
    x, y = (float(p.get(k, "0").replace("px", "")) for k in "xy")
    style, inner = f"left:{x}px;top:{y}px;width:{w}px;height:{h}px;", ""
    if kind == "color":
        if "gradient_top" in p:
            style += f"background:linear-gradient({p['gradient_top']},{p['gradient_bottom']});"
        elif "stroke" in p:
            style += f"box-sizing:border-box;border:{p['stroke']}px solid {p['color']};"
        else:
            style += f"background:{p['color']};"
    elif kind == "image":
        src = p["source"]
        src = icons.get(src.split("/")[-1]) if "/ui/icons/" in src else (MOD / f"{src.split('/', 2)[2]}.png").as_uri()
        style += image(src, p, w, h) if src else ""
    elif kind == "label":
        font = re.search(r"/set/(\w+)", p.get("font", ""))
        align = {"Left": "flex-start", "Right": "flex-end"}.get(p.get("align_x"), "center")
        style += (f"display:flex;align-items:center;justify-content:{align};white-space:pre;color:{p.get('color')};"
                  f"font:{p.get('size', '16')}px/1 F_{font[1] if font else 'barlow'},'Malgun Gothic','Microsoft YaHei';")
        inner = html.escape(p.get("text", ""))
    return f'<div style="{style}">{inner}{change.get(path, {}).get("html", "")}{"".join(draw(c, w, h, path, change) for c in children)}</div>'


def art(champ, w, h, rect):
    return f'<div style="left:0;top:0;width:{w}px;height:{h}px;{image((ART / f"{champ}.png").as_uri(), {"rect": rect}, w, h)}"></div>'


def scene(id, blue, red):
    """A faixa de baixo do draft, com os bans: 1920x314, e os cartões a partir de y=64."""
    look, pixel, local = id.split("+")[0], "8bit" in id, "local" in id
    th, src, sides = themes[look], sources[id], [blue, red]
    colors = [teams[t][0] for t in sides]
    bans = [th["ban_b"], th["ban_r"]]
    if look in TEAM_COLORS:
        # O que `Theme::dyed` faz no mod.
        swap = {}
        for s, k in enumerate("br"):
            old = th[("blue", "red")[s]]
            swap |= {old: colors[s], soft(old): soft(colors[s]), th[f"sep_{k}"]: colors[s] + th[f"sep_{k}"][7:]}
            if look == "lec":
                dark = .2 if light(colors[s]) else 0
                swap |= {th[f"card_{k}0"]: mix(colors[s], "#000000", .4 + dark), th[f"card_{k}1"]: mix(colors[s], "#000000", .5 + dark)}
            else:
                bans[s] = soft(colors[s])
        src = re.sub("(#[0-9a-f]{6})([0-9a-f]{2})", lambda m: swap.get(m[0]) or swap.get(m[1], m[1]) + m[2], src)
        turn = colors[1]
    else:
        turn = th["red"]
    small = "fusion_pixel_12" if pixel else th["font"]
    change = {"dr_board.step": {"text": WORDS[look] if local else "PICK PHASE"}, "dr_board.arrow_red": {"visible": "true"},
              "dr_board.timer": {"visible": "true", "x": "300px", "width": "1320px", "color": turn if th["line"] == "side" else th["line"]},
              "dr_board.clock": {"visible": "true", "text": "24"}, "dr_panel": {"y": "0px"}, "dr_panel.light_red": {"visible": "true"},
              "dr_board.c_red_3.fill": {"visible": "true"}}
    extra = back = ""
    for s, side in enumerate(("blue", "red")):
        tag, roster = ROSTERS[sides[s]]
        change[f"dr_board.tag_{side}"] = {"text": tag, **({"size": "32"} if pixel else {})}
        extra += f'<div style="left:{(830, 1010)[s]}px;top:44px;width:80px;height:80px;background:url({teams[sides[s]][1]}) center/contain no-repeat"></div>'
        for i in range(3):
            extra += f'<div style="left:{(868, 1052)[s] - 26 + 18 * i}px;top:182px;width:16px;height:16px;background:{colors[s] if i < 2 - s else "#4a4c56"}"></div>'
        for i, name in enumerate(roster.split()):
            card, champ = f"dr_board.c_{side}_{i}", PICKS[s][i]
            x = 4 + 58 * i if s == 0 else 1862 - 58 * i
            change |= {card: {"y": "0px"}, f"{card}.top": {"color": "#00000000"}, f"dr_board.slash_{side}_{i}": {"visible": "true", "x": f"{x}px"}}
            back += f'<div style="left:{x}px;top:-60px;width:54px;height:54px;background:{bans[s]}">'
            cut = 330 / 1140
            left = min(1 - cut, max(0, faces[BANS[s][i]] - cut / 2))
            back += art(BANS[s][i], 54, 54, f"x: {left}; y: 0.05; w: {cut}; h: {330 / 696};") + "</div>"
            name = name.upper() if th["upper"] == "1" else name
            if th["icon"] == "side":
                font, px = ("press_start", 16) if pixel else (th["font"], int(th["size"]))
                long = sum(letters[font, c] for c in name) * px
                if long > 180 and not pixel:
                    px = int(px * 180 / long)
                y = 240 - px
                for k, c in enumerate(name):
                    change[f"{card}.letters.l{k}"] = {"text": c, "y": f"{round(y)}px", "height": f"{px}px", "size": str(px)}
                    y -= letters[font, c] * px
            else:
                change[f"{card}.name"] = {"text": name}
            if champ:
                full, high = 410, 410 * 696 / 1140
                left = -max(160 - full, min(0, 80 - faces[champ] * full)) / full
                text = names[champ][list(WORDS).index(look)] if local else champ.replace("_", " ").title()
                change |= {f"{card}.picked": {"visible": "true"}, f"{card}.pos": {"visible": "false"}, f"{card}.champ": {"text": text},
                           f"{card}.art": {"html": art(champ, 160, 250, f"x: {left}; y: 0; w: {160 / full}; h: {min(1, 250 / high)};")}}
    extra += f'<div style="left:805px;top:8px;width:310px;height:30px;text-align:center;font:16px/30px F_{small};color:#e8e8e8">Grand Final</div>'
    extra += f'<div style="left:929px;top:180px;width:62px;height:20px;text-align:center;font:16px/20px F_{small};color:#e8e8e8">Bo5</div>'
    nodes = parse(src)[1]
    nodes.sort(key=lambda n: n[0] != "dr_panel")
    return (f'<div style="width:1920px;height:314px;overflow:hidden"><div style="top:64px;width:1920px;height:250px">{back}'
            + "".join(draw(n, 1920, 250, "", change) for n in nodes) + extra + "</div></div>")


def zoom(inner, x, y, w, h, k, dx=0, dy=0):
    return f'<div style="left:{x}px;top:{y}px;width:{w}px;height:{h}px;overflow:hidden"><div style="left:{-dx * k}px;top:{-dy * k}px;transform-origin:0 0;transform:scale({k})">{inner}</div></div>'


def shoot(inner, out, w, h, scale=1):
    fonts = "".join(f"@font-face{{font-family:F_{f.stem};src:url({f.as_uri()})}}" for f in (MOD / "font").glob("*.ttf"))
    page = (f"<meta charset=utf8><style>{fonts}body{{margin:0;overflow:hidden;background:radial-gradient(circle at 50% 30%,#262a44,#0b0c14 75%);width:{w}px;height:{h}px}}"
            f"div{{position:absolute}}.t{{width:{w}px;text-align:center;color:#fff}}</style>{inner}")
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
        (Path(tmp) / "p.html").write_text(page, encoding="utf8")
        subprocess.run([EDGE, "--headless", "--disable-gpu", "--allow-file-access-from-files", f"--user-data-dir={tmp}\\edge", "--hide-scrollbars",
                        "--virtual-time-budget=4000", f"--window-size={w},{h}", f"--force-device-scale-factor={scale}", f"--screenshot={tmp}\\p.png", (Path(tmp) / "p.html").as_uri()], check=True, capture_output=True)
        # O Workshop limita o tamanho das imagens: JPEG para as grandes.
        kind = "Jpeg" if out.suffix == ".jpg" else "Png"
        subprocess.run(["powershell", "-NoProfile", "-Command", f"Add-Type -A System.Drawing; $i=[Drawing.Image]::FromFile('{tmp}\\p.png'); "
                        f"$e=[Drawing.Imaging.ImageCodecInfo]::GetImageEncoders()|?{{$_.FormatDescription -eq '{kind}'}}; $p=New-Object Drawing.Imaging.EncoderParameters 1; "
                        f"$p.Param[0]=New-Object Drawing.Imaging.EncoderParameter ([Drawing.Imaging.Encoder]::Quality),([long]92); $i.Save('{out}',$e,$p); $i.Dispose()"], check=True)
    assert out.stat().st_size < 1_000_000, f"{out.name} passa do limite de 1 MB do Workshop"
    print(out.name, out.stat().st_size // 1024, "KB")


def title(text, size, y):
    return f'<div class=t style="top:{y}px;font:{size}px/1 F_bebas_neue">{text}</div>'


NOTE = '<div class=t style="top:{}px;font:20px/1 F_barlow;color:#9aa0b8">Montagem com a arte do mod, não é print do jogo · Mock-up made with the mod\'s art · Champion art: Pixel Base Game Illustration (not included)</div>'
LABEL = {"8bit": " · 8-BIT", "local": " · {}"}
LANG = {"lck": "한국어", "lpl": "中文", "cblol": "PORTUGUÊS"}

test = subprocess.run(["cargo", "test", "--quiet", "sources_are", "--", "--nocapture"], cwd=MOD, capture_output=True, text=True, encoding="utf8", check=True).stdout
sources = {}
for part in re.split(r"^@@ ", test, flags=re.M)[1:]:
    id, src = part.split("\n", 1)
    src = re.split(r"^(?:@@@|test )", src, flags=re.M)[0]
    sources[id] = src[:src.rindex("}") + 1]

(ROOT / "previews").mkdir(exist_ok=True)
boards = {id: scene(id, blue, red) for id, blue, red in SCENES}
jobs = []
for id, board in boards.items():
    look, _, option = id.partition("+")
    label = themes[look]["label"] + LABEL.get(option, "").format(LANG.get(look))
    # Em cima, o meio em tamanho dobrado; embaixo, a faixa inteira.
    jobs.append((title(f"ESPORTS DRAFT · {label}", 60, 22) + zoom(board, 0, 108, 1920, 512, 2, 480, 58) + zoom(board, 0, 676, 1920, 314, 1) + NOTE.format(1034),
          ROOT / f"previews/{id.replace('+local', '').replace('+', '_')}.jpg", 1920, 1080))
five = [i for i, *_ in SCENES if i.split("+")[0] != "lpl" and "8bit" not in i]
jobs.append(("".join(zoom(boards[i], 0, 168 + 171 * k, 1024, 167, 1024 / 1920) for k, i in enumerate(five)) + title("ESPORTS DRAFT", 100, 22)
      + '<div class=t style="top:120px;font:32px/1 F_barlow_condensed;color:#8ff0dc">Teamfight Manager 2</div>', MOD / "preview.png", 1024, 1024, .75))
with ThreadPoolExecutor(4) as pool:
    list(pool.map(lambda job: shoot(*job), jobs))

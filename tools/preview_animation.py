"""Prévia da escolha no cartão e do placar da série em HTML, para ver o ritmo sem abrir o jogo: referencias/previas/animacao.html (fora do git, tem artes de terceiros).

Os tempos vêm do board.rs. As contas (widths, art_rect, animate_reveal, animate_lock, animate_turn, sets_source; no theme.rs, dyed, soft e flow) são cópias em JavaScript: mudou lá, mudar aqui.
A animação é a dos visuais de nome em pé; LCK, LPL e os deitados têm outra. Não mostra travada: isso só no jogo."""
import base64, json, os, pathlib, re, subprocess, tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
MOD = ROOT / "mod/tfm2_esports_draft"
ART = pathlib.Path(r"C:\Program Files (x86)\Steam\steamapps\workshop\content\3009300\3833392540\BanPickIllust")
# Logos lidas do save pelo mod: as duas primeiras são Gen.G e T1 no do autor.
TEAMS = pathlib.Path(os.environ["APPDATA"]) / "TFM2EsportsDraft"
CHAMPS = ["archer", "demon", "ninja", "ice_mage", "gunner"]
board = (MOD / "src/board.rs").read_text(encoding="utf-8")


def const(name):
    return float(re.search(rf"const {name}: f32 = ([\d.]+);", board)[1])


def uri(path, mime="image/png"):
    raw = path if isinstance(path, bytes) else path.read_bytes()
    return f"data:{mime};base64," + base64.b64encode(raw).decode()


def ui(name):
    return uri(MOD / f"ui/{name}.png")


def old(name):
    """A imagem como era na v0.14.1."""
    return uri(subprocess.run(["git", "show", f"93c6e3b:mod/tfm2_esports_draft/ui/{name}.png"], cwd=ROOT, check=True, capture_output=True).stdout)


def white(number):
    """A logo branca, feita pelo próprio seletor (`Sample.Whiten`)."""
    out = pathlib.Path(tempfile.gettempdir()) / f"draft_white_{number}.png"
    code = f"""$a = [Reflection.Assembly]::LoadFrom('{MOD / "TFM2DraftPicker.exe"}'); $any = [Reflection.BindingFlags]'Static,Public,NonPublic'
$logo = ($a.GetTypes() | ? Name -eq TeamColors).GetMethod('ReadLogo', $any).Invoke($null, @('{number}', 80))
($a.GetTypes() | ? Name -eq Sample).GetMethod('Whiten', $any).Invoke($null, @($logo)).Save('{out}')"""
    subprocess.run(["powershell", "-NoProfile", "-Command", "$ErrorActionPreference = 'Stop'; " + code], check=True)
    return uri(out)


rows = [l.split("\t") for l in (MOD / "src/themes.tsv").read_text(encoding="utf-8").splitlines() if l]
themes = {r[0]: dict(zip(rows[0], r)) for r in rows[1:]}
vertical = [i for i in ("cblol", "lec", "lcs", "lcp", "msi", "worlds") if i in themes]
faces = re.search(r'const FACES: &str = "(.*?)"', (MOD / "src/art.rs").read_text(encoding="utf-8"), re.S)[1].split()
faces = dict(zip(faces[::2], faces[1::2]))
data = {
    "now": {n: const(n) for n in ("REVEAL", "GROW_TIME", "NUMBERS", "FADE", "STAGGER", "SLIDE", "LAND", "LOCK")},
    "end": float(re.search(r"REVEAL_END: \[f32; 2\] = \[[\d.]+, ([\d.]+)\]", board)[1]),
    "themes": {i: themes[i] for i in vertical},
    "flat": {i: themes[i] for i in ("lck", "lpl")},
    "tex": {"msi": ui("cracks"), "lcp": ui("dust"), "lck": ui("nebula")},
    "old_tex": {"msi": old("cracks"), "lcp": old("dust")},
    "light": {i: [ui(f"{n}_{s}") for s in ("blue", "red")] for i, n in (("cblol", "glow_edge"), ("lcs", "glow_edge"), ("lec", "glow_corner"))},
    "vignette": ui("vignette"),
    "lec": [{"fog": ui(f"fog_{s}"), "smoke": ui(f"smoke_{s}"), "fade": ui(f"fade_{s}")} for s in ("blue", "red")],
    "sides": [themes["broadcast"]["blue"], themes["broadcast"]["red"]],
    "teams": [{"tag": t, "color": c, "logo": uri(TEAMS / f"teams/{n}.png"), "white": white(n)} for t, (_, c, n) in zip(("GEN", "T1"), (l.split("\t") for l in (TEAMS / "teams.tsv").read_text(encoding="utf-8").splitlines()[:2]))],
    "logos": {i: uri(MOD / f"ui/logo_{i}.png") for i in vertical + ["lck", "lpl"]},
    "champs": [{"name": c.replace("_", " ").title(), "face": int(faces[c]) / 100, "src": uri(ART / f"{c}.png")} for c in CHAMPS],
    "shade": [uri(MOD / f"ui/shade_{s}.png") for s in ("blue", "red")],
}
fonts = "".join(f"@font-face{{font-family:{f};src:url({uri(MOD / f'font/{f}.ttf', 'font/ttf')})}}" for f in sorted({themes[i][k] for i in vertical + ["lck", "lpl"] for k in ("font", "title")}))
html = (ROOT / "tools/preview_animation.html").read_text(encoding="utf-8").replace("/*FONTS*/", fonts).replace("/*DATA*/null", json.dumps(data))
out = ROOT / "referencias/previas/animacao.html"
out.write_text(html, encoding="utf-8")
print(out, out.stat().st_size // 1024, "KB")

"""Desenha as imagens do mod: o risco dos bans, a textura dos cartões e os fundos do placar. As sem cor própria são brancas:
o mod as pinta. Com nomes na linha de comando, só essas."""
import math
import pathlib
import random
import struct
import sys
import zlib

OUT = pathlib.Path(__file__).parent.parent / "mod/tfm2_esports_draft/ui"


def write(name, w, h, alpha, color=b"\xff\xff\xff"):
    """`alpha(x, y)` = opacidade (0 a 1), ou a opacidade e a cor do ponto."""
    if sys.argv[1:] and name not in sys.argv[1:]:
        return

    def dot(x, y):
        a = alpha(x + 0.5, y + 0.5)
        a, c = a if isinstance(a, tuple) else (a, color)
        return bytes(c) + bytes([round(255 * max(0, min(1, a)))])

    rows = b"".join(b"\0" + b"".join(dot(x, y) for x in range(w)) for y in range(h))
    chunk = lambda kind, data: struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))
    head = struct.pack(">2I5B", w, h, 8, 6, 0, 0, 0)
    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", head) + chunk(b"IDAT", zlib.compress(rows, 9)) + chunk(b"IEND", b"")
    (OUT / f"{name}.png").write_bytes(png)


OUT.mkdir(exist_ok=True)
# Da esquerda, em cima, para a direita, embaixo.
write("slash", 54, 54, lambda x, y: (1.3 - abs(x - y) / 2**0.5) if 14 < x < 40 else 0)
# Listras de 45 graus, uma a cada 10 px.
write("stripes", 160, 250, lambda x, y: 1 - min((x + y) % 10, 10 - (x + y) % 10))

# Fundos do placar, de 320x250, no espírito das transmissões. Desenho nosso.
W, H = 320, 250


def glow(cx, cy, rx, ry):
    """Luz que some aos poucos a partir de um ponto."""
    return lambda x, y: max(0, 1 - math.hypot((x - cx) / rx, (y - cy) / ry)) ** 1.6


# Luz do time da vez: da borda (CBLOL, LCS) ou do canto de baixo (LEC).
for side, x in (("blue", 0), ("red", W)):
    write(f"glow_edge_{side}", W, H, glow(x, 140, 135, 165))
    corner = glow(x, H, 260, 260)
    write(f"glow_corner_{side}", W, H, lambda x, y: 0.6 * corner(x, y))

def smooth(t):
    t = max(0, min(1, t))
    return t * t * (3 - 2 * t)


# Sombra do cartão com o nome em pé: do lado do nome e embaixo. O rosto, no alto e no meio, fica limpo.
for side, flip in (("blue", False), ("red", True)):
    def shade(x, y):
        x = 160 - x if flip else x
        name = 0.85 * (1 - smooth(x / 66)) * smooth((y - 10) / 120)
        base = 0.8 * smooth((y - 130) / 120)
        rim = 0.25 * (1 - smooth(min(x, 160 - x, y) / 22))
        return 1 - (1 - name) * (1 - base) * (1 - rim)
    write(f"shade_{side}", 160, 250, shade, b"\0\0\0")
    # Os cinco cartões, da ponta da tela (0) ao placar (1).
    write(f"fade_{side}", 800, 2, lambda x, y: smooth(((800 - x if flip else x) / 800 - 0.12) / 0.78))

# Luz do cartão da vez (nas de nome em pé): forte nas bordas, com o meio escuro.
write("vignette", 160, 250, lambda x, y: smooth((math.hypot((x - 80) / 88, (y - 130) / 150) - 0.12) / 0.85))

# Ruído suave.
rng = random.Random(7)
grid = [[rng.random() for _ in range(64)] for _ in range(64)]


def noise(x, y):
    i, j, u, v = math.floor(x), math.floor(y), smooth(x % 1), smooth(y % 1)
    at = lambda a, b: grid[(j + b) % 64][(i + a) % 64]
    return (at(0, 0) * (1 - u) + at(1, 0) * u) * (1 - v) + (at(0, 1) * (1 - u) + at(1, 1) * u) * v


def clouds(x, y, w, h):
    """Quatro tamanhos de ruído somados; `w` e `h` = tamanho da maior mancha."""
    return sum(noise(x * k / w + 7 * k, y * k / h + 3 * k) / k for k in (1, 2, 4, 8)) / 1.875


# Poeira fina em três cores e manchas vermelhas embaixo (LCP).
specks = {}
for _ in range(1500):
    x, y, a, c = rng.randrange(W), rng.randrange(H), rng.random() ** 2.2, rng.choice([(222, 190, 120), (214, 96, 52), (150, 146, 140)])
    specks[x, y] = (0.12 + 0.75 * a, c)
    if a > 0.55:  # as mais fortes, com 2 px
        specks[min(x + 1, W - 1), y] = (0.35 * a, c)


def dust(x, y):
    red = 0.4 * smooth((clouds(x, y, 90, 70) - 0.42) / 0.35) * smooth((y - 60) / 150) * (0.45 + 0.55 * smooth((x - 90) / 150))
    grit = 0.10 * grid[int(y) * 7 % 64][(int(x) * 5 + int(y) * 3) % 64]
    return specks.get((int(x), int(y))) or (max(red, grit), (112, 20, 24) if red > grit else (150, 140, 130))


write("dust", W, H, dust)

# Vidro estilhaçado a partir do símbolo do meio (MSI): as divisas retas entre pontos, mais juntos perto dele.
CX, CY = W / 2, 88
seeds = []
for ring, far in enumerate((34, 58, 92, 138, 200)):
    n = (7, 9, 11, 12, 13)[ring]
    for k in range(n):
        turn, r = (k + ring * 0.37 + rng.uniform(-0.34, 0.34)) / n * math.tau, far * rng.uniform(0.82, 1.2)
        seeds.append((CX + r * math.cos(turn) * 1.15, CY + r * math.sin(turn)))
# Cada divisa tem a sua largura; muitas quase não aparecem.
widths = {(a, b): rng.choice((0, 0.5, 0.9, 1.4, 2.2, 3.4)) for b in range(len(seeds)) for a in range(b)}


def cracks(x, y):
    px, py = x + 7 * (noise(x / 11, y / 11) - 0.5), y + 7 * (noise(x / 11 + 20, y / 11 + 9) - 0.5)
    near = sorted(((px - a) ** 2 + (py - b) ** 2, k) for k, (a, b) in enumerate(seeds))[:3]
    best = 0
    for (d1, a), (d2, b) in ((near[0], near[1]), (near[0], near[2])):
        edge = (d2 - d1) / (2 * math.dist(seeds[a], seeds[b]))
        # Engorda e afina ao longo da linha.
        width = widths[min(a, b), max(a, b)] * (0.35 + 1.5 * noise(x / 26 + 5, y / 26 + 31))
        best = max(best, min(1, max(0, width - edge + 0.5)))
    r = math.hypot(x - CX, y - CY)
    light = noise(x / 34 + 40, y / 34 + 12)
    a = best * (0.3 + 0.55 * light) * smooth((r - 26) / 30) * (1 - 0.4 * smooth((y - 188) / 20))
    shine = 0.10 * smooth((clouds(x, y, 80, 80) - 0.5) / 0.3)  # o vermelho que vaza em volta
    return (a, (140 + int(45 * light), 26, 42)) if a > shine else (shine, (120, 16, 28))


write("cracks", W, H, cracks)

# Nuvens do placar roxo (LCK): mais claras no alto e nas pontas, escuras no meio.
write("nebula", W, H, lambda x, y: 0.42 * smooth((clouds(x + 40 * noise(x / 60, y / 60), y, 150, 110) - 0.38) / 0.4) * (0.45 + 0.55 * smooth(math.hypot((x - 160) / 170, (y - 140) / 150))), b"\x48\x22\xb8")


# Os cartões da LEC, atravessados por uma imagem só: água no azul, fogo no laranja. `fog` é a luz e `smoke`, a sombra.
def flow(x, y, w, h, bend):
    """Nuvens torcidas por outras: viram correnteza ou chama."""
    dx, dy = clouds(x + 300, y, 160, 120) - 0.5, clouds(x, y + 500, 160, 120) - 0.5
    return clouds(x + bend * dx, y + bend * dy, w, h)


def ripple(x, y):
    """Fios de luz na água, sobre manchas largas."""
    n = flow(x, y, 210, 120, 260)
    return 0.55 * smooth((n - 0.42) / 0.35) + 0.45 * max(0, 1 - abs(n - 0.5) / 0.016) * smooth((clouds(x + 90, y, 200, 90) - 0.45) / 0.2) * 0.6


write("fog_blue", 800, 250, ripple)
write("smoke_blue", 800, 250, lambda x, y: 0.7 * smooth((0.46 - flow(x + 200, y, 240, 150, 200)) / 0.25))
write("fog_red", 800, 250, lambda x, y: smooth((flow(x, y, 190, 90, 380) - 0.44) / 0.26))
write("smoke_red", 800, 250, lambda x, y: smooth((flow(x + 410, y + 60, 200, 80, 420) - 0.5) / 0.16))

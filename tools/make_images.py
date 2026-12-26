"""Desenha as imagens do mod: o risco dos bans, a textura dos cartões e os fundos do placar. As sem cor própria são brancas:
o mod as pinta."""
import math
import pathlib
import random
import struct
import zlib

OUT = pathlib.Path(__file__).parent.parent / "mod/tfm2_esports_draft/ui"


def write(name, w, h, alpha, color=b"\xff\xff\xff"):
    rows = b"".join(
        b"\0" + b"".join(color + bytes([round(255 * max(0, min(1, alpha(x + 0.5, y + 0.5))))]) for x in range(w))
        for y in range(h)
    )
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

# Poeira (LCP).
rng = random.Random(7)
dust = [(rng.uniform(0, W), rng.uniform(0, H), rng.uniform(0.5, 1.5), rng.uniform(0.15, 0.8)) for _ in range(170)]
haze = glow(250, 215, 170, 120)
write("dust", W, H, lambda x, y: 0.3 * haze(x, y) + sum(a * max(0, 1 - math.hypot(x - i, y - j) / r) for i, j, r, a in dust), b"\xd8\x52\x30")

# Rachaduras saindo do símbolo do meio (MSI): as divisas entre pontos sorteados, em ângulo e distância.
seeds = [(rng.uniform(0, 1), rng.uniform(0, 1), rng.uniform(0.4, 1)) for _ in range(75)]


def crack(x, y):
    dx, dy = x - W / 2, y - 95
    r = math.hypot(dx, dy)
    turn, far = math.atan2(dy, dx) / math.tau % 1, math.log(max(r, 20) / 20) / math.log(12)
    near = sorted((math.hypot(min(abs(turn - t), 1 - abs(turn - t)) * 2.6, far - f), k) for t, f, k in seeds)[:2]
    # A largura muda de pedaço para pedaço; perto do símbolo, some.
    edge = (near[1][0] - near[0][0]) * r * 1.6
    width = 3.4 * near[0][1] * near[1][1]
    # Mais fracas embaixo, onde fica o nome da fase.
    return (0.65 if y < 195 else 0.3) * max(0, 1 - edge / width) ** 0.7 * min(1, max(0, (r - 36) / 40))


write("cracks", W, H, crack, b"\xc0\x22\x2c")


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

# Névoa atravessando os cartões (LEC): ruído suave em três tamanhos, esticado na horizontal.
grid = [[rng.random() for _ in range(64)] for _ in range(64)]


def noise(x, y):
    i, j, u, v = int(x), int(y), smooth(x % 1), smooth(y % 1)
    at = lambda a, b: grid[(j + b) % 64][(i + a) % 64]
    return (at(0, 0) * (1 - u) + at(1, 0) * u) * (1 - v) + (at(0, 1) * (1 - u) + at(1, 1) * u) * v


def fog(x, y):
    bend = 30 * noise(x / 130, y / 90 + 9)
    n = sum(noise(x / (260 / k) + 7 * k, (y + bend) / (130 / k) + 3 * k) / k for k in (1, 2, 4)) / 1.75
    return smooth((n - 0.42) / 0.4)


write("fog", 800, 250, fog)

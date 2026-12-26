"""Extrai do jogo as peças dos bonecos sentados (corpo, cabelos, acessórios) para src/players.txt.

Uso: python tools/extract_players.py ["<caminho do bundle.game_data>"]
Uma linha por peça: nome e os pixels "x,y,cor". As cores 01xxxx e 02xxxx são chaves: ver players.rs.
"""
import json
import mmap
import struct
import sys
import zlib
from pathlib import Path

BUNDLE = r"C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2\bundle.game_data"
OUT = Path(__file__).resolve().parent.parent / "mod/tfm2_esports_draft/src/players.txt"
ASSET = b"asset/base/aseprite_resources/UI_aseprite/players"
CELL = 64
# Quadros da animação sentada (mental_sit). Acessórios só existem no quadro 0.
SIT = (120, 121)


def entry(m, name):
    """Entrada do bundle: ..., u32 tamanho do caminho, caminho, u32 tamanho do conteúdo, conteúdo."""
    at = m.find(struct.pack("<I", len(name)) + name)
    assert at >= 0, f"não achei {name}"
    at += 4 + len(name)
    size = struct.unpack("<I", m[at:at + 4])[0]
    return m[at + 4:at + 4 + size]


def decode_png(data):
    """RGBA de 8 bits sem entrelaçamento, que é o formato desta folha."""
    pos, idat = 8, b""
    while pos < len(data):
        size, kind = struct.unpack(">I4s", data[pos:pos + 8])
        body = data[pos + 8:pos + 8 + size]
        if kind == b"IHDR":
            w, h, depth, color, _, _, lace = struct.unpack(">IIBBBBB", body)
            assert (depth, color, lace) == (8, 6, 0), "formato de PNG inesperado"
        elif kind == b"IDAT":
            idat += body
        pos += size + 12
    raw, stride, prev, rows = zlib.decompress(idat), w * 4, bytearray(w * 4), []
    for y in range(h):
        kind, line = raw[y * (stride + 1)], bytearray(raw[y * (stride + 1) + 1:(y + 1) * (stride + 1)])
        if kind:
            for i in range(stride):
                a = line[i - 4] if i >= 4 else 0
                b, c = prev[i], prev[i - 4] if i >= 4 else 0
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                paeth = a if pa <= pb and pa <= pc else b if pb <= pc else c
                line[i] = (line[i] + (0, a, b, (a + b) // 2, paeth)[kind]) & 255
        rows.append(line)
        prev = line
    return w, h, rows


def main():
    with open(sys.argv[1] if len(sys.argv) > 1 else BUNDLE, "rb") as f, \
            mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ) as m:
        w, h, rows = decode_png(entry(m, ASSET + b"#sheet"))
        tags = json.loads(entry(m, ASSET + b"#data"))["images"]

    def pixels(tag, dx=0, dy=0):
        left, top = round(tags[tag]["x"] * w), round(tags[tag]["y"] * h)
        out = []
        for y in range(CELL):
            for x in range(CELL):
                r, g, b, a = rows[top + y][(left + x) * 4:(left + x) * 4 + 4]
                if a:
                    out.append((x + dx, y + dy, f"{r:02x}{g:02x}{b:02x}"))
        return out

    def head(frame):
        """O pixel vermelho da camada `pointer` marca onde a cabeça está."""
        return next((x, y) for x, y, c in pixels(f"pointer_{frame}") if c == "ff0000")

    base, sit = head(0), head(SIT[0])
    delta = (sit[0] - base[0], sit[1] - base[1])
    print("cabeça:", {f: head(f) for f in (0, *SIT)})
    parts = {f"body{i}": pixels(f"base_key_color_{f}") for i, f in enumerate(SIT)}
    for name, count in (("hair", 13), ("face tattoo", 6), ("glasses", 6), ("necklace", 6)):
        for i in range(1, count + 1):
            parts[f"{name.split()[-1]}{i}"] = pixels(f"{name}{i}_0", *delta)
    print("pixels diferentes entre os quadros:", len(set(parts["body0"]) ^ set(parts["body1"])))
    print("cores do corpo:", sorted({c for _, _, c in parts["body0"]}))
    OUT.write_text("".join(f"{n}\t{' '.join(f'{x},{y},{c}' for x, y, c in p)}\n" for n, p in parts.items()), newline="\n")
    print(OUT.name, OUT.stat().st_size, "bytes")


main()

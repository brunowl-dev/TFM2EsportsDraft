"""Desenha as imagens do mod (brancas, com transparência): o risco dos bans e a textura dos cartões."""
import pathlib
import struct
import zlib

OUT = pathlib.Path(__file__).parent.parent / "mod/tfm2_esports_draft/ui"


def write(name, w, h, alpha):
    rows = b"".join(
        b"\0" + b"".join(b"\xff\xff\xff" + bytes([round(255 * max(0, min(1, alpha(x + 0.5, y + 0.5))))]) for x in range(w))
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

"""Dá a cada campeão um desenho de tamanho único, para o mod reconhecê-los na troca (ver `champ_at` em lib.rs).

Uso: python tools/unique_sizes.py ["<caminho do bundle.game_data>"]   (o install.bat já roda)
A imagem não muda: só a medida do primeiro quadro parado cresce centésimos de pixel, dentro do vão transparente
entre os quadros. Escreve na pasta do mod champions/*.fanim, mod.override_info, src/sizes.tsv (o tamanho de cada um) e
src/names.tsv (os nomes em coreano, chinês e português, para o idioma da liga: ver lang.rs).
"""
import json
import mmap
import re
import shutil
import struct
import sys
from collections import defaultdict
from pathlib import Path

BUNDLE = r"C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2\bundle.game_data"
MOD = Path(__file__).resolve().parent.parent / "mod/tfm2_esports_draft"
ASSET = "asset/base/aseprite_resources/champions/"
ENTRY = re.compile(ASSET.encode() + rb"([a-z0-9_]+)#anim(.{4})(?=\{)", re.S)
# Escala do desenho no cartão e o tamanho em que o jogo o corta.
SCALE, BOX = 3, (137, 184)
STEP = 0.05
TEXTS = re.compile(rb"i18n.{4}asset/base/text/champion(.{4})(?=\{)", re.S)
# Na ordem de LEAGUES, em lang.rs.
LANGS = ["ko", "zh-hans", "pt-BR"]


def size(rect):
    return min(rect["w"] * SCALE, BOX[0]), min(rect["h"] * SCALE, BOX[1])


def overlaps(a, b):
    return a["x"] < b["x"] + b["w"] and b["x"] < a["x"] + a["w"] and a["y"] < b["y"] + b["h"] and b["y"] < a["y"] + a["h"]


def main():
    champs = {}
    with open(sys.argv[1] if len(sys.argv) > 1 else BUNDLE, "rb") as f, \
            mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ) as m:
        for hit in ENTRY.finditer(m):
            length = struct.unpack("<I", hit.group(2))[0]
            champs[hit.group(1).decode()] = json.loads(m[hit.end():hit.end() + length])
        hit = TEXTS.search(m)
        assert hit, "nomes dos campeões: o formato do bundle mudou?"
        texts = json.loads(m[hit.end():hit.end() + struct.unpack("<I", hit.group(1))[0]])
    assert len(champs) > 50, "poucos campeões: o formato do bundle mudou?"

    groups = defaultdict(list)
    for name, doc in sorted(champs.items()):
        groups[size(doc["anims"]["idle"]["frames"][0]["data"])].append(name)

    changed, stuck = {}, []
    for (w, h), names in groups.items():
        # Onde o jogo já corta, crescer não aparece.
        side = "w" if w < BOX[0] else "h" if h < BOX[1] else None
        if side is None:
            stuck += names if len(names) > 1 else []
            continue
        for k, name in enumerate(names[1:], 1):
            doc = champs[name]
            rects = [fr["data"] for anim in doc["anims"].values() for fr in anim["frames"]]
            first = doc["anims"]["idle"]["frames"][0]["data"]
            others = [r for r in rects if any(r[c] != first[c] for c in "xywh")]
            before = [overlaps(first, r) for r in others]
            first[side] = round(first[side] + k * STEP, 2)
            assert [overlaps(first, r) for r in others] == before, f"{name}: invade o quadro vizinho"
            changed[name] = doc

    sizes = [size(doc["anims"]["idle"]["frames"][0]["data"]) for name, doc in champs.items() if name not in stuck]
    assert len(set(sizes)) == len(sizes), "ainda há tamanhos repetidos"

    table = [(name, *size(doc["anims"]["idle"]["frames"][0]["data"])) for name, doc in sorted(champs.items())]
    (MOD / "src/sizes.tsv").write_text("".join(f"{n}\t{w:.4f}\t{h:.4f}\n" for n, w, h in table), encoding="utf-8", newline="\n")

    names = {lang: texts[lang]["description"] for lang in LANGS}
    rows = [(c, *(names[lang].get(c, {}).get("name", "").strip() for lang in LANGS)) for c in sorted(names["ko"])]
    # Sem um dos nomes, vale o do jogo.
    (MOD / "src/names.tsv").write_text("".join("\t".join(r) + "\n" for r in rows if all(r)), encoding="utf-8", newline="\n")

    out = MOD / "champions"
    shutil.rmtree(out, ignore_errors=True)
    out.mkdir()
    for name, doc in changed.items():
        (out / f"{name}#anim.fanim").write_text(json.dumps(doc, separators=(",", ":")), encoding="utf-8")
    override = {f"{ASSET}{n}#anim": {"remapping": f"asset/tfm2_esports_draft/champions/{n}#anim", "type": "override"} for n in changed}
    (MOD / "mod.override_info").write_text(json.dumps(override, indent=2), encoding="utf-8")
    print(f"{len(champs)} campeoes, {len(changed)} ajustados, sem ajuste possivel: {', '.join(stuck)}")


main()

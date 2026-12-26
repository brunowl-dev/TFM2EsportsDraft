"""Gira as letras das fontes para o nome em pé, lido de baixo para cima: o jogo não gira texto.

Cada letra vira uma label; as larguras vão para src/vertical.tsv (fonte, código da letra, largura em milésimos do tamanho).
Só o alfabeto latino: nos outros, o nome fica deitado. Precisa de `pip install fonttools`.
"""
import json
import pathlib

from fontTools import subset
from fontTools.pens.recordingPen import DecomposingRecordingPen
from fontTools.pens.transformPen import TransformPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTFont
from fontTools.ttLib.scaleUpem import scale_upem

MOD = pathlib.Path(__file__).parent.parent / "mod/tfm2_esports_draft"
# Largura da caixa: cabem acentos e descidas.
BOX = 1200
rows = []
for name in ["barlow", "barlow_condensed", "bebas_neue", "encode_expanded", "press_start"]:
    # Da base da letra até a borda esquerda da caixa. A pixelada fica na grade dela (8 pontos por letra), senão borra.
    RISE = 1000 if name == "press_start" else 950
    font = TTFont(MOD / f"font/{name}.ttf")
    scale_upem(font, 1000)
    options = subset.Options(layout_features=[], hinting=False, name_IDs=["*"], notdef_outline=True)
    options.drop_tables += ["GPOS", "GSUB", "GDEF", "DSIG"]
    cutter = subset.Subsetter(options)
    cutter.populate(unicodes=[*range(0x20, 0x7F), *range(0xA0, 0x180)])
    cutter.subset(font)
    shapes, glyphs = font.getGlyphSet(), {}
    for g in font.getGlyphOrder():
        flat, pen = DecomposingRecordingPen(shapes), TTGlyphPen(None)
        shapes[g].draw(flat)
        # (x, y) -> (RISE - y, x): um quarto de volta para a esquerda.
        flat.replay(TransformPen(pen, (0, 1, -1, 0, RISE, 0)))
        glyphs[g] = pen.glyph()
    wide = {code: font["hmtx"][g][0] for code, g in font.getBestCmap().items()}
    for g, shape in glyphs.items():
        font["glyf"][g] = shape
    for g in glyphs:
        shape = font["glyf"][g]
        shape.recalcBounds(font["glyf"])
        font["hmtx"][g] = (BOX, getattr(shape, "xMin", 0))
    # A linha tem a altura do tamanho da letra, com a base embaixo.
    font["hhea"].ascent, font["hhea"].descent, font["hhea"].lineGap = 1000, 0, 0
    os2 = font["OS/2"]
    os2.sTypoAscender, os2.sTypoDescender, os2.sTypoLineGap, os2.usWinAscent, os2.usWinDescent = 1000, 0, 0, 1000, 0
    out = f"{name}_vertical"
    for record in font["name"].names:
        if record.nameID in (1, 3, 4, 6, 16):
            record.string = out.replace("_", "" if record.nameID == 6 else " ").title()
    font.save(MOD / f"font/{out}.ttf")
    text = (MOD / f"font/set/{name}.font_set").read_text(encoding="utf8").replace(f"/font/{name}\"", f"/font/{out}\"")
    json.loads(text)
    (MOD / f"font/set/{out}.font_set").write_text(text, encoding="utf8", newline="\n")
    rows += [f"{name}\t{code}\t{w}" for code, w in sorted(wide.items())]
(MOD / "src/vertical.tsv").write_text("\n".join(rows) + "\n", encoding="utf8", newline="\n")
print(len(rows), "letras")

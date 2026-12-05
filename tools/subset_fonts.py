r"""Cuts the fonts the program carries down to what it draws.

The full files live in `assets/fonts/full/` (they are not compiled into the
program); the cut ones are written to `assets/fonts/`, where
`imperifex-platform` includes them. Run it again after adding an icon:

    python tools/subset_fonts.py

It needs fontTools (`pip install fonttools`). Tests in `imperifex-platform`
check that every icon has its glyph and the grid's font keeps its ranges.

Saira Condensed is not cut: its licence reserves the name for the unchanged
font, and its four files are small.
"""

import re
import sys
from pathlib import Path

from fontTools import subset
from fontTools.ttLib import TTFont

ROOT = Path(__file__).resolve().parent.parent
FONTS = ROOT / "assets" / "fonts"
ICONS = ROOT / "crates" / "imperifex-domain" / "src" / "draw.rs"

# What the grid needs of Iosevka; the rest comes from the system's fonts.
GRID = [
    (0x0020, 0x024F),  # Latin, with its supplements and extensions A and B
    (0x0250, 0x036F),  # IPA, modifiers and combining marks
    (0x0370, 0x03FF),  # Greek
    (0x0400, 0x052F),  # Cyrillic
    (0x1E00, 0x1EFF),  # Latin extended additional
    (0x2000, 0x206F),  # punctuation
    (0x2070, 0x20CF),  # superscripts, subscripts, currencies
    (0x2100, 0x214F),  # letterlike symbols
    (0x2150, 0x218F),  # number forms
    (0x2190, 0x21FF),  # arrows
    (0x2200, 0x22FF),  # mathematical operators
    (0x2300, 0x23FF),  # technical symbols
    (0x2500, 0x259F),  # box drawing and blocks
    (0x25A0, 0x27BF),  # shapes, symbols and dingbats
    (0x27F0, 0x27FF),  # long arrows
    (0x2800, 0x28FF),  # braille
    (0x2900, 0x297F),  # more arrows
    (0xE0A0, 0xE0D4),  # Powerline
    (0xFFFD, 0xFFFD),
]


def cut(name: str, unicodes: set[int], layout: bool) -> None:
    options = subset.Options()
    options.hinting = True
    options.glyph_names = False
    options.notdef_outline = True
    options.name_IDs = ["*"]
    options.layout_features = []
    font = TTFont(str(FONTS / "full" / name))
    # The grid draws a glyph for each character, so ligatures and the like are
    # never asked for.
    if not layout:
        for table in ("GSUB", "GPOS", "GDEF"):
            if table in font:
                del font[table]
    subsetter = subset.Subsetter(options)
    subsetter.populate(unicodes=sorted(unicodes))
    subsetter.subset(font)
    target = FONTS / name
    subset.save_font(font, str(target), options)
    font.close()
    print(f"{name}: {target.stat().st_size} bytes")


def icon_codepoints() -> set[int]:
    r"""The code points of the icons written as `'\u{eXXX}'`."""
    text = ICONS.read_text(encoding="utf-8")
    return {int(found, 16) for found in re.findall(r"'\x5cu\{(e[0-9a-f]{3})\}'", text)}


def main() -> int:
    icons = icon_codepoints()
    if not icons:
        print("no icon found in the sources", file=sys.stderr)
        return 1
    grid = {code for first, last in GRID for code in range(first, last + 1)}
    for name in ("IosevkaCharonMono-Regular.ttf", "IosevkaCharonMono-Bold.ttf"):
        cut(name, grid, False)
    cut("lucide.ttf", icons, False)
    return 0


if __name__ == "__main__":
    sys.exit(main())

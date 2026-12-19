#!/usr/bin/env python3
"""Build the Bangla font used by the settings window.

Why not NotoSansBengali-Regular.ttf (3.011) directly? Noto Sans Bengali 3.x
builds its half forms, phalas and conjuncts with *contextual* GSUB lookups.
HarfRust 0.3, the shaper inside iced 0.14 (cosmic-text 0.15), shapes those
wrongly: অভ্র, প্রোগ্রাম, স্বাগতম, অঙ্ক, কষ্ট ... come out with a visible hasanta and
misplaced vowel signs (about 1 word in 10 of the Avro dictionary).

Noto Sans Bengali 2.002 is the same design and metrics and covers every
character of 3.011, but uses plain ligature lookups, which HarfRust 0.3
shapes exactly like HarfBuzz (checked glyph by glyph on all 159,577 words of
avro-core's dictionary).

This script downloads 2.002 from the Noto archive and renames the family to
"Noto Sans Bengali Avro", so it can never be mixed up with a newer Noto Sans
Bengali installed on the computer. Needs fontTools.

    python3 make-ui-bengali-font.py

License: SIL Open Font License 1.1 (see OFL.txt; Noto has no Reserved Font
Name, so a renamed copy is allowed).
"""

import io
import os
import sys
import urllib.request

from fontTools.ttLib import TTFont

SOURCE = "https://raw.githubusercontent.com/googlefonts/noto-fonts/main/unhinted/ttf/NotoSansBengali/NotoSansBengali-{style}.ttf"
EXPECTED_VERSION = "Version 2.002"
OLD_FAMILY = "Noto Sans Bengali"
NEW_FAMILY = "Noto Sans Bengali Avro"


def main():
    here = os.path.dirname(os.path.abspath(__file__))
    for style in ("Regular", "Bold"):
        url = SOURCE.format(style=style)
        with urllib.request.urlopen(url, timeout=60) as response:
            font = TTFont(io.BytesIO(response.read()))
        version = font["name"].getDebugName(5)
        if version != EXPECTED_VERSION:
            sys.exit(f"{url}: expected {EXPECTED_VERSION}, got {version}")
        old_ps = OLD_FAMILY.replace(" ", "")
        new_ps = NEW_FAMILY.replace(" ", "")
        for name in font["name"].names:
            if name.nameID in (1, 3, 4, 6, 16, 18, 21):
                name.string = name.toUnicode().replace(OLD_FAMILY, NEW_FAMILY).replace(old_ps, new_ps)
        out = os.path.join(here, f"NotoSansBengaliAvro-{style}.ttf")
        font.save(out)
        print(f"wrote {out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())

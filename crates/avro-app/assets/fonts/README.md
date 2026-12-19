# Fonts of the settings window

All fonts here are licensed under the SIL Open Font License 1.1 (`OFL.txt`).

| File | Used for | Source |
| --- | --- | --- |
| `NotoSans-Regular.ttf`, `NotoSans-Bold.ttf` | English text | Noto Sans (Latin subset) |
| `NotoSansBengaliAvro-Regular.ttf`, `NotoSansBengaliAvro-Bold.ttf` | Bangla text | Noto Sans Bengali **2.002** (Copyright 2017-2022 Google Inc.), family renamed to "Noto Sans Bengali Avro" by `make-ui-bengali-font.py` |
| `NotoSansBengali-Regular.ttf`, `NotoSansBengali-Bold.ttf` | not used by the settings window | Noto Sans Bengali 3.011 |

## Why Noto Sans Bengali 2.002 and not 3.011

The window is drawn with iced 0.14, whose text engine (cosmic-text 0.15)
shapes text with HarfRust 0.3. Noto Sans Bengali 3.x builds half forms,
phalas and conjuncts with contextual OpenType lookups, and HarfRust 0.3 gets
those wrong: অভ্র, প্রোগ্রাম, স্বাগতম, অঙ্ক, কষ্ট come out with a visible hasanta
(্) and misplaced vowel signs. About one word in ten of the Avro dictionary is
affected.

Version 2.002 has the same design, the same metrics and every character of
3.011, but uses plain ligature lookups. Shaped with HarfRust 0.3 it gives
exactly the same glyphs and positions as HarfBuzz for all 159,577 words of
`avro-core/data/dictionary.txt` (Regular and Bold). The family is renamed so a
newer Noto Sans Bengali installed on the computer can never be picked instead.

When iced moves to a newer cosmic-text/HarfRust, re-check 3.x with the same
comparison (`hb-shape --text-file` against the shaper) before switching back.

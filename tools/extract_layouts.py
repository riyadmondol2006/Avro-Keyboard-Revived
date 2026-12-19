#!/usr/bin/env python3
"""Convert the Avro Keyboard 5 ``.avrolayout`` files into the compact data the
Rust engine embeds.

For every built-in layout this writes

* ``crates/avro-core/data/layouts/<id>.json`` -- metadata plus the non-empty
  key mappings (``Key_A_Normal``, ``Key_OEM1_Shift``, ``Num0`` ...), with the
  values decoded exactly like ``KeyboardLayoutLoader.LoadLayout`` does
  (CDATA text, then HTML entity decoding).
* ``assets/layout-images/<id>-normal.png`` and ``<id>-altgr.png`` -- the
  ``ImageNormalShift`` / ``ImageAltGrShift`` pictures (base64 BMP) converted
  to optimised PNGs with ImageMagick (``magick``).

Run from anywhere with ``python3 -I tools/extract_layouts.py``. The layout
files are only read as data (no code is loaded from their directory).
"""

import argparse
import base64
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile

# Built-in layouts: source file name -> stable id used by the Rust engine.
LAYOUTS = [
    ("Probhat.avrolayout", "probhat"),
    ("National (Jatiya).avrolayout", "national-jatiya"),
    ("Bornona.avrolayout", "bornona"),
    ("Munir_Optima__uni_.avrolayout", "munir-optima"),
    ("Avro Easy.avrolayout", "avro-easy"),
]

IMAGES = [("ImageNormalShift", "normal"), ("ImageAltGrShift", "altgr")]

# Invisible characters are written as \u escapes so the JSON stays reviewable.
INVISIBLE = {
    "\u200c": "\\u200c",  # ZWNJ
    "\u200d": "\\u200d",  # ZWJ
    "\u00a0": "\\u00a0",  # no-break space
}

_ENTITY = re.compile(r"&(#[0-9]+|#[xX][0-9a-fA-F]+|amp|lt|gt|quot|apos);")
_NAMED = {"amp": "&", "lt": "<", "gt": ">", "quot": '"', "apos": "'"}


def html_decode(text):
    """Same entities as Delphi's ``TNetEncoding.HTML.Decode``."""

    def repl(m):
        e = m.group(1)
        if e in _NAMED:
            return _NAMED[e]
        if e[1:2] in ("x", "X"):
            return chr(int(e[2:], 16))
        return chr(int(e[1:]))

    return _ENTITY.sub(repl, text)


class _Element:
    __slots__ = ("name", "children", "cdata", "text", "has_cdata")

    def __init__(self, name):
        self.name = name
        self.children = []
        self.cdata = []
        self.text = []
        self.has_cdata = False

    def value(self):
        """Content as the Delphi DOM sees it: whitespace-only text nodes are
        dropped, so an element holds either a CDATA section (the first one,
        taken verbatim) or plain text."""
        if self.has_cdata:
            return "".join(self.cdata[0])
        return "".join(self.text).strip()

    def find(self, name):
        for c in self.children:
            if c.name == name:
                return c
        return None


def parse_xml(path):
    """Tiny DOM built with expat so CDATA sections are kept exactly (ElementTree
    merges them with the surrounding indentation)."""
    import xml.parsers.expat

    stack = []
    root = []
    in_cdata = [False]
    parser = xml.parsers.expat.ParserCreate("UTF-8")

    def start(name, _attrs):
        el = _Element(name)
        if stack:
            stack[-1].children.append(el)
        else:
            root.append(el)
        stack.append(el)

    def end(_name):
        stack.pop()

    def chars(data):
        if not stack:
            return
        if in_cdata[0]:
            stack[-1].cdata[-1].append(data)
        else:
            stack[-1].text.append(data)

    def cdata_start():
        in_cdata[0] = True
        if stack:
            stack[-1].has_cdata = True
            stack[-1].cdata.append([])

    def cdata_end():
        in_cdata[0] = False

    parser.StartElementHandler = start
    parser.EndElementHandler = end
    parser.CharacterDataHandler = chars
    parser.StartCdataSectionHandler = cdata_start
    parser.EndCdataSectionHandler = cdata_end
    parser.buffer_text = True
    with open(path, "rb") as f:
        parser.ParseFile(f)
    return root[0]


def repo_root():
    return os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def convert_layout(path, layout_id):
    root = parse_xml(path)
    version_el = root.find("AvroKeyboardVersion")
    version = version_el.value() if version_el else ""
    if version != "5":
        raise SystemExit(f"{path}: not an Avro Keyboard 5 layout (version {version!r})")

    def meta(tag):
        el = root.find(tag)
        # Cosmetic only: trailing spaces in names/comments are dropped.
        return html_decode(el.value()).strip() if el else ""

    keydata = root.find("KeyData")
    if keydata is None:
        raise SystemExit(f"{path}: no <KeyData>")
    keys = {}
    for child in keydata.children:
        # Same as LoadLayout: CDATA text, then TNetEncoding.HTML.Decode.
        value = html_decode(child.value())
        if value:
            keys[child.name] = value

    data = {
        "id": layout_id,
        "name": meta("LayoutName"),
        "version": meta("LayoutVersion"),
        "developer": meta("DeveloperName"),
        "comment": meta("DeveloperComment"),
        "keys": keys,
    }
    images = {}
    for tag, suffix in IMAGES:
        el = root.find(tag)
        b64 = "".join(el.value().split()) if el else ""
        if b64:
            images[suffix] = base64.b64decode(b64)
    return data, images


def to_json(data):
    text = json.dumps(data, ensure_ascii=False, indent=1)
    for ch, esc in INVISIBLE.items():
        text = text.replace(ch, esc)
    return text + "\n"


def write_png(bmp, out_path, magick):
    with tempfile.TemporaryDirectory() as tmp:
        src = os.path.join(tmp, "in.bmp")
        with open(src, "wb") as f:
            f.write(bmp)
        subprocess.run(
            [
                magick,
                src,
                "-strip",
                # Lossless; these settings gave the smallest files for the
                # anti-aliased keyboard pictures.
                "-define", "png:compression-level=9",
                "-define", "png:compression-filter=5",
                "-define", "png:compression-strategy=0",
                "-define", "png:exclude-chunk=all",
                out_path,
            ],
            check=True,
        )


def main():
    root = repo_root()
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--layouts", default=os.path.join(root, "assets", "keyboard-layouts"))
    ap.add_argument("--json-out", default=os.path.join(root, "crates", "avro-core", "data", "layouts"))
    ap.add_argument("--image-out", default=os.path.join(root, "assets", "layout-images"))
    ap.add_argument("--no-images", action="store_true", help="only write the JSON files")
    args = ap.parse_args()

    magick = None if args.no_images else shutil.which("magick")
    if not args.no_images and magick is None:
        raise SystemExit("ImageMagick `magick` not found (use --no-images to skip pictures)")

    os.makedirs(args.json_out, exist_ok=True)
    if not args.no_images:
        os.makedirs(args.image_out, exist_ok=True)

    for file_name, layout_id in LAYOUTS:
        path = os.path.join(args.layouts, file_name)
        data, images = convert_layout(path, layout_id)
        json_path = os.path.join(args.json_out, layout_id + ".json")
        with open(json_path, "w", encoding="utf-8", newline="\n") as f:
            f.write(to_json(data))
        print(f"{json_path}: {len(data['keys'])} keys")
        if args.no_images:
            continue
        for suffix, bmp in images.items():
            png = os.path.join(args.image_out, f"{layout_id}-{suffix}.png")
            write_png(bmp, png, magick)
            print(f"{png}: {len(bmp)} -> {os.path.getsize(png)} bytes")
    return 0


if __name__ == "__main__":
    sys.exit(main())

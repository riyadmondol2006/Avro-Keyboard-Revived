#!/usr/bin/env python3
"""Generate the Avro Keyboard Revived logo (SVG) with the Bangla letter
converted to outlines, so it renders identically everywhere.

Requires fontTools and Noto Sans Bengali / Noto Sans (SIL OFL 1.1).
Usage: python3 tools/make_logo.py <NotoSansBengali.ttf> <NotoSans.ttf> <outdir>
"""
import sys
from pathlib import Path
from fontTools.ttLib import TTFont
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.boundsPen import BoundsPen
from fontTools.pens.transformPen import TransformPen


def load(path, weight):
    f = TTFont(path)
    if 'fvar' in f:
        from fontTools.varLib import instancer
        f = instancer.instantiateVariableFont(f, {'wght': weight})
    return f


def glyph_path(font, text, target_h, cx, cy, align='center', x=None):
    gs = font.getGlyphSet()
    cmap = font.getBestCmap()
    names = [cmap[ord(ch)] for ch in text]
    # measure
    adv = 0
    xmin = ymin = 1e9
    xmax = ymax = -1e9
    for n in names:
        bp = BoundsPen(gs)
        gs[n].draw(bp)
        if bp.bounds:
            a, b, c, d = bp.bounds
            xmin = min(xmin, adv + a); xmax = max(xmax, adv + c)
            ymin = min(ymin, b); ymax = max(ymax, d)
        adv += gs[n].width
    return names, gs, (xmin, ymin, xmax, ymax)


def outline(font, text, height=None, scale=None, cx=0, cy=0, anchor='center', left=0, baseline=0):
    names, gs, (xmin, ymin, xmax, ymax) = glyph_path(font, text, 0, 0, 0)
    if scale is None:
        scale = height / (ymax - ymin)
    if anchor == 'center':
        tx = cx - (xmin + xmax) / 2 * scale
        ty = cy + (ymin + ymax) / 2 * scale
    else:  # left/baseline
        tx, ty = left, baseline
    pen = SVGPathPen(gs)
    adv = 0
    for n in names:
        tp = TransformPen(pen, (scale, 0, 0, -scale, tx + adv * scale, ty))
        gs[n].draw(tp)
        adv += gs[n].width
    return pen.getCommands(), adv * scale


def main():
    bn = load(sys.argv[1], 700)
    lat = load(sys.argv[2], 700)
    lat_reg = load(sys.argv[2], 500)
    out = Path(sys.argv[3])
    out.mkdir(parents=True, exist_ok=True)

    import math
    letter, _ = outline(bn, 'অ', height=430, cx=512, cy=530)
    cx, cy, R = 512, 520, 404
    a0, a1 = math.radians(-80), math.radians(158)
    sx, sy = cx + R * math.cos(a0), cy + R * math.sin(a0)
    ex, ey = cx + R * math.cos(a1), cy + R * math.sin(a1)
    tx, ty = -math.sin(a1), math.cos(a1)          # tangent (direction of travel)
    nx, ny = -ty, tx                               # normal
    tip = (ex + 70 * tx, ey + 70 * ty)
    b1 = (ex - 6 * tx + 52 * nx, ey - 6 * ty + 52 * ny)
    b2 = (ex - 6 * tx - 52 * nx, ey - 6 * ty - 52 * ny)
    arc = f"M {sx:.1f} {sy:.1f} A {R} {R} 0 1 1 {ex:.1f} {ey:.1f}"
    head = f"M {tip[0]:.1f} {tip[1]:.1f} L {b1[0]:.1f} {b1[1]:.1f} L {b2[0]:.1f} {b2[1]:.1f} Z"
    icon_body = f'''
  <defs>
    <linearGradient id="bg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#12936A"/>
      <stop offset="1" stop-color="#05573E"/>
    </linearGradient>
    <radialGradient id="sun" cx="0.38" cy="0.32" r="0.75">
      <stop offset="0" stop-color="#FF7A5C"/>
      <stop offset="1" stop-color="#E4233A"/>
    </radialGradient>
    <filter id="shadow" x="-20%" y="-20%" width="140%" height="140%">
      <feDropShadow dx="0" dy="10" stdDeviation="14" flood-color="#00291D" flood-opacity="0.45"/>
    </filter>
  </defs>
  <rect x="0" y="0" width="1024" height="1024" rx="232" fill="url(#bg)"/>
  <circle cx="512" cy="520" r="292" fill="url(#sun)"/>
  <path d="{arc}" fill="none" stroke="#FFFFFF" stroke-opacity="0.9" stroke-width="30" stroke-linecap="round"/>
  <path d="{head}" fill="#FFFFFF" fill-opacity="0.9" stroke="#FFFFFF" stroke-opacity="0.9" stroke-width="12" stroke-linejoin="round"/>
  <path d="{letter}" fill="#FFFFFF" filter="url(#shadow)"/>'''
    (out / 'avro-keyboard-revived.svg').write_text(
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">{icon_body}\n</svg>\n',
        encoding='utf-8')

    # Simplified icon for tiny sizes (16-32 px): no arc, bigger letter.
    big_letter, _ = outline(bn, 'অ', height=560, cx=512, cy=530)
    defs = icon_body[:icon_body.index('</defs>') + len('</defs>')]
    small = f'''{defs}
  <rect x="0" y="0" width="1024" height="1024" rx="200" fill="url(#bg)"/>
  <circle cx="512" cy="520" r="360" fill="url(#sun)"/>
  <path d="{big_letter}" fill="#FFFFFF"/>'''
    (out / 'avro-keyboard-revived-small.svg').write_text(
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">{small}\n</svg>\n',
        encoding='utf-8')
    # Mode icons (input indicator / tray): green = Bangla, grey = English.
    mode_bn, _ = outline(bn, 'অ', height=640, cx=512, cy=530)
    mode_en, _ = outline(lat, 'A', height=620, cx=512, cy=512)
    for name, fill, path in [('mode-bangla', '#0B7A55', mode_bn), ('mode-english', '#4A5560', mode_en)]:
        (out / f'{name}.svg').write_text(
            f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">'
            f'<rect width="1024" height="1024" rx="180" fill="{fill}"/><path d="{path}" fill="#FFFFFF"/></svg>\n',
            encoding='utf-8')

    # Flat, single colour mark for tray / menu bar (template image).
    mark, _ = outline(bn, 'অ', height=740, cx=512, cy=530)
    (out / 'symbolic.svg').write_text(
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024"><path d="{mark}" fill="#000000"/></svg>\n',
        encoding='utf-8')
    eng, _ = outline(lat, 'A', height=700, cx=512, cy=512)
    (out / 'symbolic-english.svg').write_text(
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024"><path d="{eng}" fill="#000000"/></svg>\n',
        encoding='utf-8')

    # Banner for the README: icon + wordmark.
    title, w1 = outline(lat, 'Avro Keyboard', scale=0.16, anchor='left', left=0, baseline=0)
    sub, w2 = outline(lat_reg, 'Revived', scale=0.16, anchor='left', left=0, baseline=0)
    tag, w3 = outline(lat_reg, 'Bangla typing for everyone', scale=0.07, anchor='left', left=0, baseline=0)
    W = 1024 + 60 + max(w1, w2) + 40
    banner = f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W:.0f} 1024" width="{W/4:.0f}" height="256">
  <g>{icon_body}</g>
  <g transform="translate(1084, 470)"><path d="{title}" fill="#0B6B4C"/></g>
  <g transform="translate(1084, 700)"><path d="{sub}" fill="#E4233A"/></g>
  <g transform="translate(1090, 860)"><path d="{tag}" fill="#5B6B66"/></g>
</svg>
'''
    (out / 'banner.svg').write_text(banner, encoding='utf-8')
    print('written to', out)


if __name__ == '__main__':
    main()

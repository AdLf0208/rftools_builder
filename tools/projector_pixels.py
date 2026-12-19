#!/usr/bin/env python3
"""Compare a projector formula frame with grayscale off against the same
frame with it on (same camera spot, same loaded plain card).

The jar's palette-0 planes are COL_DEFAULT (0.5, 0.3, 0.5) purple; with the
projector's grayscale toggle on they draw at the luminance
0.21R + 0.72G + 0.07B = 0.356 on every channel. This counter takes the
bounding box of the purple pixels in the OFF frame and, inside that box in
the ON frame, counts how many purple pixels survive and how many neutral
grey pixels replaced them. It also counts how many pixels in the box
changed at all between the frames (any channel by more than 24), which is
the redraw measure for the render-models leg (purple planes replaced by
translucent support-block models over the same silhouette). Stdlib only
(reuses hilight_pixels.read_png).
"""
from __future__ import annotations

import json
import sys

from hilight_pixels import read_png


def purple(r: int, g: int, b: int) -> bool:
    return r > 70 and b > 70 and r > g + 25 and b > g + 25 and abs(r - b) < 45


def grey(r: int, g: int, b: int) -> bool:
    if max(r, g, b) - min(r, g, b) > 14:
        return False
    return 35 <= (r + g + b) // 3 <= 210


def scan(path: str):
    width, height, pix = read_png(path)
    channels = 3 if len(pix) == width * height * 3 else 4
    purple_px = []
    for y in range(height):
        row = y * width * channels
        for x in range(width):
            i = row + x * channels
            if channels == 4 and pix[i + 3] < 64:
                continue
            if purple(pix[i], pix[i + 1], pix[i + 2]):
                purple_px.append((x, y))
    return width, height, pix, channels, purple_px


def count_in_box(width, pix, channels, box):
    x0, y0, x1, y1 = box
    purple_n = grey_n = 0
    for y in range(y0, y1 + 1):
        row = y * width * channels
        for x in range(x0, x1 + 1):
            i = row + x * channels
            if channels == 4 and pix[i + 3] < 64:
                continue
            r, g, b = pix[i], pix[i + 1], pix[i + 2]
            if purple(r, g, b):
                purple_n += 1
            elif grey(r, g, b):
                grey_n += 1
    return purple_n, grey_n


def count_changed(width, pix, channels, pix2, ch2, box):
    x0, y0, x1, y1 = box
    changed = 0
    for y in range(y0, y1 + 1):
        row = y * width * channels
        row2 = y * width * ch2
        for x in range(x0, x1 + 1):
            i = row + x * channels
            j = row2 + x * ch2
            if channels == 4 and pix[i + 3] < 64:
                continue
            if ch2 == 4 and pix2[j + 3] < 64:
                continue
            if (
                abs(pix[i] - pix2[j]) > 24
                or abs(pix[i + 1] - pix2[j + 1]) > 24
                or abs(pix[i + 2] - pix2[j + 2]) > 24
            ):
                changed += 1
    return changed


def compare(off_path: str, on_path: str) -> dict:
    width, height, pix, ch, purple_off_px = scan(off_path)
    if not purple_off_px:
        return {
            "width": width,
            "height": height,
            "purple_off": 0,
            "purple_on_in_bbox": 0,
            "grey_on_in_bbox": 0,
            "changed_in_bbox": 0,
            "bbox": [],
        }
    box = [
        min(p[0] for p in purple_off_px),
        min(p[1] for p in purple_off_px),
        max(p[0] for p in purple_off_px),
        max(p[1] for p in purple_off_px),
    ]
    w2, h2, pix2, ch2, _ = scan(on_path)
    purple_on, grey_on = count_in_box(w2, pix2, ch2, box)
    return {
        "width": width,
        "height": height,
        "purple_off": len(purple_off_px),
        "purple_on_in_bbox": purple_on,
        "grey_on_in_bbox": grey_on,
        "changed_in_bbox": count_changed(width, pix, ch, pix2, ch2, box),
        "bbox": box,
    }


if __name__ == "__main__":
    print(json.dumps(compare(sys.argv[1], sys.argv[2])))

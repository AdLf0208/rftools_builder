#!/usr/bin/env python3
"""Count the progress HUD's magenta fill pixels in a `ctl screenshot --offscreen` PNG.

The Builder HUD paints one segment per cell and fills the first `placed` of
them with opaque magenta (0xFFFF00FF, `runtime::HUD_FILL_ARGB`). Counting
exactly that colour - not a range of magenta-ish ones - makes the count the
HUD's own: the game's other UI carries near-magentas that a range picks up
(measured on the hosted runner: the loose count read 18 of 27 cells where the
status said 9, while the exact count read 9). Counting the whole frame (rather
than a guessed GUI box) keeps the assertion independent of the window's GUI
scale. Stdlib only, as in `moreoverlays/tools/png_counts.py`.
"""
from __future__ import annotations

import json
import struct
import sys
import zlib


def read_png(path: str) -> tuple[int, int, bytearray]:
    raw = open(path, "rb").read()
    if raw[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError(f"{path}: not a PNG")
    pos, idat, width, height, depth, colour, interlace = 8, bytearray(), 0, 0, 0, 0, 0
    while pos < len(raw):
        (n,) = struct.unpack(">I", raw[pos:pos + 4])
        kind = raw[pos + 4:pos + 8]
        body = raw[pos + 8:pos + 8 + n]
        pos += 12 + n
        if kind == b"IHDR":
            width, height, depth, colour, _, _, interlace = struct.unpack(">IIBBBBB", body)
        elif kind == b"IDAT":
            idat.extend(body)
        elif kind == b"IEND":
            break
    if depth != 8 or colour not in (2, 6) or interlace:
        raise ValueError(f"unsupported PNG depth={depth} colour={colour} interlace={interlace}")
    channels = 3 if colour == 2 else 4
    data = zlib.decompress(idat)
    stride = width * channels
    out = bytearray(stride * height)
    prev = bytearray(stride)
    at = 0
    for y in range(height):
        filt = data[at]
        at += 1
        row = bytearray(data[at:at + stride])
        at += stride
        for i in range(stride):
            a = row[i - channels] if i >= channels else 0
            b = prev[i]
            c = prev[i - channels] if i >= channels else 0
            if filt == 1:
                row[i] = (row[i] + a) & 0xFF
            elif filt == 2:
                row[i] = (row[i] + b) & 0xFF
            elif filt == 3:
                row[i] = (row[i] + ((a + b) >> 1)) & 0xFF
            elif filt == 4:
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                pred = a if pa <= pb and pa <= pc else (b if pb <= pc else c)
                row[i] = (row[i] + pred) & 0xFF
            elif filt != 0:
                raise ValueError(f"bad PNG filter {filt}")
        out[y * stride:(y + 1) * stride] = row
        prev = row
    return width, height, out


def count(path: str) -> dict:
    width, height, pix = read_png(path)
    channels = 3 if len(pix) == width * height * 3 else 4
    magenta = 0
    min_x, min_y, max_x, max_y = width, height, -1, -1
    for y in range(height):
        row = y * width * channels
        for x in range(width):
            i = row + x * channels
            r, g, b = pix[i], pix[i + 1], pix[i + 2]
            a = pix[i + 3] if channels == 4 else 255
            if a < 64:
                continue
            # Exactly the HUD's opaque fill colour: red and blue full, green none.
            if (r, g, b) == (255, 0, 255):
                magenta += 1
                if x < min_x:
                    min_x = x
                if x > max_x:
                    max_x = x
                if y < min_y:
                    min_y = y
                if y > max_y:
                    max_y = y
    box = [min_x, min_y, max_x, max_y] if magenta else []
    return {"width": width, "height": height, "magenta": magenta, "box": box}


if __name__ == "__main__":
    print(json.dumps(count(sys.argv[1])))

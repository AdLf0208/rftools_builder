#!/usr/bin/env python3
"""Count the in-world hilight boxes' cyan pixels in a `ctl screenshot --offscreen` PNG.

`render_level_stage` submits one world-space wireframe box per acted Builder
cell, in opaque cyan (0xFF00FFFF) with depth disabled. The e2e arena is stone
and void and the slice-14 progress HUD is magenta, so no other pixel in the
frame is cyan: every counted pixel belongs to a hilight box. The boxes are
world geometry (not the GUI layer), and this counter reads the whole frame so
it is independent of GUI scale, exactly as `hud_pixels.py` does for the bar.
Stdlib only, as in `moreoverlays/tools/png_counts.py`.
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
    cyan = set()
    for y in range(height):
        row = y * width * channels
        for x in range(width):
            i = row + x * channels
            r, g, b = pix[i], pix[i + 1], pix[i + 2]
            a = pix[i + 3] if channels == 4 else 255
            if a < 64:
                continue
            # Cyan: green and blue both strong, red far weaker. Stone is grey,
            # the void is black and the HUD bar is magenta — none match.
            if g > 120 and b > 120 and r < g - 60 and r < b - 60:
                cyan.add((x, y))
    if not cyan:
        return {"width": width, "height": height, "cyan": 0, "components": 0, "box": []}
    min_x = min(p[0] for p in cyan)
    max_x = max(p[0] for p in cyan)
    min_y = min(p[1] for p in cyan)
    max_y = max(p[1] for p in cyan)
    # One connected outline is one highlighted cell. Counting components (4-connectivity)
    # rather than total area makes the assertion independent of perspective and of boxes
    # clipped by the window edge.
    seen = set()
    components = 0
    for start in cyan:
        if start in seen:
            continue
        stack = [start]
        seen.add(start)
        size = 0
        while stack:
            x, y = stack.pop()
            size += 1
            for neighbour in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
                if neighbour in cyan and neighbour not in seen:
                    seen.add(neighbour)
                    stack.append(neighbour)
        if size >= 8:
            components += 1
    return {
        "width": width,
        "height": height,
        "cyan": len(cyan),
        "components": components,
        "box": [min_x, min_y, max_x, max_y],
    }


if __name__ == "__main__":
    print(json.dumps(count(sys.argv[1])))

#!/usr/bin/env python3
"""Count a frame's opaque pixels near one RGB colour.

Used by the map-colour projector leg: the ghost planes tinted with a block's
`MapColor` are flat fills of one colour (the jar's clamped colour), while the
same cells drawn as block models are textured. The per-channel tolerances let
a caller accept the plane's face shading on one channel (red stays high) while
rejecting the texture's other channels.

Usage: map_pixels.py <png> <rrggbb> [tol] [tol_g] [tol_b]

Prints {"pixels": N, "width": W, "height": H} as JSON. Stdlib only (reuses
hilight_pixels.read_png).
"""
from __future__ import annotations

import json
import sys

from hilight_pixels import read_png


def count(path: str, target: tuple[int, int, int], tolerance: tuple[int, int, int]) -> dict:
    width, height, pix = read_png(path)
    channels = 3 if len(pix) == width * height * 3 else 4
    tr, tg, tb = target
    tr_t, tg_t, tb_t = tolerance
    found = 0
    for y in range(height):
        row = y * width * channels
        for x in range(width):
            i = row + x * channels
            if channels == 4 and pix[i + 3] < 64:
                continue
            if (
                abs(pix[i] - tr) <= tr_t
                and abs(pix[i + 1] - tg) <= tg_t
                and abs(pix[i + 2] - tb) <= tb_t
            ):
                found += 1
    return {"pixels": found, "width": width, "height": height}


def main(argv: list[str]) -> int:
    if len(argv) < 3:
        print(__doc__.strip().splitlines()[-2], file=sys.stderr)
        return 2
    path, colour = argv[1], argv[2]
    if len(colour) != 6:
        print(f"map_pixels: expected a 6-digit rrggbb colour, got '{colour}'", file=sys.stderr)
        return 2
    target = (int(colour[0:2], 16), int(colour[2:4], 16), int(colour[4:6], 16))
    tol = int(argv[3]) if len(argv) > 3 else 10
    tol_g = int(argv[4]) if len(argv) > 4 else tol
    tol_b = int(argv[5]) if len(argv) > 5 else tol
    print(json.dumps(count(path, target, (tol, tol_g, tol_b))))
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))

#!/usr/bin/env python3
"""Cut a part out of a JPEG 2000 height tile as raw little-endian 16-bit counts.

`tools/body-heights` reads raw counts; a PDS JPEG 2000 height product (SLDEM2015 is one)
stores them as unsigned 16-bit with 32768 added. This writes the counts of a rectangle of
the image, unchanged but for that offset, for `--raw-i16-le ... --part-of ... --at ...`.
No sample is altered, filled or smoothed.

    jp2_part.py IN.JP2 X Y WIDTH HEIGHT OUT.i16

X, Y: the rectangle's north-west pixel in the image. Needs Pillow (with OpenJPEG) and numpy.
"""
import sys

import numpy as np
from PIL import Image

Image.MAX_IMAGE_PIXELS = None


def main() -> int:
    if len(sys.argv) != 7:
        print(__doc__, file=sys.stderr)
        return 2
    src, out = sys.argv[1], sys.argv[6]
    x, y, w, h = (int(v) for v in sys.argv[2:6])
    image = Image.open(src)
    if image.mode != "I;16":
        print(f"{src}: wants unsigned 16-bit samples, found mode {image.mode}", file=sys.stderr)
        return 1
    if x < 0 or y < 0 or x + w > image.size[0] or y + h > image.size[1]:
        print(f"{src}: {w} x {h} at {x},{y} does not fit {image.size}", file=sys.stderr)
        return 1
    part = image.crop((x, y, x + w, y + h))
    part.load()
    counts = (np.asarray(part).astype(np.int32) - 32768).astype("<i2")
    counts.tofile(out)
    print(f"{out}: {w} x {h} counts, {counts.min()} to {counts.max()}")
    return 0


if __name__ == "__main__":
    sys.exit(main())

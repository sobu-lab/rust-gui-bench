#!/usr/bin/env python3
"""Generate the simple PNG and ICO icons Tauri needs at build time.

Keeping this as a script lets the repository snapshot contain only UTF-8
text files; the binary icons are created inside the cloud runner. Windows
also needs icon.ico for the executable resource, so the same PNG is embedded
in a one-image ICO file.
"""

import struct
import zlib
from pathlib import Path


def chunk(kind: bytes, data: bytes) -> bytes:
    return (
        struct.pack(">I", len(data))
        + kind
        + data
        + struct.pack(">I", zlib.crc32(kind + data) & 0xFFFFFFFF)
    )


def main():
    width = height = 32
    raw = bytearray()
    for y in range(height):
        raw.append(0)  # PNG filter: none
        for x in range(width):
            border = x in (0, width - 1) or y in (0, height - 1)
            raw.extend((35, 100, 180, 255) if border else (80, 160, 240, 255))

    png = b"\x89PNG\r\n\x1a\n"
    png += chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0))
    png += chunk(b"IDAT", zlib.compress(bytes(raw), level=9))
    png += chunk(b"IEND", b"")

    icons = Path("tauri-app/src-tauri/icons")
    icons.mkdir(parents=True, exist_ok=True)

    png_out = icons / "icon.png"
    png_out.write_bytes(png)
    print(f"wrote {png_out} ({len(png)} bytes)")

    # ICO with one PNG-compressed image:
    # ICONDIR (6 bytes) + ICONDIRENTRY (16 bytes) + PNG data.
    ico = struct.pack("<HHH", 0, 1, 1)
    ico += struct.pack(
        "<BBBBHHII",
        width,
        height,
        0,  # palette colors
        0,  # reserved
        1,  # color planes
        32,  # bits per pixel
        len(png),
        6 + 16,  # offset of PNG data
    )
    ico += png

    ico_out = icons / "icon.ico"
    ico_out.write_bytes(ico)
    print(f"wrote {ico_out} ({len(ico)} bytes)")


if __name__ == "__main__":
    main()

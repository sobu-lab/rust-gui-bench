#!/usr/bin/env python3
"""Generate the simple PNG icon Tauri needs at build time.

Keeping this as a script lets the repository snapshot contain only UTF-8
text files; the binary PNG is created inside the cloud runner.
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

    out = Path("tauri-app/src-tauri/icons/icon.png")
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_bytes(png)
    print(f"wrote {out} ({len(png)} bytes)")


if __name__ == "__main__":
    main()

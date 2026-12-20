"""Rebuild the original sandbox placeholder art and level (Python standard library only)."""
from pathlib import Path
import struct
import zlib

ROOT = Path(__file__).resolve().parents[1] / "games" / "sandbox" / "assets"
ROOT.mkdir(parents=True, exist_ok=True)
W, H = 128, 32
pixels = bytearray(W * H * 4)


def rect(x0, y0, x1, y1, color):
    for y in range(y0, y1):
        for x in range(x0, x1):
            i = (y * W + x) * 4
            pixels[i:i + 4] = bytes(color)


for frame in range(4):
    x = frame * 16
    bob = frame % 2
    # A tiny orange fox, with four walking frames and transparent surroundings.
    rect(x + 2, 9, x + 6, 13, (164, 73, 38, 255))
    rect(x + 1, 8, x + 3, 11, (245, 224, 184, 255))
    rect(x + 5, 7 + bob, x + 12, 13 + bob, (224, 118, 49, 255))
    rect(x + 6, 2 + bob, x + 8, 6 + bob, (224, 118, 49, 255))
    rect(x + 11, 2 + bob, x + 13, 6 + bob, (224, 118, 49, 255))
    rect(x + 5, 5 + bob, x + 14, 10 + bob, (247, 153, 67, 255))
    rect(x + 10, 8 + bob, x + 15, 11 + bob, (250, 228, 187, 255))
    rect(x + 13, 8 + bob, x + 15, 9 + bob, (35, 35, 44, 255))
    rect(x + 10, 6 + bob, x + 11, 7 + bob, (35, 35, 44, 255))
    rect(x + 6 - bob, 13, x + 8 - bob, 15, (75, 49, 44, 255))
    rect(x + 10 + bob, 13, x + 12 + bob, 15, (75, 49, 44, 255))

rect(64, 0, 128, 32, (255, 255, 255, 255))


def chunk(kind, data):
    return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))


raw = b"".join(b"\0" + pixels[y * W * 4:(y + 1) * W * 4] for y in range(H))
png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", W, H, 8, 6, 0, 0, 0))
png += chunk(b"IDAT", zlib.compress(raw)) + chunk(b"IEND", b"")
(ROOT / "atlas.png").write_bytes(png)

objects = []


def block(name, x, y, w, h, color, solid=True, z=0):
    collider = f"Some((half_extents: ({w / 2}, {h / 2})))" if solid else "None"
    objects.append(f'''        (
            name: "{name}",
            transform: (position: ({x:.1f}, {y:.1f}, {z:.1f}), rotation: (0.0, 0.0, 0.0, 1.0), scale: (1.0, 1.0, 1.0)),
            sprite: (size: ({float(w)}, {float(h)}), uv: (0.75, 0.25, 0.75, 0.25), tint: ({", ".join(str(v) for v in color)}), flip_x: false),
            collider: {collider},
        ),''')


wall = (0.25, 0.36, 0.44, 1.0)
block("North wall", 0, 11, 34, 1, wall)
block("South wall", 0, -11, 34, 1, wall)
block("West wall", -17, 0, 1, 23, wall)
block("East wall", 17, 0, 1, 23, wall)
for name, x, y, w, h in [("Long barrier", 3, 1, 1, 7), ("Low barrier", -3, -5, 5, 1),
                          ("Crate A", -5, 0, 2, 2), ("Crate B", 7, -4, 2, 2),
                          ("Crate C", 8, 5, 3, 2), ("Crate D", -10, 6, 2, 3)]:
    block(name + " shadow", x + 0.16, y - 0.18, w + 0.14, h + 0.14, (0.06, 0.09, 0.12, 1.0), False, -1)
    block(name, x, y, w, h, (0.48, 0.31, 0.19, 1.0))
    block(name + " top", x, y + h / 2 - 0.12, w - 0.12, 0.12, (0.79, 0.55, 0.29, 1.0), False, 0.1)
for i in range(6):
    block(f"Path marker {i}", -1 + i, -7, 0.16, 0.35, (0.28, 0.75, 0.67, 1.0), False, -2)
(ROOT / "playground.ron").write_text("(\n    objects: [\n" + "\n".join(objects) + "\n    ],\n)\n", encoding="utf-8")
print(f"Wrote atlas and {len(objects)} scene objects to {ROOT}")

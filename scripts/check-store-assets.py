#!/usr/bin/env python3
"""Verify the OpenMacro portrait PNG set. No uploads or external dependencies."""
import argparse
from pathlib import Path
import struct
import zlib

SCREENS = ("dashboard", "nearby", "repeat", "portion", "week", "trend", "diary", "plan")
DEVICES = {"App-Store": (1320, 2868), "Google-Play": (1080, 1920)}


def check_png(path, size, *, icon=False):
    """Expect 8-bit truecolour. Only the Play icon uses RGBA."""
    def require(condition, reason):
        if not condition:
            raise SystemExit(f"{path}: {reason}")

    require(path.is_file(), "missing PNG")
    require(path.stat().st_size <= (1 if icon else 8) * 1024**2, "file too large")
    data = path.read_bytes()
    require(data.startswith(b"\x89PNG\r\n\x1a\n"), "invalid PNG signature")
    offset = 8
    compressed = bytearray()
    while True:
        require(offset + 12 <= len(data), "missing or truncated PNG chunk")
        length, kind = struct.unpack_from(">I4s", data, offset)
        end = offset + 8 + length
        require(end + 4 <= len(data), "truncated PNG data")
        checksum, = struct.unpack_from(">I", data, end)
        require(checksum == zlib.crc32(data[offset + 4:end]), "bad PNG checksum")
        payload = data[offset + 8:end]
        if offset == 8:
            require(kind == b"IHDR" and length == 13, "missing PNG header")
            width, height, depth, colour, method, filt, interlace = struct.unpack(">IIBBBBB", payload)
            require((width, height) == size, f"expected {size[0]} × {size[1]}")
            require(depth == 8 and colour == (6 if icon else 2),
                    "expected RGBA" if icon else "expected RGB without an alpha channel")
            require((method, filt, interlace) == (0, 0, 0), "use non-interlaced PNG")
        elif kind == b"IDAT":
            compressed.extend(payload)
        elif kind == b"IEND":
            require(length == 0 and end + 4 == len(data), "incorrect PNG ending")
            break
        else:
            require(kind not in (b"IHDR", b"acTL", b"tRNS"), "unexpected header, animation or transparency")
        offset = end + 4

    stride = size[0] * (4 if icon else 3) + 1
    length = stride * size[1]
    decoder = zlib.decompressobj()
    try:
        pixels = decoder.decompress(compressed, length + 1)
    except zlib.error as error:
        raise SystemExit(f"{path}: invalid image data") from error
    require(len(pixels) == length and decoder.eof and not decoder.unused_data,
            "incomplete or excess image data")
    require(all(code <= 4 for code in pixels[::stride]), "invalid PNG filter")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path, help="parent of App-Store and Google-Play")
    root = parser.parse_args().directory
    for folder, size in DEVICES.items():
        directory = root / folder
        expected = {f"{n:02}-{name}.png" for n, name in enumerate(SCREENS, 1)}
        for name in sorted(expected):
            check_png(directory / name, size)
        if folder == "Google-Play":
            check_png(directory / "feature.png", (1024, 500))
            check_png(directory / "icon.png", (512, 512), icon=True)
            expected.update(("feature.png", "icon.png"))
        extra = {p.name for p in directory.glob("*") if not p.name.startswith(".")} - expected
        if extra:
            raise SystemExit(f"Unexpected files in {directory}: {sorted(extra)}")
        print(f"{folder} · {len(expected)} PNGs verified")
    print("Check the content, device UI, data rights and live store validation separately.")


if __name__ == "__main__":
    main()

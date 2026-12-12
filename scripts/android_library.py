"""Check native loading on Android 8 and 16 KB devices for both distribution paths."""
import struct
import sys
from zipfile import ZipFile


def require(condition, message):
    if not condition:
        raise SystemExit(f"Android library check failed. {message}")


def check_library(data, name):
    # ELF64 little-endian program headers work even on a stripped library.
    require(len(data) >= 64 and data[:6] == b"\x7fELF\x02\x01", f"Expected ELF64 in {name}")
    offset = struct.unpack_from("<Q", data, 32)[0]
    size, count = struct.unpack_from("<HH", data, 54)
    require(size >= 56 and offset + count * size <= len(data), f"Bad program headers in {name}")
    loads = 0
    dynamic = False
    for i in range(count):
        pos = offset + i * size
        kind = struct.unpack_from("<I", data, pos)[0]
        if kind == 1:  # PT_LOAD
            loads += 1
            align = struct.unpack_from("<Q", data, pos + 48)[0]
            require(align >= 16384, f"{name} has a {align}-byte load alignment")
        if kind == 2:  # PT_DYNAMIC
            start = struct.unpack_from("<Q", data, pos + 8)[0]
            length = struct.unpack_from("<Q", data, pos + 32)[0]
            end = start + length
            require(length >= 16 and length % 16 == 0 and end <= len(data),
                    f"Bad dynamic table in {name}")
            for entry in range(start, end, 16):
                tag = struct.unpack_from("<Q", data, entry)[0]
                if tag == 0:
                    break
                # DT_RELR and DT_ANDROID_RELR are both too new for API 26/27.
                require(tag not in (36, 0x6fffe000), f"{name} uses RELR unsupported on Android 8")
            dynamic = True
    require(loads and dynamic, f"Missing loadable or dynamic segments in {name}")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit("Usage: python3 scripts/android_library.py path/to/app.apk")
    with ZipFile(sys.argv[1]) as apk:
        libraries = [n for n in apk.namelist() if n.startswith("lib/") and n.endswith(".so")]
        require(any(n.endswith("/libmain.so") for n in libraries), "Missing native app library")
        for library in libraries:
            check_library(apk.read(library), library)

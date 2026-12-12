#!/usr/bin/env python3
"""Generate Open Spoon launcher, favicon, README and tour icons.

Edit crates/openmacro-app/assets/open-spoon.svg, then run this script.
Requires Pillow and resvg-py.
"""

from __future__ import annotations

from io import BytesIO
from pathlib import Path
from xml.etree import ElementTree

from PIL import Image, ImageDraw
from resvg_py import svg_to_bytes

ROOT = Path(__file__).resolve().parent.parent
APP = ROOT / "crates/openmacro-app"
RES = APP / "android/res"
SOURCE = APP / "assets/open-spoon.svg"
SVG = "{http://www.w3.org/2000/svg}"
ElementTree.register_namespace("", SVG[1:-1])
MASTER = 2048
CORNER_RADIUS = 0.225
DENSITIES = {"mdpi": 1.0, "hdpi": 1.5, "xhdpi": 2.0, "xxhdpi": 3.0, "xxxhdpi": 4.0}


def render(icon: ElementTree.Element) -> Image.Image:
    source = ElementTree.tostring(icon, encoding="unicode")
    png = svg_to_bytes(svg_string=source, width=MASTER, height=MASTER)
    return Image.open(BytesIO(png)).convert("RGBA")


def adaptive_layers() -> tuple[str, Image.Image, Image.Image]:
    icon = ElementTree.parse(SOURCE).getroot()
    tile = icon.find(SVG + "rect")
    background = tile.attrib["fill"]
    icon.remove(tile)
    # Android masks a 108 dp foreground to roughly the middle 72 dp.
    # Centre the full mark in those 72 dp with the same inset as iOS.
    mark = icon.find(SVG + "g")
    mark.set("transform", "translate(16.6667 16.6667) scale(.666667) " + mark.attrib["transform"])
    foreground = render(icon)
    mark.find(SVG + "path").set("fill", "#ffffff")
    return background, foreground, render(icon)


def rounded(master: Image.Image, size: int) -> Image.Image:
    icon = master.resize((size, size), Image.LANCZOS)
    big = size * 4
    mask = Image.new("L", (big, big), 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, big - 1, big - 1), radius=CORNER_RADIUS * big, fill=255)
    icon.putalpha(mask.resize((size, size), Image.LANCZOS))
    return icon


def write_ios_icon(master: Image.Image) -> None:
    folder = ROOT / "crates/openmacro-app/ios/Assets.xcassets/AppIcon.appiconset"
    folder.mkdir(parents=True, exist_ok=True)
    master.convert("RGB").resize((1024, 1024), Image.LANCZOS).save(folder / "AppIcon.png", optimize=True)


def main() -> None:
    master = render(ElementTree.parse(SOURCE).getroot())
    background, foreground, monochrome = adaptive_layers()
    legacy = master.convert("RGB")
    for name, scale in DENSITIES.items():
        folder = RES / f"mipmap-{name}"
        folder.mkdir(parents=True, exist_ok=True)
        layer = round(108 * scale)
        foreground.resize((layer, layer), Image.LANCZOS).save(folder / "ic_launcher_foreground.png", optimize=True)
        monochrome.resize((layer, layer), Image.LANCZOS).save(folder / "ic_launcher_monochrome.png", optimize=True)
        size = round(48 * scale)
        legacy.resize((size, size), Image.LANCZOS).save(folder / "ic_launcher.webp", quality=95)

    drawable = RES / "drawable"
    drawable.mkdir(parents=True, exist_ok=True)
    (drawable / "ic_launcher_background.xml").write_text(
        f"""<?xml version="1.0" encoding="utf-8"?>
<!-- Written by scripts/make-android-icons.py. -->
<shape xmlns:android="http://schemas.android.com/apk/res/android" android:shape="rectangle">
    <solid android:color="{background}" />
</shape>
"""
    )
    anydpi = RES / "mipmap-anydpi-v26"
    anydpi.mkdir(parents=True, exist_ok=True)
    (anydpi / "ic_launcher.xml").write_text(
        """<?xml version="1.0" encoding="utf-8"?>
<!-- Written by scripts/make-android-icons.py. -->
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    <background android:drawable="@drawable/ic_launcher_background" />
    <foreground android:drawable="@mipmap/ic_launcher_foreground" />
    <monochrome android:drawable="@mipmap/ic_launcher_monochrome" />
</adaptive-icon>
"""
    )

    legacy.resize((192, 192), Image.LANCZOS).save(ROOT / "crates/openmacro-app/assets/icon-192.png", optimize=True)
    write_ios_icon(master)
    for path in ("docs/images/icon-rounded.png", "promo/tour/assets/icon.png"):
        rounded(master, 512).save(ROOT / path, optimize=True)


if __name__ == "__main__":
    main()

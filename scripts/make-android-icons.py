#!/usr/bin/env python3
"""Draws OpenMacro's icon and writes every copy of it.

The icon is the dashboard's calorie ring split into the three macro colours
(protein, fat, carbs) on the app's dark background. It is drawn from the
numbers below, so this script is its source. It writes:

- crates/openmacro-app/android/res/, which scripts/android-apk.sh copies
  over the default icons in the project dx generates: an adaptive icon
  (Android 8+) with a gradient background, the ring as its foreground and a
  one-colour ring for themed icons (Android 13+), plus square icons for older
  launchers;
- crates/openmacro-app/assets/icon-192.png, the app's favicon;
- the 1024 px square iOS icon (no transparency; iOS rounds the corners) in
  crates/openmacro-app/ios/Assets.xcassets, which scripts/ios-app.sh
  compiles into the app;
- docs/images/icon-rounded.png and promo/tour/assets/icon.png, the icon
  with rounded corners for the README and the promo video.

Needs Pillow (`pip install pillow`).
"""

from __future__ import annotations

import math
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
RES = ROOT / "crates/openmacro-app/android/res"

# Colours from crates/openmacro-app/assets/main.css (dark theme).
BACKGROUND_TOP_LEFT = "#1e2230"
BACKGROUND_BOTTOM_RIGHT = "#0a0b0e"  # --bg
GLOW = "#6f8dff"  # --accent
GLOW_OPACITY = 0.30
# Clockwise from the top, with each macro's share of the ring.
SEGMENTS = [
    ("#f472b6", 0.40),  # --protein
    ("#ffd23f", 0.25),  # --fat
    ("#3ddc97", 0.35),  # --carbs
]

# Sizes as fractions of the 108 dp adaptive icon. Launchers mask it to about
# the middle 72 dp and keep the middle 66 dp safe; the ring (2 x (radius +
# width / 2) = 0.52, about 56 dp) stays whole under any mask with room around it.
RING_RADIUS = 215 / 1024
RING_WIDTH = 100 / 1024
# Distance along the ring between one segment's end and the next one's
# start; the round caps take RING_WIDTH of it.
RING_GAP = 120 / 1024
GLOW_RADIUS = 330 / 1024
# The square and rounded icons have no mask to crop them, so the ring is
# drawn larger there: about 73% of the tile.
SQUARE_SCALE = 1.42
CORNER_RADIUS = 0.225

MASTER = 2048  # drawing size; every output is scaled down from it
DENSITIES = {"mdpi": 1.0, "hdpi": 1.5, "xhdpi": 2.0, "xxhdpi": 3.0, "xxxhdpi": 4.0}


def rgb(hex_colour: str) -> tuple[int, int, int]:
    return tuple(int(hex_colour[i : i + 2], 16) for i in (1, 3, 5))


def background(size: int = MASTER) -> Image.Image:
    """A diagonal gradient from the top-left corner to the bottom-right one."""
    across = Image.linear_gradient("L").rotate(90).resize((size, size))
    down = Image.linear_gradient("L").resize((size, size))
    mask = ImageChops.add(across, down, scale=2.0)
    start = Image.new("RGB", (size, size), rgb(BACKGROUND_TOP_LEFT))
    end = Image.new("RGB", (size, size), rgb(BACKGROUND_BOTTOM_RIGHT))
    return Image.composite(end, start, mask)


def ring(scale: float, single_colour: str | None = None, glow: bool = True, size: int = MASTER) -> Image.Image:
    """The ring on a transparent layer, `scale` times its adaptive-icon size."""
    layer = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    centre = size / 2

    if glow:
        diameter = round(2 * GLOW_RADIUS * scale * size)
        # radial_gradient holds each pixel's distance from the centre of a
        # 256 px square; fade linearly to nothing at 128.
        fade = Image.radial_gradient("L").point(lambda d: round(max(0.0, 1 - d / 128) * 255 * GLOW_OPACITY))
        fade = fade.resize((diameter, diameter), Image.LANCZOS)
        light = Image.new("RGBA", (diameter, diameter), rgb(GLOW) + (0,))
        light.putalpha(fade)
        offset = round(centre - diameter / 2)
        layer.alpha_composite(light, (offset, offset))

    radius = RING_RADIUS * scale * size
    width = RING_WIDTH * scale * size
    gap = RING_GAP * scale * size
    circumference = 2 * math.pi * radius
    drawn = circumference - gap * len(SEGMENTS)
    outer = radius + width / 2
    box = (centre - outer, centre - outer, centre + outer, centre + outer)
    draw = ImageDraw.Draw(layer)

    def angle(distance: float) -> float:
        # Pillow measures degrees clockwise from three o'clock.
        return distance / circumference * 360 - 90

    def cap(degrees: float, fill: tuple[int, int, int]) -> None:
        x = centre + radius * math.cos(math.radians(degrees))
        y = centre + radius * math.sin(math.radians(degrees))
        draw.ellipse((x - width / 2, y - width / 2, x + width / 2, y + width / 2), fill=fill)

    start = gap / 2
    for colour, share in SEGMENTS:
        fill = rgb(single_colour or colour)
        end = start + drawn * share
        draw.arc(box, angle(start), angle(end), fill=fill, width=round(width))
        cap(angle(start), fill)
        cap(angle(end), fill)
        start = end + gap
    return layer


def square(scale: float = SQUARE_SCALE) -> Image.Image:
    icon = background().convert("RGBA")
    icon.alpha_composite(ring(scale))
    return icon


def rounded(size: int) -> Image.Image:
    icon = square().resize((size, size), Image.LANCZOS)
    big = size * 4
    mask = Image.new("L", (big, big), 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, big - 1, big - 1), radius=CORNER_RADIUS * big, fill=255)
    icon.putalpha(mask.resize((size, size), Image.LANCZOS))
    # A faint edge so the dark tile still has an outline on dark pages.
    edge = Image.new("RGBA", (big, big), (0, 0, 0, 0))
    ImageDraw.Draw(edge).rounded_rectangle(
        (0, 0, big - 1, big - 1), radius=CORNER_RADIUS * big, outline=(255, 255, 255, 26), width=round(big * 0.004)
    )
    icon.alpha_composite(edge.resize((size, size), Image.LANCZOS))
    return icon


def write_ios_icon() -> None:
    folder = ROOT / "crates/openmacro-app/ios/Assets.xcassets/AppIcon.appiconset"
    folder.mkdir(parents=True, exist_ok=True)
    square().convert("RGB").resize((1024, 1024), Image.LANCZOS).save(folder / "AppIcon.png", optimize=True)


def main() -> None:
    foreground = ring(1.0)
    monochrome = ring(1.0, single_colour="#ffffff", glow=False)
    legacy = square().convert("RGB")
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
    <gradient
        android:angle="315"
        android:startColor="{BACKGROUND_TOP_LEFT.upper()}"
        android:endColor="{BACKGROUND_BOTTOM_RIGHT.upper()}" />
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
    write_ios_icon()
    for path in ("docs/images/icon-rounded.png", "promo/tour/assets/icon.png"):
        rounded(512).save(ROOT / path, optimize=True)


if __name__ == "__main__":
    main()

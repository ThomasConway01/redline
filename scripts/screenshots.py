"""Regenerate the README images from demo data.

    cargo build --release
    python scripts/screenshots.py [path/to/redline binary]

Every image comes from `redline --demo`, so no real account data can leak into
the docs. Requires Pillow for the theme gallery.
"""

import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "docs" / "images"
EXE = "redline.exe" if os.name == "nt" else "redline"
TARGET = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))

SHOTS = [
    ("hero.png", ["--size", "1320x860"]),
    ("provider.png", ["--page", "claude", "--size", "1320x1060"]),
    ("history.png", ["--page", "history", "--size", "1320x1500"]),
    ("settings.png", ["--page", "settings", "--size", "1320x900"]),
    ("mini.png", ["--mini"]),
]
GALLERY = ["redline", "daylight", "nord", "dracula", "catppuccin-latte", "tokyo-night", "synthwave", "phosphor"]


def binary() -> Path:
    if len(sys.argv) > 1:
        return Path(sys.argv[1])
    for profile in ("release", "debug"):
        p = TARGET / profile / EXE
        if p.exists():
            return p
    sys.exit("build Redline first (cargo build --release)")


def shoot(exe: Path, out: Path, args: list[str]) -> None:
    subprocess.run([str(exe), "--demo", "--screenshot", str(out), *args], check=True, timeout=120)


def gallery(tmp: Path) -> None:
    thumbs = [Image.open(tmp / f"{t}.png").convert("RGB") for t in GALLERY]
    tw, th = 640, int(640 * thumbs[0].height / thumbs[0].width)
    cols, pad, label = 4, 24, 34
    rows = (len(thumbs) + cols - 1) // cols
    sheet = Image.new("RGB", (cols * tw + (cols + 1) * pad, rows * (th + label) + (rows + 1) * pad), (13, 13, 16))
    draw = ImageDraw.Draw(sheet)
    font_path = ROOT / "assets" / "fonts" / "Inter-SemiBold.ttf"
    font = ImageFont.truetype(str(font_path), 20)
    for i, (name, img) in enumerate(zip(GALLERY, thumbs)):
        x = pad + (i % cols) * (tw + pad)
        y = pad + (i // cols) * (th + label + pad)
        sheet.paste(img.resize((tw, th), Image.LANCZOS), (x, y))
        draw.text((x, y + th + 8), name, font=font, fill=(200, 200, 208))
    sheet.save(OUT / "themes.png", optimize=True)


def main() -> None:
    exe = binary()
    OUT.mkdir(parents=True, exist_ok=True)
    tmp = OUT / ".gallery"
    tmp.mkdir(exist_ok=True)
    jobs = [(OUT / name, args) for name, args in SHOTS]
    jobs += [(tmp / f"{t}.png", ["--theme", t, "--size", "1320x860"]) for t in GALLERY]
    with ThreadPoolExecutor(max_workers=4) as pool:
        list(pool.map(lambda j: shoot(exe, *j), jobs))
    gallery(tmp)
    for f in tmp.iterdir():
        f.unlink()
    tmp.rmdir()
    for name, _ in SHOTS:
        Image.open(OUT / name).save(OUT / name, optimize=True)
    print("updated", ", ".join(sorted(p.name for p in OUT.glob("*.png"))))


if __name__ == "__main__":
    main()

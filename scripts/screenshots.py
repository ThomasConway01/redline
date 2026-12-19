"""Regenerate the README images from demo data.

    cargo build --release
    python scripts/screenshots.py [path/to/redline binary]

Every image comes from `redline --demo` with an empty, temporary config
folder, so no real account data or personal settings can leak into the docs.
Requires Pillow.

Writes to docs/images/:
    hero.png, provider.png, history.png, settings.png, mini.png   app pages
    themes.png                                                     12-theme gallery
    themes.gif                                                     animated theme cycle
    social-preview.png                                             1280x640 GitHub social card
"""

import os
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "docs" / "images"
FONTS = ROOT / "assets" / "fonts"
EXE = "redline.exe" if os.name == "nt" else "redline"
TARGET = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))

SHOTS = [
    ("hero.png", ["--size", "1320x860"]),
    ("provider.png", ["--page", "claude", "--size", "1320x1060"]),
    ("history.png", ["--page", "history", "--size", "1320x1500"]),
    ("settings.png", ["--page", "settings", "--size", "1320x900"]),
    ("mini.png", ["--mini"]),
]
GALLERY = [
    "redline", "minimal", "minimal-light", "nord",
    "dracula", "catppuccin-mocha", "tokyo-night", "gruvbox",
    "synthwave", "phosphor", "sakura", "github-light",
]
GIF_THEMES = ["redline", "minimal", "nord", "catppuccin-latte", "dracula", "synthwave", "daylight", "phosphor", "tokyo-night", "sakura"]


def binary() -> Path:
    if len(sys.argv) > 1:
        return Path(sys.argv[1])
    for profile in ("release", "debug"):
        p = TARGET / profile / EXE
        if p.exists():
            return p
    sys.exit("build Redline first (cargo build --release)")


def shoot(exe: Path, out: Path, args: list[str], env: dict) -> None:
    subprocess.run([str(exe), "--demo", "--screenshot", str(out), *args], check=True, timeout=120, env=env)


def font(size: int, weight: str = "SemiBold") -> ImageFont.FreeTypeFont:
    return ImageFont.truetype(str(FONTS / f"Inter-{weight}.ttf"), size)


def gallery(tmp: Path) -> None:
    thumbs = [Image.open(tmp / f"{t}.png").convert("RGB") for t in GALLERY]
    tw, th = 640, int(640 * thumbs[0].height / thumbs[0].width)
    cols, pad, label = 4, 24, 34
    rows = (len(thumbs) + cols - 1) // cols
    sheet = Image.new("RGB", (cols * tw + (cols + 1) * pad, rows * (th + label) + (rows + 1) * pad), (13, 13, 16))
    draw = ImageDraw.Draw(sheet)
    for i, (name, img) in enumerate(zip(GALLERY, thumbs)):
        x = pad + (i % cols) * (tw + pad)
        y = pad + (i // cols) * (th + label + pad)
        sheet.paste(img.resize((tw, th), Image.LANCZOS), (x, y))
        draw.text((x, y + th + 8), name, font=font(20), fill=(200, 200, 208))
    sheet.save(OUT / "themes.png", optimize=True)


def theme_gif(tmp: Path) -> None:
    width = 880
    frames = []
    for t in GIF_THEMES:
        img = Image.open(tmp / f"{t}.png").convert("RGB")
        img = img.resize((width, int(width * img.height / img.width)), Image.LANCZOS)
        frames.append(img.quantize(colors=128, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE))
    frames[0].save(OUT / "themes.gif", save_all=True, append_images=frames[1:], duration=1400, loop=0, optimize=True, disposal=1)


def social_preview() -> None:
    """The card GitHub, X, Discord and Slack show for links to the repo."""
    W, H = 1280, 640
    card = Image.new("RGB", (W, H), (10, 10, 13))
    glow = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    gd = ImageDraw.Draw(glow)
    for r in range(420, 0, -6):
        a = int(26 * (1 - r / 420) ** 2)
        gd.ellipse((W - 330 - r, H // 2 - r, W - 330 + r, H // 2 + r), fill=(255, 59, 71, a))
    card.paste(glow, (0, 0), glow)

    hero = Image.open(OUT / "hero.png").convert("RGB")
    hw = 700
    hero = hero.resize((hw, int(hw * hero.height / hero.width)), Image.LANCZOS)
    mask = Image.new("L", hero.size, 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, *hero.size), radius=18, fill=255)
    hx, hy = W - hw - 40, (H - hero.height) // 2 + 30
    border = Image.new("RGB", (hero.width + 2, hero.height + 2), (48, 48, 58))
    bmask = Image.new("L", border.size, 0)
    ImageDraw.Draw(bmask).rounded_rectangle((0, 0, *border.size), radius=19, fill=255)
    card.paste(border, (hx - 1, hy - 1), bmask)
    card.paste(hero, (hx, hy), mask)

    icon = Image.open(ROOT / "assets" / "icon-256.png").convert("RGBA").resize((92, 92), Image.LANCZOS)
    card.paste(icon, (64, 92), icon)
    d = ImageDraw.Draw(card)
    d.text((64, 206), "Redline", font=font(76, "ExtraBold"), fill=(245, 245, 247))
    lines = ["Every AI coding limit.", "One native dashboard."]
    for i, line in enumerate(lines):
        d.text((66, 310 + i * 44), line, font=font(34, "SemiBold"), fill=(190, 190, 200))
    d.text((66, 420), "Claude  ·  Codex  ·  Antigravity", font=font(24, "SemiBold"), fill=(255, 59, 71))
    d.text((66, 520), "Rust · 25 themes · local API · MCP", font=font(20, "Regular"), fill=(120, 120, 132))
    d.text((66, 552), "github.com/ThomasConway01/redline", font=font(20, "Regular"), fill=(120, 120, 132))
    card.save(OUT / "social-preview.png", optimize=True)


def main() -> None:
    exe = binary()
    OUT.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as cfg, tempfile.TemporaryDirectory() as tmp:
        env = {**os.environ, "REDLINE_CONFIG_DIR": cfg}
        tmp = Path(tmp)
        themes = sorted(set(GALLERY) | set(GIF_THEMES))
        jobs = [(OUT / name, args) for name, args in SHOTS]
        jobs += [(tmp / f"{t}.png", ["--theme", t, "--size", "1320x860"]) for t in themes]
        with ThreadPoolExecutor(max_workers=4) as pool:
            list(pool.map(lambda j: shoot(exe, *j, env), jobs))
        gallery(tmp)
        theme_gif(tmp)
    for name, _ in SHOTS:
        Image.open(OUT / name).save(OUT / name, optimize=True)
    social_preview()
    print("updated", ", ".join(sorted(p.name for p in OUT.glob("*.*"))))


if __name__ == "__main__":
    main()

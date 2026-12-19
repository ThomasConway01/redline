"""Render the Redline app icon (PNG + ICO) from code.

    python scripts/make_icon.py

Requires Pillow. Outputs assets/icon-1024.png, assets/icon-256.png, assets/icon.ico
and the Stream Deck plugin images in integrations/streamdeck/.
"""

import math
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
S = 1024 * 2  # supersample

BG_TOP = (28, 28, 36)
BG_BOTTOM = (8, 8, 11)
WHITE = (244, 244, 246)
RED = (255, 59, 71)


def lerp(a, b, t):
    return tuple(int(round(x + (y - x) * t)) for x, y in zip(a, b))


def arc(draw, c, r, a0, a1, width, color):
    box = (c[0] - r, c[1] - r, c[0] + r, c[1] + r)
    draw.arc(box, a0, a1, fill=color, width=width)
    for a in (a0, a1):
        x = c[0] + math.cos(math.radians(a)) * (r - width / 2)
        y = c[1] + math.sin(math.radians(a)) * (r - width / 2)
        draw.ellipse((x - width / 2, y - width / 2, x + width / 2, y + width / 2), fill=color)


def render():
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))

    # Rounded-square background with a vertical gradient.
    grad = Image.new("RGBA", (S, S))
    gd = ImageDraw.Draw(grad)
    for y in range(S):
        gd.line([(0, y), (S, y)], fill=lerp(BG_TOP, BG_BOTTOM, y / S) + (255,))
    mask = Image.new("L", (S, S), 0)
    margin = int(S * 0.06)
    ImageDraw.Draw(mask).rounded_rectangle((margin, margin, S - margin, S - margin), radius=int(S * 0.2), fill=255)
    img.paste(grad, (0, 0), mask)

    d = ImageDraw.Draw(img)
    c = (S / 2, S * 0.54)
    r = S * 0.30
    th = int(S * 0.075)
    start, sweep = 135.0, 270.0

    # Soft red glow behind the red zone.
    glow = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    arc(ImageDraw.Draw(glow), c, r + th * 0.4, start + sweep * 0.8, start + sweep, th * 2, RED + (150,))
    glow = glow.filter(ImageFilter.GaussianBlur(S * 0.03))
    img.alpha_composite(glow)
    d = ImageDraw.Draw(img)

    arc(d, c, r, start, start + sweep * 0.72, th, WHITE)
    arc(d, c, r, start + sweep * 0.80, start + sweep, th, RED)

    # Ticks inside the dial.
    for i in range(11):
        a = math.radians(start + sweep * i / 10)
        r0, r1 = r - th * 1.55, r - th * (2.15 if i % 5 == 0 else 1.9)
        col = RED if i >= 8 else (120, 120, 132)
        d.line(
            [(c[0] + math.cos(a) * r0, c[1] + math.sin(a) * r0), (c[0] + math.cos(a) * r1, c[1] + math.sin(a) * r1)],
            fill=col,
            width=int(th * 0.22),
        )

    # Needle pointing into the red.
    a = math.radians(start + sweep * 0.9)
    tip = (c[0] + math.cos(a) * r * 0.80, c[1] + math.sin(a) * r * 0.80)
    d.line([c, tip], fill=RED, width=int(th * 0.62))
    d.ellipse((tip[0] - th * 0.31, tip[1] - th * 0.31, tip[0] + th * 0.31, tip[1] + th * 0.31), fill=RED)
    hub = th * 0.85
    d.ellipse((c[0] - hub, c[1] - hub, c[0] + hub, c[1] + hub), fill=WHITE)
    d.ellipse((c[0] - hub * 0.4, c[1] - hub * 0.4, c[0] + hub * 0.4, c[1] + hub * 0.4), fill=BG_BOTTOM)

    return img.resize((1024, 1024), Image.LANCZOS)


def glyph(size):
    """Monochrome white gauge glyph on transparent, for Stream Deck lists."""
    s = size * 8
    img = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    c, r, th = (s / 2, s * 0.56), s * 0.38, int(s * 0.12)
    arc(d, c, r, 135, 405, th, (255, 255, 255, 255))
    a = math.radians(135 + 270 * 0.85)
    tip = (c[0] + math.cos(a) * r * 0.8, c[1] + math.sin(a) * r * 0.8)
    d.line([c, tip], fill=(255, 255, 255, 255), width=int(th * 0.8))
    d.ellipse((c[0] - th, c[1] - th, c[0] + th, c[1] + th), fill=(255, 255, 255, 255))
    return img.resize((size, size), Image.LANCZOS)


def streamdeck(icon):
    """Images for integrations/streamdeck (sizes from Elgato's manifest docs)."""
    out = ROOT / "integrations" / "streamdeck" / "dev.redline.usage.sdPlugin" / "imgs"
    out.mkdir(parents=True, exist_ok=True)
    icon.resize((256, 256), Image.LANCZOS).save(out / "plugin-icon.png")
    icon.resize((512, 512), Image.LANCZOS).save(out / "plugin-icon@2x.png")
    for name, size in (("category", 28), ("action", 20)):
        glyph(size).save(out / f"{name}.png")
        glyph(size * 2).save(out / f"{name}@2x.png")
    for name, size in (("key", 72), ("key@2x", 144)):
        key = Image.new("RGBA", (size, size), BG_BOTTOM + (255,))
        logo = icon.resize((int(size * 0.8), int(size * 0.8)), Image.LANCZOS)
        key.alpha_composite(logo, (int(size * 0.1), int(size * 0.1)))
        key.save(out / f"{name}.png")


def main():
    icon = render()
    assets = ROOT / "assets"
    icon.save(assets / "icon-1024.png")
    icon.resize((256, 256), Image.LANCZOS).save(assets / "icon-256.png")
    icon.save(assets / "icon.ico", sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
    streamdeck(icon)
    print("wrote", ", ".join(p.name for p in assets.glob("icon*")), "+ Stream Deck images")


if __name__ == "__main__":
    main()

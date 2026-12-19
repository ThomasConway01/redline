"""Pack the Stream Deck plugin into a double-clickable installer.

    python scripts/pack_streamdeck.py [output-dir]

Writes Redline.streamDeckPlugin (a zip with the .sdPlugin folder at its root).
Elgato's official tool does the same with validation: `npx @elgato/cli pack`.
"""

import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PLUGIN = ROOT / "integrations" / "streamdeck" / "dev.redline.usage.sdPlugin"


def main() -> None:
    out_dir = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "target"
    out_dir.mkdir(parents=True, exist_ok=True)
    out = out_dir / "Redline.streamDeckPlugin"
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as z:
        for f in sorted(PLUGIN.rglob("*")):
            if f.is_file():
                z.write(f, Path(PLUGIN.name) / f.relative_to(PLUGIN))
    print(f"wrote {out}")


if __name__ == "__main__":
    main()

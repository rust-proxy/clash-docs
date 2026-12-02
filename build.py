"""Build the two manuals and their shared language selection page."""

import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent


def main():
    for config in ("zensical.toml", "zensical.zh.toml"):
        subprocess.run(
            [sys.executable, "-m", "zensical", "build", "--clean", "--strict", "-f", config],
            cwd=ROOT,
            check=True,
        )
    shutil.copyfile(ROOT / "landing/index.html", ROOT / "site/clash/index.html")


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""Vérifie que chaque lien relatif des fichiers Markdown pointe vers un fichier existant.

Usage : python3 tools/scripts/check_links.py
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
LINK = re.compile(r"\]\(([^)\s#]+)(?:#[^)]*)?\)")
SKIP = {"target", ".git"}


def main():
    broken = []
    for md in sorted(ROOT.rglob("*.md")):
        if SKIP & set(md.relative_to(ROOT).parts):
            continue
        for target in LINK.findall(md.read_text(encoding="utf-8")):
            if re.match(r"^[a-z]+:", target):
                continue
            if not (md.parent / target).exists():
                broken.append(f"{md.relative_to(ROOT)} -> {target}")
    for b in broken:
        print(f"[-] {b}")
    print(f"[*] {len(broken)} lien(s) cassé(s)")
    return 1 if broken else 0


if __name__ == "__main__":
    sys.exit(main())

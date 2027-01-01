#!/usr/bin/env python3
"""Fail if any Rust function body has more than MAX_LINES code lines.

A code line is a physical line that carries a token other than pure
brackets/commas (so closing-brace-only lines do not inflate the count).
"""
from pathlib import Path
import re
import sys

MAX_LINES = 10
ROOT = Path(__file__).resolve().parent.parent
PUNCT_ONLY = re.compile(r"^[\s{}\[\]();,]*$")


def bodies(path: Path):
    lines = path.read_text().splitlines()
    for i, line in enumerate(lines):
        if " fn " not in line and not line.lstrip().startswith("fn "):
            continue
        start = next((j for j in range(i, min(i + 4, len(lines))) if "{" in lines[j]), None)
        if start is None:
            continue
        depth = 0
        code_lines = 0
        for j in range(start, len(lines)):
            depth += lines[j].count("{") - lines[j].count("}")
            if j > start and not PUNCT_ONLY.match(lines[j]):
                code_lines += 1
            if depth == 0:
                yield i + 1, code_lines
                break


def main() -> int:
    bad = []
    for path in sorted((ROOT / "crates").rglob("*.rs")):
        for line, count in bodies(path):
            if count > MAX_LINES:
                bad.append(f"{path.relative_to(ROOT)}:{line} -> {count} code lines")
    for item in bad:
        print(item)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())

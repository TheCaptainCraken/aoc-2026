"""Merge the per-day writeup PDFs into one, keeping each day's bookmarks.

    python merge-writeups.py OUT.pdf day-01.pdf day-02.pdf ...

Each day becomes a top-level bookmark, "Day 1 — <title>", with that day's own
sections nested under it. The title comes from the PDF's metadata, which Typst
fills in from the writeup.
"""

import re
import sys
from pathlib import Path

from pypdf import PdfReader, PdfWriter


def main() -> None:
    out, *days = sys.argv[1:]
    writer = PdfWriter()
    for path in sorted(days):
        day = int(re.search(r"(\d+)", Path(path).stem).group(1))
        title = (PdfReader(path).metadata or {}).get("/Title")
        label = f"Day {day} — {title}" if title else f"Day {day}"
        writer.append(path, outline_item=label)
    writer.add_metadata({"/Title": "Advent of Code 2026 — Writeups", "/Author": "Pietro Agnoli"})
    writer.page_mode = "/UseOutlines"
    with open(out, "wb") as f:
        writer.write(f)


if __name__ == "__main__":
    main()

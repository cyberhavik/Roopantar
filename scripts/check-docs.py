#!/usr/bin/env python3
"""Validate local documentation paths, headings and media with the Python standard library."""
import re
import sys
from pathlib import Path
from urllib.parse import unquote
import xml.etree.ElementTree as ET

root = Path(__file__).resolve().parents[1]
docs = [*root.glob("*.md"), *root.glob("docs/*.md"), *root.glob("releases/*.md"), *root.glob("scripts/*.md")]
errors = []
count = 0
for doc in docs:
    body = doc.read_text(encoding="utf-8")
    if body.count("```") % 2:
        errors.append(f"{doc.name} has an unclosed code fence")
    for url in re.findall(r'(?:\]\(|(?:src|href)=")([^)"\s]+)', body):
        if url.startswith(("https://", "http://", "mailto:")):
            continue
        name, _, anchor = unquote(url).partition("#")
        path = (doc.parent / name).resolve() if name else doc
        count += 1
        if not path.is_relative_to(root) or not path.is_file():
            errors.append(f"{doc.name} → {url}")
        elif anchor:
            headings = re.findall(r"^#+ (.+)$", path.read_text(), re.M)
            if anchor not in [re.sub(r"[^\w -]", "", h.lower()).strip().replace(" ", "-") for h in headings]:
                errors.append(f"{doc.name} → missing heading {anchor}")
for path in (root / "docs").glob("*.svg"):
    ET.parse(path)
for name, magic in [("setup.png", b"\x89PNG"), ("files.png", b"\x89PNG"), ("shortcuts.png", b"\x89PNG"),
                    ("tour.gif", b"GIF8"), ("roopantar-0.7.webm", b"\x1a\x45\xdf\xa3")]:
    if not (root / "docs/media" / name).read_bytes().startswith(magic):
        errors.append(f"Unexpected file type for {name}")
if errors:
    sys.exit("\n".join(errors))
print(f"Verified {len(docs)} Markdown files, {count} local references, SVG syntax and media headers.")

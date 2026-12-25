"""Extract review material from a selected current-year PDF or HTML locally."""

import argparse
import json
import os
import re
import subprocess
from html.parser import HTMLParser
from pathlib import Path


class TableReader(HTMLParser):
    def __init__(self):
        super().__init__()
        self.rows = []
        self.cells = []
        self.cell = None

    def handle_starttag(self, tag, attrs):
        if tag == "tr":
            self.cells = []
        elif tag in ("td", "th"):
            self.cell = []

    def handle_endtag(self, tag):
        if tag in ("td", "th") and self.cell is not None:
            self.cells.append("".join(self.cell).strip())
            self.cell = None
        elif tag == "tr" and self.cells:
            self.rows.append(" ".join(self.cells))

    def handle_data(self, data):
        if self.cell is not None:
            self.cell.append(data)


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("document", type=Path)
parser.add_argument("--id", required=True)
args = parser.parse_args()
year = os.environ.get("CAMPUS_COHORT", "")
versions = os.environ.get("CAMPUS_PROGRAM_IDS", "").split(",")
if not re.fullmatch("[0-9]{4}", year) or not args.id.strip() or args.id not in versions:
    parser.error("Set CAMPUS_COHORT and CAMPUS_PROGRAM_IDS first")
doc = args.document.resolve(strict=True)
if "training" in doc.parts or doc.stat().st_size > 50_000_000:
    parser.error("training files and oversized documents are not accepted")
if doc.suffix.lower() == ".pdf":
    pages = (
        subprocess.check_output(["pdftotext", "-layout", str(doc), "-"], timeout=60)
        .decode()
        .split("\f")
    )
    lines = [(i, line) for i, page in enumerate(pages, 1) for line in page.splitlines()]
    header = pages[0]
elif doc.suffix.lower() in (".htm", ".html"):
    html = doc.read_text(encoding="utf-8")
    reader = TableReader()
    reader.feed(html)
    lines = list(enumerate(reader.rows, 1))
    header = re.sub("<[^>]+>", " ", html)
else:
    parser.error("expected PDF or UTF-8 HTML")
cohorts = set(re.findall(r"(?<!\d)(20\d\d)\s*级", header))
if cohorts != {year}:
    parser.error("missing, ambiguous or mismatched cohort; review the official source")
rows = [
    {"position": i, "row": " ".join(line.split())}
    for i, line in lines
    if re.search(r"[A-Z][0-9]{3}[A-Z0-9]{4,5}", line)
]
if not rows:
    parser.error("no course rows found; check OCR or original file")
print(
    json.dumps(
        {"usage": "review_only", "id": args.id, "term": year, "rows": rows},
        ensure_ascii=False,
        indent=2,
    )
)

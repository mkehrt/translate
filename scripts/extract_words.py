#!/usr/bin/env python3
"""Extract the words of the main text from downloaded Perseus chapter pages, as JSON.

Every word of the main text is a link with target="morph" inside
<div id="text_main">. Verses are marked in the text as a "[" link, the verse
number as plain text, then a "]" link; verse 1 has no marker. The markers
are not output as words.

Output (a list with one entry per input file, in the order given):

    [
      {
        "file": "john_pages/john_01.html",
        "doc": "Perseus:text:1999.01.0155:book=John:chapter=1",
        "chapter": 1,
        "verses": [
          {"verse": 1, "words": [{"text": "ΕΝ", "href": "morph?l=*e*n&la=greek&can=*e*n0"}, ...]},
          ...
        ]
      },
      ...
    ]

The verse number comes from the marker, so verses the edition omits (for
example John 5:4) are simply absent. Brackets that are part of the text
itself (such as "[σὺ]") are left in the words. The hrefs are printed as they
appear in the page (relative to https://www.perseus.tufts.edu/hopper/), with
HTML entities such as &amp; decoded.

Usage: extract_words.py FILE.html [FILE.html ...] > john.json
"""

import json
import re
import sys
from html.parser import HTMLParser

VOID_TAGS = {"area", "base", "br", "col", "embed", "hr", "img", "input",
             "link", "meta", "source", "track", "wbr"}

DOC_RE = re.compile(r"addDocument\('([^']*)'\)")


class MainTextParser(HTMLParser):
    """Collects the morph links in <div id="text_main">, plus the plain text
    between them, as a token stream: ("link", text, href) or ("data", text)."""

    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.depth = 0            # current element nesting depth
        self.main_depth = None    # depth of <div id="text_main">, while inside it
        self.current = None       # [href, text parts] for the link being read
        self.tokens = []

    def handle_starttag(self, tag, attrs):
        if tag in VOID_TAGS:
            return
        self.depth += 1
        attrs = dict(attrs)
        if tag == "div" and attrs.get("id") == "text_main":
            self.main_depth = self.depth
        elif (tag == "a" and self.main_depth is not None
              and attrs.get("target") == "morph"):
            self.current = [attrs.get("href", ""), []]

    def handle_startendtag(self, tag, attrs):
        pass  # self-closing tags don't change depth

    def handle_endtag(self, tag):
        if tag in VOID_TAGS:
            return
        if tag == "a" and self.current is not None:
            href, parts = self.current
            self.tokens.append(("link", "".join(parts).strip(), href))
            self.current = None
        if self.main_depth is not None and self.depth == self.main_depth:
            self.main_depth = None
        self.depth -= 1

    def handle_data(self, data):
        if self.current is not None:
            self.current[1].append(data)
        elif self.main_depth is not None:
            self.tokens.append(("data", data))


def group_verses(tokens):
    """Split the token stream into verses at each "[" N "]" marker."""
    # Keep only links and the non-blank text between them.
    toks = [t for t in tokens if t[0] == "link" or t[1].strip()]
    verses = [{"verse": 1, "words": []}]
    i = 0
    while i < len(toks):
        t = toks[i]
        if (t[0] == "link" and t[1] == "["
                and i + 2 < len(toks)
                and toks[i + 1][0] == "data"
                and toks[i + 1][1].strip().isdigit()
                and toks[i + 2][0] == "link" and toks[i + 2][1] == "]"):
            verses.append({"verse": int(toks[i + 1][1].strip()), "words": []})
            i += 3
            continue
        if t[0] == "link":
            verses[-1]["words"].append({"text": t[1], "href": t[2]})
        i += 1
    # Drop an empty verse 1 in case a page does start with a marker.
    if not verses[0]["words"] and len(verses) > 1:
        verses.pop(0)
    return verses


def extract(path):
    with open(path, encoding="utf-8") as f:
        html = f.read()
    parser = MainTextParser()
    parser.feed(html)
    parser.close()

    m = DOC_RE.search(html)
    doc = m.group(1) if m else None
    cm = re.search(r"chapter=(\d+)", doc or "")
    return {
        "file": path,
        "doc": doc,
        "chapter": int(cm.group(1)) if cm else None,
        "verses": group_verses(parser.tokens),
    }


def main(argv):
    if len(argv) < 2:
        print(__doc__.strip(), file=sys.stderr)
        return 2
    chapters = []
    for path in argv[1:]:
        ch = extract(path)
        if not any(v["words"] for v in ch["verses"]):
            print(f"warning: no morph links found in {path}", file=sys.stderr)
        chapters.append(ch)
    json.dump(chapters, sys.stdout, ensure_ascii=False, indent=2)
    sys.stdout.write("\n")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))

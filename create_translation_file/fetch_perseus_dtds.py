#!/usr/bin/env python3
"""Download every DTD and entity file an XML document depends on, recursively.

Starts from the external identifiers in the document's DOCTYPE (the external
subset and the parameter entities declared in the internal subset), then reads
each downloaded file for further <!ENTITY % ... PUBLIC/SYSTEM ...> declarations,
resolving relative system IDs against the file that declares them.

Files are saved under OUTPUT_DIR/<host>/<path>, and OUTPUT_DIR/catalog.xml is
written: an OASIS XML catalog that maps each public ID and system URL to the
local copy, so parsers can resolve everything offline, e.g.

    XML_CATALOG_FILES=OUTPUT_DIR/catalog.xml xmllint --noout --valid --nonet FILE

Already-downloaded files are not fetched again. Waits about DELAY seconds
between requests.

Usage: fetch_dtds.py XML_FILE [OUTPUT_DIR]   (default: schema, next to XML_FILE)
"""

import os
import random
import re
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from xml.sax.saxutils import quoteattr

USER_AGENT = ("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) "
              "AppleWebKit/537.36 (KHTML, like Gecko) "
              "Chrome/155.0.0.0 Safari/537.36")
DELAY = 2.0
JITTER = 1.0
TIMEOUT = 60

# <!ENTITY % name PUBLIC "pubid" "sysid">  /  <!ENTITY % name SYSTEM "sysid">
# and the DOCTYPE's own external identifier.
EXTERNAL_ID = re.compile(
    r"""(?:<!ENTITY\s+%\s+[\w.:-]+|<!DOCTYPE\s+[\w.:-]+)\s+
        (?:PUBLIC\s+(?P<q1>["'])(?P<pub>.*?)(?P=q1)\s+(?P<q2>["'])(?P<sys1>.*?)(?P=q2)
          |SYSTEM\s+(?P<q3>["'])(?P<sys2>.*?)(?P=q3))""",
    re.VERBOSE | re.DOTALL)
COMMENT = re.compile(r"<!--.*?-->", re.DOTALL)


def find_ids(text):
    """Yield (public_id or None, system_id) for each external identifier."""
    for m in EXTERNAL_ID.finditer(COMMENT.sub("", text)):
        yield m.group("pub"), m.group("sys1") or m.group("sys2")


def local_path(out_dir, url):
    u = urllib.parse.urlsplit(url)
    return os.path.join(out_dir, u.netloc, u.path.lstrip("/"))


def read_doctype(xml_file):
    """Return the text of the document up to the end of its DOCTYPE."""
    with open(xml_file, encoding="utf-8", errors="replace") as f:
        head = f.read(64 * 1024)
    start = head.find("<!DOCTYPE")
    if start < 0:
        sys.exit(f"no DOCTYPE found in the first 64 KiB of {xml_file}")
    # The DOCTYPE ends at "]>" if it has an internal subset, else at ">".
    end = head.find("]>", start)
    return head[start: end + 2 if end >= 0 else len(head)]


def main(argv):
    if len(argv) not in (2, 3):
        print(__doc__.strip(), file=sys.stderr)
        return 2
    xml_file = argv[1]
    out_dir = argv[2] if len(argv) == 3 else os.path.join(
        os.path.dirname(os.path.abspath(xml_file)), "schema")

    queue = [(pub, sysid, None) for pub, sysid in find_ids(read_doctype(xml_file))]
    seen = set()
    catalog = []          # (public_id or None, url, local path)
    failed = []
    first = True

    while queue:
        pub, sysid, base = queue.pop(0)
        url = urllib.parse.urljoin(base, sysid) if base else sysid
        if not urllib.parse.urlsplit(url).scheme.startswith("http"):
            print(f"skipping non-HTTP system id {sysid!r}", file=sys.stderr)
            continue
        if url in seen:
            if pub:
                catalog.append((pub, url, local_path(out_dir, url)))
            continue
        seen.add(url)
        path = local_path(out_dir, url)

        if os.path.exists(path):
            print(f"have  {url}")
        else:
            if not first:
                time.sleep(max(0.0, DELAY + random.uniform(-JITTER, JITTER)))
            first = False
            print(f"fetch {url}")
            try:
                req = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
                with urllib.request.urlopen(req, timeout=TIMEOUT) as resp:
                    body = resp.read()
            except (urllib.error.URLError, OSError) as e:
                print(f"  failed: {e}", file=sys.stderr)
                failed.append((url, pub, str(e)))
                continue
            os.makedirs(os.path.dirname(path), exist_ok=True)
            with open(path + ".part", "wb") as f:
                f.write(body)
            os.replace(path + ".part", path)

        catalog.append((pub, url, path))
        with open(path, encoding="utf-8", errors="replace") as f:
            for child_pub, child_sys in find_ids(f.read()):
                queue.append((child_pub, child_sys, url))

    write_catalog(out_dir, catalog)

    print(f"\n{len(seen) - len(failed)} files in {out_dir}, catalog at "
          f"{os.path.join(out_dir, 'catalog.xml')}")
    if failed:
        print(f"{len(failed)} could not be fetched:", file=sys.stderr)
        for url, pub, err in failed:
            print(f"  {url}  ({pub or 'no public id'}): {err}", file=sys.stderr)
    return 0


def write_catalog(out_dir, entries):
    lines = ['<?xml version="1.0"?>',
             '<catalog xmlns="urn:oasis:names:tc:entity:xmlns:xml:catalog" prefer="public">']
    done = set()
    for pub, url, path in entries:
        rel = os.path.relpath(path, out_dir)
        if pub and ("public", pub) not in done:
            done.add(("public", pub))
            lines.append(f"  <public publicId={quoteattr(pub)} uri={quoteattr(rel)}/>")
        if ("system", url) not in done:
            done.add(("system", url))
            lines.append(f"  <system systemId={quoteattr(url)} uri={quoteattr(rel)}/>")
    lines.append("</catalog>")
    with open(os.path.join(out_dir, "catalog.xml"), "w", encoding="utf-8") as f:
        f.write("\n".join(lines) + "\n")


if __name__ == "__main__":
    sys.exit(main(sys.argv))

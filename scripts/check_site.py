#!/usr/bin/env python3
"""Check same-origin links in a generated Zola site without fetching any URLs."""

import argparse
from html.parser import HTMLParser
from pathlib import Path
import sys
import tomllib
from urllib.parse import quote, unquote, urljoin, urlsplit


class Page(HTMLParser):
    def __init__(self):
        super().__init__()
        self.anchors = set()
        self.links = []

    def handle_starttag(self, tag, attrs):
        attributes = dict(attrs)
        anchor = attributes.get("id")
        if anchor:
            self.anchors.add(anchor)
        if tag == "a" and attributes.get("name"):
            self.anchors.add(attributes["name"])
        for attribute in ("href", "src"):
            value = attributes.get(attribute)
            if value:
                self.links.append((self.getpos()[0], value))


def page_url(base_url, relative):
    path = relative.as_posix()
    if relative.name == "index.html":
        path = path.removesuffix("index.html")
    return urljoin(base_url, quote(path))


def local_target(root, base, url):
    prefix = base.path.rstrip("/")
    path = unquote(url.path)
    if prefix and path != prefix and not path.startswith(prefix + "/"):
        raise ValueError(f"URL is outside the site path {prefix}")
    target = root / path[len(prefix):].lstrip("/")
    if target.is_dir() or path.endswith("/"):
        target /= "index.html"
    target = target.resolve()
    if not target.is_relative_to(root):
        raise ValueError("URL resolves outside the output directory")
    if not target.is_file():
        raise ValueError("target file does not exist")
    return target


def check_site(root, base_url):
    base_url = base_url.rstrip("/") + "/"
    base = urlsplit(base_url)
    pages = {}
    for file in sorted(root.rglob("*.html")):
        page = Page()
        page.feed(file.read_text(encoding="utf-8"))
        page.close()
        pages[file] = page

    if root / "index.html" not in pages:
        print(f"Missing site entry point {root / 'index.html'}", file=sys.stderr)
        return 1

    count = 0
    errors = []
    for file, page in pages.items():
        relative = file.relative_to(root)
        source_url = page_url(base_url, relative)
        for line, link in page.links:
            try:
                url = urlsplit(urljoin(source_url, link))
                if origin(url) != origin(base):
                    continue
                count += 1
                target = local_target(root, base, url)
                fragment = unquote(url.fragment.partition(":~:")[0])
                if fragment and target in pages and fragment not in pages[target].anchors:
                    raise ValueError(f"anchor {fragment!r} does not exist")
            except ValueError as error:
                errors.append(f"{relative}:{line}: {link!r}: {error}")

    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print(f"Checked {count} internal links and asset references across {len(pages)} pages.")
    return 0


def origin(url):
    default_port = {"https": 443, "http": 80}.get(url.scheme)
    return url.scheme, url.hostname, url.port if url.port is not None else default_port


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, default=Path("public"), help="Zola output directory")
    parser.add_argument("--base-url", help="Base URL used by Zola for this build")
    args = parser.parse_args()
    if args.base_url:
        base_url = args.base_url
    else:
        with Path("zola.toml").open("rb") as config:
            base_url = tomllib.load(config)["base_url"]
    return check_site(args.output.resolve(), base_url)


if __name__ == "__main__":
    sys.exit(main())

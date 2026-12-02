"""Check the bilingual contract in the generated GitHub Pages artifact."""

import json
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import urljoin, urlsplit


ROOT = Path(__file__).resolve().parents[1]
SITE = ROOT / "site"
ORIGIN = "https://docs.watfaq.com"


class Page(HTMLParser):
    def __init__(self, path):
        super().__init__()
        self.elements = []
        self.feed(path.read_text(encoding="utf-8"))

    def handle_starttag(self, tag, attrs):
        self.elements.append((tag, dict(attrs)))


def check():
    pages = {path: Page(path) for path in SITE.rglob("*.html")}
    for path, page in pages.items():
        url = f"{ORIGIN}/{path.relative_to(SITE).as_posix()}"
        for tag, attrs in page.elements:
            link = attrs.get("href") or attrs.get("src")
            if not link:
                continue
            target = urlsplit(urljoin(url, link))
            if target.netloc != "docs.watfaq.com" or target.scheme != "https":
                continue
            dest = SITE / target.path.lstrip("/")
            if dest.is_dir():
                dest /= "index.html"
            assert dest.is_file(), (path, link)

    for lang in ("en", "zh"):
        root = SITE / "clash" / lang
        index = json.loads((root / "search.json").read_text(encoding="utf-8"))
        assert index["config"]["lang"] == [lang], lang
        locations = {item["location"] for item in index["items"]}
        for source in (ROOT / "docs" / lang).rglob("*.md"):
            stem = source.relative_to(ROOT / "docs" / lang).with_suffix("")
            route = stem.parent if stem.name == "index" else stem
            suffix = route.as_posix() + "/" if route.parts else ""
            assert suffix in locations, (lang, suffix)
            elements = pages[root / route / "index.html"].elements
            assert any(tag == "html" and attrs.get("lang") == lang for tag, attrs in elements)
            expected = {code: f"/clash/{code}/{suffix}" for code in ("en", "zh")}
            for tag in ("a", "link"):
                alternate = {
                    attrs["hreflang"]: attrs["href"]
                    for t, attrs in elements
                    if t == tag and "hreflang" in attrs
                }
                assert alternate == expected, (lang, suffix, tag)


if __name__ == "__main__":
    check()
    print("Bilingual site checks passed")

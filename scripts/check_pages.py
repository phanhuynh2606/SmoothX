"""Validate the static artifact as served at /SmoothX/."""
from html.parser import HTMLParser
from pathlib import Path
import re
import shutil
import subprocess
from urllib.parse import unquote, urljoin, urlsplit
import xml.etree.ElementTree as ET

SITE = Path(__file__).resolve().parents[1] / "site"
BASE = "https://phanhuynh2606.github.io/SmoothX/"


class Page(HTMLParser):
    def __init__(self):
        super().__init__()
        self.ids = set()
        self.links = []

    def handle_starttag(self, tag, attrs):
        for name, value in attrs:
            if name == "id":
                assert value not in self.ids, f"Duplicate ID: {value}"
                self.ids.add(value)
            elif name in ("src", "href"):
                self.links.append(value)


def check_link(source, value):
    assert value and not value.startswith("/") and "\\" not in value, value
    if value.startswith("https://"):
        return
    url = urlsplit(urljoin(BASE + source, value))
    assert url.path.startswith("/SmoothX/") and url.scheme == "https", value
    path = (SITE / unquote(url.path[len("/SmoothX/"):])).resolve()
    assert SITE in path.parents and path.is_file(), value
    if path == SITE / "index.html" and url.fragment:
        assert url.fragment in page.ids, value


page = Page()
page.feed((SITE / "index.html").read_text(encoding="utf-8"))
page.close()
assert {"demo", "download", "guide", "compare", "tiles", "widgetToggle", "expand", "middle", "charts"} <= page.ids
script = (SITE / "app.js").read_text(encoding="utf-8")
missing = set(re.findall(r"byId\('([^']+)'\)", script)) - page.ids
assert not missing, f"Missing demo elements: {missing}"
for link in page.links:
    check_link("index.html", link)

private = re.compile(r"(?i)(?:[a-z]:[\\/]users[\\/]|/home/|[\w.+-]+@[\w.-]+\.\w+|github_pat_|ghp_[a-z0-9]{20,})")
for path in SITE.rglob("*"):
    assert not path.is_symlink(), path
    if path.is_dir():
        continue
    if path.suffix == ".png":
        assert path.parent == SITE / "images", path
        with path.open("rb") as image:
            assert image.read(8) == b"\x89PNG\r\n\x1a\n", path
        continue
    assert path.suffix in {".html", ".css", ".js", ".svg"}, path
    content = path.read_text(encoding="utf-8")
    assert not private.search(content), f"Possible private data in {path}"
    if path.suffix == ".css":
        for url in re.findall(r"url\(([^)]+)\)", content):
            check_link(path.relative_to(SITE).as_posix(), url.strip(" '\""))
    elif path.suffix == ".svg":
        ET.parse(path)
    elif path.suffix == ".js" and shutil.which("node"):
        subprocess.run(["node", "--check", str(path)], check=True)

print("OK /SmoothX/ - HTML, links, assets, privacy scan, " +
      ("JS syntax" if shutil.which("node") else "JS syntax skipped (no Node)"))

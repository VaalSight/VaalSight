#!/usr/bin/env python3
"""Deterministic post-release metadata synchronizer for VaalSight.

Single source of truth for:
- release-meta.json
- bucket/vaalsight.json & packaging/scoop/vaalsight.json
- packaging/homebrew/vaalsight.rb
- packaging/winget/VaalSight.yaml & packaging/winget/manifests/v/VaalSight/VaalSight/<ver>/*.yaml
- assets/badges/release.svg & docs/sitemap.xml
- llms.txt, docs/llms.txt, docs/llms-full.txt
- README.md, README.pt-BR.md
- docs/index.html, docs/ingame.html, docs/compare.html, docs/safety.html, docs/download.html

Zero external dependencies (Python 3 stdlib only).
"""

from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import json
import pathlib
import re
import sys
from typing import Any

BANNED_TOKENS = [
    "538 KB",
    "336 KB",
    "0.54 MB",
    "PDBALTPATH",
    "SLSA v4",
    "MIT License",
    "Alt+Space",
    "cadeia de supply-chain",
    "blit de pixels",
    "blit de overlay",
    "0% (ZERO)",
    "0 crates (ZERO)",
]


def discover_urls(root: pathlib.Path) -> tuple[str, str]:
    scoop = json.loads((root / "bucket/vaalsight.json").read_text(encoding="utf-8"))
    repo_url = scoop["homepage"].rstrip("/")
    index_html = (root / "docs/index.html").read_text(encoding="utf-8")
    m = re.search(r'<link rel="canonical" href="([^"]+)"', index_html)
    if not m:
        raise ValueError("Could not find canonical site URL in docs/index.html")
    site_url = m.group(1).rstrip("/")
    return repo_url, site_url


def sha256_file(path: pathlib.Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(65536), b""):
            h.update(chunk)
    return h.hexdigest()


def fmt_kb(num_bytes: int, comma: bool = False) -> str:
    s = f"{num_bytes / 1024:.1f}"
    return s.replace(".", ",") if comma else s


def build_meta_from_assets(
    tag: str, date_str: str, assets_dir: pathlib.Path, repo_url: str
) -> dict[str, Any]:
    version = tag.lstrip("v")
    win_p = assets_dir / "VaalSight.exe"
    lin_p = assets_dir / "VaalSight-Linux-x64"
    mac_p = assets_dir / "VaalSight-macOS-arm64"

    for p in (win_p, lin_p, mac_p):
        if not p.is_file():
            raise FileNotFoundError(f"Missing release asset: {p}")

    win_bytes = win_p.stat().st_size
    lin_bytes = lin_p.stat().st_size
    mac_bytes = mac_p.stat().st_size

    return {
        "tag": f"v{version}",
        "version": version,
        "date": date_str,
        "release_url": f"{repo_url}/releases/tag/v{version}",
        "assets": {
            "windows": {
                "filename": "VaalSight.exe",
                "bytes": win_bytes,
                "kb": fmt_kb(win_bytes, comma=False),
                "kb_pt": fmt_kb(win_bytes, comma=True),
                "kb_round": f"{round(win_bytes / 1024)}KB",
                "sha256": sha256_file(win_p),
                "url": f"{repo_url}/releases/download/v{version}/VaalSight.exe",
            },
            "linux": {
                "filename": "VaalSight-Linux-x64",
                "bytes": lin_bytes,
                "kb": fmt_kb(lin_bytes, comma=False),
                "kb_pt": fmt_kb(lin_bytes, comma=True),
                "sha256": sha256_file(lin_p),
                "url": f"{repo_url}/releases/download/v{version}/VaalSight-Linux-x64",
            },
            "macos": {
                "filename": "VaalSight-macOS-arm64",
                "bytes": mac_bytes,
                "kb": fmt_kb(mac_bytes, comma=False),
                "kb_pt": fmt_kb(mac_bytes, comma=True),
                "sha256": sha256_file(mac_p),
                "url": f"{repo_url}/releases/download/v{version}/VaalSight-macOS-arm64",
            },
        },
    }


def read_cargo_version(root: pathlib.Path) -> str:
    cargo = (root / "vaalsight-rs/Cargo.toml").read_text(encoding="utf-8")
    m = re.search(r'^version\s*=\s*"([^"]+)"', cargo, re.M)
    if not m:
        raise ValueError("Could not find package version in vaalsight-rs/Cargo.toml")
    return m.group(1)


def write_scoop_manifests(root: pathlib.Path, meta: dict[str, Any], repo_url: str) -> None:
    win = meta["assets"]["windows"]
    manifest = {
        "version": meta["version"],
        "description": "Pure-Rust, zero-dependency overlay and Command Deck for Path of Exile 2 (0% idle GPU/VRAM).",
        "homepage": repo_url,
        "license": "GPL-3.0-or-later",
        "architecture": {
            "64bit": {
                "url": win["url"],
                "hash": win["sha256"],
            }
        },
        "bin": "VaalSight.exe",
        "checkver": "github",
        "autoupdate": {
            "architecture": {
                "64bit": {
                    "url": f"{repo_url}/releases/download/v$version/VaalSight.exe",
                    "hash": {
                        "url": f"{repo_url}/releases/download/v$version/SHA256SUMS.txt"
                    },
                }
            }
        },
    }
    rendered = json.dumps(manifest, indent=2) + "\n"
    for rel in ("bucket/vaalsight.json", "packaging/scoop/vaalsight.json"):
        p = root / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(rendered, encoding="utf-8")


def write_homebrew_cask(root: pathlib.Path, meta: dict[str, Any], repo_url: str) -> None:
    mac = meta["assets"]["macos"]
    content = f'''cask "vaalsight" do
  version "{meta["version"]}"
  sha256 "{mac["sha256"]}"

  url "{repo_url}/releases/download/v#{{version}}/VaalSight-macOS-arm64"
  name "VaalSight"
  desc "Pure-Rust, zero-dependency overlay for Path of Exile 2 (0% idle GPU/VRAM)"
  homepage "{repo_url}"

  depends_on macos: ">= :ventura"
  depends_on arch: :arm64

  binary "VaalSight-macOS-arm64", target: "vaalsight"

  caveats <<~EOS
    To enable global hotkeys & clipboard overlay over Path of Exile 2 (Metal):
      System Settings -> Privacy & Security -> Accessibility & Input Monitoring -> enable VaalSight.
    For read-only LAN Companion mode:
      vaalsight --companion --serve 0.0.0.0:47820
  EOS
end
'''
    p = root / "packaging/homebrew/vaalsight.rb"
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(content, encoding="utf-8")


def write_winget_manifests(
    root: pathlib.Path, meta: dict[str, Any], repo_url: str, site_url: str
) -> None:
    ver = meta["version"]
    win = meta["assets"]["windows"]
    sha_upper = win["sha256"].upper()
    org_url = repo_url.rsplit("/", 1)[0]

    singleton = f"""PackageIdentifier: VaalSight.VaalSight
PackageVersion: {ver}
PackageLocale: en-US
Publisher: VaalSight Contributors
PackageName: VaalSight
License: GPL-3.0-or-later
ShortDescription: Pure-Rust, zero-dependency overlay and Command Deck for Path of Exile 2 (0% idle GPU/VRAM).
Installers:
  - Architecture: x64
    InstallerType: portable
    Commands:
      - vaalsight
    InstallerUrl: {win["url"]}
    InstallerSha256: {sha_upper}
ManifestType: singleton
ManifestVersion: 1.6.0
"""
    (root / "packaging/winget/VaalSight.yaml").write_text(singleton, encoding="utf-8")

    mdir = root / "packaging/winget/manifests/v/VaalSight/VaalSight" / ver
    mdir.mkdir(parents=True, exist_ok=True)

    (mdir / "VaalSight.VaalSight.yaml").write_text(
        f"""PackageIdentifier: VaalSight.VaalSight
PackageVersion: {ver}
DefaultLocale: en-US
ManifestType: version
ManifestVersion: 1.9.0
""",
        encoding="utf-8",
    )

    (mdir / "VaalSight.VaalSight.installer.yaml").write_text(
        f"""PackageIdentifier: VaalSight.VaalSight
PackageVersion: {ver}
InstallerType: portable
Commands:
  - vaalsight
ReleaseDate: {meta["date"]}
Installers:
  - Architecture: x64
    InstallerUrl: {win["url"]}
    InstallerSha256: {sha_upper}
ManifestType: installer
ManifestVersion: 1.9.0
""",
        encoding="utf-8",
    )

    (mdir / "VaalSight.VaalSight.locale.en-US.yaml").write_text(
        f"""PackageIdentifier: VaalSight.VaalSight
PackageVersion: {ver}
PackageLocale: en-US
Publisher: VaalSight
PublisherUrl: {org_url}
PublisherSupportUrl: {repo_url}/issues
PackageName: VaalSight
PackageUrl: {site_url}/
License: GPL-3.0-or-later
LicenseUrl: {repo_url}/blob/main/LICENSE
ShortDescription: Pure-Rust, zero-dependency overlay and Command Deck for Path of Exile 2 (0% idle GPU/VRAM).
Description: Lightweight pure-Rust native overlay and Command Deck for Path of Exile 2 with item evaluation, live Trade 2 price checks, Waystone brick warnings, and read-only Client.txt campaign/Atlas tracking. Strict 1 key = 1 action, zero Chromium/Electron/Overwolf, and zero memory reading.
Tags:
  - path-of-exile-2
  - poe2
  - overlay
  - gaming
  - rust
ReleaseNotesUrl: {meta["release_url"]}
ManifestType: defaultLocale
ManifestVersion: 1.9.0
""",
        encoding="utf-8",
    )


def write_release_badge(root: pathlib.Path, meta: dict[str, Any]) -> None:
    p = root / "assets/badges/release.svg"
    if not p.is_file():
        return
    svg = p.read_text(encoding="utf-8")
    svg = re.sub(r"v\d+\.\d+\.\d+", meta["tag"], svg)
    p.write_text(svg, encoding="utf-8")


def write_sitemap(root: pathlib.Path, meta: dict[str, Any]) -> None:
    p = root / "docs/sitemap.xml"
    if not p.is_file():
        return
    lastmod = meta["date"]
    xml = p.read_text(encoding="utf-8")
    if "<lastmod>" in xml:
        xml = re.sub(r"<lastmod>[^<]+</lastmod>", f"<lastmod>{lastmod}</lastmod>", xml)
    else:
        xml = xml.replace("</loc><priority>", f"</loc><lastmod>{lastmod}</lastmod><priority>")
    p.write_text(xml, encoding="utf-8")


def find_latest_release_notes(root: pathlib.Path, tag: str) -> pathlib.Path | None:
    exact = root / f"docs/RELEASE_NOTES_{tag}.md"
    if exact.is_file():
        return exact
    candidates = sorted((root / "docs").glob("RELEASE_NOTES_v*.md"))
    return candidates[-1] if candidates else None


def sync_llms_files(root: pathlib.Path, meta: dict[str, Any], repo_url: str) -> None:
    win = meta["assets"]["windows"]
    lin = meta["assets"]["linux"]
    mac = meta["assets"]["macos"]
    tag = meta["tag"]

    llms_path = root / "llms.txt"
    txt = llms_path.read_text(encoding="utf-8")

    txt = re.sub(
        r"`\d+\.\d+ KB` Windows / `\d+\.\d+ KB` Linux / `\d+\.\d+ KB` macOS arm64",
        f"`{win['kb']} KB` Windows / `{lin['kb']} KB` Linux / `{mac['kb']} KB` macOS arm64",
        txt,
    )
    txt = re.sub(
        r"- \*\*Version\*\*: `v\d+\.\d+\.\d+` \(\[Release v\d+\.\d+\.\d+\]\([^)]+\)\)",
        f"- **Version**: `{tag}` ([Release {tag}]({meta['release_url']}))",
        txt,
    )
    txt = re.sub(
        r"- \*\*Measured `v\d+\.\d+\.\d+` Binary Sizes\*\*",
        f"- **Measured `{tag}` Binary Sizes**",
        txt,
    )
    txt = re.sub(
        r"(Windows x64 \(`VaalSight\.exe`[^)]*\): )`\d+\.\d+ KB` \(`\d[\d,]*` bytes\)",
        rf"\g<1>`{win['kb']} KB` (`{win['bytes']:,}` bytes)",
        txt,
    )
    txt = re.sub(
        r"(Linux x64 \(`VaalSight-Linux-x64`\): )`\d+\.\d+ KB` \(`\d[\d,]*` bytes\)",
        rf"\g<1>`{lin['kb']} KB` (`{lin['bytes']:,}` bytes)",
        txt,
    )
    txt = re.sub(
        r"(macOS Apple Silicon \(`VaalSight-macOS-arm64`[^)]*\): )`\d+\.\d+ KB` \(`\d[\d,]*` bytes\)",
        rf"\g<1>`{mac['kb']} KB` (`{mac['bytes']:,}` bytes)",
        txt,
    )

    notes_path = find_latest_release_notes(root, tag)
    if notes_path:
        notes_ver = notes_path.stem.replace("RELEASE_NOTES_", "")
        notes_line = (
            f"- [Release Notes {notes_ver}]({repo_url}/blob/main/docs/{notes_path.name}): "
            f"Curated {notes_ver} highlights, asset sizes, limitations, and verification commands."
        )
        txt = re.sub(r"^- \[Release Notes v\d+\.\d+\.\d+\]\([^\n]+$", notes_line, txt, flags=re.M)

    llms_path.write_text(txt, encoding="utf-8")
    (root / "docs/llms.txt").write_text(txt, encoding="utf-8")

    sections = [txt.rstrip()]
    readme_en = root / "README.md"
    if readme_en.is_file():
        sections.append(readme_en.read_text(encoding="utf-8").strip())
    if notes_path and notes_path.is_file():
        sections.append(notes_path.read_text(encoding="utf-8").strip())
    sec = root / "SECURITY.md"
    if sec.is_file():
        sections.append(sec.read_text(encoding="utf-8").strip())
    (root / "docs/llms-full.txt").write_text("\n\n---\n\n".join(sections) + "\n", encoding="utf-8")


def sync_readmes(root: pathlib.Path, meta: dict[str, Any]) -> None:
    win = meta["assets"]["windows"]
    lin = meta["assets"]["linux"]
    mac = meta["assets"]["macos"]
    tag = meta["tag"]

    en_path = root / "README.md"
    if en_path.is_file():
        txt = en_path.read_text(encoding="utf-8")
        txt = re.sub(r"v\d+\.\d+\.\d+", tag, txt)
        txt = re.sub(
            r"`\d+\.\d+ KB` portable Windows binary \(`\d+\.\d+ KB` Linux, `\d+\.\d+ KB` macOS arm64",
            f"`{win['kb']} KB` portable Windows binary (`{lin['kb']} KB` Linux, `{mac['kb']} KB` macOS arm64",
            txt,
        )
        txt = re.sub(
            r"(\*\*`VaalSight\.exe`\*\*\]\([^)]+\) \()`\d+\.\d+ KB`\)",
            rf"\g<1>`{win['kb']} KB`)",
            txt,
        )
        txt = re.sub(
            r"(\*\*`VaalSight-Linux-x64`\*\*\]\([^)]+\) \()`\d+\.\d+ KB`\)",
            rf"\g<1>`{lin['kb']} KB`)",
            txt,
        )
        txt = re.sub(
            r"(\*\*`VaalSight-macOS-arm64`\*\*\]\([^)]+\) \()`\d+\.\d+ KB`\)",
            rf"\g<1>`{mac['kb']} KB`)",
            txt,
        )
        txt = re.sub(
            r"\*\*`\d+\.\d+ KB`\*\* Win · \*\*`\d+\.\d+ KB`\*\* Linux · \*\*`\d+\.\d+ KB`\*\* macOS",
            f"**`{win['kb']} KB`** Win · **`{lin['kb']} KB`** Linux · **`{mac['kb']} KB`** macOS",
            txt,
        )
        en_path.write_text(txt, encoding="utf-8")

    pt_path = root / "README.pt-BR.md"
    if pt_path.is_file():
        txt = pt_path.read_text(encoding="utf-8")
        txt = re.sub(r"v\d+\.\d+\.\d+", tag, txt)
        txt = re.sub(
            r"Binário portátil de `\d+,\d+ KB` no Windows \(`\d+,\d+ KB` no Linux, `\d+,\d+ KB` no macOS arm64",
            f"Binário portátil de `{win['kb_pt']} KB` no Windows (`{lin['kb_pt']} KB` no Linux, `{mac['kb_pt']} KB` no macOS arm64",
            txt,
        )
        txt = re.sub(
            r"(\*\*`VaalSight\.exe`\*\*\]\([^)]+\) \()`\d+,\d+ KB`\)",
            rf"\g<1>`{win['kb_pt']} KB`)",
            txt,
        )
        txt = re.sub(
            r"(\*\*`VaalSight-Linux-x64`\*\*\]\([^)]+\) \()`\d+,\d+ KB`\)",
            rf"\g<1>`{lin['kb_pt']} KB`)",
            txt,
        )
        txt = re.sub(
            r"(\*\*`VaalSight-macOS-arm64`\*\*\]\([^)]+\) \()`\d+,\d+ KB`\)",
            rf"\g<1>`{mac['kb_pt']} KB`)",
            txt,
        )
        txt = re.sub(
            r"\*\*`\d+,\d+ KB`\*\* Win · \*\*`\d+,\d+ KB`\*\* Linux · \*\*`\d+,\d+ KB`\*\* macOS",
            f"**`{win['kb_pt']} KB`** Win · **`{lin['kb_pt']} KB`** Linux · **`{mac['kb_pt']} KB`** macOS",
            txt,
        )
        pt_path.write_text(txt, encoding="utf-8")


def update_jsonld_block(match: re.Match[str], meta: dict[str, Any]) -> str:
    data = json.loads(match.group(1))
    ver = meta["version"]
    tag = meta["tag"]
    win = meta["assets"]["windows"]
    lin = meta["assets"]["linux"]
    mac = meta["assets"]["macos"]

    def patch_node(node: dict[str, Any]) -> None:
        if node.get("@type") == "SoftwareApplication":
            node["softwareVersion"] = ver
            node["fileSize"] = win["kb_round"]
            node["datePublished"] = meta["date"]
        for key in ("name", "description"):
            if isinstance(node.get(key), str):
                val = re.sub(r"v\d+\.\d+\.\d+", tag, node[key])
                val = re.sub(
                    r"\d+\.\d+ KB \(Windows\) / \d+\.\d+ KB \(Linux\) / \d+\.\d+ KB \(macOS\)",
                    f"{win['kb']} KB (Windows) / {lin['kb']} KB (Linux) / {mac['kb']} KB (macOS)",
                    val,
                )
                node[key] = val

    if "@graph" in data and isinstance(data["@graph"], list):
        for item in data["@graph"]:
            if isinstance(item, dict):
                patch_node(item)
    elif isinstance(data, dict):
        patch_node(data)

    return '<script type="application/ld+json">\n' + json.dumps(data, indent=2, ensure_ascii=False) + "\n</script>"


def sync_html_pages(root: pathlib.Path, meta: dict[str, Any]) -> None:
    win = meta["assets"]["windows"]
    lin = meta["assets"]["linux"]
    mac = meta["assets"]["macos"]
    tag = meta["tag"]
    cargo_ver = read_cargo_version(root)

    for html_path in sorted((root / "docs").glob("*.html")):
        if html_path.name.startswith("google"):
            continue
        html = html_path.read_text(encoding="utf-8")

        html = re.sub(
            r'<script type="application/ld\+json">(.*?)</script>',
            lambda m: update_jsonld_block(m, meta),
            html,
            flags=re.S,
        )
        html = re.sub(r"v\d+\.\d+\.\d+", tag, html)

        html = re.sub(
            r"\d+\.\d+ KB on Windows \(\d+\.\d+ KB Linux, \d+\.\d+ KB macOS\)",
            f"{win['kb']} KB on Windows ({lin['kb']} KB Linux, {mac['kb']} KB macOS)",
            html,
        )
        html = re.sub(
            r"\d+\.\d+ KB \(Windows\) / \d+\.\d+ KB \(Linux\) / \d+\.\d+ KB \(macOS\)",
            f"{win['kb']} KB (Windows) / {lin['kb']} KB (Linux) / {mac['kb']} KB (macOS)",
            html,
        )
        html = re.sub(
            r"\d+\.\d+ KB Win · \d+\.\d+ KB Linux · \d+\.\d+ KB macOS",
            f"{win['kb']} KB Win · {lin['kb']} KB Linux · {mac['kb']} KB macOS",
            html,
        )
        html = re.sub(
            r"\d+\.\d+ KB Win / \d+\.\d+ KB Linux / \d+\.\d+ KB macOS",
            f"{win['kb']} KB Win / {lin['kb']} KB Linux / {mac['kb']} KB macOS",
            html,
        )
        html = re.sub(
            r"\(\d+,\d+ KB Linux · \d+,\d+ KB macOS\)",
            f"({lin['kb_pt']} KB Linux · {mac['kb_pt']} KB macOS)",
            html,
        )
        html = re.sub(
            r"\(\d+\.\d+ KB Linux · \d+\.\d+ KB macOS\)",
            f"({lin['kb']} KB Linux · {mac['kb']} KB macOS)",
            html,
        )

        html = re.sub(r"\d+\.\d+ KB no Windows", f"{win['kb']} KB no Windows", html)
        html = re.sub(r"\d+\.\d+ KB on Windows", f"{win['kb']} KB on Windows", html)
        html = re.sub(r'(<span class="(?:proof-val|ed-stat-num|behemoth-vs)">)\d+\.\d+ KB(</span>)', rf"\g<1>{win['kb']} KB\g<2>", html)
        html = re.sub(r'(<span class="ruler-val is-vs">)\d+\.\d+ KB \(Win\)(</span>)', rf"\g<1>{win['kb']} KB (Win)\g<2>", html)
        html = re.sub(r'(x64 · )\d+\.\d+ KB( · <span data-l="pt">Estável)', rf"\g<1>{win['kb']} KB\g<2>", html)
        html = re.sub(r'(x64 · )\d+\.\d+ KB( · <span data-l="pt">Beta)', rf"\g<1>{lin['kb']} KB\g<2>", html)
        html = re.sub(r'(Apple Silicon \(arm64\) · )\d+\.\d+ KB( · <span data-l="pt">Preview)', rf"\g<1>{mac['kb']} KB\g<2>", html)

        if html_path.name == "safety.html":
            html = re.sub(
                r'(<span class="toml-key">version</span> = <span class="toml-val">")[^"]+("</span>)',
                rf"\g<1>{cargo_ver}\g<2>",
                html,
            )

        html_path.write_text(html, encoding="utf-8")


def run_integrity_checks(root: pathlib.Path, meta: dict[str, Any]) -> None:
    if (root / "llms.txt").read_bytes() != (root / "docs/llms.txt").read_bytes():
        raise AssertionError("llms.txt and docs/llms.txt are not byte-identical")

    scoop_root = json.loads((root / "bucket/vaalsight.json").read_text(encoding="utf-8"))
    scoop_pkg = json.loads((root / "packaging/scoop/vaalsight.json").read_text(encoding="utf-8"))
    assert scoop_root == scoop_pkg, "bucket/vaalsight.json and packaging/scoop/vaalsight.json diverged"
    assert scoop_root["version"] == meta["version"], "Scoop version mismatch"
    assert scoop_root["architecture"]["64bit"]["hash"] == meta["assets"]["windows"]["sha256"], "Scoop hash mismatch"

    targets = [
        "README.md", "README.pt-BR.md", "CHANGELOG.md", "SECURITY.md",
        "CONTRIBUTING.md", "llms.txt", "docs/llms.txt", "docs/llms-full.txt",
        "docs/RELEASE_NOTES_v1.0.0.md", "docs/SIGNPATH_APPLICATION.md",
        "docs/index.html", "docs/ingame.html", "docs/compare.html",
        "docs/safety.html", "docs/download.html", "docs/vaalsight.js",
    ]
    for rel in targets:
        p = root / rel
        if not p.is_file():
            continue
        txt = p.read_text(encoding="utf-8")
        for b in BANNED_TOKENS:
            assert b not in txt, f"Stale/banned token {b!r} found in {rel}"

    for html_path in sorted((root / "docs").glob("*.html")):
        if html_path.name.startswith("google"):
            continue
        html = html_path.read_text(encoding="utf-8")
        for m in re.finditer(r'<script type="application/ld\+json">(.*?)</script>', html, re.S):
            json.loads(m.group(1))
        pt_count = len(re.findall(r'data-l="pt"', html))
        en_count = len(re.findall(r'data-l="en"', html))
        assert pt_count == en_count, f"PT/EN parity mismatch in {html_path}: pt={pt_count} en={en_count}"
        assert 'name="color-scheme" content="dark"' in html, f"Missing color-scheme meta in {html_path}"

    assert (root / "docs/robots.txt").is_file(), "Missing docs/robots.txt"
    assert (root / "docs/sitemap.xml").is_file(), "Missing docs/sitemap.xml"
    json.loads((root / "docs/manifest.webmanifest").read_text(encoding="utf-8"))


def main() -> int:
    parser = argparse.ArgumentParser(description="Synchronize VaalSight release metadata across site, LLMs, and packaging.")
    parser.add_argument("--tag", help="Release tag (e.g. v1.0.1)")
    parser.add_argument("--date", default=dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%d"), help="Release date YYYY-MM-DD")
    parser.add_argument("--assets-dir", type=pathlib.Path, help="Directory containing built release binaries")
    parser.add_argument("--meta", type=pathlib.Path, help="Existing release-meta.json to load instead of scanning assets")
    parser.add_argument("--write-meta", type=pathlib.Path, help="Path to write canonical release-meta.json")
    parser.add_argument("--root", type=pathlib.Path, default=pathlib.Path("."), help="Repository root directory")
    parser.add_argument("--check", action="store_true", help="Run full docs & manifest integrity checks after syncing")
    args = parser.parse_args()

    root = args.root.resolve()
    repo_url, site_url = discover_urls(root)
    if args.meta:
        meta = json.loads(args.meta.read_text(encoding="utf-8"))
    else:
        if not args.tag or not args.assets_dir:
            parser.error("Provide either --meta <file> OR both --tag <vX.Y.Z> and --assets-dir <dir>.")
        meta = build_meta_from_assets(args.tag, args.date, args.assets_dir, repo_url)

    if args.write_meta:
        out_meta = args.write_meta if args.write_meta.is_absolute() else (root / args.write_meta)
        out_meta.write_text(json.dumps(meta, indent=2) + "\n", encoding="utf-8")

    write_scoop_manifests(root, meta, repo_url)
    write_homebrew_cask(root, meta, repo_url)
    write_winget_manifests(root, meta, repo_url, site_url)
    write_release_badge(root, meta)
    write_sitemap(root, meta)
    sync_readmes(root, meta)
    sync_llms_files(root, meta, repo_url)
    sync_html_pages(root, meta)

    if args.check:
        run_integrity_checks(root, meta)

    print(f"Synced VaalSight {meta['tag']} ({meta['date']}) successfully.")
    return 0


if __name__ == "__main__":
    sys.exit(main())

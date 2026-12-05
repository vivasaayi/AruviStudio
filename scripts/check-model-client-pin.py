#!/usr/bin/env python3
"""Check both consumers and the checked-in, selectively vendored Git source."""
import hashlib
import json
from pathlib import Path
import sys
import re

root = Path(__file__).resolve().parent.parent
url = "https://github.com/vivasaayi/aruvi-model-client.git"

def fail(message):
    sys.exit(message)

pins = []
for directory in (root / "src-tauri", root / "validation/model-client-consumer"):
    manifest = (directory / "Cargo.toml").read_text()
    matches = re.findall(r'aruvi-model-client\s*=\s*\{\s*git\s*=\s*"' + re.escape(url) + r'"\s*,\s*rev\s*=\s*"([0-9a-f]{40})"\s*\}', manifest)
    if len(matches) != 1:
        fail("Client dependency must use the private Git URL and a full commit revision")
    revision = matches[0]
    lock = (directory / "Cargo.lock").read_text()
    packages = re.findall(r'(?ms)^\[\[package\]\]\n(.*?)(?=^\[\[package\]\]|\Z)', lock)
    packages = [p for p in packages if re.search(r'^name = "aruvi-model-client"$', p, re.M)]
    expected = f'source = "git+{url}?rev={revision}#{revision}"'
    if len(packages) != 1 or expected not in packages[0].splitlines():
        fail(f"Client lockfile pin mismatch: {directory}")
    pins.append(revision)
if len(set(pins)) != 1:
    fail("Studio and consumer client pins differ")
revision = pins[0]
config = (root / ".cargo/config.toml").read_text()
expected = f'[source."git+{url}?rev={revision}"]\ngit = "{url}"\nrev = "{revision}"\nreplace-with = "vendored-private-client"'
if expected not in config or '[source.vendored-private-client]\ndirectory = "vendor/private-client"' not in config:
    fail("Vendored source configuration does not match client pin")
package = root / "vendor/private-client/aruvi-model-client"
checksums = json.loads((package / ".cargo-checksum.json").read_text())["files"]
actual = {str(p.relative_to(package)) for p in package.rglob("*") if p.is_file()} - {".cargo-checksum.json"}
if actual != set(checksums):
    fail("Vendored client file list differs from checksums")
for name, digest in checksums.items():
    if hashlib.sha256((package / name).read_bytes()).hexdigest() != digest:
        fail(f"Vendored client checksum mismatch: {name}")
if (package / "LICENSE").read_bytes() != (root / "LICENSE").read_bytes():
    fail("Vendored client license differs from Studio license")
print("Studio, consumer, lockfiles and vendored client agree:", revision)

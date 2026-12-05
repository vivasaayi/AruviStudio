#!/usr/bin/env python3
"""Test the pin guard against changed pins and vendored source corruption."""
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import tempfile

with tempfile.TemporaryDirectory(prefix="aruvi-pin-check-") as directory:
    root = Path(directory)
    url = "https://github.com/vivasaayi/aruvi-model-client.git"
    revision = "a" * 40
    for path in (root / "src-tauri", root / "validation/model-client-consumer"):
        path.mkdir(parents=True)
        (path / "Cargo.toml").write_text(f'[dependencies]\naruvi-model-client = {{ git = "{url}", rev = "{revision}" }}\n')
        (path / "Cargo.lock").write_text(f'[[package]]\nname = "aruvi-model-client"\nsource = "git+{url}?rev={revision}#{revision}"\n')
    config = root / ".cargo/config.toml"
    config.parent.mkdir()
    config.write_text(f'[source."git+{url}?rev={revision}"]\ngit = "{url}"\nrev = "{revision}"\nreplace-with = "vendored-private-client"\n[source.vendored-private-client]\ndirectory = "vendor/private-client"\n')
    package = root / "vendor/private-client/aruvi-model-client"
    package.mkdir(parents=True)
    (root / "LICENSE").write_text("Fixture license\n")
    (package / "LICENSE").write_text("Fixture license\n")
    source = package / "lib.rs"
    source.write_text("original\n")
    checksums = {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in package.iterdir()}
    (package / ".cargo-checksum.json").write_text(json.dumps({"files": checksums, "package": None}))
    scripts = root / "scripts"
    scripts.mkdir()
    shutil.copyfile(Path(__file__).with_name("check-model-client-pin.py"), scripts / "check-model-client-pin.py")
    def check(success, message):
        result = subprocess.run(["python3", str(scripts / "check-model-client-pin.py")], capture_output=True, text=True)
        assert (result.returncode == 0) == success and message in result.stdout + result.stderr, (result.stdout, result.stderr)
    check(True, "agree")
    source.write_text("changed\n")
    check(False, "checksum mismatch")
    source.write_text("original\n")
    extra = package / "extra"
    extra.write_text("extra")
    check(False, "file list differs")
    extra.unlink()
    source.unlink()
    check(False, "file list differs")
    print("Client pin guard rejects mismatched or missing vendored files")

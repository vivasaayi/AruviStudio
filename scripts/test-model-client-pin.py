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
    consumer_manifest = root / "validation/model-client-consumer/Cargo.toml"
    original_manifest = consumer_manifest.read_text()
    consumer_manifest.write_text(original_manifest.replace(revision, "b" * 40))
    check(False, "lockfile pin mismatch")
    consumer_manifest.write_text(original_manifest)
    consumer_lock = root / "validation/model-client-consumer/Cargo.lock"
    original_lock = consumer_lock.read_text()
    consumer_lock.write_text(original_lock.replace(revision, "b" * 40))
    check(False, "lockfile pin mismatch")
    consumer_lock.write_text(original_lock)
    original_config = config.read_text()
    config.write_text(original_config.replace(revision, "b" * 40))
    check(False, "source configuration")
    config.write_text(original_config)
    source.write_text("changed\n")
    check(False, "checksum mismatch")
    source.write_text("original\n")
    extra = package / "extra"
    extra.write_text("extra")
    check(False, "file list differs")
    extra.unlink()
    source.unlink()
    check(False, "file list differs")
    print("Client pin guard rejects manifest, lockfile and configuration drift and vendored file changes")

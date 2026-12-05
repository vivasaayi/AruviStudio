#!/usr/bin/env python3
"""Check crates.io versions and checksums in Studio's two locked consumers.

This makes one sparse-index request per crate name and requires Python 3.11+.
It does not audit advisories or non-crates.io sources.
"""
import concurrent.futures
import json
import time
import tomllib
import urllib.request
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LOCKFILES = ('src-tauri/Cargo.lock', 'validation/model-client-consumer/Cargo.lock')
CRATES_IO = 'registry+https://github.com/rust-lang/crates.io-index'
MAX_ENTRY_BYTES = 16 * 1024 * 1024


def index_path(name):
    name = name.lower()
    if len(name) == 1:
        return '1/' + name
    if len(name) == 2:
        return '2/' + name
    if len(name) == 3:
        return '3/' + name[0] + '/' + name
    return name[:2] + '/' + name[2:4] + '/' + name


def check(item):
    name, locked = item
    error = None
    for attempt in range(3):
        try:
            req = urllib.request.Request(
                'https://index.crates.io/' + index_path(name),
                headers={'User-Agent': 'aruvi-lockfile-check/1.0'},
            )
            with urllib.request.urlopen(req, timeout=25) as response:
                content = response.read(MAX_ENTRY_BYTES + 1)
            if len(content) > MAX_ENTRY_BYTES:
                raise ValueError('index entry too large')
            rows = {}
            for row in map(json.loads, content.splitlines()):
                if row.get('name') == name:
                    if row['vers'] in rows:
                        raise ValueError('duplicate version in index')
                    rows[row['vers']] = row
            results = []
            for file, version, checksum in locked:
                row = rows.get(version)
                if not row or not isinstance(row.get('yanked'), bool) or row.get('cksum') != checksum:
                    results.append((file, name, version, 'missing-or-checksum-mismatch'))
                elif row['yanked']:
                    results.append((file, name, version, 'yanked'))
            return results
        except Exception as exc:
            error = type(exc).__name__
            if attempt < 2:
                time.sleep((attempt + 1) * 0.3)
    return [(file, name, version, 'fetch-failed:' + error) for file, version, _ in locked]


def main():
    packages = defaultdict(list)
    for file in LOCKFILES:
        count = 0
        for package in tomllib.loads((ROOT / file).read_text())['package']:
            if package.get('source') == CRATES_IO:
                packages[package['name']].append((file, package['version'], package.get('checksum')))
                count += 1
        if count == 0:
            raise SystemExit(f'No crates.io entries found in {file}')
    with concurrent.futures.ThreadPoolExecutor(max_workers=6) as pool:
        results = [result for group in pool.map(check, packages.items()) for result in group]
    print('registry package names checked:', len(packages))
    print('locked registry entries checked:', sum(map(len, packages.values())))
    for row in sorted(results):
        print(*row, sep=' | ')
    print('issues:', len(results))
    if results:
        raise SystemExit(1)


if __name__ == '__main__':
    main()

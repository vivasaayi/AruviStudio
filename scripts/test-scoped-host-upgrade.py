#!/usr/bin/env python3
"""Rehearse a scoped Model Host upgrade and rollback using copied local data.

This does not start or modify the selected existing host. The registry is
backed up using SQLite, and the selected model is cloned or copied into a
private temporary directory. Both supplied host binaries run on loopback with
fresh synthetic credentials. No registry records or model responses are printed.
"""
import argparse
import contextlib
import hashlib
import json
import os
from pathlib import Path
import secrets
import shutil
import signal
import sqlite3
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request
from urllib.parse import urlsplit

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--registry', type=Path, required=True, help='Existing SQLite registry to snapshot read-only')
parser.add_argument('--model-file', type=Path, required=True, help='Installed GGUF to copy, named MODEL_ID.gguf')
parser.add_argument('--model', required=True, help='Installed text model ID')
parser.add_argument('--candidate', type=Path, required=True, help='Candidate host binary supporting inference-only credentials')
parser.add_argument('--previous', type=Path, required=True, help='Previous host binary for the rollback check')
parser.add_argument('--worker', type=Path, required=True, help='Compatible local llama-server binary')
parser.add_argument('--memory-mb', type=int, default=8192)
args = parser.parse_args()
if os.name != 'posix':
    parser.error('This rehearsal requires POSIX process groups')
class RejectRedirects(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None


opener = urllib.request.build_opener(urllib.request.ProxyHandler({}), RejectRedirects())
phase = 'input validation'


def digest(path):
    value = hashlib.sha256()
    with path.open('rb') as source:
        while block := source.read(1024 * 1024): value.update(block)
    return value.digest()


def records(path):
    with contextlib.closing(sqlite3.connect(path)) as connection:
        if connection.execute('PRAGMA quick_check').fetchone()[0] != 'ok':
            raise ValueError('Registry integrity check failed')
        version = connection.execute('PRAGMA user_version').fetchone()[0]
        rows = connection.execute('SELECT id, definition, installation, downloaded_bytes, error FROM models ORDER BY id').fetchall()
    return version, rows


def stop(process):
    if process.poll() is None:
        process.terminate()
        try: process.wait(timeout=30)
        except subprocess.TimeoutExpired:
            # The fixture has its own session; stop its remaining workers too.
            os.killpg(process.pid, signal.SIGKILL)
            process.wait(timeout=10)
    try: os.killpg(process.pid, signal.SIGTERM)
    except ProcessLookupError: pass


def request(url, path, token, body=None):
    data = None if body is None else json.dumps(body).encode()
    req = urllib.request.Request(url + path, data=data, headers={'Authorization':'Bearer ' + token, 'Content-Type':'application/json'})
    with opener.open(req, timeout=240) as response: return json.load(response)


try:
    registry, source, candidate, previous, worker = (path.expanduser().resolve(strict=True) for path in
                                                       (args.registry, args.model_file, args.candidate, args.previous, args.worker))
    if not all(path.is_file() for path in (registry, source, candidate, previous, worker)):
        raise ValueError('Registry, model and binaries must be regular files')
    if not args.model or Path(args.model).name != args.model or source.name != args.model + '.gguf':
        raise ValueError('Model ID and GGUF filename do not match')
    if not 1024 <= args.memory_mb <= 131072:
        raise ValueError('Memory reservation must be between 1024 and 131072 MiB')
    admin, scoped = secrets.token_urlsafe(32), secrets.token_urlsafe(32)
    with tempfile.TemporaryDirectory(prefix='aruvi-host-upgrade-rehearsal-') as temporary:
        phase = 'registry snapshot'
        root = Path(temporary).resolve(); root.chmod(0o700); (root / 'models').mkdir()
        target = root / 'registry.sqlite'
        with contextlib.closing(sqlite3.connect(registry.as_uri() + '?mode=ro', uri=True)) as original, contextlib.closing(sqlite3.connect(target)) as copied:
            original.backup(copied)
        target.chmod(0o600)
        before = records(target)
        if not any(row[0] == args.model and row[2] == 'installed' for row in before[1]):
            raise ValueError('The selected model is not installed in the copied registry')
        print('Private registry snapshot passed integrity; selected model is registered.', flush=True)
        phase = 'model copy'
        copy = root / 'models' / source.name
        clone = subprocess.run(['/bin/cp', '-c', str(source), str(copy)], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL) if sys.platform == 'darwin' else None
        if clone is None or clone.returncode:
            copy.unlink(missing_ok=True); shutil.copyfile(source, copy)
        copy.chmod(0o600)
        if digest(source) != digest(copy): raise ValueError('Copied model checksum differs')
        print('Isolated model copy matches its source.', flush=True)
        env = {key:value for key, value in os.environ.items() if not key.startswith(('ARUVI_', 'MODEL_HOST_', 'HF_TOKEN', 'DYLD_', 'LD_'))}
        env.update(MODEL_HOST_BIND='127.0.0.1:0', MODEL_HOST_DATA=str(root), MODEL_HOST_LLAMA_BIN=str(worker),
                   MODEL_HOST_TOKEN=admin, MODEL_HOST_INFERENCE_TOKEN=scoped, MODEL_HOST_MAX_LOADED='1',
                   MODEL_HOST_MEMORY_MB=str(args.memory_mb), MODEL_HOST_LOAD_TIMEOUT_SECONDS='180', MODEL_HOST_REQUEST_TIMEOUT_SECONDS='180')

        def exercise(binary, limited):
            process = subprocess.Popen([str(binary)], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
            try:
                deadline, url = time.monotonic() + 50, None
                while time.monotonic() < deadline:
                    if process.poll() is not None: raise ValueError('Fixture host exited during startup')
                    try:
                        endpoint = json.loads((root / 'endpoint.json').read_text())
                        if endpoint.get('pid') == process.pid:
                            url = endpoint['url']; break
                    except (OSError, ValueError, KeyError): pass
                    time.sleep(.2)
                if not url: raise ValueError('Fixture host did not start on loopback')
                endpoint = urlsplit(url)
                if (endpoint.scheme != 'http' or endpoint.hostname != '127.0.0.1' or endpoint.port is None
                        or endpoint.username or endpoint.password or endpoint.path not in ('', '/')
                        or endpoint.query or endpoint.fragment):
                    raise ValueError('Fixture host did not start on loopback')
                if limited:
                    try: request(url, '/api/models', scoped)
                    except urllib.error.HTTPError as error:
                        if error.code != 403: raise
                    else: raise ValueError('Scoped credential reached management')
                token = scoped if limited else admin
                listing = request(url, '/v1/models', token)
                if not any(item.get('id') == args.model for item in listing.get('data', [])):
                    raise ValueError('Copied model is not advertised')
                result = request(url, '/v1/chat/completions', token, {'model':args.model, 'messages':[{'role':'user', 'content':'Reply with the single word READY.'}], 'max_tokens':64, 'temperature':0})
                if 'ready' not in result['choices'][0]['message']['content'].lower():
                    raise ValueError('Model did not answer the fixture prompt')
                print(('Candidate scoped' if limited else 'Prior host rollback') + ' discovery and real inference passed.', flush=True)
            finally:
                stop(process)

        phase = 'candidate scoped inference'
        exercise(candidate, True)
        phase = 'candidate registry verification'
        if records(target) != before: raise ValueError('Candidate changed copied registry records or version')
        phase = 'prior host rollback inference'
        exercise(previous, False)
        phase = 'rollback registry verification'
        if records(target) != before: raise ValueError('Previous host changed copied registry records or version')
        print('Candidate and prior host preserved all copied registry records; isolated rehearsal passed.', flush=True)
except (OSError, ValueError, KeyError, TypeError, sqlite3.Error, subprocess.SubprocessError, urllib.error.URLError) as error:
    print('Scoped host upgrade rehearsal failed during ' + phase + ' (' + type(error).__name__ + ').', file=sys.stderr)
    sys.exit(1)

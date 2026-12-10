#!/usr/bin/env python3
"""Exercise staging model-host network reconciliation with disposable containers."""
import json
import os
from pathlib import Path
import subprocess
import uuid

root = Path(__file__).resolve().parent.parent
suffix = uuid.uuid4().hex[:12]
project = 'aruvi-network-test-' + suffix
network = project + '-network'
unlabelled = project + '-unlabelled'
container = project + '-host'
image = os.environ.get('ARUVI_NETWORK_TEST_IMAGE', 'node:22-bookworm-slim')
script = root / 'scripts/reconcile-model-host-network.py'


def docker(*args):
    return subprocess.run(['docker', *args], check=True, text=True, capture_output=True).stdout.strip()


def run(*args, success=True):
    result = subprocess.run(['python3', str(script), *args], text=True, capture_output=True)
    if (result.returncode == 0) != success:
        raise AssertionError(f'Unexpected exit {result.returncode}: {result.stderr}')
    return result.stdout


def attached():
    info = json.loads(docker('container', 'inspect', container))[0]
    return network in info['NetworkSettings']['Networks']


def start():
    docker('run', '-d', '--rm', '--name', container, '--network', 'bridge', image, 'sleep', '300')


try:
    image_id = docker('image', 'inspect', image, '--format', '{{.Id}}')
    docker('network', 'create', '--label', f'com.docker.compose.project={project}', network)
    docker('network', 'create', unlabelled)
    start()
    args = ['--container', container, '--expected-image', image_id, '--network', network, '--expected-project', project]
    bad_network = args.copy()
    bad_network[5] = unlabelled
    run(*bad_network, success=False)
    run(*args[:-1], 'other-project', success=False)
    assert not attached()
    bad_image = args.copy()
    bad_image[3] = 'sha256:' + '0' * 64
    run(*bad_image, success=False)
    assert not attached()
    assert 'attached' in run(*args)
    assert attached()
    assert 'already attached' in run(*args)
    docker('stop', container)
    start()
    assert not attached()
    run(*args)
    assert attached()
    # The consumer resolves the host by container name after it is recreated.
    output = docker('run', '--rm', '--network', network, image, 'getent', 'hosts', container)
    assert container in output
    print('Model Host network: identity guards, idempotency, replacement recovery and DNS passed.')
finally:
    subprocess.run(['docker', 'stop', container], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    subprocess.run(['docker', 'network', 'rm', unlabelled], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    subprocess.run(['docker', 'network', 'rm', network], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)

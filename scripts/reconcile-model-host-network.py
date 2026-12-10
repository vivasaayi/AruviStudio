#!/usr/bin/env python3
"""Attach an explicitly identified Model Host to a Compose network, if needed."""
import argparse
import json
import re
import subprocess
import sys


def inspect(kind, value):
    result = subprocess.run(
        ['docker', kind, 'inspect', value], check=True, capture_output=True, text=True
    )
    objects = json.loads(result.stdout)
    if not isinstance(objects, list) or len(objects) != 1:
        raise ValueError(f'Expected exactly one {kind}')
    return objects[0]


def reconcile(container, expected_image, network, expected_project):
    if not re.fullmatch(r'sha256:[0-9a-f]{64}', expected_image):
        raise ValueError('Expected image must be a full sha256 image ID')
    host = inspect('container', container)
    target = inspect('network', network)
    if host.get('Image') != expected_image:
        raise ValueError('Model Host image does not match the configured image ID')
    if not host.get('State', {}).get('Running'):
        raise ValueError('Model Host is not running')
    if (target.get('Labels') or {}).get('com.docker.compose.project') != expected_project:
        raise ValueError('Network does not belong to the configured Compose project')
    if target.get('Driver') != 'bridge':
        raise ValueError('Expected a bridge network')
    host_id, network_id = host['Id'], target['Id']
    if not re.fullmatch(r'[0-9a-f]{64}', host_id) or not re.fullmatch(r'[0-9a-f]{64}', network_id):
        raise ValueError('Docker returned an invalid container or network ID')
    if any(item.get('NetworkID') == network_id for item in (host.get('NetworkSettings', {}).get('Networks') or {}).values()):
        return False
    # Use immutable inspected IDs, so replacement under the same name fails closed.
    result = subprocess.run(['docker', 'network', 'connect', network_id, host_id], capture_output=True, text=True)
    if result.returncode:
        raise ValueError('Docker could not attach the network: ' + result.stderr.strip())
    updated = inspect('container', host_id)
    if not any(item.get('NetworkID') == network_id for item in (updated.get('NetworkSettings', {}).get('Networks') or {}).values()):
        raise ValueError('Docker did not report the expected network attachment')
    return True


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--container', required=True)
    parser.add_argument('--expected-image', required=True)
    parser.add_argument('--network', required=True)
    parser.add_argument('--expected-project', required=True)
    args = parser.parse_args()
    try:
        changed = reconcile(args.container, args.expected_image, args.network, args.expected_project)
    except (ValueError, KeyError, json.JSONDecodeError, subprocess.SubprocessError, OSError) as exc:
        print(f'Model Host network reconciliation failed: {type(exc).__name__}: {exc}', file=sys.stderr)
        return 1
    print('Model Host network attached' if changed else 'Model Host network already attached')
    return 0


if __name__ == '__main__':
    sys.exit(main())

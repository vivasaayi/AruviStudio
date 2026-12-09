#!/usr/bin/env python3
"""Test template rollback and cross-server ordering using disposable containers."""
import concurrent.futures
import json
import os
from pathlib import Path
import secrets
import subprocess
import tempfile
import time
import urllib.request
import uuid

root = Path(__file__).resolve().parent.parent
image = os.environ.get('ARUVI_TEST_APP_IMAGE')
if not image:
    plan = json.loads(subprocess.check_output(['bash', 'scripts/env', 'worktree', 'plan'], cwd=root, text=True))
    image = plan['image']
name = 'aruvi-template-fixture-' + uuid.uuid4().hex
names = (name, name + '-second')
volume = name + '-data'
token = secrets.token_urlsafe(32)
owned = []
volume_owned = False

def docker(*args):
    return subprocess.check_output(['docker', *args], cwd=root, text=True).strip()

def ready(container):
    address = docker('port', container, '8787/tcp').splitlines()[0]
    if not address.startswith('127.0.0.1:'):
        raise RuntimeError('Fixture must publish on IPv4 loopback')
    base = 'http://' + address
    for _ in range(120):
        try:
            with urllib.request.urlopen(base + '/health', timeout=1) as response:
                if response.status == 200:
                    return base
        except OSError:
            time.sleep(.25)
    raise RuntimeError('Fixture did not become healthy')

def call(base, tool, arguments, *, expect_error=False):
    payload = {'jsonrpc': '2.0', 'id': 1, 'method': 'tools/call',
               'params': {'name': tool, 'arguments': arguments}}
    request = urllib.request.Request(base + '/api/mcp', data=json.dumps(payload).encode(),
        headers={'Content-Type': 'application/json', 'Authorization': 'Bearer ' + token})
    with urllib.request.urlopen(request, timeout=30) as response:
        data = json.load(response)
    if data.get('error') or not isinstance(data.get('result'), dict):
        raise RuntimeError('Unexpected JSON-RPC response')
    result = data['result']
    if bool(result.get('isError')) != expect_error:
        raise RuntimeError('Unexpected MCP action result')
    return None if expect_error else result['structuredContent']['result']

def database(js):
    return docker('exec', names[0], 'node', '--no-warnings', '-e',
        'const {DatabaseSync}=require("node:sqlite");'
        'const db=new DatabaseSync("/data/aruvi-studio.db");' + js + ';db.close()')

def counts():
    return json.loads(database('console.log(JSON.stringify(['
        'db.prepare("SELECT count(*) AS n FROM capabilities").get().n,'
        'db.prepare("SELECT count(*) AS n FROM work_items").get().n]))'))

try:
    for candidate in names:
        if subprocess.run(['docker', 'inspect', candidate], stdout=subprocess.DEVNULL,
                          stderr=subprocess.DEVNULL).returncode == 0:
            raise RuntimeError('Fixture container name already exists')
    if subprocess.run(['docker', 'volume', 'inspect', volume], stdout=subprocess.DEVNULL,
                      stderr=subprocess.DEVNULL).returncode == 0:
        raise RuntimeError('Fixture volume already exists')
    docker('volume', 'create', volume)
    volume_owned = True
    with tempfile.TemporaryDirectory(prefix='aruvi-template-env-') as directory:
        env_file = Path(directory) / 'environment.env'
        fd = os.open(env_file, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
        with os.fdopen(fd, 'w') as output:
            output.write('ARUVI_MOBILE_API_TOKEN=' + token + '\nARUVI_MCP_API_TOKEN=' + token + '\n')
        bases = []
        for candidate in names:
            docker('run', '--rm', '-d', '--name', candidate, '--env-file', str(env_file),
                   '-v', volume + ':/data', '--tmpfs', '/repositories:mode=1777',
                   '-p', '127.0.0.1::8787', image)
            owned.append(candidate)
            bases.append(ready(candidate))
    product = call(bases[0], 'catalog.products.create', {'name': 'Atomic template fixture'})
    area = call(bases[0], 'catalog.product_areas.create', {'productId': product['id'], 'name': 'Area'})
    baseline = counts()
    database('db.exec("CREATE TRIGGER test_failure BEFORE INSERT ON work_items '
             'WHEN NEW.work_item_type = \'test\' BEGIN SELECT RAISE(ABORT, \'injected failure\'); END")')
    action = {'action': 'apply_capability_template', 'arguments': {
        'product_area_id': area['id'], 'template_kind': 'operator_chapter', 'name': 'Fixture'}}
    call(bases[0], 'aruvi_catalog', action, expect_error=True)
    if counts() != baseline:
        raise RuntimeError('Failed template left partial records')
    database('db.exec("DROP TRIGGER test_failure")')
    created = call(bases[0], 'aruvi_catalog', action)
    if len(created['created_nodes']) != 4 or len(created['created_work_items']) != 2:
        raise RuntimeError('Retry returned an incomplete template')

    def create_other(index):
        action = {'action': 'apply_capability_template', 'arguments': {
            'product_area_id': area['id'], 'template_kind': 'operator_chapter', 'name': f'Concurrent {index}'}}
        return call(bases[index], 'aruvi_catalog', action)

    with concurrent.futures.ThreadPoolExecutor(max_workers=2) as executor:
        concurrent_results = list(executor.map(create_other, range(2)))
    if any(len(item['created_nodes']) != 4 or len(item['created_work_items']) != 2 for item in concurrent_results):
        raise RuntimeError('Concurrent template was incomplete')
    roots = [created['topic_node'], *(item['topic_node'] for item in concurrent_results)]
    if sorted(item['sort_order'] for item in roots) != [0, 1, 2]:
        raise RuntimeError('Concurrent template roots have incorrect sort order')
    if counts() != [baseline[0] + 15, baseline[1] + 6]:
        raise RuntimeError('Retry or concurrent requests persisted unexpected records')
    print('MCP template rollback, retry and two-server ordering passed')
finally:
    if owned:
        subprocess.run(['docker', 'rm', '-f', *owned], stdout=subprocess.DEVNULL,
                       stderr=subprocess.DEVNULL, check=False)
    if volume_owned:
        subprocess.run(['docker', 'volume', 'rm', volume], stdout=subprocess.DEVNULL,
                       stderr=subprocess.DEVNULL, check=False)

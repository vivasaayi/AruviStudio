#!/usr/bin/env python3
"""Exercise the real launchd manager and watcher with disposable services on macOS."""
import contextlib
import http.server
import json
import os
from pathlib import Path
import platform
import re
import secrets
import shlex
import shutil
import subprocess
import sys
import tempfile
import threading
import time
import urllib.error
import urllib.request

ROOT = Path(__file__).resolve().parent.parent
if platform.system() != 'Darwin':
    sys.exit('This integration fixture requires a macOS GUI launchd session')

plan = json.loads(subprocess.check_output(['bash', 'scripts/env', 'worktree', 'plan'], cwd=ROOT, text=True))
env_values = dict(line.split('=', 1) for line in (Path(plan['state']) / 'environment.env').read_text().splitlines() if line and not line.startswith('#') and '=' in line)
image = os.environ.get('ARUVI_TEST_APP_IMAGE') or env_values['APP_IMAGE']
fixture_token, first_token, second_token = (secrets.token_urlsafe(32) for _ in range(3))
suffix = secrets.token_hex(6)
container = plan['project'] + '-launchd-fixture-' + suffix
owned = False
opener = urllib.request.build_opener(urllib.request.ProxyHandler({}))


class ModelHost(http.server.BaseHTTPRequestHandler):
    def log_message(self, *_): pass

    def respond(self, status, value):
        body = json.dumps(value).encode()
        self.send_response(status); self.send_header('Content-Type', 'application/json')
        self.send_header('Content-Length', str(len(body))); self.end_headers(); self.wfile.write(body)

    def do_GET(self):
        if self.headers.get('Authorization') != 'Bearer ' + self.server.token: return self.respond(401, {})
        if self.path == '/api/models':
            self.server.scope_checks += 1
            return self.respond(403, {})
        if self.path == '/v1/models': return self.respond(200, {'data':[{'id':'fixture-coder', 'task':'text'}]})
        self.respond(404, {})

    def do_POST(self):
        if self.headers.get('Authorization') != 'Bearer ' + self.server.token: return self.respond(401, {})
        size = int(self.headers.get('Content-Length', '0'))
        if self.path != '/v1/chat/completions' or not 0 < size <= 65536: return self.respond(400, {})
        if json.loads(self.rfile.read(size)).get('model') != 'fixture-coder': return self.respond(400, {})
        self.respond(200, {'choices':[{'message':{'role':'assistant', 'content':self.server.answer}, 'finish_reason':'stop'}]})


def docker(*args):
    return subprocess.check_output(['docker', *args], cwd=ROOT, text=True).strip()


def write_private(path, content):
    temporary = path.with_name(path.name + '.new')
    fd = os.open(temporary, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
    with os.fdopen(fd, 'w') as output: output.write(content)
    os.replace(temporary, path)


def wait_for(check, message, timeout=60):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        try:
            result = check()
            if result: return result
        except (OSError, ValueError, KeyError, urllib.error.URLError): pass
        time.sleep(.25)
    raise RuntimeError(message)


hosts = [http.server.ThreadingHTTPServer(('127.0.0.1', 0), ModelHost) for _ in range(2)]
hosts[0].token, hosts[0].answer = first_token, 'first fixture response'
hosts[1].token, hosts[1].answer = second_token, 'rotated fixture response'
for host in hosts: host.scope_checks = 0
for host in hosts: threading.Thread(target=host.serve_forever, daemon=True).start()

try:
    with tempfile.TemporaryDirectory(prefix='aruvi-launchd-sync-', dir='/private/tmp') as directory, contextlib.ExitStack() as cleanup:
        base = Path(directory).resolve()
        home, studio, host = base / 'home', base / 'studio checkout', base / 'host checkout'
        studio_state, host_state = base / 'studio-state', base / 'host-state'
        for path in (home, studio_state, host_state): path.mkdir(mode=0o700)
        (studio / 'scripts').mkdir(parents=True); (host / 'scripts').mkdir(parents=True)
        shutil.copy2(ROOT / 'scripts/native-model-host-watcher', studio / 'scripts/native-model-host-watcher')
        shutil.copy2(ROOT / 'scripts/configure-native-model-host', studio / 'scripts/configure-native-model-host')
        project = 'aruvi-studio-worktree-' + suffix
        studio_plan = {'product':'aruvi-studio', 'environment':'worktree', 'project':project, 'source':str(studio), 'state':str(studio_state)}
        host_plan = {'state':str(host_state)}
        write_private(studio_state / 'plan.json', json.dumps(studio_plan))
        write_private(host_state / 'plan.json', json.dumps(host_plan))
        write_private(host_state / 'status.json', json.dumps({'registered':True, 'endpoint':{'url':f'http://127.0.0.1:{hosts[0].server_port}', 'pid':101}}))
        write_private(host_state / 'environment.env', 'MODEL_HOST_INFERENCE_TOKEN=' + first_token + '\n')
        for directory_path, state in ((studio, studio_state), (host, host_state)):
            script = directory_path / 'scripts' / 'env'
            script.write_text('#!/bin/sh\ncase "$2" in\n  plan) cat ' + shlex.quote(str(state / 'plan.json')) + ';;\n  status) cat ' + shlex.quote(str(state / 'status.json')) + ';;\n  *) exit 2;;\nesac\n')
            script.chmod(0o700)
        envfile = base / 'container.env'
        write_private(envfile, 'ARUVI_MOBILE_API_TOKEN=' + fixture_token + '\nARUVI_MCP_API_TOKEN=' + fixture_token + '\n')
        container_data = base / 'container-data'; container_data.mkdir(mode=0o700); container_data.chmod(0o777)
        if subprocess.run(['docker', 'inspect', container], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL).returncode == 0:
            raise RuntimeError('Fixture container name is already in use')
        docker('create', '--name', container, '--restart', 'no', '--env-file', str(envfile),
               '--mount', 'type=bind,source=' + str(container_data) + ',target=/data',
               '--tmpfs', '/repositories:mode=1777', '-p', '127.0.0.1::8787', image)
        owned = True
        cleanup.callback(lambda: subprocess.run(['docker', 'rm', '-f', container], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL))
        docker('start', container)
        address = docker('port', container, '8787/tcp').splitlines()[0]
        if not address.startswith('127.0.0.1:'): raise RuntimeError('Fixture endpoint is not loopback-only')
        endpoint = 'http://' + address
        def health():
            with opener.open(endpoint + '/health', timeout=2) as response: return response.status == 200
        wait_for(health, 'Studio fixture did not become healthy')
        write_private(studio_state / 'mcp.json', json.dumps({'endpoint':endpoint, 'token':fixture_token}))
        mcp_script = studio / 'scripts' / 'mcp'
        mcp_script.write_text('''#!/usr/bin/env python3
import json, pathlib, sys, urllib.request
p = pathlib.Path(__file__).resolve().parent.parent
c = json.loads((p / "../studio-state/mcp.json").read_text())
body = {"jsonrpc":"2.0", "id":1, "method":"tools/call", "params":{"name":sys.argv[2], "arguments":json.load(sys.stdin)}}
r = urllib.request.Request(c["endpoint"] + "/api/mcp", data=json.dumps(body).encode(), headers={"Authorization":"Bearer " + c["token"], "Content-Type":"application/json"})
with urllib.request.build_opener(urllib.request.ProxyHandler({})).open(r, timeout=25) as response: data = json.load(response)["result"]
if data.get("isError"): raise ValueError("fixture MCP error")
print(json.dumps(data["structuredContent"]))
''')
        mcp_script.chmod(0o700)
        user_env = dict(os.environ, HOME=str(home)); user_env.pop('ORG_DEV_ROOT', None)
        manager = [sys.executable, str(studio / 'scripts/native-model-host-watcher')]
        def manage(*args, check=True):
            result = subprocess.run(manager + list(args), env=user_env, cwd=studio, text=True, capture_output=True, timeout=30)
            if check and result.returncode: raise RuntimeError('Fixture watcher manager failed')
            return result
        label = 'com.aruvi.studio.host-sync.' + suffix
        service = f'gui/{os.getuid()}/{label}'
        plist = home / 'Library' / 'LaunchAgents' / (label + '.plist')
        def stop_service():
            manage('remove', check=False)
            result = subprocess.run(['/bin/launchctl', 'print', service], capture_output=True, text=True, timeout=20)
            if result.returncode == 0 and any(line.strip() == 'path = ' + str(plist) for line in result.stdout.splitlines()):
                subprocess.run(['/bin/launchctl', 'bootout', service], capture_output=True, timeout=20)
        cleanup.callback(stop_service)
        manage('install', '--host', str(host), '--model', 'fixture-coder', '--name', 'Launchd fixture', '--credential-scope', 'inference', '--poll-seconds', '1')
        def call(action, args):
            body = {'jsonrpc':'2.0', 'id':1, 'method':'tools/call', 'params':{'name':'aruvi_models', 'arguments':{'action':action, 'arguments':args}}}
            request = urllib.request.Request(endpoint + '/api/mcp', data=json.dumps(body).encode(), headers={'Authorization':'Bearer ' + fixture_token, 'Content-Type':'application/json'})
            with opener.open(request, timeout=10) as response: result = json.load(response)['result']
            if result.get('isError'): raise ValueError('Fixture MCP action failed')
            return result['structuredContent']['result']
        def provider_for(port):
            providers = [p for p in call('list_providers', {}) if p['name'] == 'Launchd fixture' and p['base_url'] == f'http://host.docker.internal:{port}/v1']
            return providers[0] if len(providers) == 1 else None
        first = wait_for(lambda: provider_for(hosts[0].server_port), 'Watcher did not configure the first host')
        if not hosts[0].scope_checks: raise RuntimeError('First host inference scope was not checked')
        def completion(provider, expected):
            result = call('run_model_chat_completion', {'provider_id':provider['id'], 'model':'fixture-coder', 'messages':[{'role':'user', 'content':'hello'}], 'max_tokens':16})
            return result['content'] == expected
        wait_for(lambda: completion(first, hosts[0].answer), 'First host inference failed')
        write_private(host_state / 'environment.env', 'MODEL_HOST_INFERENCE_TOKEN=' + second_token + '\n')
        write_private(host_state / 'status.json', json.dumps({'registered':True, 'endpoint':{'url':f'http://127.0.0.1:{hosts[1].server_port}', 'pid':102}}))
        second = wait_for(lambda: provider_for(hosts[1].server_port), 'Watcher did not follow host and token changes')
        if second['id'] != first['id']: raise RuntimeError('Watcher replaced the provider identity')
        wait_for(lambda: completion(second, hosts[1].answer), 'Rotated host inference failed')
        stdout_log = studio_state / 'native-host-sync.stdout.log'
        def configuration_events():
            events = []
            for line in stdout_log.read_text().splitlines():
                try: value = json.loads(line)
                except ValueError: continue
                if isinstance(value, dict) and value.get('provider_id') == second['id']: events.append(value)
            return events
        wait_for(lambda: (events := configuration_events()) and events[-1].get('base_url') == second['base_url'], 'Rotated watcher configuration did not finish')
        baseline_events = len(configuration_events())
        baseline_checks = hosts[1].scope_checks
        if not baseline_checks: raise RuntimeError('Rotated host inference scope was not checked')
        def service_pid():
            result = subprocess.run(['/bin/launchctl', 'print', service], capture_output=True, text=True, timeout=20)
            if result.returncode or not any(line.strip() == 'path = ' + str(plist) for line in result.stdout.splitlines()): return None
            match = re.search(r'^\s*pid = (\d+)\s*$', result.stdout, re.MULTILINE)
            return int(match.group(1)) if match else None
        previous_pid = wait_for(service_pid, 'Could not inspect the disposable watcher process')
        result = subprocess.run(['/bin/launchctl', 'kickstart', '-k', service], capture_output=True, text=True, timeout=20)
        if result.returncode: raise RuntimeError('Could not restart the disposable watcher')
        wait_for(lambda: (pid := service_pid()) and pid != previous_pid, 'Disposable watcher did not restart')
        wait_for(lambda: len(configuration_events()) > baseline_events and hosts[1].scope_checks > baseline_checks, 'Restarted watcher did not revalidate its scoped host')
        wait_for(lambda: provider_for(hosts[1].server_port) and completion(second, hosts[1].answer), 'Inference did not recover after watcher restart')
        baseline_events = len(configuration_events()); baseline_checks = hosts[1].scope_checks
        stderr_log = studio_state / 'native-host-sync.stderr.log'
        previous_errors = stderr_log.read_text().count('retrying')
        docker('stop', container)
        wait_for(lambda: stderr_log.read_text().count('retrying') > previous_errors, 'Watcher did not observe the Studio outage')
        docker('start', container)
        restarted_address = docker('port', container, '8787/tcp').splitlines()[0]
        if not restarted_address.startswith('127.0.0.1:'): raise RuntimeError('Restarted fixture endpoint is not loopback-only')
        endpoint = 'http://' + restarted_address
        write_private(studio_state / 'mcp.json', json.dumps({'endpoint':endpoint, 'token':fixture_token}))
        wait_for(health, 'Studio fixture did not recover')
        wait_for(lambda: len(configuration_events()) > baseline_events and hosts[1].scope_checks > baseline_checks, 'Watcher did not revalidate after Studio recovered')
        recovered = wait_for(lambda: provider_for(hosts[1].server_port), 'Provider did not recover after Studio restart')
        if recovered['id'] != first['id']: raise RuntimeError('Provider identity changed after persistent Studio restart')
        wait_for(lambda: completion(recovered, hosts[1].answer), 'Inference did not recover after Studio restart')
        status = json.loads(manage('status').stdout)
        if not status['installed'] or not status['registered_from_managed_file']: raise RuntimeError('Managed watcher status is incorrect')
        for log in (stdout_log, stderr_log, plist):
            if log.stat().st_mode & 0o077: raise RuntimeError('Watcher file permissions are not private')
            text = log.read_text()
            if any(token in text for token in (fixture_token, first_token, second_token)): raise RuntimeError('Fixture credential leaked to watcher logs or plist')
        manage('remove')
        status = json.loads(manage('status').stdout)
        if status['installed'] or status['registered']: raise RuntimeError('Disposable watcher did not stop cleanly')
        print('Real launchd manager and watcher followed a scoped simulated host and token rotation, kept the provider ID, recovered from watcher and persistent Studio restarts, and removed cleanly; logs and plist contained no fixture credentials.')
finally:
    if owned: subprocess.run(['docker', 'rm', '-f', container], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    for host in hosts: host.shutdown(); host.server_close()

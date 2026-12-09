#!/usr/bin/env python3
"""Exercise native-host provider recovery against an isolated Docker Studio."""
import contextlib
import http.server
import importlib.machinery
import io
import json
import os
from pathlib import Path
import secrets
import subprocess
import sys
import tempfile
import threading
import time
import urllib.error
import urllib.request
import uuid
from unittest import mock

ROOT = Path(__file__).resolve().parent.parent
helper = importlib.machinery.SourceFileLoader("host_sync_fixture", str(ROOT / "scripts/configure-native-model-host")).load_module()
plan = json.loads(subprocess.check_output(["bash", "scripts/env", "worktree", "plan"], cwd=ROOT, text=True))
values = dict(line.split("=", 1) for line in (Path(plan["state"]) / "environment.env").read_text().splitlines() if line and not line.startswith("#") and "=" in line)
image = os.environ.get("ARUVI_TEST_APP_IMAGE") or values["APP_IMAGE"]
name = f'{plan["project"]}-host-recovery-{uuid.uuid4().hex[:12]}'
token = secrets.token_urlsafe(32)
host_token = secrets.token_urlsafe(32)
rotated_host_token = secrets.token_urlsafe(32)
opener = urllib.request.build_opener(urllib.request.ProxyHandler({}), helper.RejectRedirects())
owned = False


class Host(http.server.BaseHTTPRequestHandler):
    def log_message(self, *_): pass

    def reply(self, status, value):
        body = json.dumps(value).encode()
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        if self.headers.get("Authorization") != "Bearer " + self.server.fixture_token:
            return self.reply(401, {})
        if self.path == "/v1/models":
            return self.reply(200, {"data": [{"id": self.server.fixture_model, "task": "text"}]})
        self.reply(404, {})

    def do_POST(self):
        if self.headers.get("Authorization") != "Bearer " + self.server.fixture_token:
            return self.reply(401, {})
        size = int(self.headers.get("Content-Length", "0"))
        if self.path != "/v1/chat/completions" or not 0 < size <= 65536:
            return self.reply(400, {})
        request = json.loads(self.rfile.read(size))
        if request.get("model") != "fixture-coder":
            return self.reply(400, {})
        self.reply(200, {"choices": [{"message": {"role": "assistant", "content": self.server.fixture_reply}, "finish_reason": "stop"}]})


def docker(*args):
    return subprocess.check_output(["docker", *args], cwd=ROOT, text=True).strip()


server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Host)
server.fixture_token, server.fixture_reply = host_token, "original host reply"
replacement = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Host)
replacement.fixture_token, replacement.fixture_reply = rotated_host_token, "replacement host reply"
server.fixture_model = replacement.fixture_model = "fixture-coder"
threads = [threading.Thread(target=host.serve_forever, daemon=True) for host in (server, replacement)]
for thread in threads: thread.start()
try:
    with tempfile.TemporaryDirectory(prefix="aruvi-host-recovery-") as directory:
        env_file = Path(directory) / "environment.env"
        env_file.write_text(f"ARUVI_MOBILE_API_TOKEN={token}\nARUVI_MCP_API_TOKEN={token}\n")
        env_file.chmod(0o600)
        docker("create", "--name", name, "--restart", "no", "--env-file", str(env_file),
               "--tmpfs", "/data:mode=1777", "--tmpfs", "/repositories:mode=1777",
               "-p", "127.0.0.1::8787", image)
        owned = True
        docker("start", name)
        address = docker("port", name, "8787/tcp").splitlines()[0]
        if not address.startswith("127.0.0.1:"):
            raise RuntimeError("Fixture is not bound to loopback")
        base = "http://" + address
        deadline = time.monotonic() + 90
        while True:
            try:
                with opener.open(base + "/health", timeout=2) as response:
                    if response.status == 200: break
            except (OSError, urllib.error.URLError): pass
            if time.monotonic() >= deadline: raise RuntimeError("Fixture did not become healthy")
            time.sleep(.25)

        def call(action, arguments):
            body = {"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {
                "name": "aruvi_models", "arguments": {"action": action, "arguments": arguments}}}
            request = urllib.request.Request(base + "/api/mcp", data=json.dumps(body).encode(),
                headers={"Authorization": "Bearer " + token, "Content-Type": "application/json", "Accept": "application/json"})
            with opener.open(request, timeout=30) as response: result = json.load(response)["result"]
            if result.get("isError"): raise RuntimeError("Fixture MCP action failed: " + action)
            return result["structuredContent"]["result"]

        steps = []
        host_state = [(server.server_port, host_token, 1)]
        def poll(_):
            providers = call("list_providers", {})
            models = call("list_model_definitions", {})
            providers = [p for p in providers if p["name"] == "Recovery fixture"]
            if not steps:
                model = next(m for m in models if m["provider_id"] == providers[0]["id"] and m["name"] == "fixture-coder")
                call("delete_model_definition", {"id": model["id"]})
                steps.append("deleted model")
            elif len(steps) == 2:
                assert any(m["provider_id"] == providers[0]["id"] and m["name"] == "fixture-coder" for m in models)
                call("delete_provider", {"id": providers[0]["id"]})
                steps.append("deleted provider")
            elif len(steps) == 4:
                assert len(providers) == 1
                assert any(m["provider_id"] == providers[0]["id"] and m["name"] == "fixture-coder" for m in models)
                reply = call("run_model_chat_completion", {"provider_id": providers[0]["id"], "model": "fixture-coder",
                    "messages": [{"role": "user", "content": "hello"}], "max_tokens": 16})
                assert reply["content"] == "original host reply"
                host_state[0] = (replacement.server_port, rotated_host_token, 2)
                steps.append("changed host endpoint and credential")
            elif len(steps) == 5:
                assert providers[0]["base_url"] == f"http://host.docker.internal:{replacement.server_port}/v1"
                reply = call("run_model_chat_completion", {"provider_id": providers[0]["id"], "model": "fixture-coder",
                    "messages": [{"role": "user", "content": "hello"}], "max_tokens": 16})
                assert reply["content"] == "replacement host reply"
                expected = {"provider_id": providers[0]["id"], "provider": "Recovery fixture",
                            "base_url": providers[0]["base_url"], "model": "fixture-coder"}
                model = next(m for m in models if m["provider_id"] == providers[0]["id"] and m["name"] == "fixture-coder")
                for action, record_id, message in (("update_provider", providers[0]["id"], "provider is disabled"),
                                                   ("update_model_definition", model["id"], "model is disabled")):
                    call(action, {"id": record_id, "enabled": False})
                    for operation in (lambda: helper.probe_studio(expected),
                                      lambda: helper.configure(replacement.server_port, rotated_host_token, "fixture-coder", "Recovery fixture")):
                        try:
                            operation()
                            raise AssertionError("Disabled record was accepted")
                        except helper.SetupError as error:
                            assert message in str(error)
                    listing = call("list_providers" if action == "update_provider" else "list_model_definitions", {})
                    assert next(item for item in listing if item["id"] == record_id)["enabled"] is False
                    call(action, {"id": record_id, "enabled": True})
                helper.probe_studio(expected)
                replacement.fixture_model = "other-model"
                try:
                    helper.probe_host_model(replacement.server_port, rotated_host_token, "fixture-coder")
                    raise AssertionError("Missing host model was accepted")
                except helper.SetupError as error:
                    assert "not an installed text model" in str(error)
                replacement.fixture_model = "fixture-coder"
                helper.probe_host_model(replacement.server_port, rotated_host_token, "fixture-coder")
                raise KeyboardInterrupt()
            else:
                steps.append("recovery pending")

        arguments = ["configure-native-model-host", ".", "--watch", "--poll-seconds", "1", "--model", "fixture-coder", "--name", "Recovery fixture"]
        with mock.patch.object(sys, "argv", arguments), mock.patch.object(helper, "mcp", side_effect=call), \
             mock.patch.object(helper, "read_host_state", side_effect=lambda *_: host_state[0]), \
             mock.patch.object(helper.time, "sleep", side_effect=poll), \
             contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
            try: helper.main()
            except KeyboardInterrupt: pass
        if len(steps) != 5: raise RuntimeError("Recovery fixture did not finish")
        print("Isolated Docker Studio restored deleted records, followed host changes, respected disabled records, and detected a missing host model.")
finally:
    for host in (server, replacement): host.shutdown(); host.server_close()
    for thread in threads: thread.join()
    if owned and subprocess.run(["docker", "rm", "--force", name], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL).returncode != 0:
        raise RuntimeError("Failed to remove disposable Studio fixture")

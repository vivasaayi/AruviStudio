#!/usr/bin/env python3
"""Regression checks for native host restart synchronization."""
import contextlib
import http.server
import importlib.machinery
import io
import json
from pathlib import Path
import sys
import subprocess
import tempfile
import threading
import unittest
import urllib.error
from unittest import mock

loader = importlib.machinery.SourceFileLoader("configure_native_model_host", str(Path(__file__).with_name("configure-native-model-host")))
module = loader.load_module()


class WatchTests(unittest.TestCase):
    def test_host_status_process_identity_is_optional_and_validated(self):
        with tempfile.TemporaryDirectory() as directory:
            Path(directory, "environment.env").write_text("MODEL_HOST_TOKEN=synthetic-token\n")
            plan = json.dumps({"state": directory})
            def status(pid):
                endpoint = {"url": "http://127.0.0.1:10001"}
                if pid is not None: endpoint["pid"] = pid
                return json.dumps({"registered": True, "endpoint": endpoint})
            with mock.patch.object(module.subprocess, "check_output", side_effect=[plan, status(None), plan, status(101), plan, status("bad")]):
                self.assertEqual(module.read_host_state(Path("."), "worktree"), (10001, "synthetic-token", None))
                self.assertEqual(module.read_host(Path("."), "worktree"), (10001, "synthetic-token"))
                with self.assertRaises(module.SetupError): module.read_host_state(Path("."), "worktree")

    def test_inference_scope_uses_only_explicit_credential(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory, "environment.env")
            path.write_text("MODEL_HOST_TOKEN=synthetic-admin\nMODEL_HOST_INFERENCE_TOKEN=synthetic-inference\n")
            plan = json.dumps({"state": directory})
            status = json.dumps({"registered": True, "endpoint": {"url": "http://127.0.0.1:10001"}})
            with mock.patch.object(module.subprocess, "check_output", side_effect=[plan, status, plan, status, plan, status]):
                self.assertEqual(module.read_host_state(Path("."), "worktree", "inference"), (10001, "synthetic-inference", None))
                self.assertEqual(module.read_host_state(Path("."), "worktree", "management"), (10001, "synthetic-admin", None))
                path.write_text("MODEL_HOST_TOKEN=synthetic-admin\n")
                with self.assertRaisesRegex(module.SetupError, "inference token is not configured"):
                    module.read_host_state(Path("."), "worktree", "inference")

    def test_two_value_reader_forwards_explicit_scope(self):
        with mock.patch.object(module, "read_host_state", return_value=(1234, "synthetic-token", 99)) as reader:
            self.assertEqual(module.read_host(Path("."), "worktree", "inference"), (1234, "synthetic-token"))
            reader.assert_called_once_with(Path("."), "worktree", "inference")

    def test_scope_verification_rejects_management_and_unknown_tokens(self):
        class Handler(http.server.BaseHTTPRequestHandler):
            def do_GET(self):
                status = {"Bearer synthetic-inference": 403, "Bearer synthetic-admin": 200}.get(self.headers.get("Authorization"), 401)
                self.send_response(status); self.end_headers()
            def log_message(self, *_): pass
        server = http.server.HTTPServer(("127.0.0.1", 0), Handler)
        thread = threading.Thread(target=server.serve_forever, daemon=True); thread.start()
        try:
            module.verify_inference_scope(server.server_port, "synthetic-inference")
            for token in ["synthetic-admin", "synthetic-unknown"]:
                with self.assertRaises(module.SetupError) as error:
                    module.verify_inference_scope(server.server_port, token)
                self.assertNotIn(token, str(error.exception))
        finally:
            server.shutdown(); server.server_close(); thread.join()

    def test_scope_verification_does_not_follow_redirect(self):
        requests = []
        class Target(http.server.BaseHTTPRequestHandler):
            def do_GET(self):
                requests.append(self.headers.get("Authorization")); self.send_response(403); self.end_headers()
            def log_message(self, *_): pass
        target = http.server.HTTPServer(("127.0.0.1", 0), Target)
        class Source(http.server.BaseHTTPRequestHandler):
            def do_GET(self):
                self.send_response(302); self.send_header("Location", f"http://127.0.0.1:{target.server_port}/stolen"); self.end_headers()
            def log_message(self, *_): pass
        source = http.server.HTTPServer(("127.0.0.1", 0), Source)
        threads = [threading.Thread(target=server.serve_forever, daemon=True) for server in (source, target)]
        for thread in threads: thread.start()
        try:
            with self.assertRaises(module.SetupError): module.verify_inference_scope(source.server_port, "synthetic-token")
            self.assertEqual(requests, [])
        finally:
            for server in (source, target): server.shutdown(); server.server_close()
            for thread in threads: thread.join()

    def test_scope_is_verified_before_provider_configuration(self):
        with mock.patch.object(sys, "argv", ["configure-native-model-host", ".", "--credential-scope", "inference"]), \
             mock.patch.object(module, "read_host_state", return_value=(10001, "synthetic-inference", 101)), \
             mock.patch.object(module, "verify_inference_scope", side_effect=module.SetupError("not scoped")), \
             mock.patch.object(module, "configure") as configure, \
             contextlib.redirect_stderr(io.StringIO()):
            self.assertEqual(module.main(), 1)
        configure.assert_not_called()

    def test_discovery_does_not_forward_token_on_redirect(self):
        requests = []
        class Target(http.server.BaseHTTPRequestHandler):
            def do_GET(self):
                requests.append(self.headers.get("Authorization"))
                self.send_response(200); self.end_headers()
            def log_message(self, *_): pass
        target = http.server.HTTPServer(("127.0.0.1", 0), Target)
        class Source(http.server.BaseHTTPRequestHandler):
            def do_GET(self):
                self.send_response(302)
                self.send_header("Location", f"http://127.0.0.1:{target.server_port}/stolen")
                self.end_headers()
            def log_message(self, *_): pass
        source = http.server.HTTPServer(("127.0.0.1", 0), Source)
        threads = [threading.Thread(target=server.serve_forever, daemon=True) for server in (source, target)]
        for thread in threads: thread.start()
        try:
            with self.assertRaises(urllib.error.HTTPError):
                module.fetch_discovery(source.server_port, "synthetic-token")
            self.assertEqual(requests, [])
        finally:
            for server in (source, target): server.shutdown(); server.server_close()
            for thread in threads: thread.join()

    def test_oversized_discovery_is_rejected(self):
        response = mock.MagicMock()
        response.__enter__.return_value.read.return_value = b"x" * (2 * 1024 * 1024 + 1)
        with mock.patch.object(module.urllib.request, "build_opener") as opener:
            opener.return_value.open.return_value = response
            with self.assertRaisesRegex(module.SetupError, "too large"):
                module.fetch_discovery(10001, "synthetic-token")

    def test_slow_discovery_is_cancelled_without_exposing_token(self):
        release = threading.Event()
        class Slow(http.server.BaseHTTPRequestHandler):
            def do_GET(self):
                self.send_response(200)
                self.send_header("Content-Length", "1000")
                self.end_headers()
                self.wfile.write(b"{")
                self.wfile.flush()
                release.wait(3)
            def log_message(self, *_): pass
        server = http.server.HTTPServer(("127.0.0.1", 0), Slow)
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        try:
            with self.assertRaises(subprocess.TimeoutExpired) as error:
                module.discover_host(server.server_port, "synthetic-private-token", timeout=0.5)
            self.assertNotIn("synthetic-private-token", str(error.exception))
        finally:
            release.set()
            server.shutdown()
            server.server_close()
            thread.join()

    def test_known_configuration_error_is_actionable_without_exposing_token(self):
        with mock.patch.object(sys, "argv", ["configure-native-model-host", ".", "--model", "fixture"]), \
             mock.patch.object(module, "read_host_state", return_value=(10001, "synthetic-token", 101)), \
             mock.patch.object(module, "configure", side_effect=module.SetupError("Requested model is not an installed text model on the selected host")), \
             contextlib.redirect_stderr(io.StringIO()) as errors:
            self.assertEqual(module.main(), 1)
        self.assertIn("not an installed text model", errors.getvalue())
        self.assertNotIn("synthetic-token", errors.getvalue())

    def test_refresh_restores_host_completion_profile_and_rejects_other_urls(self):
        existing = {"id": "provider", "name": "Fixture", "provider_type": "openai_compatible", "protocol": "openai_compatible", "base_url": "http://host.docker.internal:10001/v1", "completion_profile": "openai_reasoning", "enabled": True}
        def action(name, args):
            if name == "list_providers": return [existing]
            if name == "update_provider": return {"id": "provider", "name": "Fixture"}
            if name == "discover_provider_models": return {"models": [{"id": "coding"}]}
            if name == "list_model_definitions": return [{"provider_id": "provider", "name": "coding", "enabled": True}]
            raise AssertionError(name)
        discovery = {"data": [{"id": "coding", "task": "text"}]}
        with mock.patch.object(module, "discover_host", return_value=discovery), mock.patch.object(module, "mcp", side_effect=action) as mcp:
            module.configure(10002, "synthetic-token", "coding", "Fixture")
            update = next(call.args[1] for call in mcp.call_args_list if call.args[0] == "update_provider")
            self.assertEqual(update["completion_profile"], "standard")
            self.assertEqual(update["base_url"], "http://host.docker.internal:10002/v1")
            self.assertEqual(update["auth_secret_ref"], "synthetic-token")
            mcp.reset_mock()
            module.configure(10002, "synthetic-token", "coding", "Fixture", rotate_credential=False)
            update = next(call.args[1] for call in mcp.call_args_list if call.args[0] == "update_provider")
            self.assertNotIn("auth_secret_ref", update)
            for address in ["http://host.docker.internal.evil:10001/v1", "http://host.docker.internal:10001/other", "http://user@host.docker.internal:10001/v1", "http://host.docker.internal:10001/v1?secret=1"]:
                existing["base_url"] = address
                mcp.reset_mock()
                with self.assertRaises(ValueError):
                    module.configure(10002, "synthetic-token", "coding", "Fixture")
                self.assertFalse(any(call.args[0] == "update_provider" for call in mcp.call_args_list))
            discovery["data"][0]["task"] = "speech"
            mcp.reset_mock()
            with self.assertRaises(ValueError):
                module.configure(10002, "synthetic-token", "coding", "Fixture")
            mcp.assert_not_called()

    def test_retries_outage_and_updates_only_when_connection_changes(self):
        states = [(10001, "synthetic-one", 101), (10001, "synthetic-one", 101), OSError("synthetic-secret"), (10002, "synthetic-two", 102)]
        def state(*_):
            value = states.pop(0)
            if isinstance(value, Exception):
                raise value
            return value
        def stop_after_four_sleeps(_):
            if not states:
                raise KeyboardInterrupt()
        result = {"provider": "Fixture", "base_url": "http://host.docker.internal:10001/v1", "model": "coding"}
        with mock.patch.object(sys, "argv", ["configure-native-model-host", ".", "--watch", "--poll-seconds", "1"]), \
             mock.patch.object(module, "read_host_state", side_effect=state), \
             mock.patch.object(module, "configure", return_value=result) as configure, \
             mock.patch.object(module, "probe_studio") as probe, \
             mock.patch.object(module, "probe_host_model") as host_probe, \
             mock.patch.object(module.time, "sleep", side_effect=stop_after_four_sleeps), \
             contextlib.redirect_stdout(io.StringIO()) as output, contextlib.redirect_stderr(io.StringIO()) as errors:
            with self.assertRaises(KeyboardInterrupt):
                module.main()
        self.assertEqual(configure.call_count, 2)
        self.assertEqual(probe.call_count, 1)
        host_probe.assert_called_once_with(10001, "synthetic-one", "qwen25-coder-15b-q4")
        self.assertEqual([call.args[:2] for call in configure.call_args_list], [(10001, "synthetic-one"), (10002, "synthetic-two")])
        self.assertEqual([call.kwargs["rotate_credential"] for call in configure.call_args_list], [True, True])
        self.assertIn("retrying", errors.getvalue())
        self.assertNotIn("synthetic-secret", errors.getvalue() + output.getvalue())
        self.assertNotIn("synthetic-one", errors.getvalue() + output.getvalue())
        self.assertNotIn("synthetic-two", errors.getvalue() + output.getvalue())

    def test_failed_refresh_is_retried_even_if_endpoint_is_unchanged(self):
        state = (10002, "synthetic-token", 101)
        with mock.patch.object(sys, "argv", ["configure-native-model-host", ".", "--watch", "--poll-seconds", "1"]), \
             mock.patch.object(module, "read_host_state", return_value=state), \
             mock.patch.object(module, "configure", side_effect=[OSError("private"), {"provider": "Fixture"}]) as configure, \
             mock.patch.object(module.time, "sleep", side_effect=[None, KeyboardInterrupt()]), \
             contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
            with self.assertRaises(KeyboardInterrupt):
                module.main()
        self.assertEqual(configure.call_count, 2)

    def test_subprocess_calls_have_timeouts(self):
        with mock.patch.object(module.subprocess, "run", return_value=mock.Mock(stdout='{"result": {}}')) as run:
            module.mcp("list_providers", {})
            self.assertEqual(run.call_args.kwargs["timeout"], 30)
        with mock.patch.object(module.subprocess, "check_output", side_effect=subprocess.TimeoutExpired("private-token", 15)) as call:
            with self.assertRaises(subprocess.TimeoutExpired):
                module.read_host(Path("."), "worktree")
            self.assertEqual(call.call_args.kwargs["timeout"], 15)

    def test_watcher_retries_subprocess_timeout_without_leaking_output(self):
        timeout = subprocess.TimeoutExpired("synthetic-private-token", 15, output="synthetic-private-token")
        with mock.patch.object(sys, "argv", ["configure-native-model-host", ".", "--watch", "--poll-seconds", "1"]), \
             mock.patch.object(module, "read_host_state", side_effect=[timeout, (10001, "synthetic-private-token", 101)]), \
             mock.patch.object(module, "configure", return_value={"provider": "Fixture"}) as configure, \
             mock.patch.object(module.time, "sleep", side_effect=[None, KeyboardInterrupt()]), \
             contextlib.redirect_stdout(io.StringIO()) as output, contextlib.redirect_stderr(io.StringIO()) as errors:
            with self.assertRaises(KeyboardInterrupt):
                module.main()
        self.assertEqual(configure.call_count, 1)
        self.assertIn("TimeoutExpired", errors.getvalue())
        self.assertNotIn("synthetic-private-token", errors.getvalue() + output.getvalue())

    def test_port_change_does_not_rotate_unchanged_token(self):
        states = [(10001, "synthetic-token", 101), (10002, "synthetic-token", 101), (10002, "rotated-token", 101)]
        with mock.patch.object(sys, "argv", ["configure-native-model-host", ".", "--watch", "--poll-seconds", "1"]), \
             mock.patch.object(module, "read_host_state", side_effect=states), \
             mock.patch.object(module, "configure", return_value={"provider": "Fixture"}) as configure, \
             mock.patch.object(module.time, "sleep", side_effect=[None, None, KeyboardInterrupt()]), \
             contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
            with self.assertRaises(KeyboardInterrupt):
                module.main()
        self.assertEqual([call.kwargs["rotate_credential"] for call in configure.call_args_list], [True, False, True])

    def test_same_endpoint_is_revalidated_after_host_outage_without_key_rotation(self):
        state = (10001, "synthetic-token", 101)
        with mock.patch.object(sys, "argv", ["configure-native-model-host", ".", "--watch", "--poll-seconds", "1"]), \
             mock.patch.object(module, "read_host_state", side_effect=[state, module.SetupError("Native Model Host is not running"), state]), \
             mock.patch.object(module, "configure", return_value={"provider": "Fixture"}) as configure, \
             mock.patch.object(module.time, "sleep", side_effect=[None, None, KeyboardInterrupt()]), \
             contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
            with self.assertRaises(KeyboardInterrupt):
                module.main()
        self.assertEqual(configure.call_count, 2)
        self.assertEqual([call.kwargs["rotate_credential"] for call in configure.call_args_list], [True, False])

    def test_studio_outage_is_detected_and_revalidated_without_rotating_key(self):
        state = (10001, "synthetic-token", 101)
        failure = subprocess.CalledProcessError(1, "private-command", output="synthetic-token", stderr="synthetic-token")
        with mock.patch.object(sys, "argv", ["configure-native-model-host", ".", "--watch", "--poll-seconds", "1"]), \
             mock.patch.object(module, "read_host_state", return_value=state), \
             mock.patch.object(module, "configure", return_value={"provider": "Fixture"}) as configure, \
             mock.patch.object(module, "probe_studio", side_effect=failure) as probe, \
             mock.patch.object(module.time, "sleep", side_effect=[None, None, KeyboardInterrupt()]), \
             contextlib.redirect_stdout(io.StringIO()) as output, contextlib.redirect_stderr(io.StringIO()) as errors:
            with self.assertRaises(KeyboardInterrupt):
                module.main()
        self.assertEqual(probe.call_count, 1)
        self.assertEqual([call.kwargs["rotate_credential"] for call in configure.call_args_list], [True, False])
        self.assertIn("retrying", errors.getvalue())
        self.assertNotIn("synthetic-token", errors.getvalue() + output.getvalue())

    def test_live_host_model_loss_triggers_revalidation(self):
        state = (10001, "synthetic-token", 101)
        with mock.patch.object(sys, "argv", ["configure-native-model-host", ".", "--watch", "--poll-seconds", "1"]), \
             mock.patch.object(module, "read_host_state", return_value=state), \
             mock.patch.object(module, "configure", return_value={"provider": "Fixture"}) as configure, \
             mock.patch.object(module, "probe_studio"), \
             mock.patch.object(module, "probe_host_model", side_effect=module.SetupError("Requested model is not an installed text model on the selected host")), \
             mock.patch.object(module.time, "sleep", side_effect=[None, None, KeyboardInterrupt()]), \
             contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()) as errors:
            with self.assertRaises(KeyboardInterrupt):
                module.main()
        self.assertEqual([call.kwargs["rotate_credential"] for call in configure.call_args_list], [True, False])
        self.assertIn("not an installed text model", errors.getvalue())
        self.assertNotIn("synthetic-token", errors.getvalue())

    def test_host_model_probe_rejects_bad_discovery(self):
        for response in [None, {}, {"data": {}}, {"data": [None]}, {"data": [{"id": "coding", "task": "audio"}]}]:
            with self.subTest(response=response), mock.patch.object(module, "discover_host", return_value=response), self.assertRaises(module.SetupError):
                module.probe_host_model(10001, "synthetic-token", "coding")
        with mock.patch.object(module, "discover_host", return_value={"data": [{"id": "coding", "task": "text"}]}):
            module.probe_host_model(10001, "synthetic-token", "coding")

    def test_studio_probe_detects_replaced_provider_and_model(self):
        expected = {"provider_id": "p1", "provider": "Fixture", "base_url": "http://host.docker.internal:10001/v1", "model": "coding"}
        provider = {"id": "p1", "name": "Fixture", "base_url": expected["base_url"], "provider_type": "openai_compatible", "protocol": "openai_compatible", "enabled": True}
        model = {"provider_id": "p1", "name": "coding", "enabled": True}
        with mock.patch.object(module, "mcp", side_effect=[[provider], [model]]):
            module.probe_studio(expected)
        for responses in [({},), ([],), ([dict(provider, base_url="http://host.docker.internal:2/v1")],), ([provider], []), ([provider], {})]:
            with self.subTest(responses=responses), mock.patch.object(module, "mcp", side_effect=responses), self.assertRaises(module.SetupError):
                module.probe_studio(expected)
        for responses, message in [(([dict(provider, enabled=False)],), "provider is disabled"),
                                   (([provider], [dict(model, enabled=False)]), "model is disabled")]:
            with self.subTest(message=message), mock.patch.object(module, "mcp", side_effect=responses), self.assertRaisesRegex(module.SetupError, message):
                module.probe_studio(expected)

    def test_configure_respects_disabled_provider_and_model(self):
        provider = {"id": "p1", "name": "Fixture", "base_url": "http://host.docker.internal:10001/v1", "provider_type": "openai_compatible", "protocol": "openai_compatible", "enabled": False}
        discovery = {"data": [{"id": "coding", "task": "text"}]}
        with mock.patch.object(module, "discover_host", return_value=discovery), mock.patch.object(module, "mcp", return_value=[provider]) as mcp:
            with self.assertRaisesRegex(module.SetupError, "provider is disabled"):
                module.configure(10001, "synthetic-token", "coding", "Fixture")
            mcp.assert_called_once_with("list_providers", {})
        provider["enabled"] = True
        def action(name, args):
            return {"list_providers": [provider], "update_provider": provider,
                    "discover_provider_models": {"models": [{"id": "coding"}]},
                    "list_model_definitions": [{"provider_id": "p1", "name": "coding", "enabled": False}]}[name]
        with mock.patch.object(module, "discover_host", return_value=discovery), mock.patch.object(module, "mcp", side_effect=action) as mcp:
            with self.assertRaisesRegex(module.SetupError, "model is disabled"):
                module.configure(10001, "synthetic-token", "coding", "Fixture")
            self.assertFalse(any(call.args[0] == "create_model_definition" for call in mcp.call_args_list))

    def test_missing_provider_triggers_reconfiguration(self):
        state = (10001, "synthetic-token", 101)
        with mock.patch.object(sys, "argv", ["configure-native-model-host", ".", "--watch", "--poll-seconds", "1"]), \
             mock.patch.object(module, "read_host_state", return_value=state), \
             mock.patch.object(module, "configure", return_value={"provider": "Fixture"}) as configure, \
             mock.patch.object(module, "probe_studio", side_effect=module.SetupError("Watched Studio provider is missing or changed")), \
             mock.patch.object(module.time, "sleep", side_effect=[None, None, KeyboardInterrupt()]), \
             contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
            with self.assertRaises(KeyboardInterrupt):
                module.main()
        self.assertEqual([call.kwargs["rotate_credential"] for call in configure.call_args_list], [True, False])

    def test_new_process_on_same_endpoint_is_revalidated_without_key_rotation(self):
        states = [(10001, "synthetic-token", 101), (10001, "synthetic-token", 102), (10001, "synthetic-token", 102)]
        with mock.patch.object(sys, "argv", ["configure-native-model-host", ".", "--watch", "--poll-seconds", "1"]), \
             mock.patch.object(module, "read_host_state", side_effect=states), \
             mock.patch.object(module, "configure", return_value={"provider": "Fixture"}) as configure, \
             mock.patch.object(module, "probe_studio") as probe, \
             mock.patch.object(module, "probe_host_model"), \
             mock.patch.object(module.time, "sleep", side_effect=[None, None, KeyboardInterrupt()]), \
             contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
            with self.assertRaises(KeyboardInterrupt):
                module.main()
        self.assertEqual(configure.call_count, 2)
        self.assertEqual([call.kwargs["rotate_credential"] for call in configure.call_args_list], [True, False])
        self.assertEqual(probe.call_count, 1)


if __name__ == "__main__":
    unittest.main()

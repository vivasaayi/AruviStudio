#!/usr/bin/env python3
"""Test per-worktree launchd configuration without installing a login agent."""
import importlib.machinery
import os
from pathlib import Path
import plistlib
import secrets
import subprocess
import sys
import tempfile
import time
import unittest
from unittest import mock

ROOT = Path(__file__).resolve().parent.parent
watcher = importlib.machinery.SourceFileLoader("native_host_watcher", str(ROOT / "scripts/native-model-host-watcher")).load_module()


class WatcherServiceTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="aruvi-watcher-test-")
        self.addCleanup(self.temp.cleanup)
        self.base = Path(self.temp.name).resolve()
        self.root = self.base / "studio with spaces & symbols"; (self.root / "scripts").mkdir(parents=True)
        (self.root / 'scripts' / 'configure-native-model-host').write_text('fixture')
        self.host = self.base / "host"; (self.host / "scripts").mkdir(parents=True)
        (self.host / "scripts" / "env").write_text("fixture")
        self.state = self.base / "state"; self.state.mkdir(mode=0o700)
        self.home = self.base / "home"; self.home.mkdir(mode=0o700)
        self.value = {"product":"aruvi-studio", "environment":"worktree", "project":"aruvi-studio-worktree-123456789abc", "source":str(self.root), "state":str(self.state)}

    def make_document(self, **changes):
        args = dict(root=self.root, value=self.value, home=self.home, python=Path(sys.executable).resolve(), host=self.host,
                    environment='worktree', model='fixture-coder', name='Fixture provider', scope='inference', poll=10)
        args.update(changes)
        return watcher.document(**args)

    def test_manifest_is_scoped_and_contains_no_credential(self):
        doc = self.make_document()
        payload = plistlib.dumps(doc)
        self.assertNotIn(b'MODEL_HOST_INFERENCE_TOKEN', payload)
        self.assertNotIn(b'MODEL_HOST_TOKEN', payload)
        self.assertEqual(doc['WorkingDirectory'], str(self.root))
        self.assertEqual(doc['ProgramArguments'][-5:], ['--credential-scope', 'inference', '--watch', '--poll-seconds', '10'])
        self.assertIn(str(self.home / '.docker' / 'bin'), doc['EnvironmentVariables']['PATH'])
        self.assertTrue(doc['RunAtLoad']); self.assertTrue(doc['KeepAlive'])
        self.assertEqual(Path(doc['StandardOutPath']).parent, self.state)
        other = dict(self.value, project='aruvi-studio-worktree-abcdef123456')
        self.assertNotEqual(watcher.identity(self.value, self.home)[0], watcher.identity(other, self.home)[0])

    def test_rejects_invalid_scope_host_and_nonprivate_state(self):
        with self.assertRaises(ValueError): self.make_document(scope='management-or-inference')
        with self.assertRaises(ValueError): self.make_document(model=' ')
        with self.assertRaises(ValueError): self.make_document(poll=0)
        with self.assertRaises((ValueError, OSError)): self.make_document(host=self.base / 'missing')
        self.state.chmod(0o755)
        with self.assertRaises(ValueError): self.make_document()

    def test_logs_and_owned_file_reject_links_and_foreign_configuration(self):
        target = self.base / 'target'; target.write_text('preserve'); target.chmod(0o600)
        link = self.state / 'log'; link.symlink_to(target)
        with self.assertRaises(OSError): watcher.private_log(link)
        link.unlink(); os.link(target, link)
        with self.assertRaises(ValueError): watcher.private_log(link)
        self.assertEqual(target.read_text(), 'preserve')
        label, _ = watcher.identity(self.value, self.home)
        path = self.base / 'service.plist'; path.write_bytes(plistlib.dumps(self.make_document())); path.chmod(0o600)
        self.assertEqual(watcher.managed(path, label, self.root)['Label'], label)
        with self.assertRaises(ValueError): watcher.managed(path, label, self.base)
        self.assertTrue(watcher.registered_at(subprocess.CompletedProcess([], 0, f'\tpath = {path}\n', ''), path))
        self.assertFalse(watcher.registered_at(subprocess.CompletedProcess([], 0, '\tpath = /elsewhere\n', ''), path))

    def test_install_and_remove_are_owned_per_worktree(self):
        label, path = watcher.identity(self.value, self.home)
        registered = [False]
        def launch(*args):
            if args == ('print', f'gui/{os.getuid()}'): return subprocess.CompletedProcess(args, 0, '', '')
            if args[0] == 'print':
                return subprocess.CompletedProcess(args, 0 if registered[0] else 113, f'path = {path}\n' if registered[0] else '', '')
            if args[0] == 'bootstrap': registered[0] = True
            if args[0] == 'bootout': registered[0] = False
            return subprocess.CompletedProcess(args, 0, '', '')
        patches = (mock.patch.object(watcher, 'ROOT', self.root), mock.patch.object(watcher, 'plan', return_value=self.value),
                   mock.patch.object(watcher.Path, 'home', return_value=self.home), mock.patch.object(watcher.platform, 'system', return_value='Darwin'),
                   mock.patch.object(watcher, 'launchctl', side_effect=launch), mock.patch.dict(os.environ, {}, clear=True))
        with patches[0], patches[1], patches[2], patches[3], patches[4] as controller, patches[5]:
            with mock.patch.object(watcher.sys, 'argv', ['watcher', 'install', '--host', str(self.host), '--model', 'fixture-coder', '--credential-scope', 'inference']):
                self.assertEqual(watcher.main(), 0)
            self.assertTrue(path.is_file()); self.assertEqual(path.stat().st_mode & 0o777, 0o600)
            self.assertTrue(registered[0]); self.assertEqual(watcher.managed(path, label, self.root)['Label'], label)
            def foreign(*args):
                if args[0] == 'bootout': self.fail('must not stop another service')
                if args == ('print', f'gui/{os.getuid()}'): return subprocess.CompletedProcess(args, 0, '', '')
                return subprocess.CompletedProcess(args, 0, 'path = /foreign/agent.plist\n', '')
            controller.side_effect = foreign
            with mock.patch.object(watcher.sys, 'argv', ['watcher', 'remove']): self.assertEqual(watcher.main(), 1)
            self.assertTrue(path.exists()); controller.side_effect = launch
            with mock.patch.object(watcher.sys, 'argv', ['watcher', 'remove']): self.assertEqual(watcher.main(), 0)
            self.assertFalse(path.exists()); self.assertFalse(registered[0])
            self.assertTrue((self.state / 'native-host-sync.stdout.log').exists())

    def test_failed_bootstrap_keeps_file_when_launchd_cannot_be_checked(self):
        path = self.base / 'candidate'; path.write_text('candidate'); created = path.stat()
        with mock.patch.object(watcher, 'launchctl', side_effect=subprocess.TimeoutExpired('launchctl', 20)):
            self.assertFalse(watcher.rollback_install(path, created, 'gui/1/fixture'))
        self.assertTrue(path.exists())
        with mock.patch.object(watcher, 'launchctl', return_value=subprocess.CompletedProcess([], 5, '', 'error')):
            with self.assertRaises(ValueError): watcher.service_lookup('gui/1/fixture')

    @unittest.skipUnless(os.environ.get('ARUVI_TEST_LAUNCHD') == '1', 'requires an interactive macOS launchd session')
    def test_real_launchd_starts_and_stops_a_disposable_generated_job(self):
        self.value['project'] = 'aruvi-studio-worktree-' + secrets.token_hex(6)
        sentinel = self.state / 'started'
        script = self.root / 'scripts' / 'configure-native-model-host'
        script.write_text('from pathlib import Path\nimport time\nPath(' + repr(str(sentinel)) + ').write_text("started")\ntime.sleep(300)\n')
        doc = self.make_document()
        watcher.private_log(Path(doc['StandardOutPath'])); watcher.private_log(Path(doc['StandardErrorPath']))
        path = self.base / 'transient.plist'; path.write_bytes(plistlib.dumps(doc)); path.chmod(0o600)
        label = doc['Label']; service = f'gui/{os.getuid()}/{label}'
        self.assertNotEqual(watcher.launchctl('print', service).returncode, 0)
        try:
            result = watcher.launchctl('bootstrap', f'gui/{os.getuid()}', str(path))
            self.assertEqual(result.returncode, 0, result.stderr)
            deadline = time.monotonic() + 15
            while not sentinel.exists() and time.monotonic() < deadline: time.sleep(.1)
            self.assertTrue(sentinel.exists(), 'generated launchd job did not start')
            self.assertTrue(watcher.registered_at(watcher.launchctl('print', service), path))
        finally:
            stopped = watcher.launchctl('bootout', service)
            self.assertEqual(stopped.returncode, 0, stopped.stderr)
        self.assertNotEqual(watcher.launchctl('print', service).returncode, 0)

    @unittest.skipUnless(os.environ.get('ARUVI_TEST_LAUNCHD') == '1', 'requires an interactive macOS launchd session')
    def test_real_install_status_and_remove_use_only_disposable_paths(self):
        self.value['project'] = 'aruvi-studio-worktree-' + secrets.token_hex(6)
        sentinel = self.state / 'started'
        script = self.root / 'scripts' / 'configure-native-model-host'
        script.write_text('import time\nwith open(' + repr(str(sentinel)) + ', "a") as f: f.write("started\\n")\ntime.sleep(300)\n')
        label, path = watcher.identity(self.value, self.home); service = f'gui/{os.getuid()}/{label}'
        self.assertEqual(watcher.service_lookup(service).returncode, 113)
        with mock.patch.object(watcher, 'ROOT', self.root), mock.patch.object(watcher, 'plan', return_value=self.value), \
             mock.patch.object(watcher.Path, 'home', return_value=self.home), mock.patch.dict(os.environ, {'ORG_DEV_ROOT':''}):
            try:
                with mock.patch.object(watcher.sys, 'argv', ['watcher', 'install', '--host', str(self.host), '--model', 'fixture-coder', '--credential-scope', 'inference']):
                    self.assertEqual(watcher.main(), 0)
                deadline = time.monotonic() + 15
                while not sentinel.exists() and time.monotonic() < deadline: time.sleep(.1)
                self.assertTrue(sentinel.exists(), 'installed test watcher did not start')
                self.assertTrue(path.is_file()); self.assertTrue(watcher.registered_at(watcher.service_lookup(service), path))
                restart = watcher.launchctl('kickstart', '-k', service)
                self.assertEqual(restart.returncode, 0, restart.stderr)
                deadline = time.monotonic() + 20
                while len(sentinel.read_text().splitlines()) < 2 and time.monotonic() < deadline: time.sleep(.1)
                self.assertGreaterEqual(len(sentinel.read_text().splitlines()), 2, 'test watcher did not restart')
                with mock.patch.object(watcher.sys, 'argv', ['watcher', 'status']): self.assertEqual(watcher.main(), 0)
                with mock.patch.object(watcher.sys, 'argv', ['watcher', 'remove']): self.assertEqual(watcher.main(), 0)
                self.assertFalse(path.exists()); self.assertEqual(watcher.service_lookup(service).returncode, 113)
            finally:
                if watcher.registered_at(watcher.service_lookup(service), path): watcher.launchctl('bootout', service)


if __name__ == '__main__':
    unittest.main()

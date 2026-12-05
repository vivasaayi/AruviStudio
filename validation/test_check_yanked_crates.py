"""Offline checks for the crates.io sparse-index verifier."""
import importlib.util
import io
import json
import unittest
from pathlib import Path
from unittest.mock import patch

spec = importlib.util.spec_from_file_location('yankcheck', Path(__file__).with_name('check-yanked-crates.py'))
checker = importlib.util.module_from_spec(spec)
spec.loader.exec_module(checker)


class SparseIndexChecks(unittest.TestCase):
    def test_index_paths(self):
        self.assertEqual(checker.index_path('A'), '1/a')
        self.assertEqual(checker.index_path('Ab'), '2/ab')
        self.assertEqual(checker.index_path('AbC'), '3/a/abc')
        self.assertEqual(checker.index_path('Cargo'), 'ca/rg/cargo')

    def call(self, lines, locked):
        data = b'\n'.join(json.dumps(line).encode() for line in lines)
        with patch.object(checker.urllib.request, 'urlopen', return_value=io.BytesIO(data)):
            return checker.check(('demo', locked))

    def test_accepts_valid_and_detects_yanked_or_bad_records(self):
        lines = [
            {'name': 'demo', 'vers': '1.0', 'cksum': 'a', 'yanked': False},
            {'name': 'demo', 'vers': '1.1', 'cksum': 'b', 'yanked': True},
            {'name': 'demo', 'vers': '1.2', 'cksum': 'c', 'yanked': False},
            {'name': 'demo', 'vers': '1.3', 'cksum': 'd'},
        ]
        locked = [('lock', v, c) for v, c in [('1.0', 'a'), ('1.1', 'b'), ('1.2', 'wrong'), ('1.3', 'd'), ('1.4', 'e')]]
        self.assertEqual(self.call(lines, locked), [
            ('lock', 'demo', '1.1', 'yanked'),
            ('lock', 'demo', '1.2', 'missing-or-checksum-mismatch'),
            ('lock', 'demo', '1.3', 'missing-or-checksum-mismatch'),
            ('lock', 'demo', '1.4', 'missing-or-checksum-mismatch'),
        ])

    def test_duplicate_version_fails_closed(self):
        row = {'name': 'demo', 'vers': '1', 'cksum': 'a', 'yanked': False}
        with patch.object(checker.time, 'sleep'):
            self.assertEqual(self.call([row, row], [('lock', '1', 'a')]), [('lock', 'demo', '1', 'fetch-failed:ValueError')])

    def test_failed_fetch_is_not_success(self):
        with patch.object(checker.urllib.request, 'urlopen', side_effect=OSError), patch.object(checker.time, 'sleep'):
            self.assertEqual(checker.check(('demo', [('lock', '1', 'a')])), [('lock', 'demo', '1', 'fetch-failed:OSError')])


if __name__ == '__main__':
    unittest.main()

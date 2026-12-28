"""Run the native PowerShell policy against isolated workflow fixtures."""

import copy
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[1]
CONTRACT = Path(
    'conductor/tracks/89-harness-security-quality-cicd-hardening/'
    'merge-conflict-reconcile-source-20261220.json'
)
CALLER = Path('.github/workflows/merge-conflict-reconcile.yml')
REVISION = '3723466f0686592669a08f1d5f0df8f0b5e0cfa0'
ORDINARY = '''name: Fixture
on: workflow_dispatch
permissions:
  contents: read
concurrency:
  group: fixture
jobs:
  check:
    runs-on: ubuntu-24.04
    timeout-minutes: 5
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1
        with:
          persist-credentials: false
      - run: echo fixture
'''


class WorkflowPolicyTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix='workflow-policy-')
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        for relative in [CALLER, CONTRACT, Path('scripts/check-workflow-harness.ps1')]:
            target = self.root / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / relative, target)
        self.ordinary = self.root / '.github/workflows/fixture.yml'
        self.ordinary.write_text(ORDINARY, encoding='utf-8')

    def assert_policy(self, expected):
        result = subprocess.run(
            [os.environ.get('PWSH', 'pwsh'), '-NoLogo', '-NoProfile',
             '-NonInteractive', '-File', 'scripts/check-workflow-harness.ps1'],
            cwd=self.root, capture_output=True, text=True, timeout=30, check=False,
        )
        self.assertEqual(result.returncode, expected, result.stdout + result.stderr)

    def test_reviewed_caller_and_ordinary_job(self):
        self.assert_policy(0)

    def test_other_pinned_reusable_keeps_current_main_support(self):
        self.ordinary.write_text('''name: Fixture
on: workflow_dispatch
permissions:
  contents: read
concurrency:
  group: fixture
jobs:
  check:
    uses: example/repository/.github/workflows/check.yml@1111111111111111111111111111111111111111
''', encoding='utf-8')
        self.assert_policy(0)

    def test_missing_source_contract(self):
        (self.root / CONTRACT).unlink()
        self.assert_policy(1)

    def test_source_contract_directory(self):
        (self.root / CONTRACT).unlink()
        (self.root / CONTRACT).mkdir()
        self.assert_policy(1)

    def test_malformed_source_contract(self):
        (self.root / CONTRACT).write_text('{', encoding='utf-8')
        self.assert_policy(1)

    def test_oversized_source_contract(self):
        with (self.root / CONTRACT).open('a', encoding='utf-8') as stream:
            stream.write(' ' * 16385)
        self.assert_policy(1)

    @unittest.skipIf(os.name == 'nt', 'Creating symbolic links can require Windows privileges')
    def test_linked_source_contract(self):
        target = self.root / 'linked-source.json'
        (self.root / CONTRACT).rename(target)
        (self.root / CONTRACT).symlink_to(target)
        self.assert_policy(1)

    def test_changed_source_with_matching_self_reported_digest(self):
        path = self.root / CONTRACT
        source = json.loads(path.read_text(encoding='utf-8'))
        source['content'] = source['content'].replace('timeout-minutes: 12', 'timeout-minutes: 13')
        source['sha256'] = hashlib.sha256(source['content'].encode()).hexdigest()
        path.write_text(json.dumps(source), encoding='utf-8')
        self.assert_policy(1)


def changed_text_case(path, before, after):
    def check(self):
        target = self.root / path
        original = target.read_text(encoding='utf-8')
        self.assertIn(before, original)
        target.write_text(original.replace(before, after), encoding='utf-8')
        self.assert_policy(1)
    return check


def changed_contract_case(key, value):
    def check(self):
        path = self.root / CONTRACT
        source = json.loads(path.read_text(encoding='utf-8'))
        source[key] = copy.deepcopy(value)
        path.write_text(json.dumps(source), encoding='utf-8')
        self.assert_policy(1)
    return check


CALLER_CHANGES = {
    'missing_cache_limit': ('    cache-mode: read\n', ''),
    'write_cache': ('cache-mode: read', 'cache-mode: write'),
    'mutable_pin': ('@' + REVISION, '@main'),
    'different_immutable_pin': ('@' + REVISION, '@' + '1' * 40),
    'mismatched_source_input': ('standards_revision: ' + REVISION, 'standards_revision: ' + '1' * 40),
    'write_permission': ('contents: read', 'contents: write'),
    'inherited_secrets': ('  reconcile:\n', '  reconcile:\n    secrets: inherit\n'),
    'local_execution': ('  reconcile:\n', '  reconcile:\n    steps:\n      - run: echo changed\n'),
    'misleading_inline_timeout': ('  reconcile:\n', '  reconcile:\n    timeout-minutes: 12\n'),
    'changed_trigger': ('types: [completed]', 'types: [requested]'),
}
for name, (before, after) in CALLER_CHANGES.items():
    setattr(WorkflowPolicyTests, 'test_caller_' + name, changed_text_case(CALLER, before, after))

for key, value in {
    'schema_version': 2, 'repository': 'other/repository', 'revision': '1' * 40,
    'path': '.github/workflows/other.yml', 'git_blob': '1' * 40,
    'sha256': '1' * 64, 'content': ['not source text'],
}.items():
    setattr(WorkflowPolicyTests, 'test_contract_' + key, changed_contract_case(key, value))

ORDINARY_CHANGES = {
    'missing_timeout': ('    timeout-minutes: 5\n', ''),
    'zero_timeout': ('timeout-minutes: 5', 'timeout-minutes: 0'),
    'excessive_timeout': ('timeout-minutes: 5', 'timeout-minutes: 361'),
    'mutable_action': ('@3d3c42e5aac5ba805825da76410c181273ba90b1', '@main'),
    'persisted_credentials': ('persist-credentials: false', 'persist-credentials: true'),
    'missing_permissions': ('permissions:\n  contents: read\n', ''),
    'missing_concurrency': ('concurrency:\n  group: fixture\n', ''),
}
for name, (before, after) in ORDINARY_CHANGES.items():
    setattr(WorkflowPolicyTests, 'test_ordinary_' + name,
            changed_text_case(Path('.github/workflows/fixture.yml'), before, after))


if __name__ == '__main__':
    unittest.main(verbosity=2)

import os
from pathlib import Path
import subprocess
import textwrap
import unittest


WORKFLOW = Path(__file__).resolve().parents[1] / '.github/workflows/pr-title.yml'
SCRIPT = textwrap.dedent(WORKFLOW.read_text().split('        run: |\n', 1)[1])


class PullRequestTitleTest(unittest.TestCase):
    def test_titles(self):
        cases = {
            'feat: add rotation': True,
            'fix(viewer)!: change settings': True,
            'build-tools: update tools': True,
            'feat: $(printf injected >&2)': True,
            'feat: `printf injected >&2`': True,
            'feat: ': False,
            'feat:   ': False,
            'feat(): empty scope': False,
            'Feat: uppercase type': False,
            'feat add rotation': False,
            'feat: good\nmalicious': False,
            '$(printf injected >&2): subject': False,
        }
        for title, valid in cases.items():
            with self.subTest(title=title):
                result = subprocess.run(
                    ['bash', '-e', '-o', 'pipefail', '-c', SCRIPT],
                    env={**os.environ, 'PR_TITLE': title},
                    capture_output=True, text=True, check=False,
                )
                self.assertEqual(result.returncode == 0, valid, result.stderr)
                self.assertNotIn('injected', result.stderr)


if __name__ == '__main__':
    unittest.main()

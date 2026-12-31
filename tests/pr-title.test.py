import os
import subprocess
import tempfile
import textwrap
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
WORKFLOW = (ROOT / ".github/workflows/pr-title.yml").read_text()


def step_script(name):
    step = WORKFLOW.split(f"      - name: {name}\n", 1)[1]
    return textwrap.dedent(step.split("        run: |\n", 1)[1].split("\n      - name:", 1)[0])


def run_script(name, cwd=ROOT, **env):
    return subprocess.run(
        ["bash", "-e", "-o", "pipefail", "-c", step_script(name)],
        cwd=cwd,
        env={**os.environ, **env},
        capture_output=True,
        text=True,
        check=False,
    )


class CommitlintTest(unittest.TestCase):
    def test_title(self):
        # Release-plz defaults: https://release-plz.dev/docs/config#the-pr_name-field
        # Its release commit is "chore: release": https://release-plz.dev/docs/github/advanced
        for title, valid in {
            "feat: add rotation": True,
            "fix(viewer)!: change settings": True,
            "chore: release v0.4.2": True,
            "chore(float): release v0.4.2": True,
            "chore: release": True,
            "feat: $(touch injected)": True,
            "not conventional": False,
            "feat: ": False,
            "feat: good\nmalicious": False,
            "": False,
            "   ": False,
            "v1.2.3": False,
        }.items():
            with self.subTest(title=title):
                result = run_script("Validate PR title", PR_TITLE=title)
                self.assertEqual(result.returncode == 0, valid, result.stdout + result.stderr)
                self.assertFalse((ROOT / "injected").exists())

    def test_commit_range(self):
        with tempfile.TemporaryDirectory() as tmp:
            repo = Path(tmp)

            def git(*args):
                return subprocess.run(
                    ["git", *args], cwd=repo, check=True, capture_output=True, text=True
                ).stdout.strip()

            git("init", "-q")
            git("config", "user.email", "test@example.com")
            git("config", "user.name", "Test")
            git("commit", "--allow-empty", "-qm", "invalid common ancestor")
            common = git("rev-parse", "HEAD")
            git("commit", "--allow-empty", "-qm", "invalid base-only commit")
            base = git("rev-parse", "HEAD")
            git("checkout", "-q", "--detach", common)
            git("commit", "--allow-empty", "-qm", "invalid earlier commit")
            git("commit", "--allow-empty", "-qm", "feat: valid latest commit")
            head = git("rev-parse", "HEAD")
            (repo / "node_modules").symlink_to(ROOT / "node_modules", target_is_directory=True)
            (repo / "commitlint.config.cjs").symlink_to(ROOT / "commitlint.config.cjs")
            result = run_script("Validate PR commits", cwd=repo, BASE_SHA=base, HEAD_SHA=head)
            self.assertNotEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertIn("invalid earlier commit", result.stdout + result.stderr)
            git("reset", "--hard", common)
            git("commit", "--allow-empty", "-qm", "chore: release")
            git("commit", "--allow-empty", "-qm", "feat: valid latest commit")
            head = git("rev-parse", "HEAD")
            result = run_script("Validate PR commits", cwd=repo, BASE_SHA=base, HEAD_SHA=head)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            git("commit", "--allow-empty", "--allow-empty-message", "-qm", "")
            empty_head = git("rev-parse", "HEAD")
            result = run_script("Validate PR commits", cwd=repo, BASE_SHA=base, HEAD_SHA=empty_head)
            self.assertNotEqual(result.returncode, 0, result.stdout + result.stderr)
            git("reset", "--hard", head)
            git("commit", "--allow-empty", "-qm", "------------------------ >8 ------------------------\nfeat: hidden")
            result = run_script("Validate PR commits", cwd=repo, BASE_SHA=base, HEAD_SHA=git("rev-parse", "HEAD"))
            self.assertNotEqual(result.returncode, 0, result.stdout + result.stderr)
            result = run_script("Validate PR commits", cwd=repo, BASE_SHA=head, HEAD_SHA=head)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            git("reset", "--hard", head)
            git("merge", "--no-ff", "-qm", "chore: sync base", base)
            result = run_script("Validate PR commits", cwd=repo, BASE_SHA=base, HEAD_SHA=git("rev-parse", "HEAD"))
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)


if __name__ == "__main__":
    unittest.main()

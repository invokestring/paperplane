import importlib.util
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch


script_path = Path(__file__).with_name("bot_api_watch.py")
module_spec = importlib.util.spec_from_file_location("bot_api_watch", script_path)
watch = importlib.util.module_from_spec(module_spec)
sys.modules[module_spec.name] = watch
module_spec.loader.exec_module(watch)


class Commands:
    def __init__(self, root, new_version="10.4", failure=None):
        self.root = root
        self.version = "10.3"
        self.new_version = new_version
        self.failure = failure
        self.calls = []

    def __call__(self, arguments):
        self.calls.append(arguments)
        phase = " ".join(arguments[2:])
        if phase == self.failure:
            return subprocess.CompletedProcess(arguments, 1, "", f"failure during {phase}")
        if phase == "spec version":
            return subprocess.CompletedProcess(arguments, 0, self.version + "\n", "")
        if phase == "spec fetch":
            self.version = self.new_version
            (self.root / "spec/bot-api.html").write_text(self.new_version, encoding="utf-8")
        elif phase == "spec parse":
            (self.root / "spec/bot-api.json").write_text('{"version":"10.4"}', encoding="utf-8")
        elif phase.startswith("spec diff "):
            return subprocess.CompletedProcess(arguments, 0, "# Bot API 10.3 → 10.4\n\n- added type `NewType`.\n", "")
        return subprocess.CompletedProcess(arguments, 0, "", "")


class WatchTests(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.root = Path(self.directory.name)
        (self.root / "spec").mkdir()
        (self.root / "spec/bot-api.json").write_text('{"version":"10.3"}', encoding="utf-8")
        (self.root / "spec/bot-api.html").write_text("10.3", encoding="utf-8")

    def test_unchanged_version_does_not_generate_or_prepare_a_pull_request(self):
        commands = Commands(self.root, new_version="10.3")
        result = watch.prepare(self.root, commands)
        self.assertFalse(result.changed)
        self.assertTrue(result.success)
        self.assertEqual(len(commands.calls), 3)
        self.assertFalse((self.root / "CHANGELOG.md").exists())

    def test_synthetic_new_version_runs_the_pipeline_and_prepares_pr_outputs(self):
        commands = Commands(self.root)
        result = watch.prepare(self.root, commands)
        output = self.root / "github-output"
        watch.emit(self.root, result, output)
        self.assertTrue(result.changed)
        self.assertTrue(result.success)
        self.assertIn("added type `NewType`", result.body)
        self.assertEqual(commands.calls[-2:], [["cargo", "xtask", "codegen"], ["cargo", "xtask", "ci"]])
        self.assertEqual(commands.calls[-3], ["cargo", "xtask", "fixtures", "generate"])
        metadata = output.read_text(encoding="utf-8")
        self.assertIn("changed=true", metadata)
        self.assertIn("new_version=10.4", metadata)
        self.assertIn("status=passed", metadata)
        self.assertIn("added type `NewType`", (self.root / "CHANGELOG.md").read_text(encoding="utf-8"))
        self.assertEqual((self.root / "target/bot-api-watch/pr.md").read_text(encoding="utf-8"), result.body)

    def test_validation_failures_still_prepare_a_pr_with_the_failure_log(self):
        for phase in ["spec parse", "codegen", "ci", "fixtures generate"]:
            with self.subTest(phase=phase):
                commands = Commands(self.root, failure=phase)
                result = watch.prepare(self.root, commands)
                self.assertTrue(result.changed)
                self.assertFalse(result.success)
                self.assertIn(f"failure during {phase}", result.body)
                self.assertIn(f"failure during {phase}", result.log)
                output = self.root / f"output-{phase.replace(' ', '-')}"
                watch.emit(self.root, result, output)
                self.assertIn("changed=true", output.read_text(encoding="utf-8"))
                self.assertIn("status=failed", output.read_text(encoding="utf-8"))

    def test_fetch_failure_is_an_error_and_does_not_prepare_an_unknown_version_pr(self):
        result = watch.prepare(self.root, Commands(self.root, failure="spec fetch"))
        self.assertFalse(result.changed)
        self.assertFalse(result.success)
        self.assertIn("failure during spec fetch", result.log)

    def test_invalid_version_output_is_rejected_before_it_reaches_workflow_outputs(self):
        result = watch.prepare(self.root, Commands(self.root, new_version="10.4\ninjected=true"))
        self.assertFalse(result.changed)
        self.assertFalse(result.success)
        self.assertIn("invalid version", result.log)

    def test_pr_body_is_bounded_while_the_complete_log_is_preserved(self):
        commands = Commands(self.root)

        def execute(arguments):
            if arguments == ["cargo", "xtask", "ci"]:
                return subprocess.CompletedProcess(arguments, 1, "💥" * 100000, "large failure")
            return commands(arguments)

        result = watch.prepare(self.root, execute)
        self.assertLess(len(result.body.encode("utf-8")), 60000)
        self.assertIn("truncated", result.body)
        self.assertGreater(len(result.log.encode("utf-8")), 400000)

    def test_workflow_runs_hourly_and_creates_prs_after_failed_validation(self):
        workflow = Path(__file__).parents[1] / "workflows/bot-api-watch.yml"
        text = workflow.read_text(encoding="utf-8")
        self.assertIn("cron: '0 * * * *'", text)
        self.assertIn("always() && steps.watch.outputs.changed == 'true'", text)
        self.assertIn("peter-evans/create-pull-request@", text)
        self.assertIn("body-path: ${{ steps.watch.outputs.body_path }}", text)
        self.assertIn("title: Bot API ${{ steps.watch.outputs.new_version }}", text)
        self.assertIn("labels: bot-api", text)

    def test_workflow_stages_generated_fixtures_in_the_pull_request(self):
        workflow = Path(__file__).parents[1] / "workflows/bot-api-watch.yml"
        text = workflow.read_text(encoding="utf-8")
        lines = text.split("add-paths: |\n", 1)[1].splitlines()
        staged_paths = []
        for line in lines:
            if not line.startswith("            "):
                break
            staged_paths.append(line.strip())
        self.assertIn("fixtures/", staged_paths)

    def test_main_emits_failure_outputs_and_returns_a_nonzero_exit_status(self):
        output = self.root / "github-output"
        result = watch.WatchResult("10.3", "10.4", True, False, "failure body", "failure log")
        location = self.root / ".github/scripts/bot_api_watch.py"
        with patch.object(watch, "__file__", str(location)), patch.object(watch, "prepare", return_value=result), patch.dict(watch.os.environ, {"GITHUB_OUTPUT": str(output)}):
            self.assertEqual(watch.main(), 1)
        self.assertIn("status=failed", output.read_text(encoding="utf-8"))
        self.assertEqual((self.root / "target/bot-api-watch/pr.md").read_text(encoding="utf-8"), "failure body")

    def test_changelog_preserves_releases_and_does_not_duplicate_the_new_version(self):
        path = self.root / "CHANGELOG.md"
        path.write_text("# Changelog\n\n## 0.1\n\nExisting release.\n", encoding="utf-8")
        watch.update_changelog(self.root, "10.4", "- added type `NewType`.\n")
        watch.update_changelog(self.root, "10.4", "- added type `NewType`.\n")
        text = path.read_text(encoding="utf-8")
        self.assertIn("Existing release.", text)
        self.assertEqual(text.count("## Unreleased - Bot API 10.4"), 1)


if __name__ == "__main__":
    unittest.main()

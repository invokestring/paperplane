import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


script = Path(__file__).with_name("live_smoke_gate.py")
token = "sentinel-token-must-never-appear-in-output"
chat = "-1009876543210"


class LiveGateTests(unittest.TestCase):
    def invoke(self, credentials, initial=""):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory) / "github-output"
            output.write_text(initial, encoding="utf-8")
            environment = os.environ.copy()
            for name in ["PAPERPLANE_TEST_TOKEN", "PAPERPLANE_TEST_CHAT_ID"]:
                environment.pop(name, None)
            environment.update(credentials)
            environment["GITHUB_OUTPUT"] = str(output)
            result = subprocess.run([sys.executable, "-B", str(script)], env=environment, capture_output=True, text=True)
            contents = output.read_text(encoding="utf-8")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertNotIn(token, result.stdout + result.stderr + contents)
        self.assertNotIn(chat, result.stdout + result.stderr + contents)
        return contents, result.stdout

    def test_both_credentials_enable_the_live_step(self):
        output, message = self.invoke({"PAPERPLANE_TEST_TOKEN": token, "PAPERPLANE_TEST_CHAT_ID": chat})
        self.assertEqual(output, "enabled=true\n")
        self.assertIn("configured", message)

    def test_missing_or_empty_credentials_disable_the_live_step(self):
        for credentials in [{}, {"PAPERPLANE_TEST_TOKEN": token}, {"PAPERPLANE_TEST_CHAT_ID": chat}, {"PAPERPLANE_TEST_TOKEN": "", "PAPERPLANE_TEST_CHAT_ID": chat}, {"PAPERPLANE_TEST_TOKEN": token, "PAPERPLANE_TEST_CHAT_ID": ""}]:
            with self.subTest(credentials=list(credentials)):
                output, message = self.invoke(credentials)
                self.assertEqual(output, "enabled=false\n")
                self.assertIn("skipped", message)

    def test_the_gate_appends_without_overwriting_existing_step_outputs(self):
        output, _ = self.invoke({"PAPERPLANE_TEST_TOKEN": token, "PAPERPLANE_TEST_CHAT_ID": chat}, "previous=preserved\n")
        self.assertEqual(output, "previous=preserved\nenabled=true\n")

    def test_missing_github_output_is_an_explicit_error(self):
        environment = os.environ.copy()
        for name in ["GITHUB_OUTPUT", "PAPERPLANE_TEST_TOKEN", "PAPERPLANE_TEST_CHAT_ID"]:
            environment.pop(name, None)
        result = subprocess.run([sys.executable, "-B", str(script)], env=environment, capture_output=True, text=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("GITHUB_OUTPUT", result.stderr)
        self.assertNotIn(token, result.stdout + result.stderr)


if __name__ == "__main__":
    unittest.main()

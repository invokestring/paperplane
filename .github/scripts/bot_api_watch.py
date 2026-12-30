from dataclasses import dataclass
import os
from pathlib import Path
import re
import shlex
import shutil
import subprocess
import tempfile


@dataclass
class WatchResult:
    old_version: str | None
    new_version: str | None
    changed: bool
    success: bool
    body: str
    log: str


class CommandFailed(Exception):
    pass


def clipped(text, byte_limit):
    encoded = text.encode("utf-8")
    if len(encoded) <= byte_limit:
        return text
    return encoded[:byte_limit].decode("utf-8", errors="ignore") + "\n\n[truncated; full output is in the workflow artifacts]"


def pr_body(old_version, new_version, success, diff, log):
    summary = clipped(diff, 24000) if diff else "IR diff is unavailable because preparation failed."
    status = "passed" if success else "failed; this PR needs attention"
    body = f"Bot API {old_version} → {new_version}\n\nValidation: {status}.\n\n{summary}"
    if not success:
        excerpt = clipped(log, 24000)
        fence = "`" * max(3, 1 + max((len(run) for run in re.findall(r"`+", excerpt)), default=0))
        body += f"\n\n<details><summary>Execution log</summary>\n\n{fence}text\n{excerpt}\n{fence}\n\n</details>"
    return body + "\n"


def update_changelog(root, version, diff):
    path = root / "CHANGELOG.md"
    try:
        existing = path.read_text(encoding="utf-8")
    except FileNotFoundError:
        existing = "# Changelog\n\n"
    heading = f"## Unreleased - Bot API {version}"
    if heading not in existing:
        if existing.startswith("# Changelog\n"):
            remaining = existing[len("# Changelog\n"):].lstrip("\n")
            existing = f"# Changelog\n\n{heading}\n\n{diff.rstrip()}\n\n{remaining}"
        else:
            existing = f"{heading}\n\n{diff.rstrip()}\n\n{existing}"
        path.write_text(existing, encoding="utf-8", newline="\n")


def prepare(root, execute):
    logs = []
    old_version = None
    new_version = None
    changed = False
    diff = ""

    def step(*arguments):
        command = ["cargo", "xtask", *arguments]
        logs.append("$ " + shlex.join(command) + "\n")
        completed = execute(command)
        logs.append(completed.stdout)
        logs.append(completed.stderr)
        logs.append(f"\nexit code: {completed.returncode}\n")
        if completed.returncode:
            raise CommandFailed(f"command failed: {shlex.join(command)}")
        return completed.stdout

    def version():
        value = step("spec", "version").strip()
        if not re.fullmatch(r"[0-9]+(?:\.[0-9]+)*", value):
            raise ValueError("invalid version output")
        return value

    try:
        old_version = version()
        output_dir = root / "target/bot-api-watch"
        output_dir.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=output_dir) as directory:
            old_ir = Path(directory) / "old.json"
            shutil.copyfile(root / "spec/bot-api.json", old_ir)
            step("spec", "fetch")
            new_version = version()
            changed = old_version != new_version
            if not changed:
                return WatchResult(old_version, new_version, False, True, "", "".join(logs))
            step("spec", "parse")
            diff = step("spec", "diff", str(old_ir), str(root / "spec/bot-api.json"))
            update_changelog(root, new_version, diff)
            step("fixtures", "generate")
            step("codegen")
            step("ci")
    except (CommandFailed, OSError, ValueError) as error:
        logs.append(f"\n{error}\n")
        log = "".join(logs)
        return WatchResult(old_version, new_version, changed, False, pr_body(old_version, new_version, False, diff, log), log)
    log = "".join(logs)
    return WatchResult(old_version, new_version, changed, True, pr_body(old_version, new_version, True, diff, log), log)


def emit(root, result, output):
    directory = root / "target/bot-api-watch"
    directory.mkdir(parents=True, exist_ok=True)
    body = directory / "pr.md"
    log = directory / "watch.log"
    body.write_text(result.body, encoding="utf-8", newline="\n")
    log.write_text(result.log, encoding="utf-8", newline="\n")
    values = {
        "changed": str(result.changed).lower(),
        "old_version": result.old_version or "",
        "new_version": result.new_version or "",
        "status": "passed" if result.success else "failed",
        "body_path": str(body),
        "log_path": str(log),
    }
    with output.open("a", encoding="utf-8", newline="\n") as stream:
        for key, value in values.items():
            stream.write(f"{key}={value}\n")


def main():
    root = Path(__file__).resolve().parents[2]

    def execute(arguments):
        return subprocess.run(arguments, cwd=root, capture_output=True, text=True, encoding="utf-8", errors="replace", check=False)

    result = prepare(root, execute)
    emit(root, result, Path(os.environ["GITHUB_OUTPUT"]))
    return 0 if result.success else 1


if __name__ == "__main__":
    raise SystemExit(main())

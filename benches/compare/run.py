import hashlib
import json
from importlib.metadata import version
from pathlib import Path
import platform
from statistics import median
import subprocess
from time import perf_counter_ns
import tomllib

from aiogram.types import Update


ROOT = Path(__file__).resolve().parent
FIXTURES = ROOT.parents[1] / "fixtures/updates/generated"
CASES = {
    "text": FIXTURES / "message_text.json",
    "photo": FIXTURES / "message_photo.json",
    "callback_query": FIXTURES / "update_callback_query.json",
}
MODELS = ("paperplane", "teloxide", "aiogram")
ROUNDS = 15
BATCH = 1000


def verify(case, data):
    update = Update.model_validate_json(data)
    if case == "text":
        valid = update.message and update.message.text == "sample"
    elif case == "photo":
        valid = update.message and update.message.photo and len(update.message.photo) == 1
    else:
        valid = update.callback_query and update.callback_query.chat_instance == "sample"
    if not valid or update.update_id != 1:
        raise ValueError(f"unexpected aiogram update: {case}")


def sample(worker, name, case, data):
    if name == "aiogram":
        parse = Update.model_validate_json
        start = perf_counter_ns()
        for _ in range(BATCH):
            parse(data)
        return perf_counter_ns() - start
    print(name, case, BATCH, file=worker.stdin, flush=True)
    line = worker.stdout.readline()
    if not line:
        raise RuntimeError(f"Rust benchmark exited with status {worker.wait()}")
    return int(line)


def benchmark(worker, case, data):
    verify(case, data)
    samples = {model: [] for model in MODELS}
    for model in MODELS:
        sample(worker, model, case, data)
    for i in range(ROUNDS):
        offset = i % len(MODELS)
        for model in MODELS[offset:] + MODELS[:offset]:
            samples[model].append(sample(worker, model, case, data))
    return {
        "bytes": len(data),
        "sha256": hashlib.sha256(data).hexdigest(),
        "median_ns_per_update": {name: median(times) / BATCH for name, times in samples.items()},
        "batch_ns": samples,
    }


def main():
    command = ["cargo", "run", "--release", "--locked", "--quiet", "--"]
    command.extend(f"{case}={path}" for case, path in CASES.items())
    with subprocess.Popen(command, cwd=ROOT, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True) as worker:
        results = {case: benchmark(worker, case, path.read_bytes()) for case, path in CASES.items()}
        worker.stdin.close()
        if worker.wait():
            raise subprocess.CalledProcessError(worker.returncode, command)
    packages = tomllib.loads((ROOT / "Cargo.lock").read_text(encoding="utf-8"))["package"]
    print(json.dumps({
        "rustc": subprocess.check_output(["rustc", "--version"], cwd=ROOT, text=True).strip(),
        "python": platform.python_version(),
        "platform": [platform.system(), platform.machine()],
        "versions": {
            **{p["name"]: p["version"] for p in packages if p["name"] in ("paperplane-types", "teloxide-core", "serde_json")},
            **{name: version(name) for name in ("aiogram", "pydantic", "pydantic-core")},
        },
        "rounds": ROUNDS,
        "iterations_per_batch": BATCH,
        "cases": results,
    }, indent=2))


if __name__ == "__main__":
    main()

"""Run one audited Linux development benchmark and retain its evidence in a new directory.

From the checkout: python -m monade_tools.bench_run CORPUS NEW_DIR --limit-mib 64
--memory-mib 256 --held-mib 16 --setting mixer=off. Two runs: `learn` trains and
saves the mind in NEW_DIR/mind (learn-report.txt), then `bench --mind` measures it
with the word window replayed (report.txt). Repeat with another NEW_DIR for each
predeclared variant. Pass each frozen.csv and report.txt to
monade_tools.experiment with an independently prepared source-block mapping.
Keep the checkout, executable and corpus fixed throughout a run.
The limit controls statistical training. Concept preparation has its own budget.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import signal
import subprocess
import sys
import time

from . import split_audit
from .experiment import read_run

# Variants vary model controls only. Corpus, splits, budgets and artifact paths
# are supplied by the runner. In particular a setting cannot unseal the test.
CHOICES = {
    "mixer": ("on", "off"), "words": ("yes", "no", "control"),
    "concepts": ("yes", "no", "exact", "control"),
    "groups": ("yes", "no"), "logos": ("yes", "no", "control", "ordinary"),
    "exchange": ("yes", "no", "control", "shuffled"), "levels": ("1", "2", "3"),
    "concept-logos": ("yes", "no"), "consolidate": ("yes", "no"),
    "redundant": ("keep", "skip"),
}


# The settings that the measure of a saved mind needs too (the rest are only for training).
MEASURE = ("mixer", "words", "redundant")


def settings_flags(settings: list[str]) -> list[str]:
    flags = []
    used = set()
    for setting in settings:
        key, sep, value = setting.partition("=")
        if not sep or value not in CHOICES.get(key, ()) or key in used:
            raise ValueError(f"unknown, invalid or repeated setting: {setting}")
        used.add(key)
        flags.extend([f"--{key}", value])
    return flags


def digest(path: Path) -> str:
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def write_json(path: Path, data: dict) -> None:
    temporary = path.with_suffix(".tmp")
    temporary.write_text(json.dumps(data, sort_keys=True, indent=2) + "\n", encoding="utf-8")
    temporary.replace(path)


def build(repo: Path, out: Path) -> Path:
    with (out / "build.log").open("w", encoding="utf-8") as log:
        proc = subprocess.run(["cargo", "build", "--release", "--locked", "-p", "monade-run",
                               "--bin", "monade-run", "--message-format=json-render-diagnostics"],
                              cwd=repo, stdout=subprocess.PIPE, stderr=log, text=True, check=True)
    for line in proc.stdout.splitlines():
        event = json.loads(line)
        if event.get("reason") == "compiler-artifact" and event["target"]["name"] == "monade-run" and event.get("executable"):
            return Path(event["executable"])
    raise ValueError("Cargo reported no monade-run executable")


def measure_flags(flags: list[str]) -> list[str]:
    """The flags of `settings_flags` that `bench --mind` takes too."""
    pairs = zip(flags[::2], flags[1::2])
    return [x for key, value in pairs if key[2:] in MEASURE for x in (key, value)]


def measure(argv: list[str], out: Path, timeout: int, prefix: str = "") -> dict:
    """Linux wait4 rusage for this invocation; peak RSS is a high-water mark, not summed tree RSS."""
    with (out / f"{prefix}report.txt").open("wb") as report, (out / f"{prefix}stderr.txt").open("wb") as errors:
        start = time.monotonic()
        child = subprocess.Popen(argv, cwd=out, stdout=report, stderr=errors, start_new_session=True)
        timed_out = False
        try:
            while True:
                pid, status, usage = os.wait4(child.pid, os.WNOHANG)
                if pid:
                    break
                if time.monotonic() - start >= timeout:
                    timed_out = True
                    os.killpg(child.pid, signal.SIGKILL)
                    _, status, usage = os.wait4(child.pid, 0)
                    break
                time.sleep(0.02)
            child.returncode = os.waitstatus_to_exitcode(status)
        finally:
            if child.returncode is None:
                os.killpg(child.pid, signal.SIGKILL)
                child.wait()
    return dict(exit_code=child.returncode, timed_out=timed_out,
                wall_seconds=time.monotonic() - start, user_cpu_seconds=usage.ru_utime,
                system_cpu_seconds=usage.ru_stime, wait4_maxrss_kib=usage.ru_maxrss)


def run(corpus: Path, out: Path, memory: int, limit: int, held: int, timeout: int,
        settings: list[str]) -> dict:
    if sys.platform != "linux" or min(memory, limit, held, timeout) < 1:
        raise ValueError("requires Linux and positive budgets")
    flags = settings_flags(settings)
    corpus, out = corpus.resolve(), out.resolve()
    if not corpus.is_dir() or out.is_relative_to(corpus):
        raise ValueError("supply a corpus directory and a separate output directory")
    repo = Path(subprocess.check_output(["git", "rev-parse", "--show-toplevel"], text=True).strip())
    out.mkdir(parents=True, exist_ok=False)
    manifest = dict(schema=1, status="incomplete", corpus=str(corpus), os=platform.platform(),
                    architecture=platform.machine(), cpu_count=os.cpu_count(), timeout_seconds=timeout,
                    initial_seed="0x4d4f4e4144450001 (fixed by the engine)",
                    settings=settings, memory_mib=memory, training_limit_mib=limit, held_mib=held)
    try:
        # Metadata describes this checkout. Only the executable digest identifies the build.
        manifest["commit"] = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=repo, text=True).strip()
        manifest["working_tree_dirty"] = bool(subprocess.check_output(["git", "status", "--porcelain"], cwd=repo))
        manifest["rustc"] = subprocess.check_output(["rustc", "-Vv"], cwd=repo, text=True).strip()
        audit = split_audit.audit(corpus)
        write_json(out / "split-audit.json", audit)
        if audit["exact"] or audit["near"] or not audit["has_both_splits"]:
            raise ValueError("development split audit failed; inspect split-audit.json")
        binary = build(repo, out)
        manifest["binary_sha256"] = digest(binary)
        mind = out / "mind"
        learn = [str(binary), "learn", "--corpus", str(corpus), "--mind", str(mind),
                 "--memory-mb", str(memory), "--limit", str(limit), *flags]
        manifest["learn_argv"] = learn
        write_json(out / "manifest.json", manifest)
        trained = measure(learn, out, timeout, "learn-")
        manifest["learn_measurement"] = trained
        if trained["exit_code"] != 0:
            raise ValueError(f"learn exited {trained['exit_code']}; inspect learn-stderr.txt")
        log = (out / "learn-report.txt").read_text(encoding="utf-8")
        training = re.findall(r"^provenance  training BLAKE3 ([0-9a-f]{64}) ·", log, re.M)
        window = re.findall(r"^window      BLAKE3 ([0-9a-f]{64})", log, re.M)
        if len(training) != 1:
            raise ValueError("learn report without training provenance")
        argv = [str(binary), "bench", "--corpus", str(corpus), "--mind", str(mind), "--memory-mb", str(memory),
                "--held", str(held), "--per-work", str(out / "frozen.csv"), *measure_flags(flags),
                *(["--replay-window", window[0]] if window else [])]
        manifest["argv"] = argv
        write_json(out / "manifest.json", manifest)
        measurement = measure(argv, out, timeout)
        manifest["measurement"] = measurement
        if measurement["exit_code"] != 0:
            raise ValueError(f"bench exited {measurement['exit_code']}; inspect stderr.txt")
        result = read_run(out / "frozen.csv", out / "report.txt")
        if any(split_audit.split_for(w) != "validation" for w in result.works):
            raise ValueError("expected validation-only work IDs")
        manifest.update(status="complete", training_blake3=training[0], held_blake3=result.held_digest,
                        held_works=len(result.works), held_characters=sum(n for n, _ in result.works.values()))
    except (OSError, ValueError, subprocess.SubprocessError) as exc:
        manifest.update(status="failed", error=str(exc))
        raise
    finally:
        manifest["sha256"] = {p.name: digest(p) for p in (out / name for name in
                              ("learn-report.txt", "learn-stderr.txt", "report.txt", "stderr.txt", "frozen.csv", "split-audit.json", "build.log")) if p.exists()}
        write_json(out / "manifest.json", manifest)
    return manifest


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("corpus", type=Path)
    parser.add_argument("new_directory", type=Path)
    parser.add_argument("--memory-mib", type=int, required=True)
    parser.add_argument("--limit-mib", type=int, required=True)
    parser.add_argument("--held-mib", type=int, required=True)
    parser.add_argument("--timeout-seconds", type=int, default=3600)
    parser.add_argument("--setting", action="append", default=[], metavar="KEY=VALUE",
                        help="supported controls: " + ", ".join(CHOICES))
    args = parser.parse_args()
    try:
        result = run(args.corpus, args.new_directory, args.memory_mib, args.limit_mib,
                     args.held_mib, args.timeout_seconds, args.setting)
    except (ValueError, OSError, subprocess.SubprocessError) as exc:
        parser.exit(1, f"{exc}\n")
    print(f"{result['held_works']} validation works; evidence in {args.new_directory}")


if __name__ == "__main__":
    main()

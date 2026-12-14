"""Rebuild the development portion of Monade's 203-chunk regression fixture.

From the checkout run python -m monade_tools.diagnostic_fixture NEW_DIRECTORY.
The source is pinned public repository text. Some chunks share a source across
splits, so only use this for regression checks. Never materialize test works.
"""

import argparse
from pathlib import Path
import subprocess

from blake3 import blake3

from .split_audit import split_for

SOURCE = "58c6ee6d9bb5921fd65e1034cc3dd9c3f314f002"
TRAIN = "21694348a78455c45495203e82c6756f64a4639a441b6a2e356aecebe97bcb91"
HELD = "e13427fdba42e79e6356d90eb1ba3ebbc064c95264324c15f860e545486e934a"


def build(destination: Path) -> None:
    def git(*args: str) -> str:
        return subprocess.check_output(["git", *args], encoding="utf-8")

    names = git("ls-tree", "-r", "--name-only", SOURCE, "docs").splitlines()
    sources = [name for name in names if name.endswith(".md")]
    sources += ["AGENTS.md", "CHANGELOG.md", "CONTEXT.md", "README.md"]
    words = [word for name in sources for word in git("show", f"{SOURCE}:{name}").split()]
    works = {}
    for start in range(0, len(words), 128):
        name = f"work-{start // 128:04}.txt"
        if split_for(name) != "test":
            works[name] = (" ".join(words[start:start + 128]) + "\n").encode()

    # Lock down the exact UTF-8 bytes and deterministic Rust bench order.
    for split, prefix, expected in (("training", "order ", TRAIN), ("validation", "held ", HELD)):
        ids = [name for name in works if split_for(name) == split]
        ids.sort(key=lambda name: blake3((prefix + name).encode()).digest())
        digest = blake3()
        for name in ids:
            if split == "training":
                digest.update(len(name.encode()).to_bytes(8, "little"))
            digest.update(name.encode())
            digest.update(blake3(works[name]).digest())
        if digest.hexdigest() != expected:
            raise ValueError(f"{split} digest differs from the original fixture")

    destination.mkdir(parents=True, exist_ok=False)
    for name, data in works.items():
        (destination / name).write_bytes(data)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("new_directory", type=Path)
    try:
        build(parser.parse_args().new_directory)
    except (OSError, ValueError, subprocess.SubprocessError) as exc:
        parser.exit(1, f"fixture reconstruction failed: {exc}\n")

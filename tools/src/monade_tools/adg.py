"""Measure ADG-0 on named counters of two immutable Monade generations.

Run python -m monade_tools.adg MIND/gen-000001 MIND/gen-000002.
Spelling order zero is the statistical backoff reference for each order-one
row. The previous row is a horizontal control based on byte index only.
Neither reference denotes a physical tree edge or a semantic neighbor.
"""

from __future__ import annotations

import argparse
import json
import random
import struct
import time
from pathlib import Path

from blake3 import blake3

HEADER = "monade mind 0.8 · arenas with BLAKE3 per page of 4096 bytes"
SYMBOLS = 257
SIZES = {"spelling": (SYMBOLS + 1) * SYMBOLS * 4, "see": 9 * 8 * 8 * 2 * 4}


def verified_counters(generation: Path) -> tuple[dict, str]:
    """Read only fixed-width fields and verify their manifest page hashes."""
    arenas = {}
    manifest_hash = blake3()
    with (generation / "manifest.txt").open("rb") as manifest:
        def line() -> str:
            raw = manifest.readline(1024)
            if len(raw) == 1024:
                raise ValueError("oversize manifest line")
            manifest_hash.update(raw)
            return raw.decode("utf-8").rstrip("\r\n")

        if line() != HEADER:
            raise ValueError("unknown checkpoint manifest")
        while entry := line():
            kind, name, size_text = entry.split()
            if kind != "arena":
                raise ValueError(f"expected arena entry, got {entry}")
            size = int(size_text)
            if size < 0:
                raise ValueError("negative arena length")
            if name in SIZES:
                if size != SIZES[name] or name in arenas:
                    raise ValueError(f"incompatible or duplicate {name} arena")
                path = generation / f"{name}.arena"
                with path.open("rb") as handle:
                    data = handle.read(size + 1)
                if len(data) != size:
                    raise ValueError(f"wrong length for {path}")
                for offset in range(0, size, 4096):
                    digest = blake3(data[offset:offset + 4096]).hexdigest()
                    if line() != f"page {digest}":
                        raise ValueError(f"hash mismatch at {path}, byte {offset}")
                arenas[name] = struct.unpack(f"<{size // 4}I", data)
            else:
                for _ in range((size + 4095) // 4096):
                    if not line().startswith("page "):
                        raise ValueError("missing page entry")
        if manifest.read(1):
            raise ValueError("unexpected data after empty manifest line")
    if arenas.keys() != SIZES.keys():
        raise ValueError("missing required arena")
    return arenas, manifest_hash.hexdigest()


def differences(base, target) -> dict:
    histogram = [0] * 33
    target_nonzero = 0
    for previous, value in zip(base, target, strict=True):
        delta = previous ^ value
        if previous ^ delta != value:
            raise ValueError("XOR reconstruction failed")
        histogram[delta.bit_count()] += 1
        target_nonzero += value != 0
    words = sum(histogram)
    changed = words - histogram[0]
    return {
        "words_u32": words,
        "raw_target_bytes": 4 * words,
        "nonzero_targets": target_nonzero,
        "changed_words": changed,
        "changed_bits": sum(i * n for i, n in enumerate(histogram)),
        "changed_bits_histogram_0_to_32": histogram,
    }


def compare(base_dir: Path, target_dir: Path, seed: int) -> dict:
    start_cpu = time.process_time_ns()
    start_wall = time.perf_counter_ns()
    base, base_hash = verified_counters(base_dir)
    target, target_hash = verified_counters(target_dir)
    rng = random.Random(seed)
    comparisons = {}
    # Escape and trial counts have different meanings. Preserve field roles
    # even when shuffling positions to construct the negative control.
    for field, a, b in (
        ("spelling_order_1", base["spelling"][:-SYMBOLS], target["spelling"][:-SYMBOLS]),
        ("spelling_order_0", base["spelling"][-SYMBOLS:], target["spelling"][-SYMBOLS:]),
        ("see_escapes", base["see"][::2], target["see"][::2]),
        ("see_trials", base["see"][1::2], target["see"][1::2]),
    ):
        shuffled = list(a)
        rng.shuffle(shuffled)
        comparisons[field] = {
            "temporal_same_slot": differences(a, b),
            "shuffled_base": differences(shuffled, b),
        }
    order_one = target["spelling"][:-SYMBOLS]
    order_zero = target["spelling"][-SYMBOLS:]
    comparisons["spelling_order_one"] = {
        "vertical_backoff": differences(
            (order_zero[i % SYMBOLS] for i in range(len(order_one))), order_one
        ),
        "horizontal_preceding_row": differences(order_one[:-SYMBOLS], order_one[SYMBOLS:]),
    }
    return {
        "protocol": "ADG-0/counter-slots/v1",
        "control_seed": seed,
        "base_generation": base_dir.name,
        "target_generation": target_dir.name,
        "base_manifest_blake3": base_hash,
        "target_manifest_blake3": target_hash,
        "payload_bytes_read": 2 * sum(SIZES.values()),
        "comparisons": comparisons,
        "cpu_ns": time.process_time_ns() - start_cpu,
        "wall_ns": time.perf_counter_ns() - start_wall,
    }


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base", type=Path)
    parser.add_argument("target", type=Path)
    parser.add_argument("--seed", type=int, default=0)
    args = parser.parse_args()
    try:
        report = compare(args.base, args.target, args.seed)
    except (ValueError, OSError) as exc:
        parser.exit(1, f"ADG measurement failed: {exc}\n")
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    main()

"""Compare a declared family of frozen compression runs on identical held-out works.

Run with `python -m monade_tools.experiment --help`. Supply a JSON object mapping
each work ID to its independent source block (for example one author or book).
Predeclare the family, blocking and primary metric before examining the results.
The micro-BPC difference weights by characters. The two-sided sign test addresses
a different question: whether non-tied independent blocks favor either run with
equal probability under the null. Holm adjustment covers the complete supplied family.
"""
from __future__ import annotations

import argparse
import json
import re
from collections import Counter
from dataclasses import dataclass
from fractions import Fraction
from pathlib import Path

from blake3 import blake3

HEADER = "# monade bench per-work frozen-global: id chars cost_q16"
MAX_BLOCKS = 4096
MAX_VARIANTS = 64


@dataclass
class Run:
    held_digest: str
    training: str
    works: dict[str, tuple[int, int]]
    score_digest: str | None = None
    checkpoint: dict | None = None


def read_run(scores: Path, report: Path) -> Run:
    works = {}
    score_hash = blake3()
    with scores.open("rb") as lines:
        header = next(lines, b"")
        score_hash.update(header)
        if header.decode("utf-8").strip() != HEADER:
            raise ValueError(f"{scores}: expected frozen-global score header")
        for raw in lines:
            score_hash.update(raw)
            fields = raw.decode("utf-8").rstrip().rsplit(maxsplit=2)
            if len(fields) != 3:
                raise ValueError(f"{scores}: invalid score row")
            name, n, cost = fields
            chars, q16 = int(n), int(cost)
            if name in works or chars < 0 or q16 < 0 or (chars == 0 and q16):
                raise ValueError(f"{scores}: duplicate or invalid work {name!r}")
            works[name] = chars, q16
    log = report.read_text(encoding="utf-8")
    provenance = re.findall(r"^provenance  training BLAKE3 ([0-9a-f]{64}|unavailable \(checkpoint\)) · held BLAKE3 ([0-9a-f]{64}) ·", log, re.M)
    totals = re.findall(r"^(?:validation|test)\s+(\d+) works · (\d+) characters ·", log, re.M)
    frozen = re.findall(r"^  monade frozen-global\s+(\d+)\.(\d{3})\s", log, re.M)
    if len(provenance) != 1 or len(totals) != 1 or len(frozen) != 1:
        raise ValueError(f"{report}: expected one bench report with complete provenance")
    total = sum(n for n, _ in works.values())
    if not total or (len(works), total) != tuple(map(int, totals[0])):
        raise ValueError(f"{scores}: held-out work or character counts disagree with report")
    milli = sum(cost for _, cost in works.values()) * 1000 // (65536 * total)
    if milli != int(frozen[0][0]) * 1000 + int(frozen[0][1]):
        raise ValueError(f"{scores}: frozen score disagrees with report")
    training, digest = provenance[0]
    # Older reports lack these lines. Keep them readable and explicitly
    # distinguish them from reports bound to the exact score file.
    hashes = [line for line in log.splitlines() if line.startswith("frozen-file")]
    if hashes and hashes != [f"frozen-file BLAKE3 {score_hash.hexdigest()}"]:
        raise ValueError(f"{scores}: frozen file hash disagrees with report")
    checkpoint = None
    sources = [line for line in log.splitlines() if line.startswith("checkpoint-source")]
    if sources:
        match = re.fullmatch(r"checkpoint-source manifest BLAKE3 ([0-9a-f]{64}) · ledger BLAKE3 "
                             r"([0-9a-f]{64}) · shared held keys ([0-9]+) · training content unverified", sources[0])
        if len(sources) != 1 or not match or training != "unavailable (checkpoint)":
            raise ValueError(f"{report}: invalid checkpoint provenance")
        checkpoint = dict(manifest_blake3=match[1], ledger_blake3=match[2],
                          shared_held_keys=int(match[3]), training_content_verified=False)
    return Run(digest, training, works, score_hash.hexdigest() if hashes else None, checkpoint)


def sign_test(positive: int, negative: int) -> Fraction:
    n = positive + negative
    # Tied blocks provide no directional information. Exact fair-coin binomial tail.
    coefficient = tail = 1
    for i in range(1, min(positive, negative) + 1):
        coefficient = coefficient * (n - i + 1) // i
        tail += coefficient
    return min(Fraction(1), Fraction(2 * tail, 1 << n))


def compare(base: Run, variants: dict[str, Run], blocks: dict[str, str]) -> list[dict]:
    if not 1 <= len(variants) <= MAX_VARIANTS:
        raise ValueError("supply 1 to 64 variants")
    if set(blocks) != base.works.keys() or not all(isinstance(v, str) and v for v in blocks.values()):
        raise ValueError("every work needs exactly one named source block")
    if not 2 <= len(set(blocks.values())) <= MAX_BLOCKS:
        raise ValueError("supply 2 to 4096 independent source blocks")
    rows = []
    p_values = []
    for label, run in variants.items():
        if base.held_digest != run.held_digest or base.works.keys() != run.works.keys():
            raise ValueError(f"{label}: different held-out digest or IDs")
        delta = Counter()
        chars = 0
        for work, (count, original) in base.works.items():
            n, candidate = run.works[work]
            if n != count:
                raise ValueError(f"{label}: length differs for {work}")
            chars += n
            delta[blocks[work]] += candidate - original
        wins = sum(d < 0 for d in delta.values())
        losses = sum(d > 0 for d in delta.values())
        p = sign_test(wins, losses)
        p_values.append(p)
        rows.append(dict(variant=label, training_digest=run.training,
                         frozen_file_blake3=run.score_digest, checkpoint=run.checkpoint, delta_bpc=sum(delta.values()) / (65536 * chars),
                         improved_blocks=wins, worsened_blocks=losses, tied_blocks=len(delta)-wins-losses,
                         sign_p=str(p)))
    adjusted = Fraction(0)
    for rank, i in enumerate(sorted(range(len(rows)), key=p_values.__getitem__)):
        adjusted = max(adjusted, min(1, p_values[i] * (len(rows)-rank)))
        rows[i]["holm_p"] = str(adjusted)
    return rows


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", nargs=2, metavar=("SCORES", "REPORT"), type=Path, required=True)
    parser.add_argument("--candidate", nargs=3, metavar=("NAME", "SCORES", "REPORT"), action="append", required=True)
    parser.add_argument("--blocks", type=Path, required=True, help="JSON mapping work IDs to independent source blocks")
    args = parser.parse_args()
    try:
        labels = [label for label, _, _ in args.candidate]
        if len(set(labels)) != len(labels) or len(labels) > MAX_VARIANTS:
            raise ValueError("supply up to 64 uniquely named comparisons")
        base = read_run(*args.baseline)
        variants = {name: read_run(Path(scores), Path(report)) for name, scores, report in args.candidate}
        blocks = json.loads(args.blocks.read_text(encoding="utf-8"))
        if not isinstance(blocks, dict):
            raise ValueError("expected an object mapping work IDs to source blocks")
        result = compare(base, variants, blocks)
        print(json.dumps(dict(held_digest=base.held_digest, baseline_training=base.training,
                              baseline_frozen_file_blake3=base.score_digest, baseline_checkpoint=base.checkpoint,
                              works=len(base.works), blocks=len(set(blocks.values())), comparisons=result),
                         indent=2))
    except (ValueError, OSError) as exc:
        parser.exit(2, f"{exc}\n")


if __name__ == "__main__":
    main()

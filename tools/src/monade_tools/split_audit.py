"""Check the development splits used by Rust bench, without opening sealed test works."""

from collections import Counter, defaultdict
from contextlib import ExitStack
from pathlib import Path
import os

import blake3
import zstandard

from . import corpus


def split_for(work_id: str) -> str:
    digest = blake3.blake3(work_id.encode()).digest()
    bucket = int.from_bytes(digest[:8], "little") % 10
    return "test" if bucket < 2 else "validation" if bucket == 2 else "training"


def fingerprint(path: Path) -> tuple[str, list[int]]:
    """Hash decompressed bytes, retaining only enough prefix for the standard sketch."""
    digest = blake3.blake3()
    prefix = bytearray()
    prefix_limit = 4 * corpus.SKETCH_CHARS
    with ExitStack() as stack:
        source = stack.enter_context(path.open("rb"))
        if path.name.endswith(".zst"):
            source = stack.enter_context(zstandard.ZstdDecompressor().stream_reader(source))
        while chunk := source.read(65536):
            digest.update(chunk)
            prefix.extend(chunk[:prefix_limit - len(prefix)])
    return digest.hexdigest(), corpus.sketch(prefix.decode("utf-8", errors="replace"))


def audit(root: Path) -> dict:
    """Look for exact copies and overlapping prefix sketches across training and validation."""
    counts = Counter()
    groups = defaultdict(lambda: defaultdict(list))
    postings = defaultdict(list)

    def raise_error(error):
        raise error

    for directory, _, filenames in os.walk(root, onerror=raise_error):
        for name in sorted(filenames):
            if not name.endswith((".txt", ".txt.zst")):
                continue
            path = Path(directory, name)
            work = path.relative_to(root).as_posix()
            split = split_for(work)
            counts[split] += 1
            if split == "test":
                continue
            digest, sketch = fingerprint(path)
            groups[digest][split].append(work)
            for value in sketch:
                # A ubiquitous shingle has no discriminative value for this audit.
                if len(postings[value]) <= corpus.COMMON:
                    postings[value].append((split, work, digest))

    exact = [
        {"blake3": digest, **{s: sorted(ids) for s, ids in splits.items()}}
        for digest, splits in sorted(groups.items()) if len(splits) > 1
    ]
    shared = Counter()
    for members in postings.values():
        if len(members) > corpus.COMMON:
            continue
        training = [(w, h) for s, w, h in members if s == "training"]
        for split, validation, digest in members:
            if split == "validation":
                for work, train_digest in training:
                    if digest != train_digest:
                        shared[work, validation] += 1
    near = [
        {"training": a, "validation": b, "shared": n}
        for (a, b), n in sorted(shared.items()) if n >= corpus.NEAR_SHARED
    ]
    return {"schema": 1, "counts": dict(counts), "exact": exact, "near": near,
            "has_both_splits": bool(counts["training"] and counts["validation"])}

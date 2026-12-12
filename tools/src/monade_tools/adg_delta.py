"""ADG-1a. One raw spelling/SEE snapshot and one temporal dependent snapshot.

Experimental byte strings only. Schema 1 fixes the order to spelling, then SEE,
using the engine's little-endian u32 values. Immutable raw bases carry their
source manifest digest and checksum; references hash the *entire* raw base.
Run python -m monade_tools.adg_delta BASE_GENERATION TARGET_GENERATION.
"""

import argparse
import json
import struct
import time
from pathlib import Path

import zstandard as zstd
from blake3 import blake3

from .adg import SIZES, verified_counters

RAW = b"ADG1R"
DELTA = b"ADG1D"
HASH = 32
HEADER = len(RAW) + 2 * HASH
SIZE = SIZES["spelling"] + SIZES["see"]
BLOCK = 256
BLOCKS = (SIZE + BLOCK - 1) // BLOCK


def raw_snapshot(manifest: bytes, payload: bytes) -> bytes:
    if len(manifest) != HASH or len(payload) != SIZE:
        raise ValueError("wrong manifest or counter payload length")
    return RAW + manifest + blake3(payload).digest() + payload


def checked_raw(snapshot: bytes, expected_manifest: bytes) -> memoryview:
    if len(snapshot) != HEADER + SIZE or not snapshot.startswith(RAW):
        raise ValueError("base must be a complete schema-1 raw snapshot")
    if len(expected_manifest) != HASH or snapshot[5:37] != expected_manifest:
        raise ValueError("unexpected raw generation")
    payload = memoryview(snapshot)[HEADER:]
    if blake3(payload).digest() != snapshot[37:HEADER]:
        raise ValueError("raw content checksum mismatch")
    return payload


def make_delta(base: bytes, base_id: bytes, target: bytes, target_id: bytes) -> bytes:
    previous = checked_raw(base, base_id)
    current = checked_raw(target, target_id)
    result = bytearray(DELTA + target[5:HEADER] + blake3(base).digest())
    for i in range(0, SIZE, BLOCK):
        chunk = current[i:i + BLOCK]
        edits = bytearray()
        for pos, byte in enumerate(chunk):
            mask = previous[i + pos] ^ byte
            if mask:
                edits.extend((pos, mask))
        if not edits:
            result.append(0)
        elif 1 + len(edits) < len(chunk):
            result.extend((1, len(edits) // 2))
            result.extend(edits)
        else:
            result.append(2)
            result.extend(chunk)
    return bytes(result)


def restore(base: bytes, base_id: bytes, delta: bytes, target_id: bytes) -> bytes:
    previous = checked_raw(base, base_id)
    start = HEADER + HASH
    if not start + BLOCKS <= len(delta) <= start + BLOCKS + SIZE:
        raise ValueError("invalid bounded delta length")
    if not delta.startswith(DELTA) or delta[5:37] != target_id:
        raise ValueError("unknown delta schema or target generation")
    if delta[HEADER:start] != blake3(base).digest():
        raise ValueError("wrong base reference")
    out = bytearray(previous)
    cursor = start
    for i in range(0, SIZE, BLOCK):
        if cursor >= len(delta):
            raise ValueError("missing block tag")
        tag = delta[cursor]
        cursor += 1
        length = min(BLOCK, SIZE - i)
        if tag == 0:
            continue
        if tag == 2:
            if len(delta) - cursor < length:
                raise ValueError("truncated raw block")
            out[i:i + length] = delta[cursor:cursor + length]
            cursor += length
        elif tag == 1:
            if cursor >= len(delta):
                raise ValueError("missing sparse count")
            count = delta[cursor]
            cursor += 1
            if not count or 1 + 2 * count >= length or cursor + 2 * count > len(delta):
                raise ValueError("invalid sparse length")
            last = -1
            for _ in range(count):
                pos, mask = delta[cursor:cursor + 2]
                if not last < pos < length or not mask:
                    raise ValueError("invalid sparse edit")
                out[i + pos] ^= mask
                last = pos
                cursor += 2
        else:
            raise ValueError("unknown delta block")
    if cursor != len(delta) or blake3(out).digest() != delta[37:HEADER]:
        raise ValueError("trailing bytes or target checksum mismatch")
    return RAW + delta[5:HEADER] + out


def load(generation: Path) -> tuple[bytes, bytes]:
    counters, digest = verified_counters(generation)
    manifest = bytes.fromhex(digest)
    payload = b"".join(struct.pack(f"<{len(counters[k])}I", *counters[k])
                       for k in ("spelling", "see"))
    return raw_snapshot(manifest, payload), manifest


def measure(base_dir: Path, target_dir: Path) -> dict:
    start = time.perf_counter_ns()
    base, base_id = load(base_dir)
    target, target_id = load(target_dir)
    encoded_start = time.perf_counter_ns()
    delta = make_delta(base, base_id, target, target_id)
    decoded_start = time.perf_counter_ns()
    if restore(base, base_id, delta, target_id) != target:
        raise ValueError("target reconstruction failed")
    decoded_end = time.perf_counter_ns()
    # Independent frames keep the base addressable for either scheme.
    compressor = zstd.ZstdCompressor(level=3)
    compressed = [compressor.compress(blob) for blob in (base, target, delta)]
    for frame, expected in zip(compressed, (base, target, delta), strict=True):
        if zstd.ZstdDecompressor().decompress(frame) != expected:
            raise ValueError("compressed control reconstruction failed")
    base_z, target_z, delta_z = map(len, compressed)
    return dict(schema="ADG-1a/temporal-counters/v1", base_manifest=base_id.hex(),
                target_manifest=target_id.hex(), raw_base_bytes=len(base),
                raw_target_bytes=len(target), delta_target_bytes=len(delta),
                raw_pair_bytes=len(base) + len(target), delta_pair_bytes=len(base) + len(delta),
                load_ns=encoded_start - start, encode_ns=decoded_start - encoded_start,
                decode_and_check_ns=decoded_end - decoded_start,
                zstd_version=zstd.ZSTD_VERSION, zstd_level=3,
                zstd_raw_pair_bytes=base_z + target_z, zstd_delta_pair_bytes=base_z + delta_z)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base", type=Path)
    parser.add_argument("target", type=Path)
    args = parser.parse_args()
    try:
        print(json.dumps(measure(args.base, args.target), indent=2))
    except (ValueError, OSError) as exc:
        parser.exit(1, f"ADG measurement failed: {exc}\n")

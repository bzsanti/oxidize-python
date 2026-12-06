#!/usr/bin/env python3
"""Index public Rustdoc paths, inherent methods and named fields for parity review."""

import argparse
import gzip
import json
from pathlib import Path


def build_index(source: Path, commit: str) -> dict:
    doc = json.loads(source.read_text())
    index = doc["index"]
    symbols = {}

    def record(kind: str, path: str, item: dict | None) -> None:
        details = item.get("inner", {}).get(kind, {}) if item else {}
        entry = {"kind": kind}
        if item and item.get("span"):
            span = item["span"]
            entry["source"] = [span["filename"], span["begin"][0], span["end"][0]]
        if kind == "function":
            entry["inputs"] = details.get("sig", {}).get("inputs", [])
            entry["output"] = details.get("sig", {}).get("output")
        elif kind == "struct_field":
            entry["type"] = details
        elif kind == "variant" and isinstance(details, dict):
            entry["fields"] = details.get("kind")
        symbols[path] = entry

    for item_id, pathinfo in doc["paths"].items():
        if pathinfo["crate_id"] != 0:
            continue
        kind = pathinfo["kind"]
        path = "::".join(pathinfo["path"])
        item = index.get(item_id)
        record(kind, path, item)
        if kind not in ("struct", "enum", "trait") or not item:
            continue
        inner = item["inner"].get(kind, {})
        if kind == "struct":
            shape = inner.get("kind", {})
            fields = shape.get("plain", {}).get("fields", []) if isinstance(shape, dict) else []
            for field_id in fields:
                field = index.get(str(field_id))
                if field and field.get("visibility") == "public" and field.get("name"):
                    record("struct_field", path + "::" + field["name"], field)
        for impl_id in inner.get("impls", []):
            impl = index.get(str(impl_id), {}).get("inner", {}).get("impl", {})
            if impl.get("trait") is not None:
                continue
            for member_id in impl.get("items", []):
                member = index.get(str(member_id))
                if not member or member.get("visibility") != "public" or not member.get("name"):
                    continue
                member_kind = next(iter(member.get("inner", {})), None)
                if member_kind in ("function", "assoc_const", "assoc_type"):
                    record(member_kind, path + "::" + member["name"], member)
    return {
        "source": f"oxidize-pdf v5.7.0 {commit}",
        "generator": "rustdoc JSON format 57; no default features; compression, signatures, semantic, language-detection",
        "warning": "Source index, not a parity percentage. Canonical paths may refer to private modules re-exported publicly. Optional features need separate review.",
        "symbols": {key: symbols[key] for key in sorted(symbols)},
    }


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("rustdoc_json", type=Path)
    parser.add_argument("output_gzip", type=Path)
    parser.add_argument("--commit", default="c6e2ba6358338506e8762cb3d840c2abbf18c7fb")
    args = parser.parse_args()
    payload = json.dumps(build_index(args.rustdoc_json, args.commit), ensure_ascii=False, separators=(",", ":")).encode() + b"\n"
    with args.output_gzip.open("wb") as raw:
        with gzip.GzipFile(fileobj=raw, mode="wb", filename="", mtime=0) as compressed:
            compressed.write(payload)
    print(f"{args.output_gzip}: {len(payload)} bytes uncompressed")


if __name__ == "__main__":
    main()

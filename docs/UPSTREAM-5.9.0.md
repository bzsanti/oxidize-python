# Core 5.9.0 in bridge 0.26.0

Python 0.26.0 pins `oxidize-pdf =5.9.0`, updating the published 0.25.0 baseline (core 5.7.0). The existing binding API and MCP tool catalogue are preserved. This release additionally exposes the core semantic chunking pipeline (`PdfReader.semantic_chunks`), the core token counters (`count_tokens`, `token_counter_available`) and bounded JBIG2 decoding (`decode_jbig2_file`, `decode_jbig2_embedded` with the typed `jbig2_errors` hierarchy).

Core 5.8.0/5.9.0 bring the legible OCR content layer (core #902/#909), semantic chunking corrections (core #897), `rsa 0.10` (core #905/RUSTSEC-2023-0071), the experimental off-by-default recipient encryption (core #642 — not exposed in this bridge), `/R 3` key derivation from `/Length` (core #900), `/Rotate 180` positioned reading order (core #910), and the additive run-geometry and annotation-occurrence APIs (core #911/#912 — not exposed in this bridge yet). The `with_parse_scope` equivalence recorded in `docs/PARITY_SPEC.md` remains vacuously true until a core parser-scope surface is observable from the bridge.

Core 5.9.0 does not imply full Python API parity. The release workflow validates the tagged commit before publishing to PyPI.

# 0.26.0

- Update the Rust core from 5.7.0 to 5.9.0 (pins `=5.9.0`).
- Expose the core semantic chunking pipeline as `PdfReader.semantic_chunks`.
- Expose core token counters: `count_tokens`, `token_counter_available`, `PdfReader.rag_chunks_with_builtin_counter`.
- Expose bounded JBIG2 decoding: `decode_jbig2_file`, `decode_jbig2_embedded` with the typed `jbig2_errors` hierarchy and `Jbig2DecodeLimits` budgets.
- Shared annotation objects are now listed per page occurrence (`notes()`/`highlights()`); legacy object-only edits on a shared target raise an explicit ambiguity `PdfError` instead of rejecting the document (core #912 behavior; occurrence-scoped editing is not yet exposed).
- Record the `with_parse_scope` equivalence result in the parity spec (no observable parser-scope surface in the bridge).

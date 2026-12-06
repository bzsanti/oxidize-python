# Core 5.7.0 public surface snapshot

Source: `oxidize-pdf` tag `v5.7.0`, commit `c6e2ba6358338506e8762cb3d840c2abbf18c7fb`. The compressed JSON stores 9,460 canonical paths, public associated items and named public fields, with Rustdoc input/output types and source spans. It is an index for review, not a parity score; aliases/re-exports and optional features require separate handling.

Generated from an isolated archive of the tag, with `rustc 1.94.0-nightly (7b5cde737 2025-12-27)`:

```sh
CARGO_TARGET_DIR=/tmp/oxidize-core-570-target cargo +nightly rustdoc -p oxidize-pdf --lib --no-default-features --features compression,signatures,semantic,language-detection -- -Z unstable-options --output-format json
python3 docs/evidence/issue-710-core-570/generate_public_surface.py /tmp/oxidize-core-570-target/doc/oxidize_pdf.json docs/evidence/issue-710-core-570/public-surface.json.gz
```

The normal Python dependency enables `compression,signatures,semantic,language-detection` and Python itself enables `unstable-spi`. The Rustdoc snapshot above omits `unstable-spi`; a second source pass including `external-images,performance,rayon,tiktoken,unstable-spi` found 117 additional canonical paths and no removals. Tesseract features were not built because they require an external executable. All 17 core feature declarations were reviewed directly in the tag's Cargo manifest.

The generator source is committed beside this README as `generate_public_surface.py`. Run it against the Rustdoc JSON path to reproduce the compressed index. Compressed JSON SHA-256: `70ea61430bea3b31bc726b66f482385fcf94839bedd364d71bd0cb47d0c3d444`.

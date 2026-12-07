# Bounded JBIG2 decoding in Python

The Python source exposes the public checked JBIG2 decoder from Rust core 5.7.0. It accepts a standalone `.jb2` file or an embedded JBIG2 segment stream with optional global segments. It does not invoke an external encoder, Tesseract, or a C/C++ library.

```python
from oxidize_pdf import Jbig2DecodeLimits, decode_jbig2_file

limits = Jbig2DecodeLimits(max_input_bytes=8_000_000, max_output_bytes=32_000_000)
document = decode_jbig2_file(jbig2_bytes, limits)
for page in document.pages:
    if page.pixels_kind == "bilevel":
        samples = page.bilevel_data  # packed rows, MSB first, 1 means black
    else:
        palette = page.palette      # colour_space, sample_bits, exact component values
        indices = page.indices      # row-major palette indices
        coverage = page.coverage    # False means transparent
```

`decode_jbig2_embedded(data, globals=None, limits=None)` accepts already-decoded global segments. Both calls return owned pages sorted by page number. Page dimensions and resolution are integers; resolution is in pixels per metre, with zero meaning unspecified. Bilevel rows are byte-aligned. Colour pages retain source `rgb`, `srgb`, or `adobe_rgb` spaces and 8-, 16-, or 32-bit component integers; the binding does not normalize or convert them to RGBA. `palette`, `indices` and `coverage` are `None` for bilevel pages; `bilevel_data` is `None` for colour pages.

`Jbig2DecodeLimits` exposes the seven cumulative core decoder budgets: `max_input_bytes`, `max_allocation_bytes`, `max_output_bytes`, `max_work`, `max_segments`, `max_references`, and `max_pages`. Omitting a core limit uses the core default. `max_python_result_bytes` separately caps the estimated size of each `bilevel_data`, `palette`, `indices`, and `coverage` getter result (default: 256 MiB); oversized access raises `MemoryError` before materialization. This is a per-access bridge guard, not a cumulative core decoder budget. The default allows at most about 5.59 million colour pixels for `indices` (48 estimated bytes per entry); callers needing a larger Python list can explicitly raise `max_python_result_bytes`. `document.pages` reuses page objects instead of duplicating native pixel buffers. Python list getters return independent snapshots. A negative or out-of-range Python integer is rejected before decoding. The decoder never falls back to the legacy unchecked path when a limit or format check fails.

Decoder failures inherit `Jbig2DecodeError` and `PdfError`; invalid Python argument types and out-of-range integers raise `TypeError` and `OverflowError` before decoding. `code` identifies `invalid_data`, `resource_limit`, `allocation_failed`, or `unknown_necessary_extension`; `details` retains the corresponding native fields (`detail`, `resource` plus `limit`, or `extension`). The subclasses are `Jbig2InvalidDataError`, `Jbig2ResourceLimitError`, `Jbig2AllocationError`, and `Jbig2UnsupportedExtensionError`. The checked Rust decoder still rejects some JBIG2 format variants; this API reports those rejections and does not promise universal T.88 decoding.

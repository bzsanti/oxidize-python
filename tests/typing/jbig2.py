from oxidize_pdf import (
    Jbig2DecodeLimits, Jbig2Document, Jbig2Page, Jbig2PaletteColor,
    Jbig2DecodeError, decode_jbig2_embedded, decode_jbig2_file,
)

limits = Jbig2DecodeLimits(max_output_bytes=4096, max_work=8192, max_python_result_bytes=8192)
python_budget: int = limits.max_python_result_bytes
result: Jbig2Document = decode_jbig2_file(b"", limits)
embedded: Jbig2Document = decode_jbig2_embedded(b"", b"", limits)
page: Jbig2Page = result.pages[0]
kind: str = page.pixels_kind
bitmap: bytes | None = page.bilevel_data
palette: list[Jbig2PaletteColor] | None = page.palette
if palette:
    bits: int = palette[0].sample_bits
    components: list[int] = palette[0].samples
try:
    decode_jbig2_file(b"")
except Jbig2DecodeError as error:
    code: str = error.code
    details = error.details

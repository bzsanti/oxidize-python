"""Independent byte-level JBIG2 fixtures for the public 5.7.0 decoder bridge.

These streams are constructed directly from the JBIG2 segment layout; no C/C++
encoder or external fixture generator is involved.
"""

import pickle

import pytest

import oxidize_pdf as pdf

FILE_ID = b"\x97JB2\r\n\x1a\n"


def segment(number: int, kind: int, page: int, body: bytes = b"") -> bytes:
    return (number.to_bytes(4, "big") + bytes((kind, 0, page))
            + len(body).to_bytes(4, "big") + body)


def page_info(width: int, height: int, *, color: bool = False) -> bytes:
    return (width.to_bytes(4, "big") + height.to_bytes(4, "big")
            + b"\x00" * 8 + bytes((0x80 if color else 0, 0, 0)))


def embedded_page(*, color: bool = False) -> bytes:
    return (segment(1, 48, 1, page_info(8, 2, color=color))
            + segment(2, 49, 1))


def standalone_two_pages() -> bytes:
    # Deliberately encode page 2 before page 1. The result order is page number.
    data = (segment(1, 48, 2, page_info(16, 1)) + segment(2, 49, 2)
            + segment(3, 48, 1, page_info(8, 1)) + segment(4, 49, 1)
            + segment(5, 51, 0))
    return FILE_ID + b"\x03" + data


def test_standalone_pages_are_owned_ordered_and_bilevel():
    result = pdf.decode_jbig2_file(standalone_two_pages())
    pages = result.pages
    assert [(p.number, p.width, p.height) for p in pages] == [(1, 8, 1), (2, 16, 1)]
    assert [p.bilevel_data for p in pages] == [b"\x00", b"\x00\x00"]
    assert all(p.pixels_kind == "bilevel" and p.palette is None for p in pages)
    assert result.pages[0] is pages[0]  # No deep clone of pixel buffers.
    pages.clear()
    assert len(result.pages) == 2  # Owned snapshots, not a mutable native alias.


def test_embedded_color_preserves_transparency_and_native_indices():
    page = pdf.decode_jbig2_embedded(embedded_page(color=True), b"").pages[0]
    assert (page.width, page.height, page.pixels_kind) == (8, 2, "color")
    assert page.bilevel_data is None
    assert page.palette == []
    assert page.indices == [0] * 16
    assert page.coverage == [False] * 16
    assert (page.x_resolution, page.y_resolution) == (0, 0)


@pytest.mark.parametrize("field,resource,limit", [
    ("max_input_bytes", "input", 4),
    ("max_allocation_bytes", "allocation", 0),
    ("max_output_bytes", "output", 0),
    ("max_work", "work", 0),
    ("max_segments", "segments", 0),
    ("max_pages", "pages", 0),
])
def test_cumulative_limits_preserve_error_fields(field, resource, limit):
    limits = pdf.Jbig2DecodeLimits(**{field: limit})
    assert getattr(limits, field) == limit
    with pytest.raises(pdf.Jbig2ResourceLimitError) as raised:
        pdf.decode_jbig2_embedded(embedded_page(), limits=limits)
    error = raised.value
    assert isinstance(error, pdf.Jbig2DecodeError)
    assert isinstance(error, pdf.PdfError)
    assert error.code == "resource_limit"
    assert error.details == {"resource": resource, "limit": limit}
    restored = pickle.loads(pickle.dumps(error))
    assert restored.code == error.code and restored.details == error.details


def test_invalid_file_header_is_typed_and_does_not_fall_back():
    with pytest.raises(pdf.Jbig2InvalidDataError) as raised:
        pdf.decode_jbig2_file(b"not a JBIG2 file")
    assert raised.value.code == "invalid_data"
    assert "header" in raised.value.details["detail"]


def test_budget_rejects_negative_or_out_of_range_python_values():
    with pytest.raises(OverflowError):
        pdf.Jbig2DecodeLimits(max_pages=-1)
    with pytest.raises(OverflowError):
        pdf.Jbig2DecodeLimits(max_pages=2**64)
    with pytest.raises(OverflowError):
        pdf.Jbig2DecodeLimits(max_python_result_bytes=-1)
    with pytest.raises(OverflowError):
        pdf.Jbig2DecodeLimits(max_python_result_bytes=2**64)

# MIT test vector from published core 5.7.0 issue882/custom-text-{globals,page}.jb2.
# Colour palette variants below are assembled in Python; no C/C++ tool is used.
BASE_GLOBALS = bytes.fromhex(
    "000000010001000000000f000100000001000000015f80800040000000023501000000000a"
    "00000000000000000180000000033501000000000a000000000100000002800000000435"
    "01000000000a01000000000000000108"
)
BASE_PAGE = bytes.fromhex(
    "00000005300101000000130000000100000001000000000000000000000000000006079f02010403"
    "010000002c00000001000000010000000000000000000011003f0000000101000000000000000000"
    "000000000000000000fffffffe31000100000000"
)


def colour_page_with_palette_reference() -> bytes:
    page = bytearray(BASE_PAGE)
    page[27] = 0xc0  # Colour-capable page with operator override.
    page[61] = 0x0c  # Coloured text with external REPLACE.
    page[89:89] = bytes((1, 1, 0, 0, 0, 1, 1, 32, 0, 0, 0, 12))
    header = (8).to_bytes(4, "big") + b"\x07" + (0xe0000005).to_bytes(4, "big")
    header += bytes((0x3f, 2, 1, 4, 3, 7, 1)) + (56).to_bytes(4, "big")
    page[30:45] = header
    return bytes(page)


@pytest.mark.parametrize("space_flag,color_space", [
    (0, "rgb"), (2, "srgb"), (4, "adobe_rgb"),
])
@pytest.mark.parametrize("bits,sample_bytes,expected", [
    (8, bytes((12, 34, 56)), [12, 34, 56]),
    (16, bytes.fromhex("123456789abc"), [0x1234, 0x5678, 0x9abc]),
    (32, bytes.fromhex("12345678ffffffff00000007"), [0x12345678, 0xffffffff, 7]),
])
def test_palette_sample_precision_and_coverage(space_flag, color_space, bits, sample_bytes, expected):
    palette_data = bytes((space_flag, 3, bits // 8, 0, 0, 0, 1)) + sample_bytes
    palette_segment = (7).to_bytes(4, "big") + bytes((54, 1, 0))
    palette_segment += len(palette_data).to_bytes(4, "big") + palette_data
    page = pdf.decode_jbig2_embedded(
        colour_page_with_palette_reference(), BASE_GLOBALS + palette_segment
    ).pages[0]
    assert page.pixels_kind == "color"
    assert page.bilevel_data is None
    assert page.indices == [0] and page.coverage == [True]
    assert len(page.palette) == 1
    assert page.palette[0].color_space == color_space
    assert page.palette[0].sample_bits == bits
    assert page.palette[0].samples == expected


def test_missing_palette_reference_rejects_input():
    with pytest.raises(pdf.Jbig2InvalidDataError) as raised:
        pdf.decode_jbig2_embedded(colour_page_with_palette_reference(), BASE_GLOBALS)
    assert "reference" in raised.value.details["detail"]


def test_necessary_extension_keeps_original_code():
    stream = (segment(1, 48, 1, page_info(8, 1))
              + segment(2, 62, 1, bytes.fromhex("a0000003"))
              + segment(3, 49, 1))
    with pytest.raises(pdf.Jbig2UnsupportedExtensionError) as raised:
        pdf.decode_jbig2_embedded(stream)
    assert raised.value.code == "unknown_necessary_extension"
    assert raised.value.details == {"extension": 0xa0000003}


def test_reference_count_budget_is_cumulative_and_typed():
    # Segment 2 declares one referred-to segment in its short header.
    referenced = ((2).to_bytes(4, "big") + bytes((62, 0x20, 1, 1))
                  + (4).to_bytes(4, "big") + bytes.fromhex("a0000003"))
    stream = (segment(1, 48, 1, page_info(8, 1))
              + referenced + segment(3, 49, 1))
    with pytest.raises(pdf.Jbig2ResourceLimitError) as raised:
        pdf.decode_jbig2_embedded(
            stream, limits=pdf.Jbig2DecodeLimits(max_references=0)
        )
    assert raised.value.details == {"resource": "references", "limit": 0}


def test_python_result_budget_precedes_materialization():
    limits = pdf.Jbig2DecodeLimits(max_python_result_bytes=0)
    assert limits.max_python_result_bytes == 0
    bilevel = pdf.decode_jbig2_embedded(embedded_page(), limits=limits).pages[0]
    with pytest.raises(MemoryError, match="max_python_result_bytes"):
        _ = bilevel.bilevel_data
    color = pdf.decode_jbig2_embedded(embedded_page(color=True), limits=limits).pages[0]
    with pytest.raises(MemoryError, match="max_python_result_bytes"):
        _ = color.indices
    with pytest.raises(MemoryError, match="max_python_result_bytes"):
        _ = color.coverage

def test_python_result_lists_remain_independent_snapshots():
    page = pdf.decode_jbig2_embedded(embedded_page(color=True)).pages[0]
    indices = page.indices
    coverage = page.coverage
    indices[0] = 77
    coverage[0] = True
    assert page.indices[0] == 0
    assert page.coverage[0] is False


def test_python_result_budget_catches_list_amplification():
    stream = segment(1, 48, 1, page_info(256, 256, color=True)) + segment(2, 49, 1)
    page = pdf.decode_jbig2_embedded(
        stream, limits=pdf.Jbig2DecodeLimits(max_python_result_bytes=1_000_000)
    ).pages[0]
    assert (page.width, page.height) == (256, 256)
    with pytest.raises(MemoryError, match="max_python_result_bytes"):
        _ = page.indices
    with pytest.raises(MemoryError, match="max_python_result_bytes"):
        _ = page.coverage


def test_palette_materialization_boundary_and_inline_samples():
    palette_data = bytes((0, 3, 1, 0, 0, 0, 1, 12, 34, 56))
    palette_segment = (7).to_bytes(4, "big") + bytes((54, 1, 0))
    palette_segment += len(palette_data).to_bytes(4, "big") + palette_data
    globals_data = BASE_GLOBALS + palette_segment
    page_bytes = colour_page_with_palette_reference()
    limited = pdf.decode_jbig2_embedded(
        page_bytes, globals_data, pdf.Jbig2DecodeLimits(max_python_result_bytes=511)
    ).pages[0]
    with pytest.raises(MemoryError, match="max_python_result_bytes"):
        _ = limited.palette
    accepted = pdf.decode_jbig2_embedded(
        page_bytes, globals_data, pdf.Jbig2DecodeLimits(max_python_result_bytes=512)
    ).pages[0]
    assert accepted.palette[0].samples == [12, 34, 56]

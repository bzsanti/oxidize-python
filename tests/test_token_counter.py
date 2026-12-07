"""Core 5.7.0 built-in token counters exposed by the Python bridge."""
import json
from pathlib import Path

import pytest
import oxidize_pdf as pdf

from test_rag_reader_parity import reader

ORACLE = json.loads(
    (Path(__file__).parent / "fixtures/token-counter-oracle.json").read_text(encoding="utf-8")
)


def test_counter_oracle():
    assert ORACLE["encoding"] == "cl100k_base"
    assert ORACLE["mode"] == "encode_ordinary"
    assert pdf.token_counter_available("cl100k_base")
    for case in ORACLE["cases"]:
        result = pdf.count_tokens(case["text"], "cl100k_base")
        assert result.count == case["count"], case["text"]
        assert result.is_exact and result.counter_name == "cl100k_base"


def test_word_proxy_and_metadata():
    result = pdf.count_tokens("  alpha  beta\n gamma ")
    assert (result.count, result.kind, result.counter_name, result.is_exact) == (
        3, "word_proxy", "word-proxy", False)
    assert pdf.token_counter_available("word_proxy")
    assert pdf.count_tokens("https://example.com/verify").count == 1
    assert pdf.count_tokens("https://example.com/verify", "cl100k_base").count == 6


def test_invalid_kind_and_input_budget():
    with pytest.raises(ValueError, match="unknown token counter"):
        pdf.count_tokens("test", "other")
    with pytest.raises(ValueError, match="unknown token counter"):
        pdf.token_counter_available("other")
    with pytest.raises(ValueError, match="16 MiB"):
        pdf.count_tokens("é" * (8 * 1024 * 1024 + 1))
    with pytest.raises(ValueError, match="unknown token counter"):
        reader().rag_chunks_with_builtin_counter(pdf.HybridChunkConfig(), "other")


def test_reader_uses_selected_counter():
    r = reader(b"BT /F1 10 Tf 50 600 Td (https://example.com/verify) Tj ET")
    config = pdf.HybridChunkConfig(max_tokens=4, overlap_tokens=0)
    word_chunks = r.rag_chunks_with_builtin_counter(config)
    exact_chunks = r.rag_chunks_with_builtin_counter(config, "cl100k_base")
    assert len(word_chunks) == len(exact_chunks) == 1
    word, exact = word_chunks[0], exact_chunks[0]
    assert word.text == exact.text
    assert word.token_estimate == pdf.count_tokens(word.text).count == 2
    assert exact.token_estimate == pdf.count_tokens(exact.text, "cl100k_base").count == 7
    assert not word.is_oversized and exact.is_oversized

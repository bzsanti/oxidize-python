"""Semantic chunking through the core 5.7.0 pipeline."""
import pytest
import oxidize_pdf as pdf

from test_rag_reader_parity import PROSE, reader


def test_default_semantic_chunks_preserve_typed_elements():
    chunks = reader(PROSE).semantic_chunks()
    assert chunks
    assert [c.chunk_index for c in chunks] == list(range(len(chunks)))
    for chunk in chunks:
        assert chunk.elements
        assert chunk.text == "\n".join(e.display_text for e in chunk.elements)
        assert chunk.page_numbers == sorted({e.page for e in chunk.elements}) == [0]
        assert chunk.token_estimate == pdf.count_tokens(chunk.text).count
        assert not chunk.is_oversized
    first = chunks[0].elements
    assert first is not chunks[0].elements


def test_counter_changes_budget_and_estimate():
    r = reader(b"BT /F1 10 Tf 50 600 Td (https://example.com/verify) Tj ET")
    config = pdf.SemanticChunkConfig(4).with_overlap(0)
    word = r.semantic_chunks(config, kind="word_proxy")
    exact = r.semantic_chunks(config, kind="cl100k_base")
    assert len(word) == len(exact) == 1
    assert word[0].text == exact[0].text
    assert word[0].token_estimate == pdf.count_tokens(word[0].text).count
    assert exact[0].token_estimate == pdf.count_tokens(exact[0].text, "cl100k_base").count
    assert word[0].token_estimate < exact[0].token_estimate
    assert not word[0].is_oversized and exact[0].is_oversized


def test_config_and_partition_policy_reach_core():
    default = pdf.SemanticChunkConfig(512)
    changed = default.with_respect_element_boundaries(False).with_overlap(0)
    assert default.respect_element_boundaries and default.overlap_tokens == 50
    assert not changed.respect_element_boundaries and changed.overlap_tokens == 0
    r = reader(PROSE)
    ordinary = [e.type_name for c in r.semantic_chunks(changed) for e in c.elements]
    adjusted = [e.type_name for c in r.semantic_chunks(changed, pdf.PartitionConfig(title_min_font_ratio=10)) for e in c.elements]
    assert ordinary[0] == "title" and adjusted[0] != "title"


def test_invalid_config_and_counter_rejected():
    r = reader(PROSE)
    with pytest.raises(ValueError, match="positive max_tokens"):
        r.semantic_chunks(pdf.SemanticChunkConfig(0))
    with pytest.raises(ValueError, match="overlap_tokens"):
        r.semantic_chunks(pdf.SemanticChunkConfig(10).with_overlap(10))
    with pytest.raises(ValueError, match="unknown token counter"):
        r.semantic_chunks(kind="invalid")

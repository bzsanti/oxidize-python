from oxidize_pdf import (
    Element, PartitionConfig, PdfReader, SemanticChunk, SemanticChunkConfig,
)


def analyze(reader: PdfReader) -> list[SemanticChunk]:
    config: SemanticChunkConfig = SemanticChunkConfig(512).with_respect_element_boundaries(True)
    chunks: list[SemanticChunk] = reader.semantic_chunks(config, PartitionConfig(), "cl100k_base")
    for chunk in chunks:
        index: int = chunk.chunk_index
        text: str = chunk.text
        pages: list[int] = chunk.page_numbers
        estimate: int = chunk.token_estimate
        oversized: bool = chunk.is_oversized
        elements: list[Element] = chunk.elements
        assert index >= 0 and estimate >= 0 and (text or not oversized)
        assert pages and elements
    return chunks

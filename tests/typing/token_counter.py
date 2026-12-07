from oxidize_pdf import (
    HybridChunkConfig, PdfReader, TokenCountResult, count_tokens,
    token_counter_available,
)

result: TokenCountResult = count_tokens("Hello, world!", "cl100k_base")
count: int = result.count
kind: str = result.kind
name: str = result.counter_name
exact: bool = result.is_exact
available: bool = token_counter_available("cl100k_base")
reader: PdfReader = PdfReader.from_bytes(b"%PDF-1.7\n")
chunks = reader.rag_chunks_with_builtin_counter(HybridChunkConfig(), "word_proxy")

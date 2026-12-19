# Built-in token counting (issue #710)

The Python bridge exposes the core 5.7.0 `WordProxyCounter` and `TiktokenCounter`.
Builds from this source enable `tiktoken` by default. A build without that
feature still supports `word_proxy`; selecting `cl100k_base` raises
`NotImplementedError`, and `token_counter_available("cl100k_base")` is false.

```python
from oxidize_pdf import HybridChunkConfig, PdfReader, count_tokens

exact = count_tokens("Hello, world!", "cl100k_base")
assert exact.count == 4 and exact.is_exact
reader = PdfReader.open("document.pdf")
chunks = reader.rag_chunks_with_builtin_counter(
    HybridChunkConfig(max_tokens=512), "cl100k_base"
)
```

`word_proxy` counts whitespace-separated words and reports `is_exact=False`.
`cl100k_base` uses ordinary-text BPE: a spelling such as `<|endoftext|>` is
encoded as text, not as a special token. `count_tokens` accepts at most 16 MiB
of UTF-8 input. The reader method delegates to the core document chunker, so
its selected counter controls both split budgets and `token_estimate`. Existing
`rag_chunks_with_counter` accepts a Python callback for other tokenizers. The
core's unstable SPI pipeline still uses its own word proxy, and the Python
bridge does not yet expose core semantic chunking. These remain separate #710
parity work.

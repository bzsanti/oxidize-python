use std::fs::File;
use std::io::Cursor;
use std::sync::Arc;

use pyo3::prelude::*;
use pyo3::exceptions::PyValueError;
use pyo3::types::PyBytes;

use oxidize_pdf::ai::DocumentChunker;
use oxidize_pdf::pipeline::SemanticChunker;
use oxidize_pdf::fonts::{
    DecodedGlyph, EmbeddedFontFormat, FontSubtype, ResolvedFontResource, Type3Font, Type3Glyph,
    WritingMode,
};

use crate::ai_pipeline::{
    PyDocumentChunk, PyDocumentSource, PyElement, PyExtractionProfile, PyHybridChunkConfig,
    PyPartitionConfig, PyRagChunk, PySemanticChunk, PySemanticChunkConfig,
};
use crate::content_parser::PyContentOperation;
use crate::errors;
use crate::rag_analysis::{CallbackCounter, PyElementGraph};
use crate::token_counter::BuiltinCounter;
#[cfg(feature = "unstable-spi")]
use crate::experimental_spi::PyAnalysisPipeline;
use crate::text_extraction::{
    PyExtractedText, PyExtractionOptions, PyPlainTextConfig, PyPlainTextResult, PyTextFragment,
};

/// Convert a parser `ParseError` into the appropriate Python exception.
///
/// We map directly instead of going through `PdfError` because the
/// `From<ParseError> for PdfError` conversion loses variant information
/// (e.g. `ParseError::Io` becomes `PdfError::ParseError(String)`).
pub(crate) fn parse_err_to_py(err: oxidize_pdf::parser::ParseError) -> PyErr {
    use oxidize_pdf::parser::ParseError as PE;

    match err {
        PE::Io(io_err) => errors::PdfIoError::new_err(format!("IO error: {io_err}")),
        PE::EncryptionNotSupported | PE::WrongPassword | PE::PdfLocked => {
            errors::PdfEncryptionError::new_err(err.to_string())
        }
        _ => errors::PdfParseError::new_err(err.to_string()),
    }
}

fn pdf_err_to_py(err: oxidize_pdf::PdfError) -> PyErr {
    errors::to_py_err(err)
}

// ── ParseOptions ──────────────────────────────────────────────────────────────

/// Parser configuration. preferred_encoding and log_recovery_details are stored
/// but not consumed by core 5.4.2. Lenient presets do not accept incomplete or
/// checksum-invalid Flate streams. Recovery budgets are not total memory limits.
#[pyclass(name = "ParseOptions", frozen, from_py_object)]
#[derive(Clone)]
pub struct PyParseOptions {
    pub inner: oxidize_pdf::parser::ParseOptions,
}

#[pymethods]
impl PyParseOptions {
    #[new]
    #[pyo3(signature = (
        strict_mode = true,
        recover_from_stream_errors = false,
        ignore_corrupt_streams = false,
        partial_content_allowed = false,
        lenient_streams = false,
        lenient_encoding = true,
        lenient_syntax = false,
        max_recovery_attempts = 3,
        max_recovery_bytes = 1000,
        collect_warnings = false,
        preferred_encoding = None,
        log_recovery_details = false,
    ))]
    #[allow(clippy::too_many_arguments)]
    fn new(
        strict_mode: bool,
        recover_from_stream_errors: bool,
        ignore_corrupt_streams: bool,
        partial_content_allowed: bool,
        lenient_streams: bool,
        lenient_encoding: bool,
        lenient_syntax: bool,
        max_recovery_attempts: usize,
        max_recovery_bytes: usize,
        collect_warnings: bool,
        preferred_encoding: Option<&str>,
        log_recovery_details: bool,
    ) -> PyResult<Self> {
        use oxidize_pdf::parser::encoding::EncodingType;
        let preferred_encoding = match preferred_encoding {
            None => None,
            Some("utf-8") => Some(EncodingType::Utf8),
            Some("latin-1") => Some(EncodingType::Latin1),
            Some("windows-1252") => Some(EncodingType::Windows1252),
            Some("mac-roman") => Some(EncodingType::MacRoman),
            Some("pdf-doc") => Some(EncodingType::PdfDocEncoding),
            Some("mixed") => Some(EncodingType::Mixed),
            Some(_) => return Err(pyo3::exceptions::PyValueError::new_err(
                "preferred_encoding must be None, utf-8, latin-1, windows-1252, mac-roman, pdf-doc or mixed",
            )),
        };
        Ok(Self {
            inner: oxidize_pdf::parser::ParseOptions {
                strict_mode,
                recover_from_stream_errors,
                ignore_corrupt_streams,
                partial_content_allowed,
                lenient_streams,
                lenient_encoding,
                lenient_syntax,
                max_recovery_attempts,
                max_recovery_bytes,
                collect_warnings,
                preferred_encoding,
                log_recovery_details,
            },
        })
    }

    #[staticmethod]
    fn strict() -> Self {
        Self {
            inner: oxidize_pdf::parser::ParseOptions::strict(),
        }
    }

    #[staticmethod]
    fn tolerant() -> Self {
        Self {
            inner: oxidize_pdf::parser::ParseOptions::tolerant(),
        }
    }

    #[staticmethod]
    fn lenient() -> Self {
        Self {
            inner: oxidize_pdf::parser::ParseOptions::lenient(),
        }
    }

    #[staticmethod]
    fn skip_errors() -> Self {
        Self {
            inner: oxidize_pdf::parser::ParseOptions::skip_errors(),
        }
    }

    #[getter]
    fn strict_mode(&self) -> bool {
        self.inner.strict_mode
    }

    #[getter]
    fn recover_from_stream_errors(&self) -> bool {
        self.inner.recover_from_stream_errors
    }

    #[getter]
    fn ignore_corrupt_streams(&self) -> bool {
        self.inner.ignore_corrupt_streams
    }

    #[getter]
    fn partial_content_allowed(&self) -> bool {
        self.inner.partial_content_allowed
    }

    #[getter]
    fn lenient_streams(&self) -> bool {
        self.inner.lenient_streams
    }

    #[getter]
    fn lenient_encoding(&self) -> bool {
        self.inner.lenient_encoding
    }

    #[getter]
    fn lenient_syntax(&self) -> bool {
        self.inner.lenient_syntax
    }

    #[getter]
    fn max_recovery_attempts(&self) -> usize {
        self.inner.max_recovery_attempts
    }

    #[getter]
    fn max_recovery_bytes(&self) -> usize {
        self.inner.max_recovery_bytes
    }

    #[getter]
    fn collect_warnings(&self) -> bool {
        self.inner.collect_warnings
    }

    /// Stored by core 5.4.2, but not consumed by its PDF parser.
    #[getter]
    fn preferred_encoding(&self) -> Option<&'static str> {
        use oxidize_pdf::parser::encoding::EncodingType;
        self.inner.preferred_encoding.map(|encoding| match encoding {
            EncodingType::Utf8 => "utf-8",
            EncodingType::Latin1 => "latin-1",
            EncodingType::Windows1252 => "windows-1252",
            EncodingType::MacRoman => "mac-roman",
            EncodingType::PdfDocEncoding => "pdf-doc",
            EncodingType::Mixed => "mixed",
        })
    }

    /// Stored by core 5.4.2; no recovery logging consumer exists in that release.
    #[getter]
    fn log_recovery_details(&self) -> bool {
        self.inner.log_recovery_details
    }

    fn __repr__(&self) -> String {
        format!(
            "ParseOptions(strict_mode={}, lenient_streams={})",
            self.inner.strict_mode, self.inner.lenient_streams,
        )
    }
}

// ── DocumentMetadata ──────────────────────────────────────────────────────────

#[pyclass(name = "DocumentMetadata", frozen)]
pub struct PyDocumentMetadata {
    #[pyo3(get)]
    pub title: Option<String>,
    #[pyo3(get)]
    pub author: Option<String>,
    #[pyo3(get)]
    pub subject: Option<String>,
    #[pyo3(get)]
    pub keywords: Option<String>,
    #[pyo3(get)]
    pub creator: Option<String>,
    #[pyo3(get)]
    pub producer: Option<String>,
    #[pyo3(get)]
    pub creation_date: Option<String>,
    #[pyo3(get)]
    pub modification_date: Option<String>,
    #[pyo3(get)]
    pub version: String,
    #[pyo3(get)]
    pub page_count: Option<u32>,
}

#[pymethods]
impl PyDocumentMetadata {
    fn __repr__(&self) -> String {
        format!(
            "DocumentMetadata(title={:?}, author={:?}, version={:?})",
            self.title, self.author, self.version,
        )
    }
}

/// Internal state of PyPdfReader.
///
/// When first opened on an encrypted file, we hold a raw `PdfReader` so
/// that `unlock` can work. Once the reader is ready (not encrypted or
/// successfully unlocked), we promote it to a `PdfDocument`.
///
/// Supports both file-backed and in-memory (bytes) readers.
enum ReaderState {
    /// Raw reader from file — encrypted, not yet unlocked.
    RawFile(oxidize_pdf::PdfReader<File>),
    /// Raw reader from bytes — encrypted, not yet unlocked.
    RawCursor(oxidize_pdf::PdfReader<Cursor<Vec<u8>>>),
    /// High-level document wrapper from file (ready for queries).
    FileDocument(oxidize_pdf::PdfDocument<File>),
    /// High-level document wrapper from bytes (ready for queries).
    CursorDocument(oxidize_pdf::PdfDocument<Cursor<Vec<u8>>>),
    /// Transient state during promotion (never visible to callers).
    Transitioning,
}

/// Dispatch a method call on the inner `PdfDocument` regardless of backend.
///
/// Since `PdfDocument<File>` and `PdfDocument<Cursor<Vec<u8>>>` are distinct
/// types with identical APIs, this macro expands to a match on both variants.
macro_rules! with_document {
    ($self:expr, $doc:ident => $body:expr) => {
        match &$self.state {
            ReaderState::FileDocument($doc) => $body,
            ReaderState::CursorDocument($doc) => $body,
            _ => unreachable!("promote() guarantees Document state"),
        }
    };
}

/// Like [`with_document!`] but takes a mutable borrow of the document.
///
/// #115 Capa C: a mutable borrow is `Send` (the document is `Send` since
/// oxidize-pdf 3.0.4), whereas a shared `&PdfDocument` is not (its interior
/// `RefCell`s make it `!Sync`). The heavy reader methods therefore dispatch
/// through this variant so their bodies can run inside `Python::detach`, which
/// requires an `Ungil` (i.e. `Send`) closure.
macro_rules! with_document_mut {
    ($self:expr, $doc:ident => $body:expr) => {
        match &mut $self.state {
            ReaderState::FileDocument($doc) => $body,
            ReaderState::CursorDocument($doc) => $body,
            _ => unreachable!("promote() guarantees Document state"),
        }
    };
}

// ── PdfReader ─────────────────────────────────────────────────────────────────

/// High-level PDF reader for parsing existing PDF files or byte buffers.
///
/// Example::
///
///     reader = PdfReader.open("document.pdf")
///     if reader.is_encrypted:
///         reader.unlock("password")
///     print(f"Pages: {len(reader)}")
///     text = reader.extract_text_from_page(0)
///
///     # Or from bytes:
///     reader = PdfReader.from_bytes(pdf_bytes)
#[pyclass(name = "PdfReader", unsendable)]
struct PyPdfReader {
    state: ReaderState,
    /// Cached flag — True if the file was encrypted on open.
    encrypted: bool,
}

impl PyPdfReader {
    /// Promote to PdfDocument if still in Raw state.
    fn promote(&mut self) {
        let old = std::mem::replace(&mut self.state, ReaderState::Transitioning);
        self.state = match old {
            ReaderState::RawFile(reader) => {
                ReaderState::FileDocument(oxidize_pdf::PdfDocument::new(reader))
            }
            ReaderState::RawCursor(reader) => {
                ReaderState::CursorDocument(oxidize_pdf::PdfDocument::new(reader))
            }
            other => other,
        };
    }

    /// Ensure the reader is in a Document state.
    fn ensure_document(&mut self) -> PyResult<()> {
        if matches!(
            self.state,
            ReaderState::RawFile(_) | ReaderState::RawCursor(_)
        ) {
            if self.encrypted {
                return Err(errors::PdfEncryptionError::new_err("PDF is encrypted; unlock it before reading"));
            }
            self.promote();
        }
        Ok(())
    }
}

#[pymethods]
impl PyPdfReader {
    /// Open a PDF file for reading.
    #[staticmethod]
    #[pyo3(signature = (path, options = None))]
    fn open(path: &str, options: Option<&PyParseOptions>) -> PyResult<Self> {
        let reader = if let Some(opts) = options {
            oxidize_pdf::PdfReader::open_with_options(path, opts.inner.clone())
        } else {
            oxidize_pdf::PdfReader::open(path)
        }
        .map_err(parse_err_to_py)?;
        let encrypted = reader.is_encrypted();

        if encrypted {
            Ok(Self {
                state: ReaderState::RawFile(reader),
                encrypted,
            })
        } else {
            Ok(Self {
                state: ReaderState::FileDocument(oxidize_pdf::PdfDocument::new(reader)),
                encrypted,
            })
        }
    }

    /// Open a PDF from an in-memory byte buffer.
    #[staticmethod]
    #[pyo3(signature = (data, options = None))]
    fn from_bytes(data: &[u8], options: Option<&PyParseOptions>) -> PyResult<Self> {
        let cursor = Cursor::new(data.to_vec());
        let reader = if let Some(opts) = options {
            oxidize_pdf::PdfReader::new_with_options(cursor, opts.inner.clone())
        } else {
            oxidize_pdf::PdfReader::new(cursor)
        }
        .map_err(parse_err_to_py)?;
        let encrypted = reader.is_encrypted();

        if encrypted {
            Ok(Self {
                state: ReaderState::RawCursor(reader),
                encrypted,
            })
        } else {
            Ok(Self {
                state: ReaderState::CursorDocument(oxidize_pdf::PdfDocument::new(reader)),
                encrypted,
            })
        }
    }

    /// Open a PDF from any binary stream (io.BinaryIO-compatible).
    ///
    /// The stream is read fully from its **current cursor position** into
    /// memory via `stream.read()`. The stream is NOT rewound — if you need
    /// to read from position 0, call `stream.seek(0)` yourself first.
    /// After this call, the stream cursor will be at end-of-stream.
    ///
    /// Any object with a `.read() -> bytes` method is accepted (e.g.
    /// `io.BytesIO`, `open(path, "rb")`, `urllib` responses read fully).
    /// Passing an object without `.read()` raises `AttributeError`; a
    /// `.read()` that returns text (str) raises `TypeError`.
    #[staticmethod]
    #[pyo3(signature = (stream, options = None))]
    fn from_stream(
        stream: &Bound<'_, PyAny>,
        options: Option<&PyParseOptions>,
    ) -> PyResult<Self> {
        let read_result = stream.call_method0("read")?;
        let data: Vec<u8> = read_result.extract()?;
        let cursor = Cursor::new(data);
        let reader = if let Some(opts) = options {
            oxidize_pdf::PdfReader::new_with_options(cursor, opts.inner.clone())
        } else {
            oxidize_pdf::PdfReader::new(cursor)
        }
        .map_err(parse_err_to_py)?;
        let encrypted = reader.is_encrypted();

        if encrypted {
            Ok(Self {
                state: ReaderState::RawCursor(reader),
                encrypted,
            })
        } else {
            Ok(Self {
                state: ReaderState::CursorDocument(oxidize_pdf::PdfDocument::new(reader)),
                encrypted,
            })
        }
    }

    /// Whether the PDF file is encrypted.
    #[getter]
    fn is_encrypted(&self) -> bool {
        self.encrypted
    }

    /// Unlock an encrypted PDF with the given password.
    ///
    /// The password is tried as both user and owner password.
    ///
    /// Raises:
    ///     PdfEncryptionError: If the password is incorrect.
    fn unlock(&mut self, password: &str) -> PyResult<()> {
        match &mut self.state {
            ReaderState::RawFile(ref mut reader) => {
                reader.unlock(password).map_err(parse_err_to_py)?;
            }
            ReaderState::RawCursor(ref mut reader) => {
                reader.unlock(password).map_err(parse_err_to_py)?;
            }
            _ => return Ok(()), // Already a Document — nothing to do.
        }
        self.promote();
        Ok(())
    }

    /// Number of pages in the document.
    ///
    /// Read-only property. Access as ``reader.page_count`` (an integer), not
    /// ``reader.page_count()`` — calling a property raises ``TypeError``.
    #[getter]
    fn page_count(&mut self) -> PyResult<u32> {
        self.ensure_document()?;
        with_document!(self, doc => doc.page_count().map_err(parse_err_to_py))
    }

    /// PDF version string (e.g. ``"1.4"``).
    #[getter]
    fn version(&mut self) -> PyResult<String> {
        self.ensure_document()?;
        with_document!(self, doc => doc.version().map_err(parse_err_to_py))
    }

    /// Effective PDF version, including a catalog Version override.
    #[getter]
    fn effective_version(&mut self) -> PyResult<String> {
        self.ensure_document()?;
        with_document!(self, doc => doc.effective_version().map(|v| v.to_string()).map_err(parse_err_to_py))
    }

    /// Recover page text explicitly. Always inspect the returned diagnostics.
    #[pyo3(signature = (page_index, *, max_stream_bytes, options=None))]
    fn extract_page_text_with_recovery(
        &mut self,
        py: Python<'_>,
        page_index: u32,
        max_stream_bytes: usize,
        options: Option<&PyExtractionOptions>,
    ) -> PyResult<crate::upstream::PyRecoveredText> {
        self.ensure_document()?;
        let mut extractor = options
            .map(PyExtractionOptions::extractor)
            .unwrap_or_default();
        let result = py
            .detach(|| {
                with_document_mut!(self, doc =>
                    extractor.extract_from_page_with_recovery(doc, page_index, max_stream_bytes)
                )
            })
            .map_err(parse_err_to_py)?;
        crate::upstream::PyRecoveredText::from_core(result)
    }

    /// Recover all pages with a required per-stream decoded-byte limit.
    #[pyo3(signature = (*, max_stream_bytes, options=None))]
    fn extract_text_with_recovery(
        &mut self,
        py: Python<'_>,
        max_stream_bytes: usize,
        options: Option<&PyExtractionOptions>,
    ) -> PyResult<Vec<crate::upstream::PyRecoveredText>> {
        self.ensure_document()?;
        let results = py.detach(|| with_document_mut!(self, doc => {
            let mut extractor = options.map(PyExtractionOptions::extractor).unwrap_or_default();
            (0..doc.page_count()?).map(|index|
                extractor.extract_from_page_with_recovery(doc, index, max_stream_bytes)
            ).collect::<oxidize_pdf::parser::ParseResult<Vec<_>>>()
        })).map_err(parse_err_to_py)?;
        results
            .into_iter()
            .map(crate::upstream::PyRecoveredText::from_core)
            .collect()
    }

    /// Return the parsed page at the given 0-based index.
    fn get_page(&mut self, py: Python<'_>, index: u32) -> PyResult<PyParsedPage> {
        self.ensure_document()?;
        // #115 Capa C: release the GIL during the parse.
        let page = py
            .detach(|| with_document_mut!(self, doc => doc.get_page(index)))
            .map_err(parse_err_to_py)?;
        Ok(PyParsedPage { inner: page })
    }

    /// Extract text from a single page (0-based index).
    fn extract_text_from_page(&mut self, py: Python<'_>, index: u32) -> PyResult<String> {
        self.ensure_document()?;
        let extracted = py
            .detach(|| with_document_mut!(self, doc => doc.extract_text_from_page(index)))
            .map_err(parse_err_to_py)?;
        Ok(extracted.text)
    }

    /// Extract text from all pages, returning a list of strings.
    fn extract_text(&mut self, py: Python<'_>) -> PyResult<Vec<String>> {
        self.ensure_document()?;
        let texts = py
            .detach(|| with_document_mut!(self, doc => doc.extract_text()))
            .map_err(parse_err_to_py)?;
        Ok(texts.into_iter().map(|t| t.text).collect())
    }

    /// Extract text from a single page in visual reading order.
    ///
    /// This opt-in flat-text path reorders separated blocks top-to-bottom and
    /// left-to-right. It is intended for multi-column documents whose content
    /// stream order differs from their visual reading order.
    ///
    /// New in oxidize-pdf 4.3.0 (issue #448).
    fn extract_text_from_page_with_reading_order(
        &mut self,
        py: Python<'_>,
        index: u32,
    ) -> PyResult<String> {
        self.ensure_document()?;
        let extracted = py
            .detach(|| {
                with_document_mut!(self, doc => {
                    let mut extractor = oxidize_pdf::text::TextExtractor::new()
                        .with_reading_order(true);
                    extractor.extract_from_page(doc, index)
                })
            })
            .map_err(parse_err_to_py)?;
        Ok(extracted.text)
    }

    /// Extract text from all pages in visual reading order.
    ///
    /// This is the document-wide counterpart of
    /// ``extract_text_from_page_with_reading_order``.
    ///
    /// New in oxidize-pdf 4.3.0 (issue #448).
    fn extract_text_with_reading_order(&mut self, py: Python<'_>) -> PyResult<Vec<String>> {
        self.ensure_document()?;
        let texts = py
            .detach(|| {
                with_document_mut!(self, doc => {
                    let mut extractor = oxidize_pdf::text::TextExtractor::new()
                        .with_reading_order(true);
                    extractor.extract_from_document(doc)
                })
            })
            .map_err(parse_err_to_py)?;
        Ok(texts.into_iter().map(|t| t.text).collect())
    }

    /// Extract text chunks with positional information from a page.
    ///
    /// Returns a list of ``TextChunk`` objects, each with ``text``, ``x``,
    /// ``y``, ``font_size``, and ``font_name`` attributes. Text uses page font
    /// mappings (including ToUnicode); positions and sizes include page content
    /// transforms. Chunk boundaries follow extraction fragments in content order.
    /// Artifact and figure text are included.
    fn extract_text_chunks(&mut self, py: Python<'_>, index: u32) -> PyResult<Vec<PyTextChunk>> {
        self.ensure_document()?;

        // Resolve fonts, ToUnicode and transforms through the page-aware core path.
        // Chunk boundaries follow extraction fragments, not raw PDF byte strings.
        let chunks = py
            .detach(|| {
                with_document_mut!(self, doc => {
                    let mut extractor = oxidize_pdf::text::TextExtractor::with_options(
                        oxidize_pdf::text::ExtractionOptions {
                            preserve_layout: true,
                            include_artifacts: true,
                            sort_by_position: false,
                            ..Default::default()
                        },
                    )
                    .with_unreliable_figure_text(true);
                    extractor
                        .extract_from_page(doc, index)
                        .map(|result| result.fragments)
                })
            })
            .map_err(|error| pyo3::exceptions::PyValueError::new_err(error.to_string()))?;

        Ok(chunks
            .into_iter()
            .map(|c| PyTextChunk {
                text: c.text,
                x: c.x,
                y: c.y,
                font_size: c.font_size,
                font_name: c.font_name,
            })
            .collect())
    }

    /// Get document metadata (title, author, subject, etc.).
    fn metadata(&mut self, py: Python<'_>) -> PyResult<PyDocumentMetadata> {
        self.ensure_document()?;
        let meta = py
            .detach(|| with_document_mut!(self, doc => doc.metadata()))
            .map_err(parse_err_to_py)?;
        Ok(PyDocumentMetadata {
            title: meta.title,
            author: meta.author,
            subject: meta.subject,
            keywords: meta.keywords,
            creator: meta.creator,
            producer: meta.producer,
            creation_date: meta.creation_date,
            modification_date: meta.modification_date,
            version: meta.version,
            page_count: meta.page_count,
        })
    }

    fn __len__(&mut self) -> PyResult<usize> {
        self.ensure_document()?;
        let count = with_document!(self, doc => doc.page_count().map_err(parse_err_to_py))?;
        Ok(count as usize)
    }

    /// Read existing bookmarks with the core's default traversal budgets.
    fn outline(&mut self, py: Python<'_>) -> PyResult<Option<crate::outline_read::PyReadOutline>> {
        self.ensure_document()?;
        let result = py.detach(|| with_document_mut!(self, doc => doc.outline()))
            .map_err(parse_err_to_py)?;
        Ok(result.map(|inner| crate::outline_read::PyReadOutline { inner }))
    }

    /// Read existing bookmarks with explicit budgets; malformed trees raise PdfParseError.
    fn outline_with_options(&mut self, py: Python<'_>, options: &crate::outline_read::PyOutlineReadOptions) -> PyResult<Option<crate::outline_read::PyReadOutline>> {
        let options = options.inner.clone();
        self.ensure_document()?;
        let result = py.detach(|| with_document_mut!(self, doc => doc.outline_with_options(&options)))
            .map_err(parse_err_to_py)?;
        Ok(result.map(|inner| crate::outline_read::PyReadOutline { inner }))
    }

    /// Detect signature fields in the PDF.
    ///
    /// Returns a list of dicts with ``name``, ``filter``, and ``sub_filter`` keys.
    /// An unsigned PDF returns an empty list.
    fn detect_signatures<'py>(&mut self, py: Python<'py>) -> PyResult<Vec<Bound<'py, pyo3::types::PyDict>>> {
        use pyo3::types::PyDict;

        macro_rules! detect_on_reader {
            ($reader:expr) => {{
                let sigs = oxidize_pdf::signatures::detect_signature_fields($reader)
                    .map_err(crate::signature_errors::to_py_error)?;
                let mut results = Vec::new();
                for sig in sigs {
                    let dict = PyDict::new(py);
                    dict.set_item("name", sig.name.clone().unwrap_or_default())?;
                    dict.set_item("filter", &sig.filter)?;
                    dict.set_item("sub_filter", &sig.sub_filter)?;
                    results.push(dict);
                }
                Ok(results)
            }};
        }

        match &mut self.state {
            ReaderState::RawFile(ref mut reader) => detect_on_reader!(reader),
            ReaderState::RawCursor(ref mut reader) => detect_on_reader!(reader),
            ReaderState::FileDocument(_) | ReaderState::CursorDocument(_) => {
                // detect_signature_fields requires raw PdfReader access.
                // After promotion, the reader is consumed — return empty list.
                Ok(Vec::new())
            }
            ReaderState::Transitioning => unreachable!(),
        }
    }

    /// Export document as Markdown.
    #[allow(deprecated, clippy::wrong_self_convention)]
    fn to_markdown(&mut self, py: Python<'_>) -> PyResult<String> {
        self.ensure_document()?;
        py.detach(|| with_document_mut!(self, doc => doc.to_markdown()))
            .map_err(pdf_err_to_py)
    }

    /// Export document in contextual format (for LLM prompts).
    #[allow(deprecated, clippy::wrong_self_convention)]
    fn to_contextual(&mut self, py: Python<'_>) -> PyResult<String> {
        self.ensure_document()?;
        py.detach(|| with_document_mut!(self, doc => doc.to_contextual()))
            .map_err(pdf_err_to_py)
    }

    /// Chunk document text for RAG pipeline (deprecated — prefer rag_chunks).
    #[allow(deprecated)]
    fn chunk(
        &mut self,
        py: Python<'_>,
        chunk_size: usize,
        overlap: usize,
    ) -> PyResult<Vec<PyDocumentChunk>> {
        self.ensure_document()?;
        let chunks = py
            .detach(|| with_document_mut!(self, doc => doc.chunk_with(chunk_size, overlap)))
            .map_err(pdf_err_to_py)?;
        Ok(chunks.into_iter().map(|c| PyDocumentChunk { inner: c }).collect())
    }

    /// Chunk a single page (0-based index) into LLM-friendly pieces.
    ///
    /// Cross-bridge counterpart of .NET's `PdfExtractor.ExtractChunksFromPageAsync`
    /// (RAG-010 in `docs/PARITY_SPEC.md`). Each returned `DocumentChunk`
    /// carries `page_numbers = [page_index + 1]` so consumers can later
    /// merge per-page results into a single corpus and still know which
    /// page each chunk belongs to.
    ///
    /// Defaults match `DocumentChunker.default()` (512 tokens, 50 overlap).
    #[pyo3(signature = (page_index, chunk_size = 512, overlap = 50))]
    fn chunk_page(
        &mut self,
        py: Python<'_>,
        page_index: u32,
        chunk_size: usize,
        overlap: usize,
    ) -> PyResult<Vec<PyDocumentChunk>> {
        // Bridge-level input validation. The underlying `DocumentChunker`
        // does not bounds-check `chunk_size` and enters an infinite loop
        // when it is 0 (slice never advances). Reject at the boundary
        // rather than hanging the worker thread.
        if chunk_size == 0 {
            return Err(pyo3::exceptions::PyValueError::new_err(
                "chunk_size must be > 0",
            ));
        }
        if overlap >= chunk_size {
            return Err(pyo3::exceptions::PyValueError::new_err(format!(
                "overlap ({overlap}) must be < chunk_size ({chunk_size})"
            )));
        }
        self.ensure_document()?;
        let extracted = py
            .detach(|| with_document_mut!(self, doc => doc.extract_text_from_page(page_index)))
            .map_err(parse_err_to_py)?;
        let chunker = DocumentChunker::new(chunk_size, overlap);
        let mut chunks = chunker.chunk_text(&extracted.text).map_err(pdf_err_to_py)?;
        // Stamp the source page on every chunk. The core's `chunk_text`
        // does not know which page the string came from, so without this
        // injection `page_numbers` would be empty and consumers would lose
        // the ability to filter/group by page after merging multiple
        // `chunk_page` calls.
        let page_number = (page_index as usize) + 1;
        for chunk in chunks.iter_mut() {
            chunk.page_numbers = vec![page_number];
        }
        Ok(chunks.into_iter().map(|c| PyDocumentChunk { inner: c }).collect())
    }

    /// Partition document into semantic elements.
    fn partition(&mut self, py: Python<'_>) -> PyResult<Vec<PyElement>> {
        self.ensure_document()?;
        let elements = py
            .detach(|| with_document_mut!(self, doc => doc.partition()))
            .map_err(parse_err_to_py)?;
        Ok(elements.into_iter().map(|e| PyElement { inner: e }).collect())
    }

    /// Partition using all caller-supplied core classification policies.
    fn partition_with(
        &mut self,
        py: Python<'_>,
        config: &PyPartitionConfig,
    ) -> PyResult<Vec<PyElement>> {
        self.ensure_document()?;
        let config = config.inner.clone();
        let elements = py
            .detach(|| with_document_mut!(self, doc => doc.partition_with(config)))
            .map_err(parse_err_to_py)?;
        Ok(elements
            .into_iter()
            .map(|inner| PyElement { inner })
            .collect())
    }

    /// Partition with both extraction and classification policies from a profile.
    fn partition_with_profile(
        &mut self,
        py: Python<'_>,
        profile: &PyExtractionProfile,
    ) -> PyResult<Vec<PyElement>> {
        self.ensure_document()?;
        let profile = profile.inner.clone();
        let elements = py
            .detach(|| with_document_mut!(self, doc => doc.partition_with_profile(profile)))
            .map_err(parse_err_to_py)?;
        Ok(elements
            .into_iter()
            .map(|inner| PyElement { inner })
            .collect())
    }

    /// Return elements and their index-based parent/child and next/prev graph.
    fn partition_graph(
        &mut self,
        py: Python<'_>,
        config: &PyPartitionConfig,
    ) -> PyResult<(Vec<PyElement>, PyElementGraph)> {
        self.ensure_document()?;
        let config = config.inner.clone();
        let (elements, inner) = py
            .detach(|| with_document_mut!(self, doc => doc.partition_graph(config)))
            .map_err(parse_err_to_py)?;
        Ok((
            elements
                .into_iter()
                .map(|inner| PyElement { inner })
                .collect(),
            PyElementGraph { inner },
        ))
    }

    /// Chunk using the caller's token budget, merge and heading policies.
    fn rag_chunks_with(
        &mut self,
        py: Python<'_>,
        config: &PyHybridChunkConfig,
    ) -> PyResult<Vec<PyRagChunk>> {
        self.ensure_document()?;
        let config = config.inner.clone();
        let chunks = py
            .detach(|| with_document_mut!(self, doc => doc.rag_chunks_with(config)))
            .map_err(parse_err_to_py)?;
        Ok(chunks
            .into_iter()
            .map(|inner| PyRagChunk { inner })
            .collect())
    }

    /// Use a callable ``counter(text) -> int`` for both budgets and estimates.
    /// Counts must be nonnegative integers fitting the platform's usize. The
    /// callback is treated as non-additive; exceptions are propagated unchanged.
    fn rag_chunks_with_counter(
        &mut self,
        py: Python<'_>,
        config: &PyHybridChunkConfig,
        counter: Py<PyAny>,
    ) -> PyResult<Vec<PyRagChunk>> {
        if !counter.bind(py).is_callable() {
            return Err(pyo3::exceptions::PyTypeError::new_err(
                "counter must be callable",
            ));
        }
        self.ensure_document()?;
        let config = config.inner.clone();
        let counter = Arc::new(CallbackCounter::new(counter));
        let adapter = counter.clone();
        let result = py.detach(
            || with_document_mut!(self, doc => doc.rag_chunks_with_counter(config, adapter)),
        );
        if let Some(error) = counter.take_error() {
            return Err(error);
        }
        let chunks = result.map_err(parse_err_to_py)?;
        Ok(chunks
            .into_iter()
            .map(|inner| PyRagChunk { inner })
            .collect())
    }

    /// Chunk using a built-in core counter for both split budgets and estimates.
    #[pyo3(signature=(config, kind="word_proxy"))]
    fn rag_chunks_with_builtin_counter(
        &mut self,
        py: Python<'_>,
        config: &PyHybridChunkConfig,
        kind: &str,
    ) -> PyResult<Vec<PyRagChunk>> {
        let counter = BuiltinCounter::parse(kind)?.resolve()?;
        self.ensure_document()?;
        let config = config.inner.clone();
        let chunks = py
            .detach(|| with_document_mut!(self, doc => doc.rag_chunks_with_counter(config, counter)))
            .map_err(parse_err_to_py)?;
        Ok(chunks
            .into_iter()
            .map(|inner| PyRagChunk { inner })
            .collect())
    }

    /// Partition and chunk while preserving semantic element boundaries.
    #[pyo3(signature=(config=None, partition_config=None, kind="word_proxy"))]
    fn semantic_chunks(
        &mut self,
        py: Python<'_>,
        config: Option<&PySemanticChunkConfig>,
        partition_config: Option<&PyPartitionConfig>,
        kind: &str,
    ) -> PyResult<Vec<PySemanticChunk>> {
        let counter = BuiltinCounter::parse(kind)?.resolve()?;
        let config = config.map(|v| v.inner.clone()).unwrap_or_default();
        if config.max_tokens == 0 || config.overlap_tokens >= config.max_tokens {
            return Err(PyValueError::new_err(
                "semantic chunk overlap_tokens must be less than positive max_tokens",
            ));
        }
        let partition_config = partition_config.map(|v| v.inner.clone()).unwrap_or_default();
        self.ensure_document()?;
        let elements = py
            .detach(|| with_document_mut!(self, doc => doc.partition_with(partition_config)))
            .map_err(parse_err_to_py)?;
        let chunks = py.detach(|| {
            SemanticChunker::new(config).with_token_counter(counter).chunk(&elements)
        });
        Ok(chunks.into_iter().enumerate().map(|(chunk_index, inner)| {
            PySemanticChunk { inner, chunk_index }
        }).collect())
    }

    /// Structured document JSON, distinct from EntityMap's entity JSON.
    #[allow(deprecated, clippy::wrong_self_convention)]
    fn to_json(&mut self, py: Python<'_>) -> PyResult<String> {
        self.ensure_document()?;
        py.detach(|| with_document_mut!(self, doc => doc.to_json()))
            .map_err(pdf_err_to_py)
    }

    /// Markdown rendered from classified document elements.
    #[allow(clippy::wrong_self_convention)]
    fn to_element_markdown(&mut self, py: Python<'_>) -> PyResult<String> {
        self.ensure_document()?;
        py.detach(|| with_document_mut!(self, doc => doc.to_element_markdown()))
            .map_err(parse_err_to_py)
    }

    /// Get RAG-ready chunks with default configuration.
    fn rag_chunks(&mut self, py: Python<'_>) -> PyResult<Vec<PyRagChunk>> {
        self.ensure_document()?;
        let chunks = py
            .detach(|| with_document_mut!(self, doc => doc.rag_chunks()))
            .map_err(parse_err_to_py)?;
        Ok(chunks.into_iter().map(|c| PyRagChunk { inner: c }).collect())
    }

    /// Get RAG chunks with an extraction profile.
    fn rag_chunks_with_profile(
        &mut self,
        py: Python<'_>,
        profile: &PyExtractionProfile,
    ) -> PyResult<Vec<PyRagChunk>> {
        self.ensure_document()?;
        let profile = profile.inner.clone();
        let chunks = py
            .detach(|| with_document_mut!(self, doc => doc.rag_chunks_with_profile(profile)))
            .map_err(parse_err_to_py)?;
        Ok(chunks.into_iter().map(|c| PyRagChunk { inner: c }).collect())
    }

    /// Get RAG-ready chunks stamped with source-document metadata.
    ///
    /// The caller supplies ``filename`` and ``doc_hash`` on the
    /// :class:`DocumentSource`; ``title``/``author``/``creation_date``/
    /// ``total_pages`` are auto-filled from the PDF info dictionary when the
    /// caller left them ``None``. ``chunk_id`` is prefixed with
    /// ``doc_hash`` so chunks from different documents cannot collide
    /// downstream.
    fn rag_chunks_with_source(
        &mut self,
        py: Python<'_>,
        source: &PyDocumentSource,
    ) -> PyResult<Vec<PyRagChunk>> {
        self.ensure_document()?;
        let source = source.inner.clone();
        let chunks = py
            .detach(|| with_document_mut!(self, doc => doc.rag_chunks_with_source(source)))
            .map_err(parse_err_to_py)?;
        Ok(chunks.into_iter().map(|c| PyRagChunk { inner: c }).collect())
    }

    /// Like :meth:`rag_chunks_with_source` but with a custom chunking config.
    ///
    /// Use when you need both source-document stamping and a non-default
    /// token budget (e.g. tighter chunks for an embedding model with a
    /// shorter context window).
    fn rag_chunks_with_source_and_config(
        &mut self,
        py: Python<'_>,
        source: &PyDocumentSource,
        config: &PyHybridChunkConfig,
    ) -> PyResult<Vec<PyRagChunk>> {
        self.ensure_document()?;
        let source = source.inner.clone();
        let config = config.inner.clone();
        let chunks = py
            .detach(|| {
                with_document_mut!(self, doc =>
                    doc.rag_chunks_with_source_and_config(source, config)
                )
            })
            .map_err(parse_err_to_py)?;
        Ok(chunks.into_iter().map(|c| PyRagChunk { inner: c }).collect())
    }

    /// Run a custom :class:`oxidize_pdf.experimental.AnalysisPipeline`.
    ///
    /// ``AnalysisPipeline()`` with no overrides reproduces :meth:`rag_chunks`
    /// exactly; swap in a custom strategy via ``with_chunking(...)`` to
    /// override how elements group into chunks while the pipeline keeps
    /// ownership of ``chunk_id`` / prev-next links / ``ChunkMetadata``.
    ///
    /// **Stability:** behind the unstable SPI; exempt from semver until
    /// upstream promotes it.
    #[cfg(feature = "unstable-spi")]
    fn rag_chunks_with_pipeline(
        &mut self,
        py: Python<'_>,
        pipeline: &PyAnalysisPipeline,
    ) -> PyResult<Vec<PyRagChunk>> {
        self.ensure_document()?;
        let (analysis, err_slot) = pipeline.build(py);
        let result = with_document!(self, doc =>
            doc.rag_chunks_with_pipeline(&analysis)
        );
        // Surface a Python-side strategy error before any upstream error —
        // an empty `Vec<ChunkGroup>` from a failing adapter can produce a
        // misleading downstream error.
        if let Some(err) = err_slot.lock().unwrap().take() {
            return Err(err);
        }
        let chunks = result.map_err(parse_err_to_py)?;
        Ok(chunks.into_iter().map(|c| PyRagChunk { inner: c }).collect())
    }

    /// Extract text from all pages using advanced options.
    ///
    /// Returns a list of strings, one per page.
    ///
    /// See also: :meth:`extract_fragments_with_options` for the same
    /// extraction with positional fragments instead of concatenated text.
    fn extract_text_with_options(
        &mut self,
        py: Python<'_>,
        options: &PyExtractionOptions,
    ) -> PyResult<Vec<String>> {
        self.ensure_document()?;
        let options = options.clone();
        let texts = py
            .detach(
                || with_document_mut!(self, doc => options.extractor().extract_from_document(doc)),
            )
            .map_err(parse_err_to_py)?;
        Ok(texts.into_iter().map(|t| t.text).collect())
    }

    /// Extract positional text fragments from all pages using advanced options.
    ///
    /// Returns a list of pages; each page is a list of ``TextFragment``
    /// objects carrying coordinates, font metadata, and (for tagged PDFs)
    /// marked-content identifiers (``mcid`` / ``struct_tag``).
    ///
    /// Requires ``options.preserve_layout = True`` to receive fragments;
    /// otherwise upstream returns an empty fragment list per page.
    ///
    /// See also: :meth:`extract_text_with_options` for concatenated
    /// per-page text from the same extraction call.
    ///
    /// New in oxidize-python 0.6.0 (oxidize-pdf 2.10.0, issue #269).
    fn extract_fragments_with_options(
        &mut self,
        py: Python<'_>,
        options: &PyExtractionOptions,
    ) -> PyResult<Vec<Vec<PyTextFragment>>> {
        self.ensure_document()?;
        let options = options.clone();
        let pages = py
            .detach(
                || with_document_mut!(self, doc => options.extractor().extract_from_document(doc)),
            )
            .map_err(parse_err_to_py)?;
        Ok(pages
            .into_iter()
            .map(|page| {
                page.fragments
                    .into_iter()
                    .map(|f| PyTextFragment { inner: f })
                    .collect()
            })
            .collect())
    }

    /// Extract positional text fragments from a single page using advanced
    /// options. Returns a list of ``TextFragment`` objects for the given
    /// 0-based page index.
    ///
    /// New in oxidize-python 0.6.0 (oxidize-pdf 2.10.0, issue #269).
    fn extract_fragments_from_page(
        &mut self,
        py: Python<'_>,
        page_index: u32,
        options: &PyExtractionOptions,
    ) -> PyResult<Vec<PyTextFragment>> {
        self.ensure_document()?;
        let options = options.clone();
        let extracted = py
            .detach(|| {
                with_document_mut!(self, doc =>
                    options.extractor().extract_from_page(doc, page_index)
                )
            })
            .map_err(parse_err_to_py)?;
        Ok(extracted
            .fragments
            .into_iter()
            .map(|f| PyTextFragment { inner: f })
            .collect())
    }

    /// Extract text from a single page, returning the full extraction result.
    ///
    /// Unlike :meth:`extract_text_from_page` (which yields only the concatenated
    /// string), this returns an :class:`ExtractedText` carrying ``text``,
    /// positional ``fragments`` (when ``options.preserve_layout`` is set), and
    /// the ``truncated`` flag set when ``options.max_extracted_bytes`` capped the
    /// run.
    ///
    /// New in oxidize-python 0.15.0 (oxidize-pdf 4.0.0, issue #382).
    fn extract_page_text(
        &mut self,
        py: Python<'_>,
        page_index: u32,
        options: &PyExtractionOptions,
    ) -> PyResult<PyExtractedText> {
        self.ensure_document()?;
        let options = options.clone();
        let extracted = py
            .detach(|| {
                with_document_mut!(self, doc =>
                    options.extractor().extract_from_page(doc, page_index)
                )
            })
            .map_err(parse_err_to_py)?;
        Ok(PyExtractedText { inner: extracted })
    }

    /// Extract plain text from a single page using PlainTextExtractor.
    ///
    /// Returns a ``PlainTextResult`` with text, line_count, and char_count.
    #[pyo3(signature = (page_index, config = None))]
    fn extract_plain_text(
        &mut self,
        py: Python<'_>,
        page_index: u32,
        config: Option<&PyPlainTextConfig>,
    ) -> PyResult<PyPlainTextResult> {
        self.ensure_document()?;
        let mut extractor = if let Some(cfg) = config {
            oxidize_pdf::text::PlainTextExtractor::with_config(cfg.inner.clone())
        } else {
            oxidize_pdf::text::PlainTextExtractor::new()
        };
        let result = py
            .detach(|| with_document_mut!(self, doc => extractor.extract(doc, page_index)))
            .map_err(parse_err_to_py)?;
        Ok(PyPlainTextResult { inner: result })
    }

    /// Extract plain text lines from a single page.
    ///
    /// Returns a list of strings, one per detected line.
    #[pyo3(signature = (page_index, config = None))]
    fn extract_plain_text_lines(
        &mut self,
        py: Python<'_>,
        page_index: u32,
        config: Option<&PyPlainTextConfig>,
    ) -> PyResult<Vec<String>> {
        self.ensure_document()?;
        let mut extractor = if let Some(cfg) = config {
            oxidize_pdf::text::PlainTextExtractor::with_config(cfg.inner.clone())
        } else {
            oxidize_pdf::text::PlainTextExtractor::new()
        };
        py.detach(|| with_document_mut!(self, doc => extractor.extract_lines(doc, page_index)))
            .map_err(parse_err_to_py)
    }

    /// Return the decoded content streams of the page at ``index``.
    ///
    /// The PDF ``/Contents`` entry may be a single stream or an array of
    /// streams; the bridge flattens both forms into a list of ``bytes``
    /// in writer-emission order. Each entry is the decoded (filters
    /// applied, e.g. FlateDecode removed) operator sequence — callers
    /// parse the PostScript-like content stream directly.
    ///
    /// Pages without a ``/Contents`` entry return an empty list. An out
    /// of range ``index`` raises ``PdfError``.
    fn get_page_content_streams(&mut self, py: Python<'_>, index: u32) -> PyResult<Vec<Vec<u8>>> {
        self.ensure_document()?;
        // Both calls return the same ParseError, so the closure returns the raw
        // Result and the original error type is preserved by mapping outside.
        py.detach(|| {
            with_document_mut!(self, doc => {
                let page = doc.get_page(index)?;
                doc.get_page_content_streams(&page)
            })
        })
        .map_err(parse_err_to_py)
    }

    /// Return the structured ``/Resources`` view of the page at ``index``.
    ///
    /// Returns ``None`` when the page has neither a direct ``/Resources``
    /// entry nor an inherited one. Raises ``PdfError`` if ``index`` is out
    /// of bounds.
    fn get_page_resources(
        &mut self,
        py: Python<'_>,
        index: u32,
    ) -> PyResult<Option<PyPageResources>> {
        self.ensure_document()?;
        with_document!(self, doc => {
            let page = doc.get_page(index).map_err(parse_err_to_py)?;
            let Some(resources) = page.get_resources() else {
                return Ok(None);
            };
            let resources = resources.clone();
            let built = build_page_resources(py, &resources, doc)?;
            Ok(Some(built))
        })
    }

    /// Resolve a page font into renderer-ready data.
    ///
    /// ``resource_name`` is the key from ``PageResources.fonts`` without the
    /// leading slash (for example ``"F1"``).
    fn resolve_font(
        &mut self,
        py: Python<'_>,
        page_index: u32,
        resource_name: &str,
    ) -> PyResult<PyResolvedFontResource> {
        self.ensure_document()?;
        let resource_name = resource_name.trim_start_matches('/').to_owned();
        let resolved = py
            .detach(|| {
                with_document_mut!(self, doc => {
                    let inner = ResolvedFontResource::from_page(doc, page_index, &resource_name)?;
                    // Core 5.4 Type3 resolution includes the entire base encoding
                    // in `differences`. Keep the Python property as explicit overrides.
                    let differences = if inner.subtype == FontSubtype::Type3 {
                        type3_explicit_differences(doc, page_index, &resource_name)?
                    } else {
                        inner.differences.clone()
                    };
                    Ok::<_, oxidize_pdf::parser::ParseError>(PyResolvedFontResource { inner, differences })
                })
            })
            .map_err(parse_err_to_py)?;
        Ok(resolved)
    }

    fn __repr__(&mut self) -> PyResult<String> {
        self.ensure_document()?;
        let count = with_document!(self, doc => doc.page_count().map_err(parse_err_to_py))?;
        Ok(format!("PdfReader(pages={count})"))
    }
}

/// Read only explicitly declared Type3 encoding overrides; decoding continues
/// to use the core's complete effective encoding, including base glyph names.
fn type3_explicit_differences<R: std::io::Read + std::io::Seek>(
    doc: &oxidize_pdf::parser::PdfDocument<R>,
    page_index: u32,
    resource_name: &str,
) -> oxidize_pdf::parser::ParseResult<std::collections::BTreeMap<u8, String>> {
    use oxidize_pdf::parser::{ParseError, PdfObject};
    let invalid = || ParseError::SyntaxError {
        position: 0,
        message: "Invalid Type3 encoding resource".into(),
    };
    let page = doc.get_page(page_index)?;
    let resources = doc.get_page_resources(&page)?.ok_or_else(invalid)?;
    let fonts = doc.resolve(resources.get("Font").ok_or_else(invalid)?)?;
    let font = doc.resolve(
        fonts
            .as_dict()
            .and_then(|d| d.get(resource_name))
            .ok_or_else(invalid)?,
    )?;
    let mut result = std::collections::BTreeMap::new();
    if let Some(encoding) = font.as_dict().and_then(|d| d.get("Encoding")) {
        let encoding = doc.resolve(encoding)?;
        if let Some(differences) = encoding.as_dict().and_then(|d| d.get("Differences")) {
            let differences = doc.resolve(differences)?;
            if let Some(array) = differences.as_array() {
                let mut code = 0i64;
                for entry in &array.0 {
                    match entry {
                        PdfObject::Integer(value) => code = *value,
                        PdfObject::Name(name) => {
                            if let Ok(byte) = u8::try_from(code) {
                                result.insert(byte, name.0.clone());
                            }
                            code = code.saturating_add(1);
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    Ok(result)
}

fn font_subtype_name(value: FontSubtype) -> &'static str {
    match value {
        FontSubtype::Type1 => "Type1",
        FontSubtype::TrueType => "TrueType",
        FontSubtype::CidFontType0 => "CIDFontType0",
        FontSubtype::CidFontType2 => "CIDFontType2",
        FontSubtype::Type3 => "Type3",
    }
}

fn writing_mode_name(value: WritingMode) -> &'static str {
    match value {
        WritingMode::Horizontal => "horizontal",
        WritingMode::Vertical => "vertical",
    }
}

fn embedded_font_format_name(value: EmbeddedFontFormat) -> &'static str {
    match value {
        EmbeddedFontFormat::Type1 => "Type1",
        EmbeddedFontFormat::TrueType => "TrueType",
        EmbeddedFontFormat::Type1C => "Type1C",
        EmbeddedFontFormat::CidFontType0C => "CIDFontType0C",
        EmbeddedFontFormat::OpenType => "OpenType",
    }
}

/// One renderer-ready glyph decoded from a PDF text string.
#[pyclass(name = "DecodedGlyph", frozen)]
pub struct PyDecodedGlyph {
    inner: DecodedGlyph,
}

#[pymethods]
impl PyDecodedGlyph {
    #[getter]
    fn source_code<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> {
        PyBytes::new(py, &self.inner.source_code)
    }

    #[getter]
    fn cid(&self) -> Option<u32> {
        self.inner.cid
    }

    #[getter]
    fn gid(&self) -> Option<u16> {
        self.inner.gid
    }

    #[getter]
    fn unicode(&self) -> Option<String> {
        self.inner.unicode.clone()
    }

    #[getter]
    fn advance(&self) -> f64 {
        self.inner.advance
    }

    fn __repr__(&self) -> String {
        format!(
            "DecodedGlyph(cid={:?}, gid={:?}, unicode={:?}, advance={})",
            self.inner.cid, self.inner.gid, self.inner.unicode, self.inner.advance,
        )
    }
}

/// Decoded embedded font program attached to a resolved font resource.
#[pyclass(name = "ResolvedEmbeddedFont", frozen)]
pub struct PyResolvedEmbeddedFont {
    format: String,
    data: Vec<u8>,
}

#[pymethods]
impl PyResolvedEmbeddedFont {
    #[getter]
    fn format(&self) -> &str {
        &self.format
    }

    #[getter]
    fn data<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> {
        PyBytes::new(py, &self.data)
    }

    fn __repr__(&self) -> String {
        format!(
            "ResolvedEmbeddedFont(format={:?}, bytes={})",
            self.format,
            self.data.len(),
        )
    }
}

/// One resolved Type 3 CharProc glyph.
#[pyclass(name = "Type3Glyph", frozen)]
pub struct PyType3Glyph {
    inner: Type3Glyph,
}

#[pymethods]
impl PyType3Glyph {
    #[getter]
    fn code(&self) -> u8 {
        self.inner.code
    }

    #[getter]
    fn name(&self) -> &str {
        &self.inner.name
    }

    #[getter]
    fn width(&self) -> f64 {
        self.inner.width
    }

    #[getter]
    fn procedure_width(&self) -> (f64, f64) {
        self.inner.procedure_width
    }

    #[getter]
    fn bbox(&self) -> Option<(f64, f64, f64, f64)> {
        self.inner.bbox.map(|v| (v[0], v[1], v[2], v[3]))
    }

    #[getter]
    fn operations(&self) -> Vec<PyContentOperation> {
        self.inner
            .operations
            .iter()
            .cloned()
            .map(|inner| PyContentOperation { inner })
            .collect()
    }

    fn __repr__(&self) -> String {
        format!(
            "Type3Glyph(code={}, name={:?}, operations={})",
            self.inner.code,
            self.inner.name,
            self.inner.operations.len(),
        )
    }
}

/// A fully resolved Type 3 font suitable for a downstream renderer.
#[pyclass(name = "Type3Font", frozen)]
pub struct PyType3Font {
    inner: Type3Font,
}

#[pymethods]
impl PyType3Font {
    #[getter]
    fn name(&self) -> Option<String> {
        self.inner.name.clone()
    }

    #[getter]
    fn font_matrix(&self) -> (f64, f64, f64, f64, f64, f64) {
        let v = self.inner.font_matrix;
        (v[0], v[1], v[2], v[3], v[4], v[5])
    }

    #[getter]
    fn font_bbox(&self) -> (f64, f64, f64, f64) {
        let v = self.inner.font_bbox;
        (v[0], v[1], v[2], v[3])
    }

    #[getter]
    fn glyphs(&self) -> Vec<PyType3Glyph> {
        self.inner
            .glyphs()
            .cloned()
            .map(|inner| PyType3Glyph { inner })
            .collect()
    }

    fn glyph(&self, code: u8) -> Option<PyType3Glyph> {
        self.inner
            .glyph(code)
            .cloned()
            .map(|inner| PyType3Glyph { inner })
    }

    fn __repr__(&self) -> String {
        format!(
            "Type3Font(name={:?}, glyphs={})",
            self.inner.name,
            self.inner.glyphs().count(),
        )
    }
}

/// A parser font resource resolved for rendering and text decoding.
#[pyclass(name = "ResolvedFontResource", frozen)]
pub struct PyResolvedFontResource {
    inner: ResolvedFontResource,
    differences: std::collections::BTreeMap<u8, String>,
}

#[pymethods]
impl PyResolvedFontResource {
    #[getter]
    fn resource_name(&self) -> &str {
        &self.inner.resource_name
    }

    #[getter]
    fn base_font(&self) -> Option<String> {
        self.inner.base_font.clone()
    }

    #[getter]
    fn subtype(&self) -> &'static str {
        font_subtype_name(self.inner.subtype)
    }

    #[getter]
    fn encoding(&self) -> Option<String> {
        self.inner.encoding.clone()
    }

    #[getter]
    fn writing_mode(&self) -> &'static str {
        writing_mode_name(self.inner.writing_mode)
    }

    #[getter]
    fn differences(&self) -> std::collections::BTreeMap<u8, String> {
        self.differences.clone()
    }

    #[getter]
    fn embedded_font(&self) -> Option<PyResolvedEmbeddedFont> {
        self.inner
            .embedded_font
            .as_ref()
            .map(|font| PyResolvedEmbeddedFont {
                format: embedded_font_format_name(font.format).to_owned(),
                data: font.data.clone(),
            })
    }

    #[getter]
    fn type3(&self) -> Option<PyType3Font> {
        self.inner.type3.clone().map(|inner| PyType3Font { inner })
    }

    fn decode_glyphs(&self, data: &[u8]) -> PyResult<Vec<PyDecodedGlyph>> {
        self.inner
            .decode_glyphs(data)
            .map(|glyphs| {
                glyphs
                    .into_iter()
                    .map(|inner| PyDecodedGlyph { inner })
                    .collect()
            })
            .map_err(parse_err_to_py)
    }

    fn __repr__(&self) -> String {
        format!(
            "ResolvedFontResource(resource_name={:?}, subtype={:?})",
            self.inner.resource_name,
            font_subtype_name(self.inner.subtype),
        )
    }
}

// ── TextChunk ─────────────────────────────────────────────────────────────────

/// A chunk of extracted text with positional information.
#[pyclass(name = "TextChunk", frozen)]
struct PyTextChunk {
    #[pyo3(get)]
    text: String,
    #[pyo3(get)]
    x: f64,
    #[pyo3(get)]
    y: f64,
    #[pyo3(get)]
    font_size: f64,
    #[pyo3(get)]
    font_name: Option<String>,
}

#[pymethods]
impl PyTextChunk {
    fn __repr__(&self) -> String {
        format!(
            "TextChunk(text={:?}, x={}, y={}, font_size={})",
            self.text, self.x, self.y, self.font_size
        )
    }
}

// ── ParsedPage ────────────────────────────────────────────────────────────────

/// A page obtained from parsing an existing PDF.
///
/// Provides read-only access to page dimensions and rotation.
#[pyclass(name = "ParsedPage")]
pub(crate) struct PyParsedPage {
    pub(crate) inner: oxidize_pdf::ParsedPage,
}

#[pymethods]
impl PyParsedPage {
    /// Effective page width in points (accounts for rotation).
    #[getter]
    fn width(&self) -> f64 {
        self.inner.width()
    }

    /// Effective page height in points (accounts for rotation).
    #[getter]
    fn height(&self) -> f64 {
        self.inner.height()
    }

    /// Page rotation in degrees (0, 90, 180, or 270).
    #[getter]
    fn rotation(&self) -> i32 {
        self.inner.rotation
    }

    fn __repr__(&self) -> String {
        format!(
            "ParsedPage({}x{}, rotation={})",
            self.inner.width(),
            self.inner.height(),
            self.inner.rotation
        )
    }
}

// ── PageResources / FontResource / ImageResource / FormXObjectResource ───────

/// A font referenced by a page's ``/Resources /Font`` sub-dictionary.
#[pyclass(name = "FontResource", frozen)]
pub struct PyFontResource {
    /// Font subtype (``Type1``, ``TrueType``, ``Type0``, etc.).
    #[pyo3(get)]
    pub subtype: String,
    /// Value of ``/BaseFont`` (e.g. ``"Helvetica-Bold"`` or ``"ABCDEF+Arial"``).
    #[pyo3(get)]
    pub base_font: String,
    /// Name of the encoding dictionary or predefined encoding, if present.
    #[pyo3(get)]
    pub encoding: Option<String>,
    /// ``True`` if the font descriptor carries embedded font program data
    /// (``/FontFile``, ``/FontFile2`` or ``/FontFile3``).
    #[pyo3(get)]
    pub is_embedded: bool,
    /// ``True`` if ``base_font`` begins with a 6-letter subset tag like ``ABCDEF+``.
    #[pyo3(get)]
    pub is_subset: bool,
}

#[pymethods]
impl PyFontResource {
    fn __repr__(&self) -> String {
        format!(
            "FontResource(base_font={:?}, subtype={:?}, embedded={}, subset={})",
            self.base_font, self.subtype, self.is_embedded, self.is_subset,
        )
    }
}

/// An image (``/Subtype /Image`` XObject) referenced by a page's Resources.
#[pyclass(name = "ImageResource", frozen)]
pub struct PyImageResource {
    #[pyo3(get)]
    pub width: u32,
    #[pyo3(get)]
    pub height: u32,
    #[pyo3(get)]
    pub bits_per_component: u32,
    /// Filter chain, in application order (outermost last per PDF spec).
    #[pyo3(get)]
    pub filter: Vec<String>,
    /// Color-space name (``DeviceGray``, ``DeviceRGB``, ``ICCBased``, …).
    #[pyo3(get)]
    pub color_space: String,
}

#[pymethods]
impl PyImageResource {
    fn __repr__(&self) -> String {
        format!(
            "ImageResource({}x{}, bpc={}, color_space={:?}, filter={:?})",
            self.width, self.height, self.bits_per_component, self.color_space, self.filter,
        )
    }
}

/// A Form XObject (``/Subtype /Form``) referenced by a page's Resources.
///
/// Minimal shape for the current pass — extended as callers consume it.
#[pyclass(name = "FormXObjectResource", frozen)]
pub struct PyFormXObjectResource {
    /// Form bounding box ``(llx, lly, urx, ury)`` if declared.
    #[pyo3(get)]
    pub bbox: Option<(f64, f64, f64, f64)>,
}

#[pymethods]
impl PyFormXObjectResource {
    fn __repr__(&self) -> String {
        format!("FormXObjectResource(bbox={:?})", self.bbox)
    }
}

/// Structured view of a page's ``/Resources`` dictionary.
///
/// Unlike .NET's flat ``(fonts, images)`` shape — dictated by its JSON
/// boundary — Python uses a hierarchical form: each category is a dict
/// keyed by the resource name used in the page's content stream.
#[pyclass(name = "PageResources")]
pub struct PyPageResources {
    fonts: Py<pyo3::types::PyDict>,
    images: Py<pyo3::types::PyDict>,
    forms: Py<pyo3::types::PyDict>,
    ext_g_states: Py<pyo3::types::PyDict>,
    proc_sets: Vec<String>,
    resource_keys: Vec<String>,
}

#[pymethods]
impl PyPageResources {
    #[getter]
    fn fonts<'py>(&self, py: Python<'py>) -> Bound<'py, pyo3::types::PyDict> {
        self.fonts.bind(py).clone()
    }

    #[getter]
    fn images<'py>(&self, py: Python<'py>) -> Bound<'py, pyo3::types::PyDict> {
        self.images.bind(py).clone()
    }

    #[getter]
    fn forms<'py>(&self, py: Python<'py>) -> Bound<'py, pyo3::types::PyDict> {
        self.forms.bind(py).clone()
    }

    #[getter]
    fn ext_g_states<'py>(&self, py: Python<'py>) -> Bound<'py, pyo3::types::PyDict> {
        self.ext_g_states.bind(py).clone()
    }

    #[getter]
    fn proc_sets(&self) -> Vec<String> {
        self.proc_sets.clone()
    }

    #[getter]
    fn resource_keys(&self) -> Vec<String> {
        self.resource_keys.clone()
    }

    fn __repr__(&self) -> String {
        format!(
            "PageResources(keys={:?}, proc_sets={:?})",
            self.resource_keys, self.proc_sets,
        )
    }
}

/// Resolve an indirect reference to a dictionary-bearing object, returning
/// an owned `PdfDictionary`. For streams, returns the stream's dictionary.
fn resolve_to_dict<R: std::io::Read + std::io::Seek>(
    obj: &oxidize_pdf::parser::objects::PdfObject,
    doc: &oxidize_pdf::PdfDocument<R>,
) -> Option<oxidize_pdf::parser::objects::PdfDictionary> {
    use oxidize_pdf::parser::objects::PdfObject;
    let resolved = doc.resolve(obj).ok()?;
    match resolved {
        PdfObject::Dictionary(d) => Some(d),
        PdfObject::Stream(s) => Some(s.dict),
        _ => None,
    }
}

/// Look up a sub-dictionary by key inside a page's Resources, transparently
/// following an indirect reference if present. Returns None when the key is
/// absent or the target is not a dictionary.
fn get_sub_dict<R: std::io::Read + std::io::Seek>(
    parent: &oxidize_pdf::parser::objects::PdfDictionary,
    key: &str,
    doc: &oxidize_pdf::PdfDocument<R>,
) -> Option<oxidize_pdf::parser::objects::PdfDictionary> {
    use oxidize_pdf::parser::objects::PdfObject;
    match parent.get(key)? {
        PdfObject::Dictionary(d) => Some(d.clone()),
        obj @ PdfObject::Reference(_, _) => resolve_to_dict(obj, doc),
        _ => None,
    }
}

fn is_subset_font_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    if bytes.len() < 8 {
        return false;
    }
    if bytes[6] != b'+' {
        return false;
    }
    bytes[..6].iter().all(|b| b.is_ascii_uppercase())
}

fn font_descriptor_has_font_file(fd_dict: &oxidize_pdf::parser::objects::PdfDictionary) -> bool {
    fd_dict.contains_key("FontFile")
        || fd_dict.contains_key("FontFile2")
        || fd_dict.contains_key("FontFile3")
}

/// Check whether a font carries embedded program data.
///
/// For simple fonts (``/Type1``, ``/TrueType``, ``/Type3``) we walk directly
/// into ``/FontDescriptor``. For composite fonts (``/Type0``) the descriptor
/// lives inside the CIDFont referenced by ``/DescendantFonts`` — the top-level
/// Type0 dictionary has no descriptor of its own. Without this second path
/// any embedded CJK / emoji font would be misreported as non-embedded.
fn has_embedded_font_data<R: std::io::Read + std::io::Seek>(
    font_dict: &oxidize_pdf::parser::objects::PdfDictionary,
    doc: &oxidize_pdf::PdfDocument<R>,
) -> bool {
    use oxidize_pdf::parser::objects::PdfObject;

    if let Some(fd_obj) = font_dict.get("FontDescriptor") {
        if let Some(fd_dict) = resolve_to_dict(fd_obj, doc) {
            if font_descriptor_has_font_file(&fd_dict) {
                return true;
            }
        }
    }

    // Composite fonts: descend into /DescendantFonts.
    let Some(desc_obj) = font_dict.get("DescendantFonts") else {
        return false;
    };
    let resolved = match desc_obj {
        PdfObject::Reference(_, _) => match doc.resolve(desc_obj).ok() {
            Some(o) => o,
            None => return false,
        },
        other => other.clone(),
    };
    let PdfObject::Array(arr) = resolved else {
        return false;
    };
    for entry in &arr.0 {
        let Some(cid_dict) = resolve_to_dict(entry, doc) else {
            continue;
        };
        if let Some(fd_obj) = cid_dict.get("FontDescriptor") {
            if let Some(fd_dict) = resolve_to_dict(fd_obj, doc) {
                if font_descriptor_has_font_file(&fd_dict) {
                    return true;
                }
            }
        }
    }
    false
}

fn build_font_resource<R: std::io::Read + std::io::Seek>(
    font_obj: &oxidize_pdf::parser::objects::PdfObject,
    doc: &oxidize_pdf::PdfDocument<R>,
) -> Option<PyFontResource> {
    use oxidize_pdf::parser::objects::PdfObject;

    let font_dict = resolve_to_dict(font_obj, doc)?;

    let subtype = font_dict
        .get("Subtype")
        .and_then(|o| o.as_name())
        .map(|n| n.0.clone())
        .unwrap_or_default();

    let base_font = font_dict
        .get("BaseFont")
        .and_then(|o| o.as_name())
        .map(|n| n.0.clone())
        .unwrap_or_default();

    let encoding = font_dict.get("Encoding").and_then(|o| {
        let resolved = match o {
            PdfObject::Reference(_, _) => doc.resolve(o).ok()?,
            other => other.clone(),
        };
        match resolved {
            PdfObject::Name(n) => Some(n.0),
            PdfObject::Dictionary(d) => d
                .get("BaseEncoding")
                .and_then(|be| be.as_name())
                .map(|n| n.0.clone()),
            _ => None,
        }
    });

    let is_subset = is_subset_font_name(&base_font);
    let is_embedded = has_embedded_font_data(&font_dict, doc);

    Some(PyFontResource {
        subtype,
        base_font,
        encoding,
        is_embedded,
        is_subset,
    })
}

fn build_image_resource<R: std::io::Read + std::io::Seek>(
    xobj: &oxidize_pdf::parser::objects::PdfObject,
    doc: &oxidize_pdf::PdfDocument<R>,
) -> Option<PyImageResource> {
    use oxidize_pdf::parser::objects::PdfObject;

    let dict = resolve_to_dict(xobj, doc)?;

    let to_u32 = |key: &str| -> u32 {
        dict.get(key)
            .and_then(|o| o.as_integer())
            .and_then(|i| u32::try_from(i).ok())
            .unwrap_or(0)
    };
    let width = to_u32("Width");
    let height = to_u32("Height");
    let bits_per_component = to_u32("BitsPerComponent");

    let filter = match dict.get("Filter") {
        Some(PdfObject::Name(n)) => vec![n.0.clone()],
        Some(PdfObject::Array(arr)) => arr
            .0
            .iter()
            .filter_map(|o| o.as_name().map(|n| n.0.clone()))
            .collect(),
        _ => Vec::new(),
    };

    let color_space_obj = dict.get("ColorSpace").and_then(|o| match o {
        PdfObject::Reference(_, _) => doc.resolve(o).ok(),
        other => Some(other.clone()),
    });
    let color_space = match color_space_obj {
        Some(PdfObject::Name(n)) => n.0,
        Some(PdfObject::Array(arr)) => arr
            .0
            .first()
            .and_then(|o| o.as_name())
            .map(|n| n.0.clone())
            .unwrap_or_default(),
        _ => String::new(),
    };

    Some(PyImageResource {
        width,
        height,
        bits_per_component,
        filter,
        color_space,
    })
}

fn build_form_resource<R: std::io::Read + std::io::Seek>(
    xobj: &oxidize_pdf::parser::objects::PdfObject,
    doc: &oxidize_pdf::PdfDocument<R>,
) -> Option<PyFormXObjectResource> {
    use oxidize_pdf::parser::objects::PdfObject;

    let dict = resolve_to_dict(xobj, doc)?;
    let bbox = match dict.get("BBox") {
        Some(PdfObject::Array(arr)) if arr.0.len() == 4 => {
            let vals: Vec<f64> = arr
                .0
                .iter()
                .map(|o| {
                    o.as_real()
                        .or_else(|| o.as_integer().map(|i| i as f64))
                        .unwrap_or(0.0)
                })
                .collect();
            Some((vals[0], vals[1], vals[2], vals[3]))
        }
        _ => None,
    };
    Some(PyFormXObjectResource { bbox })
}

/// Maximum recursion depth when converting nested PDF objects to Python.
/// Beyond this the converter collapses to ``None`` instead of risking a
/// stack overflow on adversarial or circular-resolved input.
const PDF_TO_PY_MAX_DEPTH: u8 = 64;

/// Convert a `PdfObject` into a Python primitive. Streams and unresolved
/// references collapse to ``None`` — callers that need those branches should
/// drop to the core layer directly. Recursion is bounded by
/// [`PDF_TO_PY_MAX_DEPTH`].
fn pdf_object_to_py(
    py: Python<'_>,
    obj: &oxidize_pdf::parser::objects::PdfObject,
    depth: u8,
) -> PyResult<Py<PyAny>> {
    use oxidize_pdf::parser::objects::PdfObject;
    use pyo3::types::{PyBool, PyBytes, PyDict, PyFloat, PyInt, PyList, PyString};

    if depth >= PDF_TO_PY_MAX_DEPTH {
        return Ok(py.None());
    }

    match obj {
        PdfObject::Null => Ok(py.None()),
        PdfObject::Boolean(b) => Ok(PyBool::new(py, *b).to_owned().into_any().unbind()),
        PdfObject::Integer(i) => Ok(PyInt::new(py, *i).into_any().unbind()),
        PdfObject::Real(f) => Ok(PyFloat::new(py, *f).into_any().unbind()),
        PdfObject::Name(n) => Ok(PyString::new(py, &n.0).into_any().unbind()),
        PdfObject::String(s) => match s.as_str() {
            Ok(text) => Ok(PyString::new(py, text).into_any().unbind()),
            Err(_) => Ok(PyBytes::new(py, s.as_bytes()).into_any().unbind()),
        },
        PdfObject::Array(arr) => {
            let list = PyList::empty(py);
            for item in &arr.0 {
                list.append(pdf_object_to_py(py, item, depth + 1)?)?;
            }
            Ok(list.into_any().unbind())
        }
        PdfObject::Dictionary(d) => {
            let dict = PyDict::new(py);
            for (k, v) in &d.0 {
                dict.set_item(&k.0, pdf_object_to_py(py, v, depth + 1)?)?;
            }
            Ok(dict.into_any().unbind())
        }
        PdfObject::Reference(_, _) | PdfObject::Stream(_) => Ok(py.None()),
    }
}

fn build_page_resources<R: std::io::Read + std::io::Seek>(
    py: Python<'_>,
    resources: &oxidize_pdf::parser::objects::PdfDictionary,
    doc: &oxidize_pdf::PdfDocument<R>,
) -> PyResult<PyPageResources> {
    use oxidize_pdf::parser::objects::PdfObject;
    use pyo3::types::PyDict;

    let fonts = PyDict::new(py);
    let images = PyDict::new(py);
    let forms = PyDict::new(py);
    let ext_g_states = PyDict::new(py);
    let mut proc_sets: Vec<String> = Vec::new();

    if let Some(font_dict) = get_sub_dict(resources, "Font", doc) {
        for (name, font_obj) in &font_dict.0 {
            if let Some(font) = build_font_resource(font_obj, doc) {
                fonts.set_item(&name.0, Py::new(py, font)?)?;
            }
        }
    }

    if let Some(xo_dict) = get_sub_dict(resources, "XObject", doc) {
        for (name, xo_obj) in &xo_dict.0 {
            let Some(xo_dict_resolved) = resolve_to_dict(xo_obj, doc) else {
                continue;
            };
            let subtype = xo_dict_resolved
                .get("Subtype")
                .and_then(|o| o.as_name())
                .map(|n| n.0.as_str())
                .unwrap_or_default();
            match subtype {
                "Image" => {
                    if let Some(img) = build_image_resource(xo_obj, doc) {
                        images.set_item(&name.0, Py::new(py, img)?)?;
                    }
                }
                "Form" => {
                    if let Some(form) = build_form_resource(xo_obj, doc) {
                        forms.set_item(&name.0, Py::new(py, form)?)?;
                    }
                }
                _ => {}
            }
        }
    }

    if let Some(gs_dict) = get_sub_dict(resources, "ExtGState", doc) {
        for (name, gs_obj) in &gs_dict.0 {
            let Some(gs_entry) = resolve_to_dict(gs_obj, doc) else {
                continue;
            };
            let entry_dict = PyDict::new(py);
            for (k, v) in &gs_entry.0 {
                entry_dict.set_item(&k.0, pdf_object_to_py(py, v, 0)?)?;
            }
            ext_g_states.set_item(&name.0, entry_dict)?;
        }
    }

    if let Some(ps_obj) = resources.get("ProcSet") {
        let resolved = match ps_obj {
            PdfObject::Reference(_, _) => doc.resolve(ps_obj).ok(),
            other => Some(other.clone()),
        };
        if let Some(PdfObject::Array(arr)) = resolved {
            for item in &arr.0 {
                if let Some(n) = item.as_name() {
                    proc_sets.push(n.0.clone());
                }
            }
        }
    }

    let resource_keys: Vec<String> = resources.0.keys().map(|n| n.0.clone()).collect();

    Ok(PyPageResources {
        fonts: fonts.unbind(),
        images: images.unbind(),
        forms: forms.unbind(),
        ext_g_states: ext_g_states.unbind(),
        proc_sets,
        resource_keys,
    })
}

// ── verify_pdf_signatures ─────────────────────────────────────────────────────

/// Verify digital signatures in a PDF byte buffer.
///
/// Returns name/filter/sub_filter, valid, error, error_code and error_details.
/// Uses the detailed CMS verifier, including signed attributes and ByteRange
/// validation. A successful call with false cryptographic flags is NOT valid.
/// This does not establish certificate trust, revocation or timestamp validity.
#[pyfunction]
fn verify_pdf_signatures<'py>(
    pdf_bytes: &[u8],
    py: Python<'py>,
) -> PyResult<Vec<Bound<'py, pyo3::types::PyDict>>> {
    use pyo3::types::PyDict;
    use std::io::Cursor;

    let cursor = Cursor::new(pdf_bytes.to_vec());
    let mut reader = oxidize_pdf::PdfReader::new(cursor)
        .map_err(|e| errors::PdfParseError::new_err(e.to_string()))?;

    let sig_fields = oxidize_pdf::signatures::detect_signature_fields(&mut reader)
        .map_err(crate::signature_errors::to_py_error)?;

    let mut results = Vec::new();
    for field in sig_fields {
        let dict = PyDict::new(py);
        dict.set_item("name", field.name.clone().unwrap_or_default())?;
        dict.set_item("filter", &field.filter)?;
        dict.set_item("sub_filter", &field.sub_filter)?;

        let verification = oxidize_pdf::signatures::parse_pkcs7_signature_detailed(&field.contents)
            .and_then(|parsed| oxidize_pdf::signatures::verify_signature_detailed(
                pdf_bytes, &parsed, &field.byte_range,
            ));
        let failure = match verification {
            Ok(result) if result.is_valid() => None,
            Ok(result) if !result.hash_valid => Some(
                oxidize_pdf::signatures::SignatureError::HashVerificationFailed {
                    details: "Document digest does not match the signature".into(),
                },
            ),
            Ok(_) => Some(oxidize_pdf::signatures::SignatureError::SignatureVerificationFailed {
                details: "Cryptographic signature verification returned false".into(),
            }),
            Err(error) => Some(error),
        };
        dict.set_item("valid", failure.is_none())?;
        if let Some(error) = failure {
            let error = crate::signature_errors::to_py_error(error);
            let value = error.value(py);
            dict.set_item("error", value.str()?)?;
            dict.set_item("error_code", value.getattr("code")?)?;
            dict.set_item("error_details", value.getattr("details")?)?;
        } else {
            dict.set_item("error", py.None())?;
            dict.set_item("error_code", py.None())?;
            dict.set_item("error_details", py.None())?;
        }
        results.push(dict);
    }

    Ok(results)
}

// ── Registration ──────────────────────────────────────────────────────────────

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyParseOptions>()?;
    m.add_class::<PyDocumentMetadata>()?;
    m.add_class::<PyPdfReader>()?;
    m.add_class::<PyParsedPage>()?;
    m.add_class::<PyTextChunk>()?;
    m.add_class::<PyFontResource>()?;
    m.add_class::<PyImageResource>()?;
    m.add_class::<PyFormXObjectResource>()?;
    m.add_class::<PyPageResources>()?;
    m.add_class::<PyDecodedGlyph>()?;
    m.add_class::<PyResolvedEmbeddedFont>()?;
    m.add_class::<PyType3Glyph>()?;
    m.add_class::<PyType3Font>()?;
    m.add_class::<PyResolvedFontResource>()?;
    m.add_function(wrap_pyfunction!(verify_pdf_signatures, m)?)?;
    Ok(())
}

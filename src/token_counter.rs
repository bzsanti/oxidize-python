//! Built-in core token counters for standalone counts and document chunking.
use std::sync::Arc;
#[cfg(feature = "tiktoken")]
use std::sync::OnceLock;

#[cfg(feature = "tiktoken")]
use oxidize_pdf::pipeline::TiktokenCounter;
use oxidize_pdf::pipeline::{TokenCounter, WordProxyCounter};
#[cfg(not(feature = "tiktoken"))]
use pyo3::exceptions::PyNotImplementedError;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

const MAX_TEXT_BYTES: usize = 16 * 1024 * 1024;

#[derive(Clone, Copy)]
pub(crate) enum BuiltinCounter {
    WordProxy,
    Cl100kBase,
}

impl BuiltinCounter {
    pub(crate) fn parse(value: &str) -> PyResult<Self> {
        match value {
            "word_proxy" => Ok(Self::WordProxy),
            "cl100k_base" => Ok(Self::Cl100kBase),
            _ => Err(PyValueError::new_err(format!(
                "unknown token counter: {value}; expected word_proxy or cl100k_base"
            ))),
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::WordProxy => "word-proxy",
            Self::Cl100kBase => "cl100k_base",
        }
    }

    fn kind(self) -> &'static str {
        match self {
            Self::WordProxy => "word_proxy",
            Self::Cl100kBase => "cl100k_base",
        }
    }

    fn is_exact(self) -> bool {
        matches!(self, Self::Cl100kBase)
    }

    fn available(self) -> bool {
        matches!(self, Self::WordProxy) || cfg!(feature = "tiktoken")
    }

    pub(crate) fn resolve(self) -> PyResult<Arc<dyn TokenCounter>> {
        match self {
            Self::WordProxy => Ok(Arc::new(WordProxyCounter)),
            Self::Cl100kBase => {
                #[cfg(feature = "tiktoken")]
                {
                    static COUNTER: OnceLock<Arc<TiktokenCounter>> = OnceLock::new();
                    Ok(COUNTER
                        .get_or_init(|| Arc::new(TiktokenCounter::cl100k_base()))
                        .clone())
                }
                #[cfg(not(feature = "tiktoken"))]
                {
                    Err(PyNotImplementedError::new_err(
                        "cl100k_base requires the tiktoken build feature",
                    ))
                }
            }
        }
    }
}

#[pyclass(name = "TokenCountResult", frozen)]
pub struct PyTokenCountResult {
    #[pyo3(get)]
    count: usize,
    #[pyo3(get)]
    kind: &'static str,
    #[pyo3(get)]
    counter_name: &'static str,
    #[pyo3(get)]
    is_exact: bool,
}

#[pyfunction]
fn token_counter_available(kind: &str) -> PyResult<bool> {
    Ok(BuiltinCounter::parse(kind)?.available())
}

/// Count ordinary text; special-token spellings are treated as plain text.
#[pyfunction]
#[pyo3(signature=(text, kind="word_proxy"))]
fn count_tokens(py: Python<'_>, text: &str, kind: &str) -> PyResult<PyTokenCountResult> {
    let kind = BuiltinCounter::parse(kind)?;
    if text.len() > MAX_TEXT_BYTES {
        return Err(PyValueError::new_err(
            "token-count input exceeds 16 MiB UTF-8",
        ));
    }
    let counter = kind.resolve()?;
    let count = py.detach(|| counter.count(text));
    Ok(PyTokenCountResult {
        count,
        kind: kind.kind(),
        counter_name: kind.name(),
        is_exact: kind.is_exact(),
    })
}

pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<PyTokenCountResult>()?;
    module.add_function(wrap_pyfunction!(token_counter_available, module)?)?;
    module.add_function(wrap_pyfunction!(count_tokens, module)?)?;
    Ok(())
}

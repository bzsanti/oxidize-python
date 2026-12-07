//! Bounded, lossless JBIG2 decoding from the published Rust core.
use oxidize_pdf::parser::filter_impls::jbig2::{
    self, ColorSpace, ComponentSamples, DecodeError, DecodeLimits, DecodedDocument, DecodedPage,
    LimitKind, PagePixels, PaletteColor,
};
use pyo3::exceptions::PyMemoryError;
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyList};

const DEFAULT_PYTHON_RESULT_BYTES: u64 = 256 * 1024 * 1024;

#[pyclass(name = "Jbig2DecodeLimits", frozen, from_py_object)]
#[derive(Clone, Copy)]
pub struct PyJbig2DecodeLimits {
    inner: DecodeLimits,
    max_python_result_bytes: u64,
}

#[pymethods]
impl PyJbig2DecodeLimits {
    #[new]
    #[allow(clippy::too_many_arguments)] // Mirrors the explicit Python limit keywords.
    #[pyo3(signature = (
        max_input_bytes=None, max_allocation_bytes=None, max_output_bytes=None,
        max_work=None, max_segments=None, max_references=None, max_pages=None,
        max_python_result_bytes=None
    ))]
    fn new(
        max_input_bytes: Option<u64>,
        max_allocation_bytes: Option<u64>,
        max_output_bytes: Option<u64>,
        max_work: Option<u64>,
        max_segments: Option<u64>,
        max_references: Option<u64>,
        max_pages: Option<u64>,
        max_python_result_bytes: Option<u64>,
    ) -> Self {
        let defaults = DecodeLimits::default();
        Self {
            max_python_result_bytes: max_python_result_bytes.unwrap_or(DEFAULT_PYTHON_RESULT_BYTES),
            inner: DecodeLimits {
                max_input_bytes: max_input_bytes.unwrap_or(defaults.max_input_bytes),
                max_allocation_bytes: max_allocation_bytes.unwrap_or(defaults.max_allocation_bytes),
                max_output_bytes: max_output_bytes.unwrap_or(defaults.max_output_bytes),
                max_work: max_work.unwrap_or(defaults.max_work),
                max_segments: max_segments.unwrap_or(defaults.max_segments),
                max_references: max_references.unwrap_or(defaults.max_references),
                max_pages: max_pages.unwrap_or(defaults.max_pages),
            },
        }
    }

    #[getter]
    fn max_input_bytes(&self) -> u64 {
        self.inner.max_input_bytes
    }
    #[getter]
    fn max_allocation_bytes(&self) -> u64 {
        self.inner.max_allocation_bytes
    }
    #[getter]
    fn max_output_bytes(&self) -> u64 {
        self.inner.max_output_bytes
    }
    #[getter]
    fn max_work(&self) -> u64 {
        self.inner.max_work
    }
    #[getter]
    fn max_segments(&self) -> u64 {
        self.inner.max_segments
    }
    #[getter]
    fn max_references(&self) -> u64 {
        self.inner.max_references
    }
    #[getter]
    fn max_pages(&self) -> u64 {
        self.inner.max_pages
    }
    #[getter]
    fn max_python_result_bytes(&self) -> u64 {
        self.max_python_result_bytes
    }
}

#[pyclass(name = "Jbig2PaletteColor", frozen, from_py_object)]
#[derive(Clone)]
pub struct PyJbig2PaletteColor {
    #[pyo3(get)]
    pub color_space: &'static str,
    #[pyo3(get)]
    pub sample_bits: u8,
    samples: [u32; 3],
}

#[pymethods]
impl PyJbig2PaletteColor {
    #[getter]
    fn samples(&self) -> Vec<u32> {
        self.samples.to_vec()
    }
}

impl From<PaletteColor> for PyJbig2PaletteColor {
    fn from(value: PaletteColor) -> Self {
        let color_space = match value.color_space {
            ColorSpace::Rgb => "rgb",
            ColorSpace::Srgb => "srgb",
            ColorSpace::AdobeRgb => "adobe_rgb",
        };
        let (sample_bits, samples) = match value.samples {
            ComponentSamples::U8(v) => (8, v.map(u32::from)),
            ComponentSamples::U16(v) => (16, v.map(u32::from)),
            ComponentSamples::U32(v) => (32, v),
        };
        Self {
            color_space,
            sample_bits,
            samples,
        }
    }
}

#[pyclass(name = "Jbig2Page", frozen, from_py_object)]
#[derive(Clone)]
pub struct PyJbig2Page {
    #[pyo3(get)]
    number: u32,
    #[pyo3(get)]
    width: u32,
    #[pyo3(get)]
    height: u32,
    #[pyo3(get)]
    x_resolution: u32,
    #[pyo3(get)]
    y_resolution: u32,
    #[pyo3(get)]
    pixels_kind: &'static str,
    bilevel_data: Option<Vec<u8>>,
    palette: Option<Vec<PaletteColor>>,
    indices: Option<Vec<u32>>,
    coverage: Option<Vec<bool>>,
    max_python_result_bytes: u64,
}

impl PyJbig2Page {
    fn from_decoded(page: DecodedPage, max_python_result_bytes: u64) -> Self {
        let (pixels_kind, bilevel_data, palette, indices, coverage) = match page.pixels {
            PagePixels::Bilevel { data } => ("bilevel", Some(data), None, None, None),
            PagePixels::Color {
                palette,
                indices,
                coverage,
            } => ("color", None, Some(palette), Some(indices), Some(coverage)),
        };
        Self {
            number: page.number,
            width: page.width,
            height: page.height,
            x_resolution: page.x_resolution,
            y_resolution: page.y_resolution,
            pixels_kind,
            bilevel_data,
            palette,
            indices,
            coverage,
            max_python_result_bytes,
        }
    }

    fn check_materialization(&self, items: usize, bytes_per_item: u64) -> PyResult<()> {
        let estimated_bytes = u64::try_from(items)
            .ok()
            .and_then(|items| items.checked_mul(bytes_per_item))
            .ok_or_else(|| PyMemoryError::new_err("JBIG2 Python result size overflow"))?;
        if estimated_bytes > self.max_python_result_bytes {
            return Err(PyMemoryError::new_err(format!(
                "JBIG2 Python result exceeds max_python_result_bytes ({})",
                self.max_python_result_bytes
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl PyJbig2Page {
    #[getter]
    fn bilevel_data<'py>(&self, py: Python<'py>) -> PyResult<Option<Bound<'py, PyBytes>>> {
        self.bilevel_data
            .as_ref()
            .map(|data| {
                self.check_materialization(data.len(), 1)?;
                Ok(PyBytes::new(py, data))
            })
            .transpose()
    }
    #[getter]
    fn palette(&self) -> PyResult<Option<Vec<PyJbig2PaletteColor>>> {
        self.palette
            .as_ref()
            .map(|colors| {
                self.check_materialization(colors.len(), 512)?;
                Ok(colors.iter().cloned().map(Into::into).collect())
            })
            .transpose()
    }
    #[getter]
    fn indices<'py>(&self, py: Python<'py>) -> PyResult<Option<Bound<'py, PyList>>> {
        self.indices
            .as_ref()
            .map(|values| {
                self.check_materialization(values.len(), 48)?;
                PyList::new(py, values.iter().copied())
            })
            .transpose()
    }
    #[getter]
    fn coverage<'py>(&self, py: Python<'py>) -> PyResult<Option<Bound<'py, PyList>>> {
        self.coverage
            .as_ref()
            .map(|values| {
                self.check_materialization(values.len(), 16)?;
                PyList::new(py, values.iter().copied())
            })
            .transpose()
    }
}

#[pyclass(name = "Jbig2Document", frozen)]
pub struct PyJbig2Document {
    pages: Vec<Py<PyJbig2Page>>,
}

#[pymethods]
impl PyJbig2Document {
    #[getter]
    fn pages(&self, py: Python<'_>) -> Vec<Py<PyJbig2Page>> {
        self.pages.iter().map(|page| page.clone_ref(py)).collect()
    }
}

impl PyJbig2Document {
    fn from_decoded(
        py: Python<'_>,
        value: DecodedDocument,
        max_python_result_bytes: u64,
    ) -> PyResult<Self> {
        let pages = value
            .pages
            .into_iter()
            .map(|page| Py::new(py, PyJbig2Page::from_decoded(page, max_python_result_bytes)))
            .collect::<PyResult<Vec<_>>>()?;
        Ok(Self { pages })
    }
}

fn limit_name(resource: LimitKind) -> &'static str {
    match resource {
        LimitKind::Input => "input",
        LimitKind::Allocation => "allocation",
        LimitKind::Output => "output",
        LimitKind::Work => "work",
        LimitKind::Segments => "segments",
        LimitKind::References => "references",
        LimitKind::Pages => "pages",
    }
}

fn to_py_error(py: Python<'_>, error: DecodeError) -> PyErr {
    convert_error(py, error).unwrap_or_else(|conversion_error| conversion_error)
}

fn convert_error(py: Python<'_>, error: DecodeError) -> PyResult<PyErr> {
    let message = error.to_string();
    let details = pyo3::types::PyDict::new(py);
    let (class, code) = match error {
        DecodeError::InvalidData(detail) => {
            details.set_item("detail", detail)?;
            ("Jbig2InvalidDataError", "invalid_data")
        }
        DecodeError::ResourceLimit { resource, limit } => {
            details.set_item("resource", limit_name(resource))?;
            details.set_item("limit", limit)?;
            ("Jbig2ResourceLimitError", "resource_limit")
        }
        DecodeError::AllocationFailed => ("Jbig2AllocationError", "allocation_failed"),
        DecodeError::UnknownNecessaryExtension(extension) => {
            details.set_item("extension", extension)?;
            (
                "Jbig2UnsupportedExtensionError",
                "unknown_necessary_extension",
            )
        }
    };
    let exception = py
        .import("oxidize_pdf.jbig2_errors")?
        .getattr(class)?
        .call1((message, code, details))?;
    Ok(PyErr::from_value(exception))
}

/// Decode an entire standalone JBIG2 file. Output uses native JBIG2 polarity.
#[pyfunction]
#[pyo3(signature=(data, limits=None))]
fn decode_jbig2_file(
    py: Python<'_>,
    data: &Bound<'_, PyBytes>,
    limits: Option<PyRef<'_, PyJbig2DecodeLimits>>,
) -> PyResult<PyJbig2Document> {
    let max_python_result_bytes = limits
        .as_ref()
        .map(|v| v.max_python_result_bytes)
        .unwrap_or(DEFAULT_PYTHON_RESULT_BYTES);
    let limits = limits.as_ref().map(|v| v.inner).unwrap_or_default();
    let bytes = data.as_bytes();
    let decoded = py
        .detach(|| jbig2::decode_file(bytes, limits))
        .map_err(|error| to_py_error(py, error))?;
    PyJbig2Document::from_decoded(py, decoded, max_python_result_bytes)
}

/// Decode JBIG2 page segments and optional globals with explicit limits.
#[pyfunction]
#[pyo3(signature=(data, globals=None, limits=None))]
fn decode_jbig2_embedded(
    py: Python<'_>,
    data: &Bound<'_, PyBytes>,
    globals: Option<&Bound<'_, PyBytes>>,
    limits: Option<PyRef<'_, PyJbig2DecodeLimits>>,
) -> PyResult<PyJbig2Document> {
    let globals = globals.map(|v| v.as_bytes()).unwrap_or_default();
    let max_python_result_bytes = limits
        .as_ref()
        .map(|v| v.max_python_result_bytes)
        .unwrap_or(DEFAULT_PYTHON_RESULT_BYTES);
    let limits = limits.as_ref().map(|v| v.inner).unwrap_or_default();
    let bytes = data.as_bytes();
    let decoded = py
        .detach(|| jbig2::decode_embedded(bytes, globals, limits))
        .map_err(|error| to_py_error(py, error))?;
    PyJbig2Document::from_decoded(py, decoded, max_python_result_bytes)
}

pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<PyJbig2DecodeLimits>()?;
    module.add_class::<PyJbig2PaletteColor>()?;
    module.add_class::<PyJbig2Page>()?;
    module.add_class::<PyJbig2Document>()?;
    module.add_function(wrap_pyfunction!(decode_jbig2_file, module)?)?;
    module.add_function(wrap_pyfunction!(decode_jbig2_embedded, module)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_conversion_preserves_space_precision_and_component_values() {
        let cases = [
            (
                ColorSpace::Rgb,
                ComponentSamples::U8([0, 127, 255]),
                "rgb",
                8,
                [0, 127, 255],
            ),
            (
                ColorSpace::Srgb,
                ComponentSamples::U16([0, 32768, 65535]),
                "srgb",
                16,
                [0, 32768, 65535],
            ),
            (
                ColorSpace::AdobeRgb,
                ComponentSamples::U32([0, 0x8000_0000, u32::MAX]),
                "adobe_rgb",
                32,
                [0, 0x8000_0000, u32::MAX],
            ),
        ];
        for (color_space, samples, space, bits, values) in cases {
            let color = PyJbig2PaletteColor::from(PaletteColor {
                color_space,
                samples,
            });
            assert_eq!(color.color_space, space);
            assert_eq!(color.sample_bits, bits);
            assert_eq!(color.samples, values);
        }
    }

    #[test]
    fn page_conversion_preserves_palette_indices_coverage_and_resolution() {
        let decoded = DecodedPage {
            number: 7,
            width: 2,
            height: 1,
            x_resolution: 2835,
            y_resolution: 2835,
            pixels: PagePixels::Color {
                palette: vec![PaletteColor {
                    color_space: ColorSpace::AdobeRgb,
                    samples: ComponentSamples::U16([0x1234, 0x5678, 0x9abc]),
                }],
                indices: vec![0, 0],
                coverage: vec![true, false],
            },
        };
        let page = PyJbig2Page::from_decoded(decoded, DEFAULT_PYTHON_RESULT_BYTES);
        assert_eq!((page.number, page.width, page.height), (7, 2, 1));
        assert_eq!((page.x_resolution, page.y_resolution), (2835, 2835));
        assert_eq!(page.pixels_kind, "color");
        assert_eq!(
            page.palette.unwrap()[0].samples,
            ComponentSamples::U16([0x1234, 0x5678, 0x9abc])
        );
        assert_eq!(page.indices.unwrap(), vec![0, 0]);
        assert_eq!(page.coverage.unwrap(), vec![true, false]);
    }
}

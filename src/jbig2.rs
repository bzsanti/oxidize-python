//! Bounded, lossless JBIG2 decoding from the published Rust core.
use oxidize_pdf::parser::filter_impls::jbig2::{
    self, ColorSpace, ComponentSamples, DecodeError, DecodeLimits, DecodedDocument, DecodedPage,
    LimitKind, PagePixels, PaletteColor,
};
use pyo3::prelude::*;
use pyo3::types::PyBytes;

#[pyclass(name = "Jbig2DecodeLimits", frozen, from_py_object)]
#[derive(Clone, Copy)]
pub struct PyJbig2DecodeLimits {
    inner: DecodeLimits,
}

#[pymethods]
impl PyJbig2DecodeLimits {
    #[new]
    #[pyo3(signature = (
        max_input_bytes=None, max_allocation_bytes=None, max_output_bytes=None,
        max_work=None, max_segments=None, max_references=None, max_pages=None
    ))]
    fn new(
        max_input_bytes: Option<u64>,
        max_allocation_bytes: Option<u64>,
        max_output_bytes: Option<u64>,
        max_work: Option<u64>,
        max_segments: Option<u64>,
        max_references: Option<u64>,
        max_pages: Option<u64>,
    ) -> Self {
        let defaults = DecodeLimits::default();
        Self {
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
}

#[pyclass(name = "Jbig2PaletteColor", frozen, from_py_object)]
#[derive(Clone)]
pub struct PyJbig2PaletteColor {
    #[pyo3(get)]
    pub color_space: &'static str,
    #[pyo3(get)]
    pub sample_bits: u8,
    #[pyo3(get)]
    pub samples: Vec<u32>,
}

impl From<PaletteColor> for PyJbig2PaletteColor {
    fn from(value: PaletteColor) -> Self {
        let color_space = match value.color_space {
            ColorSpace::Rgb => "rgb",
            ColorSpace::Srgb => "srgb",
            ColorSpace::AdobeRgb => "adobe_rgb",
        };
        let (sample_bits, samples) = match value.samples {
            ComponentSamples::U8(v) => (8, v.map(u32::from).to_vec()),
            ComponentSamples::U16(v) => (16, v.map(u32::from).to_vec()),
            ComponentSamples::U32(v) => (32, v.to_vec()),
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
    palette: Option<Vec<PyJbig2PaletteColor>>,
    indices: Option<Vec<u32>>,
    coverage: Option<Vec<bool>>,
}

impl From<DecodedPage> for PyJbig2Page {
    fn from(page: DecodedPage) -> Self {
        let (pixels_kind, bilevel_data, palette, indices, coverage) = match page.pixels {
            PagePixels::Bilevel { data } => ("bilevel", Some(data), None, None, None),
            PagePixels::Color {
                palette,
                indices,
                coverage,
            } => (
                "color",
                None,
                Some(palette.into_iter().map(Into::into).collect()),
                Some(indices),
                Some(coverage),
            ),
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
        }
    }
}

#[pymethods]
impl PyJbig2Page {
    #[getter]
    fn bilevel_data<'py>(&self, py: Python<'py>) -> Option<Bound<'py, PyBytes>> {
        self.bilevel_data
            .as_ref()
            .map(|data| PyBytes::new(py, data))
    }
    #[getter]
    fn palette(&self) -> Option<Vec<PyJbig2PaletteColor>> {
        self.palette.clone()
    }
    #[getter]
    fn indices(&self) -> Option<Vec<u32>> {
        self.indices.clone()
    }
    #[getter]
    fn coverage(&self) -> Option<Vec<bool>> {
        self.coverage.clone()
    }
}

#[pyclass(name = "Jbig2Document", frozen, from_py_object)]
#[derive(Clone)]
pub struct PyJbig2Document {
    pages: Vec<PyJbig2Page>,
}

#[pymethods]
impl PyJbig2Document {
    #[getter]
    fn pages(&self) -> Vec<PyJbig2Page> {
        self.pages.clone()
    }
}

impl From<DecodedDocument> for PyJbig2Document {
    fn from(value: DecodedDocument) -> Self {
        Self {
            pages: value.pages.into_iter().map(Into::into).collect(),
        }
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
    let limits = limits.as_ref().map(|v| v.inner).unwrap_or_default();
    jbig2::decode_file(data.as_bytes(), limits)
        .map(Into::into)
        .map_err(|error| to_py_error(py, error))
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
    let limits = limits.as_ref().map(|v| v.inner).unwrap_or_default();
    jbig2::decode_embedded(data.as_bytes(), globals, limits)
        .map(Into::into)
        .map_err(|error| to_py_error(py, error))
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
                vec![0, 127, 255],
            ),
            (
                ColorSpace::Srgb,
                ComponentSamples::U16([0, 32768, 65535]),
                "srgb",
                16,
                vec![0, 32768, 65535],
            ),
            (
                ColorSpace::AdobeRgb,
                ComponentSamples::U32([0, 0x8000_0000, u32::MAX]),
                "adobe_rgb",
                32,
                vec![0, 0x8000_0000, u32::MAX],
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
        let page = PyJbig2Page::from(decoded);
        assert_eq!((page.number, page.width, page.height), (7, 2, 1));
        assert_eq!((page.x_resolution, page.y_resolution), (2835, 2835));
        assert_eq!(page.pixels_kind, "color");
        assert_eq!(
            page.palette.unwrap()[0].samples,
            vec![0x1234, 0x5678, 0x9abc]
        );
        assert_eq!(page.indices.unwrap(), vec![0, 0]);
        assert_eq!(page.coverage.unwrap(), vec![true, false]);
    }
}

use pyo3::prelude::*;

mod actions;
mod advanced_tables;
mod ai_pipeline;
mod annotations;
mod batch_recovery_streaming;
mod charts;
mod content_parser;
mod document;
mod errors;
mod existing_document;
mod incremental_annotations;
mod incremental_ink;
mod incremental_geometric;
#[cfg(feature = "unstable-spi")]
mod experimental_spi;
mod forms;
mod graphics;
mod graphics_advanced;
mod graphics_extraction;
mod image;
mod jbig2;
mod json_util;
mod layout;
mod list;
mod operations;
mod outlines;
mod outline_read;
mod page;
mod page_labels;
mod page_transitions;
mod parser;
mod parse_events;
mod rag_analysis;
mod security;
mod semantic;
mod semantic_comparison;
mod coordinates;
mod signing;
mod signature_errors;
mod table;
mod text;
mod text_extraction;
mod token_counter;
mod tier8;
mod streaming_options;
mod types;
mod upstream;
mod verification;
mod tagged_validation;
mod incremental_tagged;
mod incremental_notes_highlights;
mod viewer_preferences;
mod xmp_metadata;

/// oxidize-pdf Python bindings
#[pymodule]
fn _oxidize_pdf(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;

    // Register submodules
    errors::register(m)?;
    tagged_validation::register(m)?;
    incremental_tagged::register(m)?;
    incremental_notes_highlights::register(m)?;
    existing_document::register(m)?;
    incremental_annotations::register(m)?;
    incremental_ink::register(m)?;
    incremental_geometric::register(m)?;
    upstream::register(m)?;
    types::register(m)?;
    document::register(m)?;
    page::register(m)?;
    text::register(m)?;
    graphics::register(m)?;
    parser::register(m)?;
    rag_analysis::register(m)?;
    operations::register(m)?;
    security::register(m)?;
    image::register(m)?;
    jbig2::register(m)?;
    token_counter::register(m)?;
    table::register(m)?;
    list::register(m)?;
    annotations::register(m)?;
    actions::register(m)?;
    forms::register(m)?;
    outlines::register(m)?;
    outline_read::register(m)?;
    page_labels::register(m)?;
    tier8::register(m)?;
    streaming_options::register(m)?;
    viewer_preferences::register(m)?;
    charts::register(m)?;
    advanced_tables::register(m)?;
    graphics_advanced::register(m)?;
    page_transitions::register(m)?;
    ai_pipeline::register(m)?;
    text_extraction::register(m)?;
    batch_recovery_streaming::register(m)?;
    content_parser::register(m)?;
    xmp_metadata::register(m)?;
    verification::register(m)?;
    semantic::register(m)?;
    semantic_comparison::register(m)?;
    coordinates::register(m)?;
    signing::register(m)?;
    graphics_extraction::register(m)?;
    layout::register(m)?;
    #[cfg(feature = "unstable-spi")]
    experimental_spi::register(m)?;

    Ok(())
}

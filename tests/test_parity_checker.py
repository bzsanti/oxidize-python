"""Negative controls: removing an option/result/test must fail the parity gate."""
import importlib.util
from pathlib import Path
import shutil
import pytest

ROOT = Path(__file__).resolve().parents[1]

def _current_core_pin() -> str:
    """Read the live exact pin so the negative control survives repins."""
    import re
    cargo = (ROOT / 'Cargo.toml').read_text(encoding='utf-8')
    match = re.search(r'^oxidize-pdf\s*=\s*\{\s*version\s*=\s*"=(\d+\.\d+\.\d+)"', cargo, re.MULTILINE)
    return match.group(1)

CORE_PIN = _current_core_pin()

EXPORT_MUTATIONS = {
    'export': 'plan_merge_existing_pdfs',
    'jbig2-export': 'decode_jbig2_file',
    'token-counter-export': 'count_tokens',
}
SOURCE_MUTATIONS = {
    'core': ('Cargo.toml', f'version = "={CORE_PIN}"', 'version = "=0.0.0"'),
    'error-code': ('python/oxidize_pdf/signature_errors.py', "'unsupported_algorithm'", "'removed_algorithm'"),
    'error-field': ('python/oxidize_pdf/signature_errors.py', 'offset: int', 'offset: str'),
    'event-field': ('python/oxidize_pdf/parse_events.py', '    data: bytes', '    lost_data: bytes'),
    'option': ('python/oxidize_pdf/_oxidize_pdf.pyi', 'page_labels_first_input_wins: bool = False', 'removed_option: bool = False'),
    'result': ('python/oxidize_pdf/_oxidize_pdf.pyi', 'def unreachable_objects(self)', 'def missing_objects(self)'),
    'jbig2-option': ('python/oxidize_pdf/_oxidize_pdf.pyi', 'max_references: int | None = None', 'removed_references: int | None = None'),
    'jbig2-result': ('python/oxidize_pdf/_oxidize_pdf.pyi', 'def coverage(self)', 'def missing_coverage(self)'),
    'jbig2-test': ('tests/test_jbig2_parity.py', 'def test_standalone_pages_are_owned_ordered_and_bilevel(', 'def removed_standalone_pages('),
    'token-counter-option': ('python/oxidize_pdf/_oxidize_pdf.pyi', 'def count_tokens(text: str, kind:', 'def count_tokens(text: str, removed_kind:'),
    'token-counter-result': ('python/oxidize_pdf/_oxidize_pdf.pyi', 'def is_exact(self)', 'def removed_is_exact(self)'),
    'token-counter-test': ('tests/test_token_counter.py', 'def test_counter_oracle(', 'def removed_counter_oracle('),
    'semantic-option': ('python/oxidize_pdf/_oxidize_pdf.pyi', 'def with_respect_element_boundaries(self, respect: bool)', 'def without_element_boundaries(self, respect: bool)'),
    'semantic-result': ('python/oxidize_pdf/_oxidize_pdf.pyi', 'class SemanticChunk:', 'class MissingSemanticChunk:'),
    'semantic-test': ('tests/test_semantic_chunks.py', 'def test_counter_changes_budget_and_estimate(', 'def removed_counter_behavior('),
    'jbig2-code': ('python/oxidize_pdf/jbig2_errors.py', '"unknown_necessary_extension"', '"removed_extension"'),
    'jbig2-limit': ('python/oxidize_pdf/jbig2_errors.py', '"references"', '"removed_references"'),
    'jbig2-error-field': ('python/oxidize_pdf/jbig2_errors.py', '    extension: int', '    extension: str'),
    'test': ('tests/test_existing_document.py', 'def test_extract_preserves_prefix_and_full_plan(', 'def removed_behavior('),
}

@pytest.mark.parametrize('kind', [*SOURCE_MUTATIONS, *EXPORT_MUTATIONS])
def test_parity_checker_rejects_contract_regressions(tmp_path, kind):
    spec = importlib.util.spec_from_file_location('parity_checker', ROOT / 'scripts/check_parity.py')
    checker = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(checker)
    for relative in ['Cargo.toml', 'docs/parity-contract.json', 'python/oxidize_pdf/_oxidize_pdf.pyi', 'tests/test_existing_document.py', 'tests/test_incremental_signing.py', 'tests/test_extraction_options_parity.py', 'tests/test_incremental_annotations.py', 'tests/test_incremental_ink.py', 'tests/test_incremental_geometric.py', 'tests/test_tagged_validation.py', 'tests/test_incremental_tagged.py', 'tests/test_notes_highlights.py', 'tests/test_semantic_comparison.py', 'tests/test_raw_images.py', 'tests/test_marked_content.py', 'tests/test_coordinates.py', 'tests/test_render_context.py', 'tests/test_page_geometry.py', 'tests/test_clipping_paths.py', 'tests/test_dash_patterns.py', 'tests/test_blend_modes.py', 'tests/test_color_conversions.py', 'tests/test_rag_reader_parity.py', 'tests/test_page_streamer.py', 'tests/test_incremental_parser_payloads.py', 'tests/test_batch_options.py', 'tests/test_aes_entropy.py', 'tests/test_streaming_memory_options.py', 'tests/test_signature_errors.py', 'tests/test_outline_read.py', 'tests/test_parser_recovery_options.py', 'tests/test_parser_recovery_options.py', 'python/oxidize_pdf/signature_errors.py', 'python/oxidize_pdf/parse_events.py', 'python/oxidize_pdf/jbig2_errors.py', 'tests/test_jbig2_parity.py', 'tests/test_token_counter.py', 'tests/test_semantic_chunks.py']:
        target = tmp_path / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(ROOT / relative, target)
    checker.REPO_ROOT = tmp_path
    exports = checker.parse_init_exports((ROOT / 'python/oxidize_pdf/__init__.py').read_text(encoding="utf-8"))
    assert checker.check_contract(exports) == []
    if kind in EXPORT_MUTATIONS:
        exports.remove(EXPORT_MUTATIONS[kind])
    else:
        relative, before, after = SOURCE_MUTATIONS[kind]
        path = tmp_path / relative
        source = path.read_text(encoding="utf-8")
        assert before in source
        path.write_text(source.replace(before, after, 1), encoding="utf-8")
    assert checker.check_contract(exports), kind

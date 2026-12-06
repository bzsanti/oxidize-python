"""Negative controls: removing an option/result/test must fail the parity gate."""
import importlib.util
from pathlib import Path
import shutil
import pytest

ROOT = Path(__file__).resolve().parents[1]

@pytest.mark.parametrize('kind', ['option', 'result', 'test', 'export', 'core', 'event-field', 'error-code', 'error-field', 'jbig2-option', 'jbig2-result', 'jbig2-test', 'jbig2-export', 'jbig2-code', 'jbig2-limit', 'jbig2-error-field'])
def test_parity_checker_rejects_contract_regressions(tmp_path, kind):
    spec = importlib.util.spec_from_file_location('parity_checker', ROOT / 'scripts/check_parity.py')
    checker = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(checker)
    for relative in ['Cargo.toml', 'docs/parity-contract.json', 'python/oxidize_pdf/_oxidize_pdf.pyi', 'tests/test_existing_document.py', 'tests/test_incremental_signing.py', 'tests/test_extraction_options_parity.py', 'tests/test_incremental_annotations.py', 'tests/test_incremental_ink.py', 'tests/test_incremental_geometric.py', 'tests/test_tagged_validation.py', 'tests/test_incremental_tagged.py', 'tests/test_notes_highlights.py', 'tests/test_semantic_comparison.py', 'tests/test_raw_images.py', 'tests/test_marked_content.py', 'tests/test_coordinates.py', 'tests/test_render_context.py', 'tests/test_page_geometry.py', 'tests/test_clipping_paths.py', 'tests/test_dash_patterns.py', 'tests/test_blend_modes.py', 'tests/test_color_conversions.py', 'tests/test_rag_reader_parity.py', 'tests/test_page_streamer.py', 'tests/test_incremental_parser_payloads.py', 'tests/test_batch_options.py', 'tests/test_aes_entropy.py', 'tests/test_streaming_memory_options.py', 'tests/test_signature_errors.py', 'tests/test_outline_read.py', 'tests/test_parser_recovery_options.py', 'tests/test_parser_recovery_options.py', 'python/oxidize_pdf/signature_errors.py', 'python/oxidize_pdf/parse_events.py', 'python/oxidize_pdf/jbig2_errors.py', 'tests/test_jbig2_parity.py']:
        target = tmp_path / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(ROOT / relative, target)
    checker.REPO_ROOT = tmp_path
    exports = checker.parse_init_exports((ROOT / 'python/oxidize_pdf/__init__.py').read_text(encoding="utf-8"))
    assert checker.check_contract(exports) == []
    if kind in ('export', 'jbig2-export'):
        exports.remove('decode_jbig2_file' if kind == 'jbig2-export' else 'plan_merge_existing_pdfs')
    else:
        path = tmp_path / ('python/oxidize_pdf/signature_errors.py' if kind in ('error-code', 'error-field') else 'python/oxidize_pdf/jbig2_errors.py' if kind in ('jbig2-code', 'jbig2-limit', 'jbig2-error-field') else 'python/oxidize_pdf/parse_events.py' if kind == 'event-field' else 'Cargo.toml' if kind == 'core' else 'tests/test_jbig2_parity.py' if kind == 'jbig2-test' else 'tests/test_existing_document.py' if kind == 'test' else 'python/oxidize_pdf/_oxidize_pdf.pyi')
        source = path.read_text(encoding="utf-8")
        before, after = {
            'core': ('=5.7.0', '=0.0.0'),
            'error-code': ("'unsupported_algorithm'", "'removed_algorithm'"),
            'error-field': ('offset: int', 'offset: str'),
            'event-field': ('    data: bytes', '    lost_data: bytes'),
            'option': ('page_labels_first_input_wins: bool = False', 'removed_option: bool = False'),
            'result': ('def unreachable_objects(self)', 'def missing_objects(self)'),
            'jbig2-option': ('max_references: int | None = None', 'removed_references: int | None = None'),
            'jbig2-result': ('def coverage(self)', 'def missing_coverage(self)'),
            'jbig2-test': ('def test_standalone_pages_are_owned_ordered_and_bilevel(', 'def removed_standalone_pages('),
            'jbig2-code': ('"unknown_necessary_extension"', '"removed_extension"'),
            'jbig2-limit': ('"references"', '"removed_references"'),
            'jbig2-error-field': ('    extension: int', '    extension: str'),
            'test': ('def test_extract_preserves_prefix_and_full_plan(', 'def removed_behavior('),
        }[kind]
        assert before in source
        path.write_text(source.replace(before, after, 1), encoding="utf-8")
    assert checker.check_contract(exports), kind

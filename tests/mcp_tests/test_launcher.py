"""Regression tests for the lightweight ``oxidize-mcp`` launcher.

The base install (no ``[mcp]`` extra) must fail the command with a short
stderr hint and a non-zero exit — no traceback, no stdout — while any failure
that is NOT a missing optional dependency must keep its real error.
"""

import subprocess
import sys

import pytest

from oxidize_pdf.mcp import launcher


def test_launcher_import_never_pulls_fastmcp():
    """The module behind the console script stays standard-library only."""
    result = subprocess.run(
        [
            sys.executable,
            "-c",
            "import sys; import oxidize_pdf.mcp.launcher; "
            "sys.exit(1 if any(m == 'fastmcp' or m.startswith('fastmcp.') "
            "for m in sys.modules) else 0)",
        ],
        capture_output=True,
    )
    assert result.returncode == 0, result.stderr.decode()


def test_main_reports_missing_dependencies(monkeypatch, capsys):
    monkeypatch.setattr(launcher.importlib.util, "find_spec", lambda name: None)

    with pytest.raises(SystemExit) as excinfo:
        launcher.main()

    assert excinfo.value.code == 1
    captured = capsys.readouterr()
    assert captured.out == ""
    assert "pip install 'oxidize-pdf[mcp]'" in captured.err
    assert "Traceback" not in captured.err


def test_main_names_only_the_missing_modules(monkeypatch, capsys):
    real_find_spec = launcher.importlib.util.find_spec

    def fake(name):
        return None if name == "fastmcp" else real_find_spec(name)

    monkeypatch.setattr(launcher.importlib.util, "find_spec", fake)

    with pytest.raises(SystemExit) as excinfo:
        launcher.main()

    assert excinfo.value.code == 1
    err = capsys.readouterr().err
    assert "fastmcp" in err
    assert "pydantic" not in err  # present modules are not listed


def test_server_import_failure_is_not_hidden(monkeypatch, capsys):
    # Dependencies resolve, but importing the server itself fails (None entry
    # in sys.modules raises ImportError at import time): the launcher must
    # propagate the real failure instead of printing the install hint.
    monkeypatch.setattr(
        launcher.importlib.util, "find_spec", lambda name: object()
    )
    monkeypatch.setitem(sys.modules, "oxidize_pdf.mcp.server", None)

    with pytest.raises(ImportError):
        launcher.main()

    assert "pip install" not in capsys.readouterr().err

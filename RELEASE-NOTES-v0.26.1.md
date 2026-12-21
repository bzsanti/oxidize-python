# 0.26.1

- Fix `oxidize-mcp` startup on installs without the `[mcp]` extra: the console
  script now points at a lightweight launcher
  (`oxidize_pdf.mcp.launcher:main`) that checks the optional dependencies
  before importing FastMCP. Without `pip install "oxidize-pdf[mcp]"` the
  command exits with a one-line hint on stderr and a non-zero status instead
  of crashing with `ModuleNotFoundError` and a traceback (0.26.0 regression).
- Library behavior is unchanged: `import oxidize_pdf` never loads MCP
  dependencies, the `[mcp]` extra keeps the same pins, and with the extra
  installed `oxidize-mcp` serves the same 12 tools, resources, and prompts
  over stdio.
- Internal failures (broken or incompatible `fastmcp`/`mcp_types`/`pydantic`
  installs, server-side import errors) still propagate with their real
  traceback; the hint is printed only for genuinely missing dependencies.
- Regression tests added (`tests/mcp_tests/test_launcher.py`).

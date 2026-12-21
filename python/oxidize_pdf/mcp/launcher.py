"""Lightweight ``oxidize-mcp`` entry point.

This module is imported by the console script and must stay standard-library
only: the optional ``[mcp]`` extra dependencies are checked here BEFORE any
module that imports them. When they are missing, the user gets a short,
actionable stderr message and a non-zero exit instead of a traceback
(installing the base ``oxidize-pdf`` registers the command but not FastMCP).

A failure that is NOT a missing optional dependency (broken or incompatible
``fastmcp``/``mcp_types``/``pydantic`` installs, a server-side import error)
propagates with its real traceback — it is never hidden behind the
"install the extra" message.
"""

from __future__ import annotations

import importlib.util
import sys

# Top-level modules the server and its tool modules import directly.
_REQUIRED_MODULES = ("fastmcp", "mcp_types", "pydantic")


def _missing_dependencies() -> list[str]:
    """Names of required optional modules that are not importable.

    ``find_spec`` only resolves module location — it never executes the
    module, so a broken installation is not misreported as "not installed".
    """
    missing: list[str] = []
    for name in _REQUIRED_MODULES:
        try:
            if importlib.util.find_spec(name) is None:
                missing.append(name)
        except (ImportError, ValueError):
            # Parent-package failure or malformed spec: treat as not usable.
            missing.append(name)
    return missing


def main() -> None:
    missing = _missing_dependencies()
    if missing:
        print(
            "oxidize-mcp needs the optional MCP dependencies "
            f"(missing: {', '.join(missing)}). "
            "Install them with: pip install 'oxidize-pdf[mcp]'",
            file=sys.stderr,
        )
        raise SystemExit(1)

    # Late import: only reached when the extra is present, so the base install
    # never touches fastmcp. The server keeps its own stdio transport behavior.
    from oxidize_pdf.mcp.server import run

    run()


if __name__ == "__main__":
    main()

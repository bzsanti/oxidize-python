"""Structured errors for bounded JBIG2 decoding."""

from typing import Literal, TypedDict

from oxidize_pdf._oxidize_pdf import PdfError

Jbig2ErrorCode = Literal[
    "invalid_data", "resource_limit", "allocation_failed", "unknown_necessary_extension"
]
Jbig2LimitKind = Literal[
    "input", "allocation", "output", "work", "segments", "references", "pages"
]


class Jbig2ErrorDetails(TypedDict, total=False):
    detail: str
    resource: Jbig2LimitKind
    limit: int
    extension: int


class Jbig2DecodeError(PdfError):
    """Base decoder error with a native variant code and original fields."""

    code: Jbig2ErrorCode
    details: Jbig2ErrorDetails

    def __init__(self, message: str, code: Jbig2ErrorCode, details: Jbig2ErrorDetails) -> None:
        super().__init__(message)
        self.code = code
        self.details = details.copy()

    def __reduce__(self) -> tuple[object, ...]:
        return type(self), (str(self), self.code, self.details), self.__dict__


class Jbig2InvalidDataError(Jbig2DecodeError, ValueError):
    """The input does not satisfy the supported JBIG2 profile."""


class Jbig2ResourceLimitError(Jbig2DecodeError, ValueError):
    """A per-call input, allocation, output, work or count budget was exceeded."""


class Jbig2AllocationError(Jbig2DecodeError, MemoryError):
    """A checked decoder allocation could not be satisfied."""


class Jbig2UnsupportedExtensionError(Jbig2DecodeError, ValueError):
    """The input requires an unknown necessary JBIG2 extension."""

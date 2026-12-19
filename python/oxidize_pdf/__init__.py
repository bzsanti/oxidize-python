"""oxidize-pdf: Python bindings for the oxidize-pdf Rust library."""

from oxidize_pdf._oxidize_pdf import __version__

# Upstream 5.4 application APIs
from oxidize_pdf._oxidize_pdf import (
    BuildIdentification,
    TextRecoveryDiagnostic,
    RecoveredText,
    SignatureSlot,
    create_signature_slot,
    list_signature_slots,
    read_signature_slot,
    remove_signature_slot,
    draw_signature_slot,
    complete_signature_slot,
)

# Errors
from oxidize_pdf._oxidize_pdf import (
    PdfError,
    PdfEncryptionError,
    PdfIoError,
    PdfParseError,
    PdfPermissionError,
)

# Types
from oxidize_pdf._oxidize_pdf import (
    Color,
    Margins,
    Point,
    Rectangle,
)

# Document & Page
from oxidize_pdf._oxidize_pdf import (
    Document,
    Page,
)

# Text
from oxidize_pdf._oxidize_pdf import (
    EmbeddedFont,
    Font,
    HeaderFooter,
    HeaderFooterOptions,
    TextAlign,
    TextRenderingMode,
    measure_text,
    measure_char,
)

# Lists
from oxidize_pdf._oxidize_pdf import (
    BulletStyle,
    OrderedList,
    OrderedListStyle,
    UnorderedList,
)

# Parser
from oxidize_pdf._oxidize_pdf import (
    DocumentMetadata,
    FontResource,
    FormXObjectResource,
    ImageResource,
    PageResources,
    ParsedPage,
    ParseOptions,
    PdfReader,
    DecodedGlyph,
    ResolvedEmbeddedFont,
    ResolvedFontResource,
    Type3Font,
    Type3Glyph,
    TextChunk,
    # Feature 28 fix
    verify_pdf_signatures,
)

# Operations
from oxidize_pdf._oxidize_pdf import (
    split_pdf,
    merge_pdfs,
    rotate_pdf,
    extract_pages,
    # Feature 6
    reorder_pdf_pages,
    swap_pdf_pages,
    move_pdf_page,
    reverse_pdf_pages,
    # Feature 7
    OverlayPosition,
    OverlayOptions,
    overlay_pdf,
    # Feature 8
    ExtractImagesOptions,
    ExtractedImageData,
    ImageExtractionLimits,
    extract_images_from_pdf,
    extract_images_in_memory,
    # Feature 10
    merge_pdfs_to_bytes,
    rotate_pdf_to_bytes,
    extract_pages_to_bytes,
    split_pdf_to_bytes,
    # Feature 49: SplitMode
    PageRange,
    SplitMode,
    split_pdf_with_mode,
    # OPS-002: SplitOptions
    SplitOptions,
    split_pdf_with_options,
    # Feature 50: MergeOptions
    MergeOptions,
    merge_pdfs_with_options,
    # OPS-004: MergeInput
    MergeInput,
    merge_pdfs_with_inputs,
    # Feature 51: RotateOptions
    RotationAngle,
    RotateOptions,
    rotate_pdf_with_options,
    # Feature 52: extract_page_range
    extract_page_range_to_bytes,
    extract_page_range_to_file,
    # Feature 53: PageContentAnalyzer
    PageType,
    ContentAnalysis,
    analyze_page_content,
    analyze_document_content,
)

# Image
from oxidize_pdf._oxidize_pdf import (
    Image,
)

# Tables
from oxidize_pdf._oxidize_pdf import (
    GridStyle,
    HeaderStyle,
    Table,
    TableCell,
    TableOptions,
    TableStyle,
)

# Graphics (Tier 3)
from oxidize_pdf._oxidize_pdf import (
    BlendMode,
    ClippingPath,
    LineCap,
    LineDashPattern,
    LineJoin,
    # Feature 54: Calibrated Colors
    CalGrayColorSpace,
    CalRgbColorSpace,
    CalibratedColor,
    LabColor,
    # GFX-019: Page-level colour-space resources (oxidize-pdf 2.11.0)
    PageColorSpace,
    # Issue #358: CID-keyed positioned glyph runs (oxidize-pdf 3.0.0)
    CidMapping,
    CidShowElement,
)

# Annotations (Tier 6)
from oxidize_pdf._oxidize_pdf import (
    Annotation,
    AnnotationType,
    # Feature 55: Rich Annotations
    MarkupType,
    MarkupAnnotation,
    AnnotationIcon,
    TextAnnotation,
    BorderStyleType,
    BorderStyle,
    # F83: Annotations Deep
    LineEndingStyle,
    BorderEffectStyle,
    BorderEffect,
    CircleAnnotation,
    SquareAnnotation,
    LineAnnotation,
    StampName,
    StampAnnotation,
    FileAttachmentIcon,
    FileAttachmentAnnotation,
    FreeTextAnnotation,
    InkAnnotation,
    PolygonAnnotation,
    PolylineAnnotation,
    QuadPoints,
    HighlightAnnotation,
    PopupFlags,
    PopupAnnotation,
    HighlightMode,
    LinkAnnotation,
)

# Actions (Tier 6)
from oxidize_pdf._oxidize_pdf import (
    Destination,
    GoToAction,
    JavaScriptAction,
    NamedDestinations,
    ResetFormAction,
    UriAction,
    # Feature 56: Actions Extension
    LaunchAction,
    StandardNamedAction,
    NamedAction,
    SubmitFormAction,
    HideAction,
)

# Forms (Tier 6)
from oxidize_pdf._oxidize_pdf import (
    CheckBox,
    ComboBox,
    ListBox,
    RadioButton,
    TextField,
    # Feature 57: Form Validation
    FieldValue,
    ValidationRule,
    FieldValidator,
    FormValidationSystem,
)

# Outlines (Tier 6)
from oxidize_pdf._oxidize_pdf import (
    OutlineItem,
    OutlineTree,
)

# Page Labels (Tier 6)
from oxidize_pdf._oxidize_pdf import (
    PageLabel,
    PageLabelStyle,
    PageLabelTree,
)

# Tier 8 — Enterprise
from oxidize_pdf._oxidize_pdf import (
    # Feature 30: Tagged PDF
    StandardStructureType,
    StructTree,
    StructureElement,
    # Feature 31: Coordinate Systems
    CoordinateSystem,
    # Feature 32: Calibrated Colors
    LabColorSpace,
    # Feature 33: Templates
    TemplateContext,
    TemplateRenderer,
    # F84: Templates Deep
    TemplateParser,
    TemplateAnalysis,
    Placeholder,
    # Feature 34: OCR
    MockOcrProvider,
    OcrEngine,
    # Feature 35: Batch Processing
    BatchOptions,
    # Feature 36: Streaming/Lazy
    LazyDocument,
    StreamingOptions,
    MemoryOptions,
    UnsupportedMemoryOption,
    MemoryConfiguration,
    StreamingConfiguration,
    MemoryStats,
    StreamingDocument,

    # Feature 37: PDF Recovery
    validate_pdf,
    # Feature 38: PDF/A Validation
    PdfALevel,
    PdfAConformance,
    PdfAValidationResult,
    PdfAValidator,
    # Feature 39: PDF Comparison
    compare_pdfs,
    # Feature 41: Dashboards
    # F86: Dashboard Deep
    TrendDirection,
    KpiCard,
    DashboardTheme,
    DashboardBuilder,
)

# Security
from oxidize_pdf._oxidize_pdf import (
    EncryptionStrength,
    Permissions,
    Recipient,
)

# Signatures Deep (F75)
from oxidize_pdf._oxidize_pdf import (
    DigestAlgorithm,
    SignatureAlgorithm,
    ByteRange,
    SignatureField,
    TrustStore,
    ParsedSignature,
    HashVerificationResult,
    SignatureVerificationResult,
    CertificateValidationResult,
    FullSignatureValidationResult,
    compute_pdf_hash_py as compute_pdf_hash,
    parse_pkcs7_signature_py as parse_pkcs7_signature,
    verify_pdf_signature_py as verify_pdf_signature,
    validate_pdf_certificate_py as validate_pdf_certificate,
    has_incremental_update_py as has_incremental_update,
)

# Viewer Preferences (F44)
from oxidize_pdf._oxidize_pdf import (
    Duplex,
    PageLayout,
    PageMode,
    PrintScaling,
    ViewerPreferences,
)

# Writer Config (F47)
from oxidize_pdf._oxidize_pdf import (
    WriterConfig,
)

# Font Encoding (F48)
from oxidize_pdf._oxidize_pdf import (
    FontEncoding,
)

# Charts (Tier 9 — F58)
from oxidize_pdf._oxidize_pdf import (
    ChartType,
    LegendPosition,
    BarOrientation,
    ChartData,
    BarChart,
    BarChartBuilder,
    DataSeries,
    LineChart,
    LineChartBuilder,
    PieSegment,
    PieChart,
    PieChartBuilder,
    ChartRenderer,
    DashboardBarChart,
    DashboardPieChart,
    DashboardLineChart,
)

# Page Transitions (F60)
from oxidize_pdf._oxidize_pdf import (
    TransitionStyle,
    TransitionDimension,
    TransitionMotion,
    TransitionDirection,
    PageTransition,
)

# Advanced Tables (F61)
from oxidize_pdf._oxidize_pdf import (
    CellAlignment,
    CellBorderStyle,
    CellPadding,
    CellStyle,
    HeaderCell,
    HeaderBuilder,
    AdvColumn,
    AdvancedTable,
    AdvancedTableBuilder,
    AdvTableRenderer,
)

# AI/ML Pipeline (F59)
from oxidize_pdf._oxidize_pdf import (
    DetectedLanguage,
    DocumentChunk,
    DocumentChunker,
    MarkdownOptions,
    MarkdownExporter,
    TokenEfficientExporter,
    JsonExporter,
    ExtractionProfile,
    ReadingOrderStrategy,
    PartitionConfig,
    MergePolicy,
    # Upstream 4.0.0 — contextual retrieval (#376)
    ContextFormat,
    ContextMode,
    HybridChunkConfig,
    SemanticChunkConfig,
    SemanticChunk,
    Element,
    # Upstream 4.0.0 — rich table structure (#375)
    RichCell,
    TableStructure,
    RagChunk,
    # Upstream 2.16.0 — enriched chunk metadata + source stamping
    ElementBBox,
    ContentTypeFlags,
    PageRegion,
    DocumentSource,
)

# Advanced Graphics (Tier 13 — F65-F70)
from oxidize_pdf._oxidize_pdf import (
    # F65: Shadings (enums + types)
    ShadingType,
    ShadingPoint,
    ColorStop,
    AxialShading,
    RadialShading,
    GouraudVertex,
    FreeFormGouraudShading,
    ConicShading,
    ShadingManager,
    # F66: Patterns
    PaintType,
    TilingType,
    PatternMatrix,
    TilingPattern,
    PatternManager,
    # F67: FormXObject
    FormXObject,
    FormXObjectBuilder,
    FormTemplates,
    FormXObjectManager,
    # F68: ExtGState
    RenderingIntent,
    ExtGState,
    ExtGStateManager,
    # F69: SoftMask + TransparencyGroup
    SoftMaskType,
    SoftMask,
    SoftMaskState,
    TransparencyGroup,
    # F70: Advanced Color Spaces
    IccColorSpace,
    StandardIccProfile,
    IccProfile,
    IccProfileManager,
    SeparationColorSpace,
    SeparationColor,
    SpotColors,
)

# Text Extraction Deep (Tier 14 — F71-F74)
from oxidize_pdf._oxidize_pdf import (
    # F71: ExtractionOptions + TextFragment + SpaceDecision (oxidize-pdf 2.10.0)
    ExtractionOptions,
    InkColorSpace,
    InkColor,
    InkStroke,
    InkId,
    Ink,
    InkMutation,
    InkUpdate,
    IncrementalInkEditor,

    FreeTextAlignment,
    FreeTextId,
    FreeText,
    FreeTextMutation,
    FreeTextUpdate,
    IncrementalFreeTextEditor,

    CarriageReturnHandling,
    TextFragment,
    SpaceDecision,
    # F72: LineBreakMode, PlainTextConfig, PlainTextResult
    LineBreakMode,
    PlainTextConfig,
    PlainTextResult,
    # F73: ColumnLayout, ColumnOptions, ColumnContent
    ColumnLayout,
    ColumnOptions,
    ColumnContent,
    # F74: MatchType, TextMatch, TextValidationResult, TextValidator
    MatchType,
    TextMatch,
    TextValidationResult,
    TextValidator,
)

# Batch/Recovery/Streaming Full (Tier 15 — F62-F64)
from oxidize_pdf._oxidize_pdf import (
    # F62: Batch Processing
    BatchJob,
    JobResult,
    BatchSummary,
    ProgressInfo,
    BatchProcessor,
    batch_split_pdfs,
    batch_merge_pdfs,
    # F63: Recovery Full
    RepairStrategy,
    CorruptionType,
    CorruptionReport,
    RepairResult,
    ScanResult,
    ObjectScanner,
    quick_recover,
    detect_pdf_corruption,
    analyze_pdf_corruption,
    repair_pdf,
    # F64: Streaming Full
    StreamingPage,
    PageStreamer,
    IncrementalParser,
)

# Forms Deep (Tier 16 — F76)
from oxidize_pdf._oxidize_pdf import (
    # Group A: Form Management
    FormData,
    Widget,
    FieldOptions,
    PushButton,
    AcroForm,
    FormManager,
    # Group B: Field Actions
    SpecialFormatType,
    FieldAction,
    FieldActions,
    ActionSettings,
    FieldActionSystem,
    # Group C: Calculations
    SimpleOperation,
    PercentMode,
    SeparatorStyle,
    NegativeStyle,
    SpecialFormat,
    FieldFormat,
    JavaScriptCalculation,
    CalculationSettings,
    CalculationSummary,
    CalculationSystemSummary,
    CalculationEngine,
    FormCalculationSystem,
    # Group D: Appearance
    AppearanceState,
    AppearanceStream,
    # Validation result (dedicated type)
    ValidationResult,
    # Incremental form filling (oxidize-pdf 2.15.0, #318)
    IncrementalFormFiller,
)

# Content Parser (Tier 17 — F77)
from oxidize_pdf._oxidize_pdf import (
    ContentParser,
    ContentOperation,
    TextElement,
    XRefEntry,
    XRefTable,
)

# XMP Metadata (Tier 17 — F78)
from oxidize_pdf._oxidize_pdf import (
    XmpNamespace,
    XmpValue,
    XmpProperty,
    XmpMetadata,
)

# Compliance + Comparison Deep (Tier 18 — F79 + F80)
from oxidize_pdf._oxidize_pdf import (
    # F79: Compliance System
    VerificationLevel,
    ComplianceStats,
    IsoRequirement,
    RequirementInfo,
    ComplianceSystem,
    # F80: PDF Comparison Deep
    DifferenceSeverity,
    PdfDifference,
    ComparisonResult,
    compare_pdfs_deep_py as compare_pdfs_deep,
    extract_pdf_differences_py as extract_pdf_differences,
    pdfs_structurally_equivalent_py as pdfs_structurally_equivalent,
)

# Semantic Marking (Tier 19 — F81)
from oxidize_pdf._oxidize_pdf import (
    EntityType,
    RelationType,
    ExportFormat,
    BoundingBox,
    EntityMetadata,
    SemanticEntity,
    Entity,
    EntityMap,
)

# Graphics Extraction (Tier 19 — F82)
from oxidize_pdf._oxidize_pdf import (
    LineOrientation,
    VectorLine,
    ExtractedGraphics,
    ExtractionConfig,
    GraphicsExtractor,
)

# Layout (oxidize-pdf 2.5.0)
from oxidize_pdf._oxidize_pdf import (
    PageConfig,
    TextBlockMetrics,
    fit_image_dimensions,
    centered_image_x,
    measure_text_block,
    TextSpan,
    RichText,
    FlowLayout,
)

__all__ = [
    "BuildIdentification",
    "TextRecoveryDiagnostic",
    "RecoveredText",
    "SignatureSlot",
    "create_signature_slot",
    "list_signature_slots",
    "read_signature_slot",
    "remove_signature_slot",
    "draw_signature_slot",
    "complete_signature_slot",

    "__version__",
    # Errors
    "PdfError",
    "PdfEncryptionError",
    "PdfIoError",
    "PdfParseError",
    "PdfPermissionError",
    # Types
    "Color",
    "Margins",
    "Point",
    "Rectangle",
    # Document & Page
    "Document",
    "Page",
    # Text
    "Font",
    "EmbeddedFont",
    "HeaderFooter",
    "HeaderFooterOptions",
    "TextAlign",
    "TextRenderingMode",
    "measure_text",
    "measure_char",
    # Lists
    "BulletStyle",
    "OrderedList",
    "OrderedListStyle",
    "UnorderedList",
    # Parser
    "DocumentMetadata",
    "FontResource",
    "FormXObjectResource",
    "ImageResource",
    "PageResources",
    "ParsedPage",
    "ParseOptions",
    "PdfReader",
    "DecodedGlyph",
    "ResolvedEmbeddedFont",
    "ResolvedFontResource",
    "Type3Font",
    "Type3Glyph",
    "TextChunk",
    "verify_pdf_signatures",
    # Operations
    "split_pdf",
    "merge_pdfs",
    "rotate_pdf",
    "extract_pages",
    "reorder_pdf_pages",
    "swap_pdf_pages",
    "move_pdf_page",
    "reverse_pdf_pages",
    "OverlayPosition",
    "OverlayOptions",
    "overlay_pdf",
    "ExtractImagesOptions",
    "ExtractedImageData",
    "ImageExtractionLimits",
    "extract_images_from_pdf",
    "extract_images_in_memory",
    "merge_pdfs_to_bytes",
    "rotate_pdf_to_bytes",
    "extract_pages_to_bytes",
    "split_pdf_to_bytes",
    # Feature 49
    "PageRange",
    "SplitMode",
    "split_pdf_with_mode",
    # OPS-002
    "SplitOptions",
    "split_pdf_with_options",
    # Feature 50
    "MergeOptions",
    "merge_pdfs_with_options",
    # OPS-004
    "MergeInput",
    "merge_pdfs_with_inputs",
    # Feature 51
    "RotationAngle",
    "RotateOptions",
    "rotate_pdf_with_options",
    # Feature 52
    "extract_page_range_to_bytes",
    "extract_page_range_to_file",
    # Feature 53
    "PageType",
    "ContentAnalysis",
    "analyze_page_content",
    "analyze_document_content",
    # Image
    "Image",
    # Tables
    "GridStyle",
    "HeaderStyle",
    "Table",
    "TableCell",
    "TableOptions",
    "TableStyle",
    # Graphics (Tier 3)
    "BlendMode",
    "ClippingPath",
    "LineCap",
    "LineDashPattern",
    "LineJoin",
    # Feature 54
    "CalGrayColorSpace",
    "CalRgbColorSpace",
    "CalibratedColor",
    "LabColor",
    # GFX-019: Page-level colour-space resources (oxidize-pdf 2.11.0)
    "PageColorSpace",
    # Issue #358: CID-keyed positioned glyph runs (oxidize-pdf 3.0.0)
    "CidMapping",
    "CidShowElement",
    # Annotations
    "Annotation",
    "AnnotationType",
    # Feature 55
    "MarkupType",
    "MarkupAnnotation",
    "AnnotationIcon",
    "TextAnnotation",
    "BorderStyleType",
    "BorderStyle",
    # F83: Annotations Deep
    "LineEndingStyle",
    "BorderEffectStyle",
    "BorderEffect",
    "CircleAnnotation",
    "SquareAnnotation",
    "LineAnnotation",
    "StampName",
    "StampAnnotation",
    "FileAttachmentIcon",
    "FileAttachmentAnnotation",
    "FreeTextAnnotation",
    "InkAnnotation",
    "PolygonAnnotation",
    "PolylineAnnotation",
    "QuadPoints",
    "HighlightAnnotation",
    "PopupFlags",
    "PopupAnnotation",
    "HighlightMode",
    "LinkAnnotation",
    # Actions
    "Destination",
    "GoToAction",
    "JavaScriptAction",
    "NamedDestinations",
    "ResetFormAction",
    "UriAction",
    # Feature 56
    "LaunchAction",
    "StandardNamedAction",
    "NamedAction",
    "SubmitFormAction",
    "HideAction",
    # Forms
    "CheckBox",
    "ComboBox",
    "ListBox",
    "RadioButton",
    "TextField",
    # Feature 57
    "FieldValue",
    "ValidationRule",
    "FieldValidator",
    "FormValidationSystem",
    # Outlines
    "OutlineItem",
    "OutlineTree",
    # Page Labels
    "PageLabel",
    "PageLabelStyle",
    "PageLabelTree",
    # Tier 8: Enterprise base
    "StandardStructureType",
    "StructTree",
    "StructureElement",
    "CoordinateSystem",
    "LabColorSpace",
    "MockOcrProvider",
    "OcrEngine",
    "BatchOptions",
    "LazyDocument",
    "StreamingOptions",
    "MemoryOptions",
    "UnsupportedMemoryOption",
    "MemoryConfiguration",
    "StreamingConfiguration",
    "MemoryStats",
    "StreamingDocument",

    "validate_pdf",
    "compare_pdfs",
    # F84: Templates Deep
    "TemplateContext",
    "TemplateRenderer",
    "TemplateParser",
    "TemplateAnalysis",
    "Placeholder",
    # F85: PdfA Validation Deep
    "PdfALevel",
    "PdfAConformance",
    "PdfAValidationResult",
    "PdfAValidator",
    # F86: Dashboard Deep
    "TrendDirection",
    "KpiCard",
    "DashboardTheme",
    "DashboardBuilder",
    # Security
    "EncryptionStrength",
    "Permissions",
    "Recipient",
    # Signatures Deep (F75)
    "DigestAlgorithm",
    "SignatureAlgorithm",
    "ByteRange",
    "SignatureField",
    "TrustStore",
    "ParsedSignature",
    "HashVerificationResult",
    "SignatureVerificationResult",
    "CertificateValidationResult",
    "FullSignatureValidationResult",
    "compute_pdf_hash",
    "parse_pkcs7_signature",
    "verify_pdf_signature",
    "validate_pdf_certificate",
    "has_incremental_update",
    # Viewer Preferences (F44)
    "Duplex",
    "PageLayout",
    "PageMode",
    "PrintScaling",
    "ViewerPreferences",
    # Writer Config (F47)
    "WriterConfig",
    # Font Encoding (F48)
    "FontEncoding",
    # Charts (F58)
    "ChartType",
    "LegendPosition",
    "BarOrientation",
    "ChartData",
    "BarChart",
    "BarChartBuilder",
    "DataSeries",
    "LineChart",
    "LineChartBuilder",
    "PieSegment",
    "PieChart",
    "PieChartBuilder",
    "ChartRenderer",
    "DashboardBarChart",
    "DashboardPieChart",
    "DashboardLineChart",
    # Page Transitions (F60)
    "TransitionStyle",
    "TransitionDimension",
    "TransitionMotion",
    "TransitionDirection",
    "PageTransition",
    # Advanced Tables (F61)
    "CellAlignment",
    "CellBorderStyle",
    "CellPadding",
    "CellStyle",
    "HeaderCell",
    "HeaderBuilder",
    "AdvColumn",
    "AdvancedTable",
    "AdvancedTableBuilder",
    "AdvTableRenderer",
    # AI/ML Pipeline (F59)
    "DetectedLanguage",
    "DocumentChunk",
    "DocumentChunker",
    "MarkdownOptions",
    "MarkdownExporter",
    "TokenEfficientExporter",
    "JsonExporter",
    "ExtractionProfile",
    "ReadingOrderStrategy",
    "PartitionConfig",
    "MergePolicy",
    "ContextFormat",
    "ContextMode",
    "HybridChunkConfig",
    "SemanticChunkConfig",
    "SemanticChunk",
    "RichCell",
    "TableStructure",
    "Element",
    "RagChunk",
    "ElementBBox",
    "ContentTypeFlags",
    "PageRegion",
    "DocumentSource",
    # Advanced Graphics (Tier 13 — F65-F70)
    # F65: Shadings
    "ShadingType",
    "ShadingPoint",
    "ColorStop",
    "AxialShading",
    "RadialShading",
    "GouraudVertex",
    "FreeFormGouraudShading",
    "ConicShading",
    "ShadingManager",
    # F66: Patterns
    "PaintType",
    "TilingType",
    "PatternMatrix",
    "TilingPattern",
    "PatternManager",
    # F67: FormXObject
    "FormXObject",
    "FormXObjectBuilder",
    "FormTemplates",
    "FormXObjectManager",
    # F68: ExtGState
    "RenderingIntent",
    "ExtGState",
    "ExtGStateManager",
    # F69: SoftMask + TransparencyGroup
    "SoftMaskType",
    "SoftMask",
    "SoftMaskState",
    "TransparencyGroup",
    # F70: Advanced Color Spaces
    "IccColorSpace",
    "StandardIccProfile",
    "IccProfile",
    "IccProfileManager",
    "SeparationColorSpace",
    "SeparationColor",
    "SpotColors",
    # Text Extraction Deep (Tier 14 — F71-F74)
    # F71
    "ExtractionOptions",
    "InkColorSpace",
    "InkColor",
    "InkStroke",
    "InkId",
    "Ink",
    "InkMutation",
    "InkUpdate",
    "IncrementalInkEditor",

    "FreeTextAlignment",
    "FreeTextId",
    "FreeText",
    "FreeTextMutation",
    "FreeTextUpdate",
    "IncrementalFreeTextEditor",

    "CarriageReturnHandling",
    "TextFragment",
    "SpaceDecision",
    # F72
    "LineBreakMode",
    "PlainTextConfig",
    "PlainTextResult",
    # F73
    "ColumnLayout",
    "ColumnOptions",
    "ColumnContent",
    # F74
    "MatchType",
    "TextMatch",
    "TextValidationResult",
    "TextValidator",
    # Batch/Recovery/Streaming (Tier 15 — F62-F64)
    # F62
    "BatchJob",
    "JobResult",
    "BatchSummary",
    "ProgressInfo",
    "BatchProcessor",
    "batch_split_pdfs",
    "batch_merge_pdfs",
    # F63
    "RepairStrategy",
    "CorruptionType",
    "CorruptionReport",
    "RepairResult",
    "ScanResult",
    "ObjectScanner",
    "quick_recover",
    "detect_pdf_corruption",
    "analyze_pdf_corruption",
    "repair_pdf",
    # F64
    "StreamingPage",
    "PageStreamer",
    "IncrementalParser",
    # Forms Deep (Tier 16 — F76)
    # Group A
    "FormData",
    "Widget",
    "FieldOptions",
    "PushButton",
    "AcroForm",
    "FormManager",
    # Group B
    "SpecialFormatType",
    "FieldAction",
    "FieldActions",
    "ActionSettings",
    "FieldActionSystem",
    # Group C
    "SimpleOperation",
    "PercentMode",
    "SeparatorStyle",
    "NegativeStyle",
    "SpecialFormat",
    "FieldFormat",
    "JavaScriptCalculation",
    "CalculationSettings",
    "CalculationSummary",
    "CalculationSystemSummary",
    "CalculationEngine",
    "FormCalculationSystem",
    # Group D
    "AppearanceState",
    "AppearanceStream",
    "ValidationResult",
    "IncrementalFormFiller",
    # Content Parser (Tier 17 — F77)
    "ContentParser",
    "ContentOperation",
    "TextElement",
    "XRefEntry",
    "XRefTable",
    # XMP Metadata (Tier 17 — F78)
    "XmpNamespace",
    "XmpValue",
    "XmpProperty",
    "XmpMetadata",
    # Compliance + Comparison Deep (Tier 18 — F79 + F80)
    # F79: Compliance System
    "VerificationLevel",
    "ComplianceStats",
    "IsoRequirement",
    "RequirementInfo",
    "ComplianceSystem",
    # F80: PDF Comparison Deep
    "DifferenceSeverity",
    "PdfDifference",
    "ComparisonResult",
    "compare_pdfs_deep",
    "extract_pdf_differences",
    "pdfs_structurally_equivalent",
    # Semantic Marking (Tier 19 — F81)
    "EntityType",
    "RelationType",
    "ExportFormat",
    "BoundingBox",
    "EntityMetadata",
    "SemanticEntity",
    "Entity",
    "EntityMap",
    # Graphics Extraction (Tier 19 — F82)
    "LineOrientation",
    "VectorLine",
    "ExtractedGraphics",
    "ExtractionConfig",
    "GraphicsExtractor",
    # Layout (oxidize-pdf 2.5.0)
    "PageConfig",
    "TextBlockMetrics",
    "fit_image_dimensions",
    "centered_image_x",
    "measure_text_block",
    "TextSpan",
    "RichText",
    "FlowLayout",
]

# Explicit preservation policies and complete dry-run reports.
from oxidize_pdf._oxidize_pdf import (
    DocumentStructure,
    StructureDisposition,
    ExistingDocumentEngine,
    InputSemanticRole,
    PageMutationReport,
    StructureSemanticReport,
    InputSemanticReport,
    ExistingDocumentExecutionPlan,
    SemanticPreservationReport,
    ExistingDocumentPolicy,
    ExistingDocumentMergeInput,
    plan_merge_existing_pdfs,
    merge_existing_pdfs,
    plan_extract_existing_pdf_pages,
    extract_existing_pdf_pages,
    plan_split_existing_pdf,
    split_existing_pdf,
)
__all__ += ['DocumentStructure', 'StructureDisposition', 'ExistingDocumentEngine', 'InputSemanticRole', 'PageMutationReport', 'StructureSemanticReport', 'InputSemanticReport', 'ExistingDocumentExecutionPlan', 'SemanticPreservationReport', 'ExistingDocumentPolicy', 'ExistingDocumentMergeInput', 'plan_merge_existing_pdfs', 'merge_existing_pdfs', 'plan_extract_existing_pdf_pages', 'extract_existing_pdf_pages', 'plan_split_existing_pdf', 'split_existing_pdf']

from oxidize_pdf._oxidize_pdf import PageMutation, plan_pdf_page_mutations, mutate_pdf_pages_lossless
__all__ += ["PageMutation", "plan_pdf_page_mutations", "mutate_pdf_pages_lossless"]

# Provider-neutral CMS signing.
from oxidize_pdf._oxidize_pdf import (
    PdfValue,
    SignatureTarget,
    CertificationPermission,
    FieldLock,
    SignaturePreparationOptions,
    SignatureWatermark,
    SignatureAppearanceLayout,
    SignatureAppearance,
    PreparedSignature,
    prepare_incremental_signature,
)
__all__ += ['PdfValue', 'SignatureTarget', 'CertificationPermission', 'FieldLock', 'SignaturePreparationOptions', 'SignatureWatermark', 'SignatureAppearanceLayout', 'SignatureAppearance', 'PreparedSignature', 'prepare_incremental_signature']

from oxidize_pdf._oxidize_pdf import ElementGraph
__all__ += ["ElementGraph"]

from oxidize_pdf.parse_events import ParseEvent
__all__ += ["ParseEvent"]

from oxidize_pdf.signature_errors import (
    PdfSignatureError, PdfSignatureValueError, PdfSignatureRuntimeError,
    SignatureErrorCode, SignatureErrorDetails,
)
__all__ += ["PdfSignatureError", "PdfSignatureValueError", "PdfSignatureRuntimeError",
            "SignatureErrorCode", "SignatureErrorDetails"]

from oxidize_pdf.signature_errors import SignatureVerificationSummary
__all__ += ["SignatureVerificationSummary"]

from oxidize_pdf._oxidize_pdf import OutlineReadOptions, ReadOutline, ReadOutlineItem, ReadOutlineDestination
__all__ += ["OutlineReadOptions", "ReadOutline", "ReadOutlineItem", "ReadOutlineDestination"]

from oxidize_pdf._oxidize_pdf import RecoveryOptions
__all__ += ["RecoveryOptions"]

# Incremental geometric annotations (core 5.4.2).
from oxidize_pdf._oxidize_pdf import (
    GeometricColorSpace,
    GeometricColor,
    GeometricId,
    GeometricLineEnding,
    GeometricKind,
    GeometricGeometry,
    GeometricStyle,
    GeometricAnnotation,
    GeometricMutation,
    GeometricUpdate,
    IncrementalGeometricEditor,
)
__all__ += [
    "GeometricColorSpace",
    "GeometricColor",
    "GeometricId",
    "GeometricLineEnding",
    "GeometricKind",
    "GeometricGeometry",
    "GeometricStyle",
    "GeometricAnnotation",
    "GeometricMutation",
    "GeometricUpdate",
    "IncrementalGeometricEditor",
]

# Bounded tagged-PDF inspection.
from oxidize_pdf._oxidize_pdf import (
    TaggedPdfFindingSeverity,
    TaggedPdfFindingCode,
    TaggedPdfObjectRef,
    TaggedPdfLimits,
    TaggedPdfValidationOptions,
    TaggedPdfFinding,
    TaggedPdfStructureElement,
    TaggedPdfArtifact,
    TaggedPdfValidationReport,
    validate_tagged_pdf,
)
__all__ += [
    "TaggedPdfFindingSeverity",
    "TaggedPdfFindingCode",
    "TaggedPdfObjectRef",
    "TaggedPdfLimits",
    "TaggedPdfValidationOptions",
    "TaggedPdfFinding",
    "TaggedPdfStructureElement",
    "TaggedPdfArtifact",
    "TaggedPdfValidationReport",
    "validate_tagged_pdf",
]

from oxidize_pdf._oxidize_pdf import (
    SemanticDifferenceClass,
    RevisionObjectChangeKind,
    SemanticComparisonLimits,
    SemanticComparisonOptions,
    SemanticPdfDifference,
    RevisionObjectChange,
    PdfRevisionSummary,
    SemanticComparisonResult,
    compare_pdfs_semantically,
)
__all__ += ['SemanticDifferenceClass', 'RevisionObjectChangeKind', 'SemanticComparisonLimits', 'SemanticComparisonOptions', 'SemanticPdfDifference', 'RevisionObjectChange', 'PdfRevisionSummary', 'SemanticComparisonResult', 'compare_pdfs_semantically']

from oxidize_pdf._oxidize_pdf import (
    ImageColorSpace,
    ImageFormat,
)
__all__ += ["ImageColorSpace", "ImageFormat"]

from oxidize_pdf._oxidize_pdf import TransformMatrix

__all__ += ["TransformMatrix"]

from oxidize_pdf._oxidize_pdf import RenderContext

__all__ += ["RenderContext"]

from oxidize_pdf._oxidize_pdf import (
    WindingRule,
    ClippingPathCommand,
)
__all__ += ["WindingRule", "ClippingPathCommand"]

from oxidize_pdf._oxidize_pdf import (
    TaggedPdfMutation,
    TaggedPdfChangedObjectKind,
    TaggedPdfChangedObject,
    TaggedPdfEditPlan,
    TaggedPdfMutationReport,
    IncrementalTaggedPdfEditor,
)
__all__ += ['TaggedPdfMutation', 'TaggedPdfChangedObjectKind', 'TaggedPdfChangedObject', 'TaggedPdfEditPlan', 'TaggedPdfMutationReport', 'IncrementalTaggedPdfEditor']

from oxidize_pdf._oxidize_pdf import (
    TextNoteId,
    HighlightId,
    HighlightQuad,
    HighlightColor,
    HighlightOpacity,
    TextNote,
    Highlight,
    TextNoteMutation,
    HighlightMutation,
    TextNoteUpdate,
    IncrementalTextNoteEditor,
    HighlightUpdate,
    IncrementalHighlightEditor,
)
__all__ += ['TextNoteId', 'HighlightId', 'HighlightQuad', 'HighlightColor', 'HighlightOpacity', 'TextNote', 'Highlight', 'TextNoteMutation', 'HighlightMutation', 'TextNoteUpdate', 'IncrementalTextNoteEditor', 'HighlightUpdate', 'IncrementalHighlightEditor']

# Bounded JBIG2 decode from core 5.7.0.
from oxidize_pdf._oxidize_pdf import (
    Jbig2DecodeLimits, Jbig2PaletteColor, Jbig2Page, Jbig2Document,
    decode_jbig2_file, decode_jbig2_embedded,
)
from oxidize_pdf.jbig2_errors import (
    Jbig2DecodeError, Jbig2InvalidDataError, Jbig2ResourceLimitError,
    Jbig2AllocationError, Jbig2UnsupportedExtensionError,
)
__all__ += [
    "Jbig2DecodeLimits", "Jbig2PaletteColor", "Jbig2Page", "Jbig2Document",
    "decode_jbig2_file", "decode_jbig2_embedded", "Jbig2DecodeError",
    "Jbig2InvalidDataError", "Jbig2ResourceLimitError", "Jbig2AllocationError",
    "Jbig2UnsupportedExtensionError",
]

# Built-in word proxy and cl100k_base counters from core 5.7.0.
from oxidize_pdf._oxidize_pdf import TokenCountResult, count_tokens, token_counter_available
__all__ += ["TokenCountResult", "count_tokens", "token_counter_available"]

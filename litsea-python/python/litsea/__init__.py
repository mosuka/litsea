"""Python binding for Litsea, a compact word segmentation and POS tagging library.

Models are not bundled with this package; download one from the Litsea
repository and load it by path, bytes, or URL::

    from litsea import Segmenter, Language

    seg = Segmenter.open(Language.JAPANESE, "models/japanese.model")
    seg.segment("すもももももももものうち")

The kind of model is detected from the file, so loading a ``*_pos.model``
gives a segmenter whose ``has_pos`` is ``True`` and whose
``segment_with_pos`` works.
"""

from ._litsea import (
    BinaryMetrics,
    CancelToken,
    InvalidArgumentError,
    IoError,
    Language,
    LitseaError,
    ModelError,
    MulticlassMetrics,
    ParseError,
    PosUnavailableError,
    Segmenter,
    Token,
    TwoStageMetrics,
    UnsupportedError,
    Upos,
    __version__,
    train_adaboost,
    train_pos,
    train_segmentation,
    version,
)

__all__ = [
    "BinaryMetrics",
    "CancelToken",
    "InvalidArgumentError",
    "IoError",
    "Language",
    "LitseaError",
    "ModelError",
    "MulticlassMetrics",
    "ParseError",
    "PosUnavailableError",
    "Segmenter",
    "Token",
    "TwoStageMetrics",
    "UnsupportedError",
    "Upos",
    "__version__",
    "train_adaboost",
    "train_pos",
    "train_segmentation",
    "version",
]

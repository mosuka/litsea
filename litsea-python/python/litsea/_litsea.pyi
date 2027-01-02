"""Type stubs for the compiled `litsea._litsea` extension module."""

import os
from collections.abc import Mapping, Sequence
from typing import ClassVar, TypeAlias

__version__: str

def version() -> str:
    """Return the version of the underlying ``litsea`` crate."""

class Language:
    """A language supported by Litsea's models.

    Anywhere a ``Language`` is accepted, its name works too (``"japanese"``
    or ``"ja"``, case-insensitive).

    This is a PyO3 class rather than a :class:`enum.Enum`: the members are
    class attributes, so ``for language in Language`` does not work. Use
    :meth:`Language.all` to enumerate them. ``str(language)`` returns the
    canonical name.
    """

    JAPANESE: ClassVar[Language]
    CHINESE: ClassVar[Language]
    KOREAN: ClassVar[Language]
    ENGLISH: ClassVar[Language]
    THAI: ClassVar[Language]
    CLASSICAL_CHINESE: ClassVar[Language]
    VIETNAMESE: ClassVar[Language]
    CANTONESE: ClassVar[Language]
    LAO: ClassVar[Language]
    FRENCH: ClassVar[Language]
    CLASSICAL_TIBETAN: ClassVar[Language]
    SPANISH: ClassVar[Language]
    PORTUGUESE: ClassVar[Language]
    RUSSIAN: ClassVar[Language]
    GERMAN: ClassVar[Language]
    PERSIAN: ClassVar[Language]
    INDONESIAN: ClassVar[Language]
    HEBREW: ClassVar[Language]
    TURKISH: ClassVar[Language]
    ROMANIAN: ClassVar[Language]
    DUTCH: ClassVar[Language]
    CZECH: ClassVar[Language]
    ITALIAN: ClassVar[Language]
    HINDI: ClassVar[Language]
    ARABIC: ClassVar[Language]
    AFRIKAANS: ClassVar[Language]
    MARATHI: ClassVar[Language]
    POLISH: ClassVar[Language]

    @property
    def name(self) -> str:
        """The canonical lowercase name, for example ``"japanese"``."""

    @staticmethod
    def parse(name: str) -> Language:
        """Parse a language name or code."""

    @staticmethod
    def all() -> list[Language]:
        """Return every supported language."""

    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...

class Upos:
    """A Universal POS tag.

    Like :class:`Language`, this is a PyO3 class rather than a
    :class:`enum.Enum`; use :meth:`Upos.all` to enumerate the tags.
    ``str(tag)`` returns the tag name.
    """

    ADJ: ClassVar[Upos]
    ADP: ClassVar[Upos]
    ADV: ClassVar[Upos]
    AUX: ClassVar[Upos]
    CCONJ: ClassVar[Upos]
    DET: ClassVar[Upos]
    INTJ: ClassVar[Upos]
    NOUN: ClassVar[Upos]
    NUM: ClassVar[Upos]
    PART: ClassVar[Upos]
    PRON: ClassVar[Upos]
    PROPN: ClassVar[Upos]
    PUNCT: ClassVar[Upos]
    SCONJ: ClassVar[Upos]
    SYM: ClassVar[Upos]
    VERB: ClassVar[Upos]
    X: ClassVar[Upos]

    @property
    def name(self) -> str:
        """The tag name, for example ``"NOUN"``."""

    @staticmethod
    def all() -> list[Upos]:
        """Return all 17 tags, in UD order."""

    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...

class Token:
    """A segmented token.

    ``start`` and ``end`` are byte offsets into the input string.
    """

    @property
    def surface(self) -> str: ...
    @property
    def pos(self) -> Upos | None: ...
    @property
    def start(self) -> int: ...
    @property
    def end(self) -> int: ...

LanguageArg: TypeAlias = Language | str
CorpusArg: TypeAlias = str | os.PathLike[str] | Sequence[str | os.PathLike[str]]

class Segmenter:
    """A word segmenter, optionally with POS tagging."""

    @staticmethod
    def open(
        path: str | os.PathLike[str],
        *,
        user_words: Sequence[str] | None = None,
        user_words_gate: float | None = None,
        user_word_tags: dict[str, str] | None = None,
    ) -> Segmenter:
        """Load a model from a filesystem path.

        The model says what language it is for and whether it tags: see
        ``language`` and ``has_pos``.

        ``user_words`` are emitted as single tokens where they occur;
        ``user_words_gate`` (``0.0``-``1.0``) applies a word only where the
        model's margin against it is small enough. ``user_word_tags`` maps
        further words to a UPOS tag (``{"チャットGPT": "PROPN"}``): they are
        emitted as single tokens too, and ``segment_with_pos`` gives their
        tokens that tag.
        """

    @staticmethod
    def from_bytes(
        data: bytes,
        *,
        user_words: Sequence[str] | None = None,
        user_words_gate: float | None = None,
        user_word_tags: dict[str, str] | None = None,
    ) -> Segmenter:
        """Load a model from raw bytes."""

    @staticmethod
    def from_uri(
        uri: str,
        *,
        user_words: Sequence[str] | None = None,
        user_words_gate: float | None = None,
        user_word_tags: dict[str, str] | None = None,
    ) -> Segmenter:
        """Load a model from a path, ``file://`` path, or ``http(s)://`` URL."""

    @property
    def language(self) -> Language:
        """The language of the model."""

    @property
    def has_pos(self) -> bool:
        """Whether the model tags parts of speech."""

    def segment(self, text: str) -> list[str]:
        """Split a sentence into tokens."""

    def segment_batch(self, texts: Sequence[str]) -> list[list[str]]:
        """Split several sentences into tokens, releasing the GIL."""

    def segment_tokens(self, text: str) -> list[Token]:
        """Split a sentence into tokens carrying byte offsets."""

    def segment_with_pos(self, text: str) -> list[Token]:
        """Split a sentence into tokens and tag each with a UPOS tag."""

    def segment_with_pos_batch(self, texts: Sequence[str]) -> list[list[Token]]:
        """Split and tag several sentences, releasing the GIL."""

class CancelToken:
    """A flag that asks a running training to stop."""

    def __init__(self) -> None: ...
    def cancel(self) -> None: ...
    def reset(self) -> None: ...
    @property
    def cancelled(self) -> bool: ...

class BinaryMetrics:
    """How well a model of :func:`train_adaboost` fits its corpora."""

    @property
    def accuracy(self) -> float: ...
    @property
    def precision(self) -> float: ...
    @property
    def recall(self) -> float: ...
    @property
    def num_instances(self) -> int: ...
    @property
    def true_positives(self) -> int: ...
    @property
    def false_positives(self) -> int: ...
    @property
    def false_negatives(self) -> int: ...
    @property
    def true_negatives(self) -> int: ...

class MulticlassMetrics:
    """How well a model with several classes fits its corpora."""

    @property
    def accuracy(self) -> float: ...
    @property
    def macro_precision(self) -> float: ...
    @property
    def macro_recall(self) -> float: ...
    @property
    def num_instances(self) -> int: ...
    @property
    def correct_per_class(self) -> Mapping[str, int]: ...
    @property
    def predicted_per_class(self) -> Mapping[str, int]: ...
    @property
    def gold_per_class(self) -> Mapping[str, int]: ...

class TwoStageMetrics:
    """How well each stage of a model of :func:`train_pos` fits its corpora."""

    @property
    def stage1(self) -> MulticlassMetrics: ...
    @property
    def stage2(self) -> MulticlassMetrics: ...

def train_segmentation(
    language: LanguageArg,
    corpus: CorpusArg,
    model: str | os.PathLike[str],
    *,
    epochs: int = 10,
    tag_free: bool = False,
    prune: int | None = None,
    format: str | None = None,
    cancel: CancelToken | None = None,
) -> MulticlassMetrics:
    """Train a segmentation model from corpora.

    Args:
        language: The language of the corpora.
        corpus: The path of a corpus, or a sequence of them.
        model: Where to write the model.
        epochs: How many times to go through the corpora.
        tag_free: Leave out the features that read the boundaries decided
            before. The model is then faster, and for a language written with
            spaces about as good.
        prune: How many features to keep, those with the largest weights. The
            model is then trained a second time, with these alone. ``None``
            keeps all of them.
        format: What separates the words of the corpora: ``"space"`` or
            ``"tsv"``. ``None`` reads it from each corpus.
        cancel: Ends the training early. The model is then written as far as
            it was trained.

    Returns:
        How well the model fits the corpora. The classes are ``"B"``, a place
        where a word begins, and ``"O"``, any other place.
    """

def train_pos(
    language: LanguageArg,
    corpus: CorpusArg,
    model: str | os.PathLike[str],
    *,
    epochs: int = 10,
    feature_set: str = "fast",
    dominance: float = 0.99,
    format: str | None = None,
    cancel: CancelToken | None = None,
) -> TwoStageMetrics:
    """Train a model that segments and tags.

    Every word of the corpora must have a UPOS tag (``word/NOUN``).

    Args:
        language: As for :func:`train_segmentation`.
        corpus: As for :func:`train_segmentation`.
        model: As for :func:`train_segmentation`.
        epochs: As for :func:`train_segmentation`.
        feature_set: The features of the tagger: ``"fast"``, ``"balanced"``,
            or ``"full"``.
        dominance: The share of its occurrences, more than 0.5 and at most
            1.0, that the most frequent tag of a word needs for the word to be
            tagged without the classifier.
        format: As for :func:`train_segmentation`.
        cancel: As for :func:`train_segmentation`.

    Returns:
        How well the boundaries (``stage1``) and the tags (``stage2``) of the
        model fit the corpora.
    """

def train_adaboost(
    language: LanguageArg,
    corpus: CorpusArg,
    model: str | os.PathLike[str],
    *,
    iterations: int = 100,
    threshold: float = 0.01,
    tag_free: bool = False,
    base_model: str | None = None,
    format: str | None = None,
    cancel: CancelToken | None = None,
) -> BinaryMetrics:
    """Train a segmentation model by boosting (AdaBoost).

    Better than :func:`train_segmentation` for a model of a few kilobytes.

    Args:
        language: As for :func:`train_segmentation`.
        corpus: As for :func:`train_segmentation`.
        model: As for :func:`train_segmentation`.
        iterations: The largest number of rounds, each of which adds a feature.
        threshold: Stop when no feature is better than chance by this much.
        tag_free: As for :func:`train_segmentation`.
        base_model: The path or URL of a model to go on from. It must come
            from this function: any other, as the bundled ones, gets worse.
        format: As for :func:`train_segmentation`.
        cancel: As for :func:`train_segmentation`.

    Returns:
        How well the model fits the corpora.
    """

class LitseaError(Exception):
    """Base class for every error raised by litsea."""

class InvalidArgumentError(LitseaError):
    """An argument was invalid, such as an unknown language name."""

class ModelError(LitseaError):
    """A model could not be obtained, or is not the kind the call needs."""

class IoError(LitseaError):
    """A file could not be read or written."""

class ParseError(LitseaError):
    """A model or training data file is malformed."""

class UnsupportedError(LitseaError):
    """The operation is not supported in this build or environment."""

class PosUnavailableError(LitseaError):
    """POS tagging was requested from a segmentation-only model."""

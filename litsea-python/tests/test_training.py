"""Training and cancellation."""

from __future__ import annotations

import re
import subprocess
import threading
import time
from collections.abc import Callable
from pathlib import Path
from typing import Any

import pytest
from conftest import REPO_ROOT
from litsea import (
    CancelToken,
    InvalidArgumentError,
    IoError,
    Language,
    LitseaError,
    MulticlassMetrics,
    ParseError,
    Segmenter,
    train_adaboost,
    train_pos,
    train_segmentation,
)

CORPORA = REPO_ROOT / "litsea-c" / "tests" / "corpora"
CORPUS = CORPORA / "corpus.txt"
CORPUS_POS = CORPORA / "corpus_pos.txt"


def train_with_cli(binary: Path, args: list[str], corpora: list[Path], model: Path) -> bytes:
    """Train a model with the CLI and return it."""
    subprocess.run(
        [str(binary), "train", "-l", "japanese", *args, *map(str, corpora), str(model)],
        check=True,
        capture_output=True,
    )
    return model.read_bytes()


# Each option on its own, next to the option of the CLI: one that is dropped,
# or given in the place of another, makes another model.
OPTIONS: list[tuple[Callable[..., Any], dict[str, Any], list[str]]] = [
    (train_segmentation, {}, []),
    (train_segmentation, {"epochs": 3}, ["--epochs", "3"]),
    (train_segmentation, {"tag_free": True}, ["--tag-free"]),
    (train_segmentation, {"prune": 40}, ["--prune", "40"]),
    (train_segmentation, {"format": "tsv"}, ["--format", "tsv"]),
    (train_pos, {}, ["--pos"]),
    (train_pos, {"epochs": 3}, ["--pos", "--epochs", "3"]),
    (train_pos, {"feature_set": "full"}, ["--pos", "--stage2-features", "full"]),
    (train_pos, {"dominance": 0.8}, ["--pos", "--dominance", "0.8"]),
    (train_adaboost, {}, ["--adaboost"]),
    (train_adaboost, {"iterations": 3}, ["--adaboost", "--iterations", "3"]),
    (train_adaboost, {"threshold": 0.1}, ["--adaboost", "--threshold", "0.1"]),
    (train_adaboost, {"tag_free": True}, ["--adaboost", "--tag-free"]),
    (train_adaboost, {"format": "tsv"}, ["--adaboost", "--format", "tsv"]),
]


@pytest.mark.parametrize(
    ("train", "options", "args"),
    OPTIONS,
    ids=lambda value: getattr(value, "__name__", None) or " ".join(map(str, value)) or "defaults",
)
def test_trains_the_model_of_the_cli(
    tmp_path: Path, litsea_cli: Path, train: Callable[..., Any], options: dict[str, Any], args: list[str]
) -> None:
    """A function and `litsea train` make the same model, byte for byte."""
    corpora = [CORPUS_POS if train is train_pos else CORPUS]
    if "format" in options:
        # One corpus with tabs, where every line of the other is then a word.
        tabs = tmp_path / "corpus.tsv"
        tabs.write_text(CORPUS.read_text(encoding="utf-8").replace(" ", "\t"), encoding="utf-8")
        corpora.append(tabs)
    model = tmp_path / "python.model"

    train(Language.JAPANESE, corpora, model, **options)

    assert model.read_bytes() == train_with_cli(litsea_cli, args, corpora, tmp_path / "cli.model")
    if options:
        train(Language.JAPANESE, corpora, model)
        assert model.read_bytes() != (tmp_path / "cli.model").read_bytes(), "the option changes nothing"


def test_goes_on_from_a_base_model(tmp_path: Path, litsea_cli: Path) -> None:
    """`base_model` is the model the boosting goes on from."""
    base = tmp_path / "base.model"
    model = tmp_path / "python.model"
    train_adaboost("ja", CORPUS, base, iterations=3)

    train_adaboost("ja", CORPUS, model, iterations=3, base_model=str(base))

    args = ["--adaboost", "--iterations", "3", "--load-model", str(base)]
    assert model.read_bytes() == train_with_cli(litsea_cli, args, [CORPUS], tmp_path / "cli.model")
    assert len(model.read_text().splitlines()) > len(base.read_text().splitlines())
    with pytest.raises(IoError):
        train_adaboost("ja", CORPUS, model, base_model=str(tmp_path / "missing.model"))


def test_reads_one_corpus_or_several(tmp_path: Path) -> None:
    """A path is one corpus; the files of a sequence are read in its order."""
    lines = CORPUS.read_text(encoding="utf-8").splitlines(keepends=True)
    parts = [tmp_path / "1.txt", tmp_path / "2.txt"]
    parts[0].write_text("".join(lines[:7]), encoding="utf-8")
    parts[1].write_text("".join(lines[7:]), encoding="utf-8")

    def trained(corpus: Any) -> bytes:
        model = tmp_path / "trained.model"
        train_segmentation(Language.JAPANESE, corpus, model)
        return model.read_bytes()

    one = trained(CORPUS)
    assert trained(str(CORPUS)) == one
    assert trained([str(CORPUS)]) == one
    assert trained(tuple(parts)) == one
    assert trained(parts[::-1]) != one
    with pytest.raises(TypeError):
        trained(1)


def check_stage(metrics: MulticlassMetrics) -> None:
    """Check that the numbers of the metrics fit each other."""
    assert sum(metrics.gold_per_class.values()) == metrics.num_instances > 0
    assert sum(metrics.predicted_per_class.values()) == metrics.num_instances
    correct = sum(metrics.correct_per_class.values())
    assert metrics.accuracy == pytest.approx(100.0 * correct / metrics.num_instances)
    assert metrics.accuracy > 90.0


def test_metrics_and_models(tmp_path: Path) -> None:
    """The metrics are those of the training, and the models load."""
    model = tmp_path / "japanese.model"
    segmentation = train_segmentation(Language.JAPANESE, CORPUS, model)
    check_stage(segmentation)
    assert set(segmentation.gold_per_class) == {"B", "O"}
    seg = Segmenter.open(Language.JAPANESE, model)
    assert not seg.has_pos
    assert "".join(seg.segment("これはテストです。")) == "これはテストです。"

    pos = train_pos(Language.JAPANESE, CORPUS_POS, model)
    check_stage(pos.stage1)
    check_stage(pos.stage2)
    assert set(pos.stage1.gold_per_class) == {"B", "O"}
    assert "NOUN" in pos.stage2.gold_per_class
    seg = Segmenter.open(Language.JAPANESE, model)
    assert seg.has_pos
    assert all(token.pos is not None for token in seg.segment_with_pos("これはテストです。"))

    boosted = train_adaboost(Language.JAPANESE, CORPUS, model)
    places = [boosted.true_positives, boosted.false_positives, boosted.false_negatives, boosted.true_negatives]
    assert sum(places) == boosted.num_instances > 0
    assert boosted.accuracy > 90.0
    assert "accuracy" in repr(boosted)


@pytest.mark.parametrize("train", [train_segmentation, train_pos, train_adaboost])
def test_refused_trainings(tmp_path: Path, train: Callable[..., Any]) -> None:
    """A training that cannot start raises, and leaves the files alone."""
    model = tmp_path / "trained.model"
    mixed = tmp_path / "mixed.txt"
    mixed.write_text("これ/PRON は/ADP\nテスト です/AUX\n", encoding="utf-8")

    with pytest.raises(IoError):
        train("ja", [CORPUS_POS, tmp_path / "missing.txt"], model)
    with pytest.raises(IoError):
        train("ja", CORPUS_POS, tmp_path / "missing" / "trained.model")
    with pytest.raises(ParseError):
        train("ja", mixed, model)
    with pytest.raises(InvalidArgumentError):
        train("ja", [], model)
    with pytest.raises(InvalidArgumentError, match="klingon"):
        train("klingon", CORPUS_POS, model)
    with pytest.raises(InvalidArgumentError, match="csv"):
        train("ja", CORPUS_POS, model, format="csv")
    with pytest.raises(InvalidArgumentError, match=re.escape(mixed.name)):
        train("ja", CORPUS_POS, mixed)

    assert mixed.read_text(encoding="utf-8").startswith("これ/PRON")
    assert not model.exists()


def test_refused_options(tmp_path: Path) -> None:
    """An option out of its range is refused, by its name."""
    model = tmp_path / "trained.model"
    with pytest.raises(InvalidArgumentError, match="epoch"):
        train_segmentation("ja", CORPUS, model, epochs=0)
    with pytest.raises(InvalidArgumentError, match="epoch"):
        train_pos("ja", CORPUS_POS, model, epochs=0)
    with pytest.raises(InvalidArgumentError, match="turbo"):
        train_pos("ja", CORPUS_POS, model, feature_set="turbo")
    with pytest.raises(InvalidArgumentError, match="dominance"):
        train_pos("ja", CORPUS_POS, model, dominance=1.5)
    with pytest.raises(InvalidArgumentError, match="tag"):
        train_pos("ja", CORPUS, model)
    assert not model.exists()


@pytest.mark.parametrize("train", [train_segmentation, train_pos, train_adaboost])
def test_cancel_before_training(tmp_path: Path, train: Callable[..., Any]) -> None:
    """A training that has learned nothing has no model to write."""
    model = tmp_path / "cancelled.model"
    cancel = CancelToken()
    cancel.cancel()
    assert cancel.cancelled

    with pytest.raises(LitseaError) as excinfo:
        train(Language.JAPANESE, CORPUS_POS, model, cancel=cancel)

    # No subclass: nothing is wrong with the arguments.
    assert excinfo.type is LitseaError
    assert not model.exists()


def test_training_releases_the_gil(tmp_path: Path) -> None:
    """Another Python thread must be able to run while training does.

    If the training held the GIL, the canceller thread could not execute
    until it returned, so its timestamp would land after training finished.

    The number of epochs is bounded, to some seconds without the cancelling,
    so that a regression fails the assertion instead of hanging the suite.
    """
    model = tmp_path / "cancelled.model"
    cancel = CancelToken()
    started = threading.Event()
    cancelled_at: list[float] = []

    def canceller() -> None:
        started.wait(timeout=30.0)
        time.sleep(0.2)
        cancelled_at.append(time.monotonic())
        cancel.cancel()

    thread = threading.Thread(target=canceller)
    thread.start()

    started.set()
    train_started = time.monotonic()
    metrics = train_segmentation(Language.JAPANESE, CORPUS, model, epochs=3_000, cancel=cancel)
    train_finished = time.monotonic()
    thread.join(timeout=30.0)

    assert cancelled_at, "the canceller thread never ran"
    assert train_started < cancelled_at[0] < train_finished, (
        "the canceller ran outside the training window, so the GIL was not released"
    )
    # Cancelling is no error: the model is written as far as it was trained.
    check_stage(metrics)
    assert Segmenter.open(Language.JAPANESE, model).segment("これはテストです。")

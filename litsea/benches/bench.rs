//! Criterion benchmarks for the segmentation and POS-tagging hot paths.
//!
//! Covers short- and long-text `segment()` micro-benches
//! ([`bench_segment_short`]/[`bench_segment_long`]), the `external_corpus`
//! throughput group that mirrors the external tokenizer-speed-bench harness
//! ([`bench_external_corpus`]; see `docs/src/advanced/benchmarking.md`), and
//! a handful of internal component benchmarks (character-type
//! classification, corpus ingestion, single-instance AdaBoost prediction).

use std::hint::black_box;
use std::path::PathBuf;

use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};

use litsea::adaboost::AdaBoost;
use litsea::language::Language;
use litsea::segmenter::{SegmentBuffer, Segmenter};
use litsea::two_stage::TwoStageLearner;

#[path = "../tests/common/bundled.rs"]
mod bundled;

use bundled::BundledModel;

/// Load an AdaBoost model file from the models directory.
fn load_adaboost_model(model_name: &str) -> AdaBoost {
    let model_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../models").join(model_name);
    let mut learner = AdaBoost::new(0.01, 100);
    learner
        .load_model_from_path(&model_path)
        .unwrap_or_else(|e| panic!("Failed to load model {}: {}", model_path.display(), e));
    learner
}

/// The bundled models of one kind, one for each language that has it.
///
/// # Arguments
/// * `pos` - Whether to return the two-stage models.
fn models(pos: bool) -> impl Iterator<Item = BundledModel> {
    bundled::models().into_iter().filter(move |model| model.pos == pos)
}

/// Builds the segmenter of a segmentation model.
fn adaboost_segmenter(model: &BundledModel) -> Segmenter {
    Segmenter::with_learner(model.language, load_adaboost_model(&model.name))
}

/// Builds the segmenter of a two-stage model.
fn two_stage_segmenter(model: &BundledModel) -> Segmenter {
    let mut learner = TwoStageLearner::new();
    learner
        .load_model_from_path(&model.path())
        .unwrap_or_else(|e| panic!("Failed to load model {}: {}", model.name, e));
    Segmenter::with_two_stage_learner(model.language, learner)
}

// ---------------------------------------------------------------------------
// Segmentation micro-benchmarks
// ---------------------------------------------------------------------------

/// The input of [`bench_segment_short`]: the example sentence of the
/// language in the tests, except where the benchmark had a sentence of its
/// own first, which is kept so that the results stay comparable.
fn short_input(language: Language) -> String {
    match language {
        Language::Chinese => "这是一个测试。".to_string(),
        Language::Korean => "이것은테스트입니다.".to_string(),
        Language::English => "This is a test.".to_string(),
        Language::Thai => "นี่คือการทดสอบ".to_string(),
        Language::ClassicalChinese => "學而時習之不亦說乎".to_string(),
        Language::French => "Aujourd’hui, c’est la fête\u{202F}!".to_string(),
        _ => bundled::sentence(language),
    }
}

/// Benchmarks AdaBoost-format `segment()` on a short sentence for each
/// language.
fn bench_segment_short(c: &mut Criterion) {
    let mut group = c.benchmark_group("segment_short");

    for model in models(false) {
        let input = short_input(model.language);
        let segmenter = adaboost_segmenter(&model);
        let id = BenchmarkId::new("adaboost", model.language);
        group.bench_with_input(id, input.as_str(), |b, text| {
            b.iter(|| black_box(segmenter.segment(black_box(text))));
        });
    }

    group.finish();
}

/// Benchmarks AdaBoost-format `segment()` on a long text (bocchan.txt) for
/// Japanese.
fn bench_segment_long(c: &mut Criterion) {
    let text = bundled::read("resources/bocchan.txt");
    let lines: Vec<&str> = text.lines().map(|l| l.trim()).filter(|l| !l.is_empty()).collect();

    let mut group = c.benchmark_group("segment_long_japanese");

    let ada_learner = load_adaboost_model("japanese.model");
    let ada_segmenter = Segmenter::with_learner(Language::Japanese, ada_learner);
    group.bench_function("adaboost", |b| {
        b.iter(|| {
            for line in &lines {
                black_box(ada_segmenter.segment(black_box(line)));
            }
        });
    });

    group.finish();
}

// ---------------------------------------------------------------------------
// External-corpus throughput benchmarks (tokenizer-speed-bench parity)
// ---------------------------------------------------------------------------

/// Reads the benchmark corpus of a language as unfiltered lines (no
/// trimming, no empty-line filtering — the same workload as
/// tokenizer-speed-bench) and returns the lines together with their total
/// character count (newline-free, the same chars/sec definition as the
/// external harness).
fn load_corpus_lines(language: Language) -> (Vec<String>, u64) {
    let text = bundled::corpus_text(language);
    let lines: Vec<String> = text.lines().map(|l| l.to_string()).collect();
    let chars = lines.iter().map(|l| l.chars().count() as u64).sum();
    (lines, chars)
}

/// Runs a segmentation case and a `*-two-stage` POS case for each language
/// (issues #169, #332 and #334). The Japanese, Korean, Chinese and English
/// cases reproduce a litsea bench of the external tokenizer-speed-bench
/// harness in-repo, on the same model and corpus; the others have no
/// counterpart there.
/// One iteration segments every line of the corpus, and criterion's
/// `Throughput::Elements` makes the report read as chars/sec. Methodology
/// differences from the external harness (criterion sampling instead of
/// process-interleaved single passes; the workspace's tuned release
/// profile) are documented in `docs/src/advanced/benchmarking.md`.
fn bench_external_corpus(c: &mut Criterion) {
    let mut group = c.benchmark_group("external_corpus");
    group.sample_size(30);

    for model in models(false) {
        let (lines, chars) = load_corpus_lines(model.language);
        let segmenter = adaboost_segmenter(&model);
        group.throughput(Throughput::Elements(chars));
        group.bench_function(model.language.to_string(), |b| {
            b.iter(|| {
                for line in &lines {
                    black_box(segmenter.segment(black_box(line)));
                }
            });
        });
    }

    // Issues #147 and #169.
    for model in models(true) {
        let (lines, chars) = load_corpus_lines(model.language);
        let segmenter = two_stage_segmenter(&model);
        group.throughput(Throughput::Elements(chars));
        group.bench_function(format!("{}-two-stage", model.language), |b| {
            b.iter(|| {
                for line in &lines {
                    black_box(segmenter.segment_with_pos(black_box(line)).unwrap());
                }
            });
        });
    }

    group.finish();
}

// ---------------------------------------------------------------------------
// Internal component benchmarks
// ---------------------------------------------------------------------------

/// Benchmarks single-character type classification (Japanese Hiragana).
fn bench_char_type(c: &mut Criterion) {
    let segmenter = Segmenter::new(Language::Japanese);
    c.bench_function("char_type_hiragana", |b| {
        b.iter(|| black_box(segmenter.char_type(black_box('あ'))));
    });
}

/// Benchmarks adding one short sentence's training instances to a fresh
/// segmenter's AdaBoost learner.
fn bench_add_corpus(c: &mut Criterion) {
    c.bench_function("add_corpus", |b| {
        b.iter_batched(
            || Segmenter::new(Language::Japanese),
            |mut segmenter| segmenter.add_corpus(black_box("これ は テスト です 。")),
            criterion::BatchSize::SmallInput,
        );
    });
}

/// Benchmarks a single string-keyed [`litsea::adaboost::AdaBoost::predict`]
/// call against a realistic attribute set (the test-only reference path, not
/// the packed `segment()` hot path).
fn bench_predict_adaboost(c: &mut Criterion) {
    let learner = load_adaboost_model("japanese.model");
    let segmenter = Segmenter::with_learner(Language::Japanese, learner);

    // Capture a realistic attribute set from the corpus pipeline.
    let mut attrs = None;
    segmenter.add_corpus_with_writer("テスト です", |a, _| {
        if attrs.is_none() {
            attrs = Some(a);
        }
    });
    let attrs = attrs.expect("corpus should produce at least one attribute set");

    c.bench_function("predict_adaboost", |b| {
        b.iter(|| segmenter.learner().predict(black_box(&attrs)));
    });
}

/// Paired comparison of the owned-output `segment()` API against the
/// buffer-reusing `segment_into()` API (issue #184) on the same
/// corpora as `external_corpus` (same per-line iteration, chars/sec via
/// `Throughput::Elements`). The `*-strings` ids are the `segment()` baseline; the `*-ranges` ids reuse
/// one `SegmentBuffer` across the whole corpus, so their difference is the
/// per-call allocation cost the new API removes. The `*-two-stage-strings`
/// / `*-two-stage-ranges` ids pair `segment_with_pos()` with
/// `segment_with_pos_into()` (issue #318) on the two-stage models the same
/// way. Compare ids within one run (same machine state), per the paired
/// methodology in `docs/src/advanced/benchmarking.md`.
fn bench_segment_into(c: &mut Criterion) {
    let mut group = c.benchmark_group("segment_into");
    group.sample_size(30);

    for model in models(false) {
        let id = model.language;
        let (lines, chars) = load_corpus_lines(model.language);
        let segmenter = adaboost_segmenter(&model);
        group.throughput(Throughput::Elements(chars));
        group.bench_function(format!("{id}-strings"), |b| {
            b.iter(|| {
                for line in &lines {
                    black_box(segmenter.segment(black_box(line)));
                }
            });
        });
        group.bench_function(format!("{id}-ranges"), |b| {
            let mut buf = SegmentBuffer::new();
            b.iter(|| {
                for line in &lines {
                    black_box(segmenter.segment_into(black_box(line), &mut buf));
                }
            });
        });
    }

    // Issue #318.
    for model in models(true) {
        let id = model.language;
        let (lines, chars) = load_corpus_lines(model.language);
        let segmenter = two_stage_segmenter(&model);
        group.throughput(Throughput::Elements(chars));
        group.bench_function(format!("{id}-two-stage-strings"), |b| {
            b.iter(|| {
                for line in &lines {
                    black_box(segmenter.segment_with_pos(black_box(line)).unwrap());
                }
            });
        });
        group.bench_function(format!("{id}-two-stage-ranges"), |b| {
            let mut buf = SegmentBuffer::new();
            b.iter(|| {
                for line in &lines {
                    black_box(segmenter.segment_with_pos_into(black_box(line), &mut buf).unwrap());
                }
            });
        });
    }

    group.finish();
}

criterion_group!(
    benches,
    bench_segment_short,
    bench_segment_long,
    bench_external_corpus,
    bench_segment_into,
    bench_char_type,
    bench_add_corpus,
    bench_predict_adaboost,
);
criterion_main!(benches);

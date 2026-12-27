//! Criterion benchmarks for the segmentation and POS-tagging hot paths.
//!
//! Covers short- and long-text `segment()` micro-benches
//! ([`bench_segment_short`]/[`bench_segment_long`]), the `external_corpus`
//! throughput group that mirrors the external tokenizer-speed-bench harness
//! ([`bench_external_corpus`]; see `docs/src/advanced/benchmarking.md`), and
//! two component benchmarks (character-type classification and training on
//! one sentence).

use std::hint::black_box;
use std::sync::atomic::AtomicBool;

use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};

use litsea::train::{self, SegmentationOptions};
use litsea::{Corpus, Language, Model, SegmentBuffer, Segmenter};

#[path = "../tests/common/bundled.rs"]
mod bundled;

use bundled::BundledModel;

/// The bundled models of one kind, one for each language that has it.
///
/// # Arguments
/// * `pos` - Whether to return the POS models.
fn models(pos: bool) -> impl Iterator<Item = BundledModel> {
    bundled::models().into_iter().filter(move |model| model.pos == pos)
}

/// Builds the segmenter of a bundled model.
fn segmenter_of(model: &BundledModel) -> Segmenter {
    let path = model.path();
    let model = Model::open(&path)
        .unwrap_or_else(|e| panic!("Failed to load model {}: {e}", path.display()));
    Segmenter::new(model)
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

/// Benchmarks `segment()` on a short sentence for each language.
fn bench_segment_short(c: &mut Criterion) {
    let mut group = c.benchmark_group("segment_short");

    for model in models(false) {
        let input = short_input(model.language);
        let segmenter = segmenter_of(&model);
        let id = BenchmarkId::from_parameter(model.language);
        group.bench_with_input(id, input.as_str(), |b, text| {
            b.iter(|| black_box(segmenter.segment(black_box(text))));
        });
    }

    group.finish();
}

/// Benchmarks `segment()` on a long text (bocchan.txt) for Japanese.
fn bench_segment_long(c: &mut Criterion) {
    let text = bundled::read("resources/bocchan.txt");
    let lines: Vec<&str> = text.lines().map(|l| l.trim()).filter(|l| !l.is_empty()).collect();

    let segmenter = models(false)
        .find(|model| model.language == Language::Japanese)
        .map(|model| segmenter_of(&model))
        .expect("a Japanese model");
    c.bench_function("segment_long_japanese", |b| {
        b.iter(|| {
            for line in &lines {
                black_box(segmenter.segment(black_box(line)));
            }
        });
    });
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
        let segmenter = segmenter_of(&model);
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
        let segmenter = segmenter_of(&model);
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

/// Trains one epoch on one short sentence.
fn train_on_one_sentence(corpus: &Corpus) -> Model {
    let options = SegmentationOptions {
        epochs: 1,
        ..SegmentationOptions::default()
    };
    let running = AtomicBool::new(true);
    train::segmentation(Language::Japanese, corpus, &options, &running, None)
        .expect("the sentence can be learned")
        .0
}

/// Benchmarks single-character type classification (Japanese Hiragana).
fn bench_char_type(c: &mut Criterion) {
    let corpus = Corpus::parse("これ は テスト です 。", None).expect("a corpus");
    let segmenter = Segmenter::new(train_on_one_sentence(&corpus));
    c.bench_function("char_type_hiragana", |b| {
        b.iter(|| black_box(segmenter.char_type(black_box('あ'))));
    });
}

/// Benchmarks training on one short sentence, from the corpus to the model.
fn bench_train(c: &mut Criterion) {
    let corpus = Corpus::parse("これ は テスト です 。", None).expect("a corpus");
    c.bench_function("train_one_sentence", |b| {
        b.iter(|| black_box(train_on_one_sentence(black_box(&corpus))));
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
        let segmenter = segmenter_of(&model);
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
        let segmenter = segmenter_of(&model);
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
    bench_train,
);
criterion_main!(benches);

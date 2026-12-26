//! AdaBoost binary classifier for word-boundary prediction.
//!
//! Defines [`AdaBoost`]: training over presence stumps on string features,
//! text-format model I/O, and training-set metrics. Its weights back
//! [`Segmenter::segment`](crate::segmenter::Segmenter::segment) through the
//! packed scoring table compiled in `crate::packed_model`.
//!
//! [`AdaBoost`] is also the general-purpose container for the model *file
//! format* (`feature\tweight` lines plus a bias line), independent of how
//! the weights were produced: the bundled
//! `models/{japanese,chinese,korean,english}.model` segmentation models
//! (issue #165) and the two-stage architecture's
//! collapsed stage-1 boundary classifier (`crate::trainer::TwoStageTrainer`)
//! are both trained as a 2-class Averaged Perceptron and losslessly
//! converted to this format, never touching this file's `train` method.
//!
//! A model file may start with a version line, `litsea-segmentation v<N>`
//! (issue #336). A file without one is version 1, the format every engine
//! up to 0.16.0 reads. Those engines parse no line they do not know and drop
//! feature strings they cannot parse without an error, so a model with
//! features of templates added later (the `TW*` character trigrams, version
//! 2; the `QW*` character 4-grams, version 3, issue #343) declares the
//! highest version its features need: older engines then refuse the file
//! (0.16.0 and earlier with "Invalid bias at line 1", later ones by naming
//! the version) instead of scoring it without those features. The writer
//! adds the line only when a feature needs it, so every other model stays
//! readable by older engines.

use std::collections::{BTreeMap, HashSet};
use std::fs::File;
use std::io::{BufRead, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

// Only the path-based initializers read through it, and they are compiled
// out on wasm32. (`save_model` still takes a path on every target; leaving
// that surface alone keeps this change scoped to the training pipeline.)
#[cfg(not(target_arch = "wasm32"))]
use std::io::BufReader;

// Internal maps use FxHashMap: the keys are internally generated feature
// strings (no HashDoS exposure). The packed scoring pipeline does zero
// string lookups during segment() inference; feature_index is hashed when
// loading models, adding instances, building the PackedModel, and in the
// public predict(), where FxHash is still faster than the default SipHash.
use rustc_hash::FxHashMap;

use crate::error::{LitseaError, Result};
use crate::metrics::BinaryMetrics;
use crate::packed_model::{MAX_FORMAT_VERSION, feature_format_version, is_tag_dependent_feature};

/// Name that starts the optional version line of a model file:
/// `litsea-segmentation v<N>` (see the module docs).
pub(crate) const VERSION_LINE_NAME: &str = "litsea-segmentation";

/// Parses a version line, `litsea-segmentation v<N>` with `N >= 1`.
/// Returns `None` for any other line.
fn parse_version_line(line: &str) -> Option<u32> {
    let version = line.strip_prefix(VERSION_LINE_NAME)?.strip_prefix(" v")?;
    // Digits only: `u32::from_str` would also take a leading `+`.
    if version.is_empty() || !version.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    version.parse::<u32>().ok().filter(|&v| v >= 1)
}

type Label = i8;

/// Accumulator for the feature-vocabulary pass over a features file.
///
/// The pass is shared by the path-based and in-memory entry points, which
/// differ only in where the lines come from: the former streams them from a
/// file (a real corpus's features run to hundreds of megabytes), the latter
/// walks a `&str`.
#[derive(Default)]
struct FeaturePass {
    /// Feature name to initial weight. A `BTreeMap` so the keys end up
    /// sorted, which keeps the bias bucket (the empty string) at index 0.
    map: BTreeMap<String, f64>,
    /// Total number of feature occurrences, used to reserve the instance
    /// buffer.
    buf_size: usize,
    /// Number of instances (non-blank lines).
    num_instances: usize,
}

impl FeaturePass {
    /// Records one `label\tfeature...` line.
    ///
    /// # Arguments
    /// * `line`: The line to observe; blank lines are skipped.
    fn observe(&mut self, line: &str) {
        if line.is_empty() {
            return;
        }
        // The first column is the label; the rest are features. Empty
        // tokens are skipped ("" is the reserved bias-bucket name).
        self.observe_features(line.split('\t').skip(1).filter(|h| !h.is_empty()));
    }

    /// Records the features of one instance.
    ///
    /// # Arguments
    /// * `features`: The features, none of them empty.
    fn observe_features<'a>(&mut self, features: impl Iterator<Item = &'a str>) {
        for h in features {
            if !self.map.contains_key(h) {
                self.map.insert(h.to_string(), 0.0);
            }
            self.buf_size += 1;
        }

        self.num_instances += 1;
    }
}

/// AdaBoost binary classifier used for word-boundary prediction.
///
/// Weak hypotheses are presence stumps over string features. The learner
/// stores the model as a dense weight vector with an `FxHashMap` feature
/// index and a cached bias term. Single-feature lookups are O(1) when the
/// packed scoring table (`crate::packed_model`) is compiled from the weights
/// and in the public [`predict`](Self::predict); the `segment()` hot path
/// itself scores by packed integer key and never consults the index.
///
/// This type also doubles as the on-disk *format* for models that were not
/// produced by [`train`](Self::train): the bundled segmentation models and
/// the two-stage architecture's collapsed stage-1 boundary classifier are
/// both trained as a 2-class Averaged Perceptron and losslessly converted to
/// this struct's weight vector and text format (see `crate::trainer`'s
/// module docs), so `predict`/`segment()` cannot distinguish an
/// AdaBoost-trained model from a collapsed one at inference time.
#[derive(Debug)]
pub struct AdaBoost {
    /// The threshold for stopping the training.
    threshold: f64,
    /// The maximum number of iterations for training.
    num_iterations: usize,
    /// Per-instance boosting weight (normalized to sum to 1 after each
    /// iteration).
    instance_weights: Vec<f64>,
    /// Dense per-feature weight vector, parallel to `features`.
    model: Vec<f64>,
    /// Feature names in their deterministic storage order; index 0 is
    /// always the bias bucket (the empty string).
    features: Vec<String>,
    /// Feature name -> index into `features`/`model`.
    feature_index: FxHashMap<String, usize>,
    /// Per-instance gold label (`1` or `-1`).
    labels: Vec<Label>,
    /// Flattened, sorted feature-index lists of every instance; sliced by
    /// `instances`.
    instances_buf: Vec<usize>,
    instances: Vec<(usize, usize)>, // (start, end) index in instances_buf
    /// Number of training instances added so far.
    num_instances: usize,
    /// Cached value of `-sum(model) / 2.0`, kept in sync by every
    /// weight-mutating path so `bias()` is O(1) on the inference hot path.
    cached_bias: f64,
}

impl Default for AdaBoost {
    /// Creates a learner with the default hyperparameters used across the
    /// library and CLI: `threshold = 0.01`, `num_iterations = 100`.
    fn default() -> Self {
        AdaBoost::new(0.01, 100)
    }
}

impl AdaBoost {
    /// Creates a new instance of [`AdaBoost`].
    /// This method initializes the AdaBoost parameters such as threshold
    /// and number of iterations.
    ///
    /// The bias feature (the empty-string key `""`) is registered at feature
    /// index 0 up front. `train()` and `save_model()` rely on this invariant,
    /// and it must hold on every construction path — including learners that
    /// only ever receive data through [`add_instance`](Self::add_instance).
    ///
    /// # Arguments
    /// * `threshold`: The threshold for stopping the training.
    /// * `num_iterations`: The maximum number of iterations for training.
    ///
    /// # Returns
    /// A new instance of [`AdaBoost`].
    pub fn new(threshold: f64, num_iterations: usize) -> Self {
        // The bias bucket "" always occupies feature index 0.
        let mut feature_index = FxHashMap::default();
        feature_index.insert(String::new(), 0);
        AdaBoost {
            threshold,
            num_iterations,
            instance_weights: vec![],
            model: vec![0.0],
            features: vec![String::new()],
            feature_index,
            labels: vec![],
            instances_buf: vec![],
            instances: vec![],
            num_instances: 0,
            cached_bias: 0.0,
        }
    }

    /// Returns the early-stopping threshold this learner was created with.
    #[must_use]
    pub fn threshold(&self) -> f64 {
        self.threshold
    }

    /// Returns the maximum number of boosting iterations.
    #[must_use]
    pub fn num_iterations(&self) -> usize {
        self.num_iterations
    }

    /// Builds a finished model, without training data, from its weights.
    ///
    /// # Arguments
    /// * `weights`: The weight of each feature, in any order, every feature
    ///   once. The bias is not one of them.
    /// * `bias`: The bias, which [`bias`](Self::bias) then returns as it is.
    ///
    /// # Returns
    /// The model, its features sorted by name after the bias bucket.
    pub(crate) fn from_weights(mut weights: Vec<(String, f64)>, bias: f64) -> Self {
        weights.sort_unstable_by(|a, b| a.0.cmp(&b.0));
        let mut learner = AdaBoost::default();
        learner.set_weights(weights, bias);
        learner
    }

    /// Replaces the features and weights of a learner without instances;
    /// see [`from_weights`](Self::from_weights). The weights must be sorted
    /// by the name of the feature.
    fn set_weights(&mut self, weights: Vec<(String, f64)>, bias: f64) {
        // The bias is -sum(model) / 2 with the bias bucket in the sum, so the
        // bucket is what is missing to make it so. The bias itself is kept
        // as it is: the sum of many weights would only come near it.
        let bucket = -bias * 2.0 - weights.iter().map(|&(_, w)| w).sum::<f64>();
        // The bucket must be at index 0.
        (self.features, self.model) =
            std::iter::once((String::new(), bucket)).chain(weights).unzip();
        self.feature_index =
            self.features.iter().enumerate().map(|(i, f)| (f.clone(), i)).collect();
        self.cached_bias = bias;
    }

    /// Returns the model with its `count` features of the largest absolute
    /// weight, and without training data. Equal weights are taken in the
    /// order of the feature names. The bias stays as it is.
    ///
    /// # Arguments
    /// * `count`: How many features to keep. A model with fewer keeps all.
    ///
    /// # Returns
    /// The pruned model.
    ///
    /// # Example
    /// ```
    /// use litsea::AdaBoost;
    ///
    /// let mut model = AdaBoost::default();
    /// model.load_model_from_reader("UW1:a\t0.5\nUW1:b\t-2\nUW1:c\t1\n0\n".as_bytes())?;
    /// let mut text = Vec::new();
    /// model.pruned(2).save_model_to_writer(&mut text)?;
    /// assert_eq!(String::from_utf8_lossy(&text), "UW1:b\t-2\nUW1:c\t1\n0\n");
    /// # Ok::<(), litsea::LitseaError>(())
    /// ```
    #[must_use]
    pub fn pruned(&self, count: usize) -> AdaBoost {
        let mut weights: Vec<(&str, f64)> =
            self.feature_weights().filter(|&(_, w)| w != 0.0).collect();
        weights.sort_unstable_by(|a, b| b.1.abs().total_cmp(&a.1.abs()).then_with(|| a.0.cmp(b.0)));
        weights.truncate(count);
        let weights = weights.into_iter().map(|(feature, w)| (feature.to_string(), w)).collect();
        AdaBoost::from_weights(weights, self.bias())
    }

    /// Returns the number of features with a weight other than zero, the
    /// ones [`save_model`](Self::save_model) writes. The bias is not one.
    #[must_use]
    pub fn num_features(&self) -> usize {
        self.feature_weights().filter(|&(_, w)| w != 0.0).count()
    }

    /// Returns whether a feature reads the boundaries decided before it.
    /// Without such a feature the model decides every boundary on its own,
    /// and [`Segmenter::segment`](crate::segmenter::Segmenter::segment)
    /// skips a pass (issue #183).
    #[must_use]
    pub fn is_tag_free(&self) -> bool {
        !self.feature_weights().any(|(f, w)| w != 0.0 && is_tag_dependent_feature(f))
    }

    /// Recomputes the cached bias from the current model weights. Must be
    /// called by every path that changes weight values, except for
    /// [`set_weights`](Self::set_weights), which knows the bias.
    fn recompute_bias(&mut self) {
        self.cached_bias = -self.model.iter().sum::<f64>() / 2.0;
    }

    /// Initializes the features from a file.
    /// The file should contain lines with a label followed by tab-separated
    /// features (the format produced by [`Extractor`](crate::extractor::Extractor)).
    /// Feature values embed raw corpus characters, so splitting must never
    /// happen on general Unicode whitespace (e.g. U+3000 inside a feature).
    ///
    /// # Arguments
    /// * `filename`: The path to the file containing the features.
    ///
    /// # Returns
    /// A result indicating success or failure.
    ///
    /// # Errors
    /// Returns an I/O error if the file cannot be opened or read, or
    /// [`LitseaError::InvalidData`] if the file contains no real (non-bias)
    /// feature (i.e. every line has a label but no feature columns).
    ///
    /// This method reads the file line by line, extracts features,
    /// and initializes the model with the features and their corresponding weights.
    /// It also counts the number of instances and reserves space in the vectors for efficient memory usage.
    ///
    /// # Note
    /// The features are collected in a `BTreeMap`, so they end up sorted by
    /// name; the bias feature (the empty string) sorts first and therefore
    /// keeps its reserved slot at index 0.
    /// The model is initialized with zeros for each feature.
    /// The number of instances is counted to ensure that the model can handle the data efficiently.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn initialize_features(&mut self, filename: &Path) -> Result<()> {
        let file = File::open(filename)?;
        let reader = BufReader::new(file);
        let mut state = FeaturePass::default();

        // Streamed line by line rather than slurped: a features file for a
        // real corpus can be hundreds of megabytes.
        for line in reader.lines() {
            state.observe(&line?);
        }

        self.finish_features(state)
    }

    /// Initializes the model's features from a features file's contents.
    ///
    /// The in-memory counterpart of
    /// [`initialize_features`](Self::initialize_features), for callers with
    /// no filesystem (WebAssembly) or with the features already in memory.
    ///
    /// # Arguments
    /// * `features`: The contents of a features file (`label\tfeature...`
    ///   lines).
    ///
    /// # Returns
    /// A result indicating success or failure.
    ///
    /// # Errors
    /// Returns [`LitseaError::InvalidData`] if the content contains no real
    /// (non-bias) feature.
    pub fn initialize_features_from_str(&mut self, features: &str) -> Result<()> {
        let mut state = FeaturePass::default();
        for line in features.lines() {
            state.observe(line);
        }

        self.finish_features(state)
    }

    /// Installs the vocabulary a feature pass collected.
    ///
    /// # Arguments
    /// * `pass`: The collected feature names and counts.
    ///
    /// # Returns
    /// A result indicating success or failure.
    ///
    /// # Errors
    /// Returns [`LitseaError::InvalidData`] if no real feature was seen.
    fn finish_features(&mut self, pass: FeaturePass) -> Result<()> {
        let FeaturePass {
            mut map,
            buf_size,
            num_instances,
        } = pass;
        self.num_instances = num_instances;

        // The bias term (empty string key) is always present.
        map.insert("".to_string(), 0.0);

        // A map with only the bias term means no actual features were extracted.
        if map.len() == 1 {
            return Err(LitseaError::InvalidData(
                "No features found in the training data (only bias term present)".to_string(),
            ));
        }

        self.features = map.keys().cloned().collect();
        self.model = map.values().cloned().collect();
        self.feature_index =
            self.features.iter().enumerate().map(|(i, f)| (f.clone(), i)).collect();

        self.instance_weights.reserve(self.num_instances);
        self.labels.reserve(self.num_instances);
        self.instances.reserve(self.num_instances);
        self.instances_buf.reserve(buf_size);

        self.recompute_bias();
        Ok(())
    }

    /// Initializes the instances from a file.
    /// The file should contain lines with a label followed by tab-separated
    /// features (the format produced by [`Extractor`](crate::extractor::Extractor)).
    ///
    /// Must be called after [`initialize_features`](Self::initialize_features) on the same file,
    /// because it depends on the feature index built by that method.
    ///
    /// # Arguments
    /// * `filename`: The path to the file containing the instances.
    ///
    /// # Returns
    /// A result indicating success or failure.
    ///
    /// # Errors
    /// Returns an I/O error if the file cannot be opened or read, or
    /// [`LitseaError::InvalidData`] if a line is missing its label or the
    /// label cannot be parsed as an `i8`.
    ///
    /// This method reads the file line by line, extracts the label and features,
    /// and initializes the instances with their corresponding weights.
    /// It calculates the score for each instance from the current model
    /// weights (the model itself is only read, never modified here).
    /// The instance weights are initialized based on the label and score.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn initialize_instances(&mut self, filename: &Path) -> Result<()> {
        let file = File::open(filename)?;
        let reader = BufReader::new(file);
        let bias = self.bias();

        // Streamed for the same reason as `initialize_features`.
        for line in reader.lines() {
            self.ingest_instance_line(&line?, bias)?;
        }

        Ok(())
    }

    /// Initializes the instances from a features file's contents.
    ///
    /// The in-memory counterpart of
    /// [`initialize_instances`](Self::initialize_instances). Must be called
    /// after [`initialize_features_from_str`](Self::initialize_features_from_str)
    /// on the **same** content, because it depends on the feature index that
    /// pass builds - which is also why the features arrive as a `&str`
    /// rather than a reader: the content is scanned twice.
    ///
    /// # Arguments
    /// * `features`: The contents of a features file.
    ///
    /// # Returns
    /// A result indicating success or failure.
    ///
    /// # Errors
    /// Returns [`LitseaError::InvalidData`] if a line is missing its label or
    /// the label cannot be parsed as an `i8`.
    pub fn initialize_instances_from_str(&mut self, features: &str) -> Result<()> {
        let bias = self.bias();
        for line in features.lines() {
            self.ingest_instance_line(line, bias)?;
        }

        Ok(())
    }

    /// Adds one `label\tfeature...` line to the instance set.
    ///
    /// # Arguments
    /// * `line`: The line to ingest; blank lines are skipped.
    /// * `bias`: The model's bias, read once by the caller.
    ///
    /// # Returns
    /// A result indicating success or failure.
    ///
    /// # Errors
    /// Returns [`LitseaError::InvalidData`] if the line is missing its label
    /// or the label cannot be parsed as an `i8`.
    fn ingest_instance_line(&mut self, line: &str, bias: f64) -> Result<()> {
        // Skip blank lines (consistent with initialize_features).
        if line.is_empty() {
            return Ok(());
        }
        let mut parts = line.split('\t');
        let label: Label = parts
            .next()
            .ok_or_else(|| LitseaError::InvalidData("Missing label in instance line".to_string()))?
            .parse()
            .map_err(|e| LitseaError::InvalidData(format!("Invalid label: {}", e)))?;
        // Empty tokens are skipped: "" is the bias-bucket name and must
        // never be treated as an instance feature.
        let exponent = self.ingest_instance(parts.filter(|h| !h.is_empty()), label, bias);
        self.instance_weights.push(exponent.exp());

        Ok(())
    }

    /// Adds one instance to the instance set, but for its weight, which the
    /// caller must add.
    ///
    /// # Arguments
    /// * `features`: The features; those the model does not know are skipped.
    /// * `label`: The label.
    /// * `bias`: The model's bias, read once by the caller.
    ///
    /// # Returns
    /// The natural logarithm of the weight that the present model gives the
    /// instance: the more wrong the model is, the larger.
    fn ingest_instance<'a>(
        &mut self,
        features: impl Iterator<Item = &'a str>,
        label: Label,
        bias: f64,
    ) -> f64 {
        let start = self.instances_buf.len();
        for h in features {
            if let Some(&pos) = self.feature_index.get(h) {
                self.instances_buf.push(pos);
            }
        }
        let instance = &mut self.instances_buf[start..];
        // Sort feature indices so that binary_search in train() works
        // correctly, and so that the sum below does not depend on the order
        // of the features.
        instance.sort_unstable();
        let score = instance.iter().fold(bias, |score, &pos| score + self.model[pos]);
        self.instances.push((start, self.instances_buf.len()));
        self.labels.push(label);
        -2.0 * label as f64 * score
    }

    /// Initializes the features and the instances from rows, the features
    /// of each instance with its label, and goes on from a model if there
    /// is one.
    ///
    /// The weights of that model are in place before the instances are
    /// weighed, so that training starts from the mistakes it makes.
    ///
    /// # Arguments
    /// * `base`: The model to go on from.
    /// * `rows`: Calls its argument with every row. It is called twice, first
    ///   for the names of the features, and must give the same rows.
    ///
    /// # Returns
    /// A result indicating success or failure.
    ///
    /// # Errors
    /// Returns [`LitseaError::InvalidData`] if no row has a feature.
    pub(crate) fn initialize_from_rows(
        &mut self,
        base: Option<&AdaBoost>,
        rows: impl Fn(&mut dyn FnMut(HashSet<String>, Label)),
    ) -> Result<()> {
        let mut pass = FeaturePass::default();
        rows(&mut |features, _| pass.observe_features(features.iter().map(String::as_str)));
        self.finish_features(pass)?;
        if let Some(base) = base {
            for (feature, &weight) in base.features.iter().zip(&base.model) {
                self.merge_weight(feature, weight);
            }
            self.recompute_bias();
        }

        let bias = self.bias();
        let mut exponents = Vec::with_capacity(self.num_instances);
        rows(&mut |features, label| {
            exponents.push(self.ingest_instance(features.iter().map(String::as_str), label, bias));
        });
        // Only the ratios of the weights matter. The largest is 1, since a
        // model with large scores would give infinite ones.
        let largest = exponents.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        self.instance_weights = exponents.iter().map(|e| (e - largest).exp()).collect();
        Ok(())
    }

    /// Sets the weight of a feature, and appends the feature if it is new,
    /// so that the indices of the instances stay valid. The caller must
    /// [recompute the bias](Self::recompute_bias).
    fn merge_weight(&mut self, feature: &str, weight: f64) {
        if let Some(&idx) = self.feature_index.get(feature) {
            self.model[idx] = weight;
        } else {
            let idx = self.features.len();
            self.features.push(feature.to_string());
            self.model.push(weight);
            self.feature_index.insert(feature.to_string(), idx);
        }
    }

    /// Trains the AdaBoost model.
    /// This method iteratively updates the model based on the training data.
    ///
    /// # Arguments
    /// * `running`: An `AtomicBool` flag to control the running state of the training process.
    ///   Training stops early (without error) if this is set to false.
    ///
    /// This method performs the following steps:
    /// 1. Initializes the error vector and sums of weights.
    /// 2. Iterates through the training data for a specified number of iterations.
    /// 3. For each instance, calculates the error based on the current model.
    /// 4. Finds the best hypothesis based on the error rates.
    /// 5. Updates the model with the best hypothesis and calculates the alpha value.
    /// 6. Updates the instance weights based on the predictions.
    /// 7. Normalizes the instance weights to ensure they sum to 1.
    ///
    /// Training is a no-op when no instances have been added, and stops early
    /// if the instance weight sum degenerates (non-positive or non-finite).
    pub fn train(&mut self, running: &AtomicBool) {
        // Without instances (or features) there is nothing to learn; the
        // error-rate computation below would divide by zero.
        if self.num_instances == 0 || self.features.is_empty() {
            return;
        }

        let num_features = self.features.len();
        // Reused across iterations: num_features is invariant during
        // training, so one allocation suffices.
        let mut errors = vec![0.0f64; num_features];

        for _t in 0..self.num_iterations {
            if !running.load(Ordering::SeqCst) {
                break;
            }

            errors.fill(0.0);
            let mut instance_weight_sum = 0.0;
            let mut positive_weight_sum = 0.0;

            // Calculate errors and sum of weights
            for i in 0..self.num_instances {
                let d = self.instance_weights[i];
                let label = self.labels[i];
                instance_weight_sum += d;
                if label > 0 {
                    positive_weight_sum += d;
                }
                let delta = d * label as f64;
                let (start, end) = self.instances[i];
                for &h in &self.instances_buf[start..end] {
                    errors[h] -= delta;
                }
            }

            // A degenerate weight state would turn the error rates into NaN
            // and corrupt the model; stop instead.
            if instance_weight_sum <= 0.0 || !instance_weight_sum.is_finite() {
                break;
            }

            // Find the best hypothesis.
            // Initialize h_best to 0 (the bias bucket, i.e., the empty-string feature "").
            // The initial best_error_rate corresponds to a hypothetical weak learner that
            // predicts all instances as negative (label = -1), whose error rate equals the
            // fraction of positive instances.  Any real feature (index >= 1) must beat this
            // baseline to be selected.  If none does, h_best stays 0 and the bias bucket
            // is updated, which is equivalent to adding a constant "all-negative" weak learner.
            let mut h_best = 0;
            let mut best_error_rate = positive_weight_sum / instance_weight_sum;
            for (h, _) in errors.iter().enumerate().skip(1) {
                let mut e = errors[h] + positive_weight_sum;
                e /= instance_weight_sum;
                if (0.5 - e).abs() > (0.5 - best_error_rate).abs() {
                    h_best = h;
                    best_error_rate = e;
                }
            }

            if (0.5 - best_error_rate).abs() < self.threshold {
                break;
            }

            // Calculate alpha (weight for the weak learner)
            let alpha =
                0.5 * ((1.0 - best_error_rate).max(1e-10) / best_error_rate.max(1e-10)).ln();
            let alpha_exp = alpha.exp();
            self.model[h_best] += alpha;

            // Update model
            for i in 0..self.num_instances {
                let label = self.labels[i];
                let (start, end) = self.instances[i];
                let hs = &self.instances_buf[start..end];
                let prediction = if hs.binary_search(&h_best).is_ok() { 1 } else { -1 };
                if label * prediction < 0 {
                    self.instance_weights[i] *= alpha_exp;
                } else {
                    self.instance_weights[i] /= alpha_exp;
                }
            }

            // Normalize instance weights (guard against zero sum to prevent NaN).
            let sum_w: f64 = self.instance_weights.iter().sum();
            if sum_w > 0.0 {
                for d in &mut self.instance_weights {
                    *d /= sum_w;
                }
            }
        }

        // The training loop mutates model weights directly; refresh the
        // cached bias once at the end.
        self.recompute_bias();
    }

    /// Saves the trained model to a file.
    /// The model is saved in a format where each line contains a feature and its weight,
    /// with the last line containing the bias term.
    ///
    /// # Arguments
    /// * `filename`: The path to the file where the model will be saved.
    ///
    /// # Returns
    /// A result indicating success or failure.
    ///
    /// # Errors
    /// Returns [`LitseaError::InvalidInput`] if the model has no real
    /// (non-bias) feature, or an I/O error if the file cannot be created or
    /// written to.
    ///
    /// This method writes the model to a file in a tab-separated format,
    /// where each line contains a feature and its corresponding weight,
    /// in the learner's (deterministic) feature order.
    /// The last line contains the bias term, which is calculated as the negative sum of the model weights divided by 2.
    /// The bias bucket (the empty-string feature `""`) is identified by name
    /// and folded into the bias line instead of being written as a feature.
    /// A model with a feature that needs a format version above 1 (a `TW*`
    /// character trigram or a `QW*` character 4-gram) starts with the
    /// version line `litsea-segmentation v<N>`, `N` being the highest
    /// version any feature needs (see the module docs); other models do
    /// not, and stay readable by litsea 0.16.0 and earlier.
    pub fn save_model(&self, filename: &Path) -> Result<()> {
        // Buffered output: one syscall per line would scale with model size.
        let mut file = std::io::BufWriter::new(File::create(filename)?);
        self.save_model_to_writer(&mut file)?;
        file.flush()?;
        Ok(())
    }

    /// Writes the model to an arbitrary writer in the same text format as
    /// [`save_model`](Self::save_model).
    ///
    /// This is the format-producing core of `save_model`; it exists so the
    /// model can be embedded as a section of a larger file (the two-stage
    /// model format). The writer is not flushed.
    ///
    /// # Arguments
    /// * `writer` - The writer receiving the model text.
    ///
    /// # Errors
    /// Returns [`LitseaError::InvalidInput`] if the model has no real
    /// (non-bias) feature, or an I/O error if writing fails.
    pub fn save_model_to_writer<W: Write>(&self, writer: &mut W) -> Result<()> {
        // A model without any real (non-bias) feature has nothing to save.
        if !self.features.iter().any(|f| !f.is_empty()) {
            return Err(LitseaError::InvalidInput("Cannot save an empty model".to_string()));
        }
        let version = self.required_format_version();
        if version > 1 {
            writeln!(writer, "{} v{}", VERSION_LINE_NAME, version)?;
        }
        for (h, w) in self.feature_weights().filter(|&(_, w)| w != 0.0) {
            writeln!(writer, "{}\t{}", h, w)?;
        }
        // Adding zero makes a zero of a negative one.
        writeln!(writer, "{}", self.bias() + 0.0)?;
        Ok(())
    }

    /// Loads a model from a URI.
    /// The URI can be a file path, a `file://` path, or an `http(s)://` URL
    /// (the latter requires the `remote_model` feature).
    /// The model should contain lines with a feature and its weight,
    /// with the last line containing the bias term.
    ///
    /// For local files, prefer the synchronous
    /// [`load_model_from_path`](Self::load_model_from_path).
    ///
    /// # Arguments
    /// * `uri`: The URI of the file containing the model.
    ///
    /// # Errors
    /// Returns an error if the URI is invalid, the model bytes cannot be
    /// fetched (unsupported scheme, missing file, or network failure), or
    /// the model content is malformed (see
    /// [`load_model_from_reader`](Self::load_model_from_reader)).
    pub async fn load_model(&mut self, uri: &str) -> Result<()> {
        let bytes = crate::model_io::read_model_bytes(uri).await?;
        self.load_model_from_reader(bytes.as_slice())
    }

    /// Loads a model from a local file path (synchronous).
    ///
    /// # Arguments
    /// * `path`: The path to the file containing the model.
    ///
    /// # Errors
    /// Returns an I/O error if the file cannot be opened, or a parse error
    /// if the model content is malformed (see
    /// [`load_model_from_reader`](Self::load_model_from_reader)).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load_model_from_path(&mut self, path: &Path) -> Result<()> {
        let file = File::open(path)?;
        self.load_model_from_reader(BufReader::new(file))
    }

    /// Loads a model from a buffered reader (synchronous).
    ///
    /// If the learner already holds real features or instances (e.g. training
    /// data was loaded via [`initialize_features`](Self::initialize_features)
    /// or added via [`add_instance`](Self::add_instance)), the loaded weights
    /// are merged into the existing feature index by feature name and unknown
    /// features are appended. This keeps previously built instance data valid
    /// for incremental training. Otherwise the model is loaded as-is, with
    /// features sorted by name and the bias bucket `""` kept at index 0.
    ///
    /// # Arguments
    /// * `reader`: A buffered reader containing the model data.
    ///
    /// # Errors
    /// Returns `LitseaError::InvalidData` if the content cannot be parsed or
    /// violates the model format: the file must consist of an optional
    /// version line (`litsea-segmentation v<N>`, first line only), unique
    /// tab-separated weight lines, and exactly one bias line (a single
    /// number) as its last line, and every value must be finite. An empty
    /// file, a file without a bias line (e.g. a truncated download), a file
    /// with more than one bias line, a file with a weight line after the
    /// bias line, a version line that is malformed, not the first line, or
    /// newer than this engine reads, and a feature that needs a newer format
    /// version than the file declares (such as a `TW*` feature in a file
    /// without a version line, or a `QW*` feature under a `v2` line) are
    /// rejected. The learner is not modified on error.
    ///
    /// `save_model` always writes the bias line last, and the loader
    /// requires it there: the bias-bucket weight is reconstructed from the
    /// bias value and the sum of all weights, so a weight line after the
    /// bias line would leave the bias inconsistent with the file.
    pub fn load_model_from_reader<R: BufRead>(&mut self, reader: R) -> Result<()> {
        let mut m: Vec<(String, f64)> = Vec::new();
        // Whether every feature sorts after the one before, as save_model
        // writes them; there is no duplicate then.
        let mut sorted = true;
        let mut first_weight_line = 0;
        let mut bias = None;
        let mut any_line = false;
        // A file without a version line is version 1.
        let mut declared_version = 1;

        for (line_num, line) in reader.lines().enumerate() {
            let line = line?;
            if line.is_empty() {
                return Err(LitseaError::InvalidData(format!(
                    "Empty line at line {}",
                    line_num + 1
                )));
            }
            any_line = true;
            if line.starts_with(VERSION_LINE_NAME) && !line.contains('\t') {
                if line_num != 0 {
                    return Err(LitseaError::InvalidData(format!(
                        "Version line at line {}; it must be the first line",
                        line_num + 1
                    )));
                }
                match parse_version_line(&line) {
                    Some(v) if v <= MAX_FORMAT_VERSION => declared_version = v,
                    Some(v) => {
                        return Err(LitseaError::InvalidData(format!(
                            "Unsupported segmentation model version v{} at line 1: this \
                             litsea reads up to v{}; upgrade litsea to read this model",
                            v, MAX_FORMAT_VERSION
                        )));
                    }
                    None => {
                        return Err(LitseaError::InvalidData(format!(
                            "Malformed version line at line 1: '{}' (expected '{} v<N>')",
                            line, VERSION_LINE_NAME
                        )));
                    }
                }
                continue;
            }
            // Model lines are tab-separated ("feature\tweight", written by
            // save_model); feature names may embed any non-tab character.
            let mut parts = line.split('\t');

            let h = parts.next().ok_or_else(|| {
                LitseaError::InvalidData(format!("Empty line at line {}", line_num + 1))
            })?;

            if let Some(v) = parts.next() {
                if bias.is_some() {
                    return Err(LitseaError::InvalidData(format!(
                        "Weight line after the bias line at line {}; the bias line must be the \
                         last line",
                        line_num + 1
                    )));
                }
                let value: f64 = v.parse().map_err(|e| {
                    LitseaError::InvalidData(format!(
                        "Invalid value at line {}: {}",
                        line_num + 1,
                        e
                    ))
                })?;
                if !value.is_finite() {
                    return Err(LitseaError::InvalidData(format!(
                        "Non-finite weight at line {}: {}",
                        line_num + 1,
                        v
                    )));
                }
                let needed = feature_format_version(h);
                if needed > declared_version {
                    return Err(LitseaError::InvalidData(format!(
                        "Feature '{}' at line {} needs segmentation model format v{}, but the \
                         file declares v{}; its first line must be '{} v{}'",
                        h,
                        line_num + 1,
                        needed,
                        declared_version,
                        VERSION_LINE_NAME,
                        needed
                    )));
                }
                match m.last() {
                    Some((last, _)) => sorted &= last.as_str() < h,
                    None => first_weight_line = line_num + 1,
                }
                m.push((h.to_string(), value));
            } else {
                if bias.is_some() {
                    return Err(LitseaError::InvalidData(format!(
                        "Duplicate bias line at line {}",
                        line_num + 1
                    )));
                }
                let b: f64 = h.parse().map_err(|e| {
                    LitseaError::InvalidData(format!(
                        "Invalid bias at line {}: {}",
                        line_num + 1,
                        e
                    ))
                })?;
                if !b.is_finite() {
                    return Err(LitseaError::InvalidData(format!(
                        "Non-finite bias at line {}: {}",
                        line_num + 1,
                        h
                    )));
                }
                bias = Some(b);
            }
        }

        if !any_line {
            return Err(LitseaError::InvalidData("Empty model file".to_string()));
        }
        let Some(bias) = bias else {
            return Err(LitseaError::InvalidData(
                "Model file has no bias line; the file may be truncated".to_string(),
            ));
        };

        if !sorted {
            let mut seen = HashSet::with_capacity(m.len());
            if let Some(index) = m.iter().position(|(h, _)| !seen.insert(h.as_str())) {
                // The weight lines follow one another.
                return Err(LitseaError::InvalidData(format!(
                    "Duplicate feature at line {}: '{}'",
                    first_weight_line + index,
                    m[index].0
                )));
            }
            m.sort_unstable_by(|a, b| a.0.cmp(&b.0));
        }
        // The name of the bias bucket is no feature. It sorts first.
        if m.first().is_some_and(|(h, _)| h.is_empty()) {
            m.remove(0);
        }

        // A learner is "fresh" when it holds no instances and no real
        // features (only the bias bucket registered by `new()`); in that case
        // the loaded model replaces everything. Otherwise the weights are
        // merged into the existing feature index.
        if self.num_instances == 0 && self.features.len() <= 1 {
            // Fresh load: replace everything, features sorted by name.
            self.set_weights(m, bias);
        } else {
            // Incremental load: merge weights by feature name so that indices
            // referenced by already-built instances stay valid; append
            // features that are not part of the training data.
            let bucket = -bias * 2.0 - m.iter().map(|&(_, w)| w).sum::<f64>();
            self.merge_weight("", bucket);
            for (feature, weight) in &m {
                self.merge_weight(feature, *weight);
            }
            self.recompute_bias();
        }
        Ok(())
    }

    /// Adds a new instance to the model.
    /// The instance is represented by a set of attributes and a label.
    ///
    /// # Arguments
    /// * `attributes`: A `HashSet<String>` containing the attributes of the instance.
    /// * `label`: The label of the instance, represented as an `i8`.
    pub fn add_instance(&mut self, attributes: HashSet<String>, label: i8) {
        let start = self.instances_buf.len();
        let attrs: Vec<String> = attributes.into_iter().collect();
        for attr in attrs.iter() {
            let idx = if let Some(&pos) = self.feature_index.get(attr) {
                pos
            } else {
                let pos = self.features.len();
                self.features.push(attr.clone());
                self.model.push(0.0);
                self.feature_index.insert(attr.clone(), pos);
                pos
            };
            self.instances_buf.push(idx);
        }
        let end = self.instances_buf.len();
        // Sort feature indices numerically so that binary_search in train() works correctly.
        self.instances_buf[start..end].sort_unstable();
        self.instances.push((start, end));
        self.labels.push(label);
        self.instance_weights.push(1.0);
        self.num_instances += 1;
        // New features enter with weight 0.0, so the cached bias (the model
        // weight sum) is unchanged; no recompute needed on this hot-ish path.
    }

    /// Predicts the label for a given set of attributes.
    ///
    /// # Arguments
    /// * `attributes`: A `HashSet<String>` containing the attributes to predict.
    ///
    /// # Returns
    /// The predicted label as an `i8`, where 1 indicates a positive prediction and -1 indicates a negative prediction.
    #[must_use]
    pub fn predict(&self, attributes: &HashSet<String>) -> i8 {
        let mut score = self.bias();
        for attr in attributes {
            if let Some(&idx) = self.feature_index.get(attr) {
                score += self.model[idx];
            }
        }
        if score >= 0.0 { 1 } else { -1 }
    }

    /// Returns the model weight of a single attribute (0.0 if unknown).
    ///
    /// Test-only: the production scoring path looks weights up by packed
    /// integer key (see `crate::packed_model`); this string-keyed lookup
    /// remains as the reference implementation for differential tests.
    ///
    /// # Arguments
    /// * `attr` - The attribute (feature string) to look up.
    ///
    /// # Returns
    /// The weight of the attribute, or 0.0 if the model does not contain it.
    #[cfg(test)]
    pub(crate) fn weight(&self, attr: &str) -> f64 {
        self.feature_index.get(attr).map_or(0.0, |&idx| self.model[idx])
    }

    /// Returns the model-format version this model needs: the highest
    /// [`feature_format_version`] over the features
    /// [`save_model_to_writer`](Self::save_model_to_writer) writes (named
    /// features with a non-zero weight), or 1 if none needs more.
    pub(crate) fn required_format_version(&self) -> u32 {
        self.features
            .iter()
            .zip(&self.model)
            .filter(|(h, w)| !h.is_empty() && **w != 0.0)
            .map(|(h, _)| feature_format_version(h))
            .max()
            .unwrap_or(1)
    }

    /// Iterates over `(feature name, weight)` pairs, excluding the bias
    /// bucket (the empty-string feature at index 0).
    ///
    /// Used by the segmenter to compile the packed scoring table
    /// (`crate::packed_model::PackedModel`) after a model (re)load.
    ///
    /// # Returns
    /// An iterator yielding each named feature and its current weight.
    pub(crate) fn feature_weights(&self) -> impl Iterator<Item = (&str, f64)> + '_ {
        self.features
            .iter()
            .zip(self.model.iter())
            .filter(|(feature, _)| !feature.is_empty())
            .map(|(feature, &weight)| (feature.as_str(), weight))
    }

    /// Gets the bias term of the model.
    ///
    /// For a loaded model it is the bias in the file, and during training
    /// the negative sum of the model weights divided by 2. The value is
    /// cached, so this is O(1).
    ///
    /// # Returns
    /// The bias term as a `f64`.
    #[must_use]
    pub fn bias(&self) -> f64 {
        self.cached_bias
    }

    /// Calculates and returns the performance metrics of the model on the training data.
    #[must_use]
    pub fn metrics(&self) -> BinaryMetrics {
        let bias = self.bias();
        let mut true_positives = 0; // true positives
        let mut false_positives = 0; // false positives
        let mut false_negatives = 0; // false negatives
        let mut true_negatives = 0; // true negatives

        for i in 0..self.num_instances {
            let label = self.labels[i];
            let (start, end) = self.instances[i];
            let mut score = bias;
            for &h in &self.instances_buf[start..end] {
                score += self.model[h];
            }
            if score >= 0.0 {
                if label > 0 {
                    true_positives += 1;
                } else {
                    false_positives += 1;
                }
            } else if label > 0 {
                false_negatives += 1;
            } else {
                true_negatives += 1;
            }
        }

        let accuracy =
            (true_positives + true_negatives) as f64 / self.num_instances.max(1) as f64 * 100.0;
        let precision =
            true_positives as f64 / (true_positives + false_positives).max(1) as f64 * 100.0;
        let recall =
            true_positives as f64 / (true_positives + false_negatives).max(1) as f64 * 100.0;

        BinaryMetrics {
            accuracy,
            precision,
            recall,
            num_instances: self.num_instances,
            true_positives,
            false_positives,
            false_negatives,
            true_negatives,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::collections::HashSet;
    use std::io::Write;
    use std::sync::atomic::AtomicBool;

    use tempfile::NamedTempFile;

    #[test]
    fn test_initialize_features() -> Result<()> {
        // Create a dummy features file
        let mut features_file = NamedTempFile::new()?;
        writeln!(features_file, "1\tfeat1\tfeat2")?;
        writeln!(features_file, "0\tfeat3")?;
        features_file.as_file().sync_all()?;

        let mut learner = AdaBoost::new(0.01, 10);
        learner.initialize_features(features_file.path())?;

        // Features is an ordered set that should contain ""(empty string), "feat1", "feat2", "feat3"
        assert!(learner.features.contains(&"".to_string()));
        assert!(learner.features.contains(&"feat1".to_string()));
        assert!(learner.features.contains(&"feat2".to_string()));
        assert!(learner.features.contains(&"feat3".to_string()));
        Ok(())
    }

    #[test]
    fn test_initialize_instances() -> Result<()> {
        // First, initialize features in the feature file.
        let mut features_file = NamedTempFile::new()?;
        writeln!(features_file, "1\tfeat1\tfeat2")?;
        features_file.as_file().sync_all()?;

        let mut learner = AdaBoost::new(0.01, 10);
        learner.initialize_features(features_file.path())?;

        // Create a dummy instance file
        let mut instance_file = NamedTempFile::new()?;
        // Example: "1 feat1" line. The learner resolves feat1 through the
        // feature_index hash lookup built by initialize_features.
        writeln!(instance_file, "1\tfeat1")?;
        instance_file.as_file().sync_all()?;

        learner.initialize_instances(instance_file.path())?;

        // The number of instances should be 1, and the instance_weights, labels, and instances should be updated accordingly.
        assert_eq!(learner.num_instances, 1);
        assert_eq!(learner.labels.len(), 1);
        assert_eq!(learner.instance_weights.len(), 1);
        assert_eq!(learner.instances.len(), 1);

        Ok(())
    }

    #[test]
    fn test_train_immediate_stop() -> Result<()> {
        // Initialize features using a features file.
        let mut features_file = NamedTempFile::new()?;
        writeln!(features_file, "1\tfeat1\tfeat2")?;
        features_file.as_file().sync_all()?;

        let mut learner = AdaBoost::new(0.01, 3);
        learner.initialize_features(features_file.path())?;

        // Create a dummy instance file with one instance.
        let mut instance_file = NamedTempFile::new()?;
        writeln!(instance_file, "1\tfeat1")?;
        instance_file.as_file().sync_all()?;
        learner.initialize_instances(instance_file.path())?;

        // Set running to false to immediately exit the learning loop.
        let running = AtomicBool::new(false);
        learner.train(&running);

        // If normalization of model or instance_weights is performed after learning, it should be OK.
        let weight_sum: f64 = learner.instance_weights.iter().sum();

        // weight_sum should be normalized to 1.0.
        assert!((weight_sum - 1.0).abs() < 1e-6);

        // Model weights should remain at their initial state (all zeros) since
        // training was immediately stopped before any iteration could execute.
        assert!(
            learner.model.iter().all(|w| *w == 0.0),
            "Model weights should be all zeros after immediate stop"
        );

        Ok(())
    }

    #[test]
    fn test_save_and_load_model() -> Result<()> {
        // Build a learner through the public load path so the bias bucket
        // invariant holds, then save it and reload it into a fresh learner.
        let mut learner = AdaBoost::new(0.01, 10);
        learner.load_model_from_reader("feat1\t0.5\nfeat2\t-0.3\n0.1\n".as_bytes())?;

        // Save the model to a temporary file.
        let temp_model = NamedTempFile::new()?;
        learner.save_model(temp_model.path())?;

        // Load the model with a new learner (synchronous path API).
        let mut learner2 = AdaBoost::new(0.01, 10);
        learner2.load_model_from_path(temp_model.path())?;

        // The feature set survives the round-trip and predictions match.
        assert_eq!(learner2.features, learner.features);
        let empty: HashSet<String> = HashSet::new();
        for attrs in [attrs_of("feat1"), attrs_of("feat2"), empty] {
            assert_eq!(learner.predict(&attrs), learner2.predict(&attrs));
        }

        Ok(())
    }

    #[tokio::test]
    async fn test_load_model_uri() -> Result<()> {
        let mut learner = AdaBoost::new(0.01, 10);
        learner.load_model_from_reader("feat1\t0.5\n0.0\n".as_bytes())?;

        let temp_model = NamedTempFile::new()?;
        learner.save_model(temp_model.path())?;

        // Load via the async URI API with a plain path.
        let mut learner2 = AdaBoost::new(0.01, 10);
        learner2.load_model(temp_model.path().to_str().unwrap()).await?;
        assert_eq!(learner2.features, learner.features);
        Ok(())
    }

    #[test]
    fn test_load_model_merges_into_existing_features() -> Result<()> {
        // Regression test for the incremental-training path (bug B4):
        // loading a model after training data must keep existing feature
        // indices valid by merging weights by name.
        let mut features_file = NamedTempFile::new()?;
        writeln!(features_file, "1\tfeat1\tfeat2")?;
        writeln!(features_file, "-1\tfeat3")?;
        features_file.as_file().sync_all()?;

        let mut learner = AdaBoost::new(0.01, 10);
        learner.initialize_features(features_file.path())?;
        learner.initialize_instances(features_file.path())?;

        let feat1_idx = learner.feature_index["feat1"];
        let feat3_idx = learner.feature_index["feat3"];

        // A model that knows feat1 (existing) and feat9 (new).
        let model_content = "feat1\t0.5\nfeat9\t-0.25\n0.0\n";
        learner.load_model_from_reader(model_content.as_bytes())?;

        // Existing indices are unchanged and weights are applied in place.
        assert_eq!(learner.feature_index["feat1"], feat1_idx);
        assert_eq!(learner.feature_index["feat3"], feat3_idx);
        assert!((learner.model[feat1_idx] - 0.5).abs() < 1e-9);
        // The unknown feature is appended, not substituted.
        assert!(learner.feature_index["feat9"] >= learner.features.len() - 2);
        assert_eq!(learner.features.len(), learner.model.len());
        Ok(())
    }

    #[test]
    fn test_add_instance_and_predict() {
        let mut learner = AdaBoost::new(0.01, 10);

        // Here, features and model are empty in the initial state. They are newly registered by add_instance.
        let mut attrs = HashSet::new();
        attrs.insert("A".to_string());
        learner.add_instance(attrs.clone(), 1);

        // When the same attribute is passed to predict, score returns 1 based on the initial model value (0.0) (because score>=0).
        let prediction = learner.predict(&attrs);
        assert_eq!(prediction, 1);
    }

    #[test]
    fn test_adaboost_default_params() {
        // #127: Default must match the documented library/CLI defaults.
        let learner = AdaBoost::default();
        assert!((learner.threshold - 0.01).abs() < f64::EPSILON);
        assert_eq!(learner.num_iterations, 100);
    }

    #[test]
    fn test_bias() {
        let mut learner = AdaBoost::new(0.01, 10);

        // Set model weights as an example (direct field assignment bypasses
        // the mutating APIs, so refresh the cache explicitly).
        learner.model = vec![0.2, 0.3, -0.1];
        learner.recompute_bias();

        // bias = -sum(model)/2 = -(0.2+0.3-0.1)/2 = -0.4/2 = -0.2
        assert!((learner.bias() + 0.2).abs() < 1e-6);
    }

    #[test]
    fn test_bias_cache_stays_consistent() {
        // Regression test for #103: bias() is cached; every mutating path
        // must leave it equal to -sum(model)/2.
        let expected = |l: &AdaBoost| -l.model.iter().sum::<f64>() / 2.0;

        // After add_instance + train.
        let mut learner = AdaBoost::new(0.01, 20);
        learner.add_instance(attrs_of("a"), 1);
        learner.add_instance(attrs_of("c"), -1);
        learner.train(&AtomicBool::new(true));
        assert!((learner.bias() - expected(&learner)).abs() < 1e-12);

        // After a fresh model load.
        let mut learner = AdaBoost::new(0.01, 10);
        learner
            .load_model_from_reader("feat1\t0.5\nfeat2\t-0.25\n0.1\n".as_bytes())
            .unwrap();
        assert!((learner.bias() - expected(&learner)).abs() < 1e-12);

        // After an incremental (merge) load on top of training data.
        learner.add_instance(attrs_of("feat9"), 1);
        learner.load_model_from_reader("feat9\t0.75\n0.0\n".as_bytes()).unwrap();
        assert!((learner.bias() - expected(&learner)).abs() < 1e-12);
    }

    #[test]
    fn test_metrics() {
        let mut learner = AdaBoost::new(0.01, 10);

        // Set features and model for prediction
        learner.features = vec!["A".to_string(), "B".to_string()];
        learner.model = vec![0.5, -1.0];
        learner.feature_index =
            learner.features.iter().enumerate().map(|(i, f)| (f.clone(), i)).collect();
        learner.recompute_bias();

        // Instance 1: Attribute "A" → score = 0.25 + 0.5 = 0.75 (positive example)
        let mut attrs1 = HashSet::new();
        attrs1.insert("A".to_string());
        learner.add_instance(attrs1, 1);

        // Instance 2: Attribute "B" → score = 0.25 + (-1.0) = -0.75 (negative example)
        let mut attrs2 = HashSet::new();
        attrs2.insert("B".to_string());
        learner.add_instance(attrs2, -1);

        let metrics = learner.metrics();
        assert_eq!(metrics.true_positives, 1);
        assert_eq!(metrics.true_negatives, 1);
        assert_eq!(metrics.false_positives, 0);
        assert_eq!(metrics.false_negatives, 0);
        assert_eq!(metrics.num_instances, 2);

        // Since this is a simple case, the accuracy is 100%.
        assert!((metrics.accuracy - 100.0).abs() < 1e-6);
    }

    #[test]
    fn test_metrics_zero_instances() {
        // An empty AdaBoost with no instances should return zeroed metrics
        // without division-by-zero panics.
        let learner = AdaBoost::new(0.01, 10);
        let metrics = learner.metrics();
        assert_eq!(metrics.num_instances, 0);
        assert_eq!(metrics.true_positives, 0);
        assert_eq!(metrics.false_positives, 0);
        assert_eq!(metrics.false_negatives, 0);
        assert_eq!(metrics.true_negatives, 0);
        // .max(1) guard ensures 0/1 = 0.0, not NaN.
        assert!((metrics.accuracy - 0.0).abs() < f64::EPSILON);
        assert!((metrics.precision - 0.0).abs() < f64::EPSILON);
        assert!((metrics.recall - 0.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_metrics_all_positive() {
        // All-positive instances: precision=100%, recall=100%, no false negatives.
        // Verifies the .max(1) guard handles zero denominators correctly.
        let mut learner = AdaBoost::new(0.01, 10);
        learner.features = vec!["".to_string(), "A".to_string()];
        learner.feature_index.insert("".to_string(), 0);
        learner.feature_index.insert("A".to_string(), 1);
        // model: weight for "" (bias bucket) = 0, weight for "A" = 1.0
        // bias = -(0.0 + 1.0) / 2.0 = -0.5
        // score for instance with "A": -0.5 + 1.0 = 0.5 >= 0 → positive prediction
        learner.model = vec![0.0, 1.0];
        learner.recompute_bias();

        let mut attrs = HashSet::new();
        attrs.insert("A".to_string());
        learner.add_instance(attrs.clone(), 1);
        learner.add_instance(attrs, 1);

        let metrics = learner.metrics();
        assert_eq!(metrics.num_instances, 2);
        assert_eq!(metrics.true_positives, 2);
        assert_eq!(metrics.false_positives, 0);
        assert_eq!(metrics.false_negatives, 0);
        assert_eq!(metrics.true_negatives, 0);
        assert!((metrics.accuracy - 100.0).abs() < f64::EPSILON);
        assert!((metrics.precision - 100.0).abs() < f64::EPSILON);
        assert!((metrics.recall - 100.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_load_model_from_reader_empty_input() {
        // #101: an empty model file is rejected (consistent with the
        // perceptron loader), and the learner state stays untouched.
        let mut learner = AdaBoost::new(0.01, 10);
        let result = learner.load_model_from_reader("".as_bytes());
        assert!(matches!(result, Err(LitseaError::InvalidData(_))));
        assert_eq!(learner.features, vec![String::new()]);
    }

    #[test]
    fn test_load_model_rejects_nonfinite_weight() {
        // #101: NaN/inf parse successfully as f64 but poison bias() and every
        // score comparison; they must be rejected at load time.
        for content in ["feat1\tNaN\n0.0\n", "feat1\tinf\n0.0\n"] {
            let mut learner = AdaBoost::new(0.01, 10);
            let result = learner.load_model_from_reader(content.as_bytes());
            assert!(
                matches!(result, Err(LitseaError::InvalidData(_))),
                "expected InvalidData for {:?}",
                content
            );
        }
    }

    #[test]
    fn test_load_model_rejects_nonfinite_bias() {
        let mut learner = AdaBoost::new(0.01, 10);
        let result = learner.load_model_from_reader("feat1\t0.5\n-inf\n".as_bytes());
        assert!(matches!(result, Err(LitseaError::InvalidData(_))));
    }

    #[test]
    fn test_load_model_rejects_weight_lines_after_bias() {
        // save_model always writes the bias line last. A weight line after
        // it would leave the reconstructed bias bucket inconsistent with the
        // file (the bias of the removed RWCP.model, whose bias line was
        // first, came out as -0.43 instead of -0.0332), so such a file is
        // rejected (#267) and the learner keeps its previous model.
        let mut learner = AdaBoost::new(0.01, 10);
        learner.load_model_from_reader("feat0\t0.25\n0.5\n".as_bytes()).unwrap();
        let (features, model, bias) =
            (learner.features.clone(), learner.model.clone(), learner.bias());

        for (content, line) in
            [("0.5\nfeat1\t0.5\n", "line 2"), ("feat0\t0.1\n0.5\nfeat1\t0.5\n", "line 3")]
        {
            match learner.load_model_from_reader(content.as_bytes()) {
                Err(LitseaError::InvalidData(msg)) => {
                    assert!(msg.contains("after the bias line"), "{msg}");
                    assert!(msg.contains(line), "{msg}");
                }
                other => panic!("expected InvalidData for {content:?}, got {other:?}"),
            }
            assert_eq!(learner.features, features);
            assert_eq!(learner.model, model);
            assert_eq!(learner.bias(), bias);
        }
    }

    #[test]
    fn test_the_bias_of_a_file_is_kept_as_it_is() -> Result<()> {
        // The sum of these weights is not exact, and the bias must not get
        // the rest of it (issue #504).
        for bias in ["0", "-0.3", "1.25"] {
            let text = format!("a\t0.1\nb\t0.2\nc\t-0.7\nd\t1000000.1\n{bias}\n");
            let mut learner = AdaBoost::default();
            learner.load_model_from_reader(text.as_bytes())?;
            assert_eq!(learner.bias(), bias.parse::<f64>().unwrap());
            let mut saved = Vec::new();
            learner.save_model_to_writer(&mut saved)?;
            assert_eq!(String::from_utf8(saved).unwrap(), text);
            assert_eq!(learner.pruned(2).bias(), learner.bias());
        }
        Ok(())
    }

    #[test]
    fn test_load_model_takes_features_in_any_order_but_once() -> Result<()> {
        let load = |text: &str| {
            let mut learner = AdaBoost::default();
            learner.load_model_from_reader(text.as_bytes()).map(|()| learner)
        };
        let learner = load("c\t1\na\t2\nb\t3\n0.5\n")?;
        let mut saved = Vec::new();
        learner.save_model_to_writer(&mut saved)?;
        assert_eq!(String::from_utf8(saved).unwrap(), "a\t2\nb\t3\nc\t1\n0.5\n");
        assert_eq!(learner.predict(&HashSet::from(["b".to_string()])), 1);

        for (text, line) in [
            ("a\t1\na\t2\n0\n", 2),
            ("b\t1\na\t2\nc\t3\nb\t4\n0\n", 4),
            ("litsea-segmentation v2\nb\t1\na\t2\nb\t4\n0\n", 4),
        ] {
            let error = load(text).expect_err("a duplicate").to_string();
            assert!(error.contains(&format!("Duplicate feature at line {line}: ")), "{error}");
        }
        Ok(())
    }

    #[test]
    fn test_pruned() -> Result<()> {
        let mut learner = AdaBoost::default();
        learner.load_model_from_reader("a\t1\nb\t-3\nc\t-1\nd\t0\ne\t2\n0.5\n".as_bytes())?;
        let text = |count: usize| {
            let mut text = Vec::new();
            learner.pruned(count).save_model_to_writer(&mut text).expect("save");
            String::from_utf8(text).unwrap()
        };
        // "a" and "c" weigh the same, and "a" sorts first.
        assert_eq!(text(3), "a\t1\nb\t-3\ne\t2\n0.5\n");
        assert_eq!(text(100), "a\t1\nb\t-3\nc\t-1\ne\t2\n0.5\n");
        assert_eq!(learner.num_features(), 4);
        assert_eq!(learner.pruned(3).num_features(), 3);
        Ok(())
    }

    #[test]
    fn test_load_model_rejects_double_bias() {
        let mut learner = AdaBoost::new(0.01, 10);
        let result = learner.load_model_from_reader("feat1\t0.5\n0.1\n0.2\n".as_bytes());
        assert!(matches!(result, Err(LitseaError::InvalidData(_))));
    }

    #[test]
    fn test_load_model_rejects_duplicate_feature() {
        // save_model never emits the same feature twice; a duplicate would
        // make the reconstructed bias-bucket weight inconsistent.
        let mut learner = AdaBoost::new(0.01, 10);
        let result = learner.load_model_from_reader("feat1\t0.5\nfeat1\t0.25\n0.0\n".as_bytes());
        assert!(matches!(result, Err(LitseaError::InvalidData(_))));
    }

    #[test]
    fn test_load_model_from_reader_invalid_bias() {
        let mut learner = AdaBoost::new(0.01, 10);
        // A single non-numeric token (no tab separator) should fail as an invalid bias.
        let result = learner.load_model_from_reader("not_a_number".as_bytes());
        assert!(matches!(result, Err(LitseaError::InvalidData(_))));
    }

    #[test]
    fn test_load_model_from_reader_invalid_weight() {
        let mut learner = AdaBoost::new(0.01, 10);
        // A feature line with a non-numeric weight should fail.
        let result = learner.load_model_from_reader("feat1\tnot_a_number".as_bytes());
        assert!(matches!(result, Err(LitseaError::InvalidData(_))));
    }

    #[test]
    fn test_save_model_empty() {
        let learner = AdaBoost::new(0.01, 10);
        let temp = NamedTempFile::new().unwrap();
        let result = learner.save_model(temp.path());
        assert!(matches!(result, Err(LitseaError::InvalidInput(_))));
    }

    /// Loads `text` into a fresh learner and returns what the writer emits.
    fn save_text(text: &str) -> String {
        let mut learner = AdaBoost::new(0.01, 10);
        learner.load_model_from_reader(text.as_bytes()).unwrap();
        let mut out = Vec::new();
        learner.save_model_to_writer(&mut out).unwrap();
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn test_save_writes_version_line_only_when_a_feature_needs_it() {
        // #336: a model with a TW* (character trigram) weight starts with
        // the version line, so litsea 0.16.0 and earlier refuse it; save ->
        // load -> save keeps the line and is byte-identical.
        let tw = save_text("litsea-segmentation v2\nUW1:a\t0.5\nTW1:abc\t0.25\n0.1\n");
        assert_eq!(tw.lines().next(), Some("litsea-segmentation v2"), "{tw}");
        assert_eq!(save_text(&tw), tw);

        // #343: a QW* (character 4-gram) weight needs v3, whether or not
        // the model also has TW* weights: the line names the highest
        // version any feature needs.
        let qw = save_text("litsea-segmentation v3\nUW1:a\t0.5\nQW1:abcd\t0.25\n0.1\n");
        assert_eq!(qw.lines().next(), Some("litsea-segmentation v3"), "{qw}");
        assert_eq!(save_text(&qw), qw);
        let both = save_text("litsea-segmentation v3\nTW1:abc\t0.5\nQW3:abcd\t0.25\n0.1\n");
        assert_eq!(both.lines().next(), Some("litsea-segmentation v3"), "{both}");
        assert_eq!(both.matches(VERSION_LINE_NAME).count(), 1, "{both}");

        // #333: an SY* (syllable) weight needs v4, with or without the
        // other versioned groups.
        let sy = save_text("litsea-segmentation v4\nUW1:a\t0.5\nSY3:hôm nay\t0.25\n0.1\n");
        assert_eq!(sy.lines().next(), Some("litsea-segmentation v4"), "{sy}");
        assert_eq!(save_text(&sy), sy);
        let all = save_text("litsea-segmentation v4\nQW1:abcd\t0.5\nSY1:hôm\t0.25\n0.1\n");
        assert_eq!(all.lines().next(), Some("litsea-segmentation v4"), "{all}");

        // Without a TW weight the output has no version line: a weight line
        // per feature, then the bias line, as before #336.
        let plain = save_text("UW1:a\t0.5\nWC1:aI\t-0.25\n0.1\n");
        assert!(!plain.contains(VERSION_LINE_NAME), "{plain}");
        assert_eq!(plain.lines().count(), 3, "{plain}");

        // A TW feature with a zero weight is not written, so it needs no
        // version line either.
        let zero = save_text("litsea-segmentation v2\nTW1:abc\t0\nUW1:a\t0.5\n0.1\n");
        assert!(!zero.contains(VERSION_LINE_NAME) && !zero.contains("TW1"), "{zero}");
    }

    #[test]
    fn test_load_accepts_version_lines() {
        // An explicit v1 line is accepted like no line at all.
        let mut learner = AdaBoost::new(0.01, 10);
        learner
            .load_model_from_reader("litsea-segmentation v1\nUW1:a\t0.5\n0\n".as_bytes())
            .unwrap();
        assert!(learner.feature_index.contains_key("UW1:a"));
        assert!(!learner.feature_index.contains_key(VERSION_LINE_NAME));

        // A v2 model with TW features, merged into a learner that already
        // has features, keeps both.
        learner
            .load_model_from_reader("litsea-segmentation v2\nTW1:abc\t0.25\n0\n".as_bytes())
            .unwrap();
        assert!(learner.feature_index.contains_key("UW1:a"));
        assert!(learner.feature_index.contains_key("TW1:abc"));
        assert_eq!(learner.required_format_version(), 2);

        // A v3 model with QW features merges the same way and raises the
        // version the learner's features need.
        learner
            .load_model_from_reader("litsea-segmentation v3\nQW2:abcd\t0.25\n0\n".as_bytes())
            .unwrap();
        assert!(learner.feature_index.contains_key("TW1:abc"));
        assert!(learner.feature_index.contains_key("QW2:abcd"));
        assert_eq!(learner.required_format_version(), 3);
    }

    #[test]
    fn test_load_rejects_bad_version_lines() {
        // Each case is refused with a message naming the problem, and the
        // learner keeps its previous model.
        let mut learner = AdaBoost::new(0.01, 10);
        learner.load_model_from_reader("feat0\t0.25\n0.5\n".as_bytes()).unwrap();
        let (features, model, bias) =
            (learner.features.clone(), learner.model.clone(), learner.bias());

        let future = format!("litsea-segmentation v{}\nUW1:a\t0.5\n0\n", MAX_FORMAT_VERSION + 1);
        let cases = [
            (future.as_str(), "Unsupported segmentation model version"),
            ("litsea-segmentation v0\nUW1:a\t0.5\n0\n", "Malformed version line"),
            ("litsea-segmentation v\nUW1:a\t0.5\n0\n", "Malformed version line"),
            ("litsea-segmentation v+2\nUW1:a\t0.5\n0\n", "Malformed version line"),
            ("litsea-segmentation 2\nUW1:a\t0.5\n0\n", "Malformed version line"),
            ("litsea-segmentation v2 \nUW1:a\t0.5\n0\n", "Malformed version line"),
            ("UW1:a\t0.5\nlitsea-segmentation v2\n0\n", "must be the first line"),
            // A TW feature in a file without a version line (an older
            // writer, or a tool that forgot the line).
            ("UW1:a\t0.5\nTW1:abc\t0.25\n0\n", "needs segmentation model format v2"),
            ("litsea-segmentation v1\nTW4:abc\t0.25\n0\n", "the file declares v1"),
            // A QW feature (#343) without a version line, or under a line
            // that declares only the trigrams' v2.
            ("UW1:a\t0.5\nQW1:abcd\t0.25\n0\n", "needs segmentation model format v3"),
            (
                "litsea-segmentation v2\nTW1:abc\t0.5\nQW3:abcd\t0.25\n0\n",
                "the file declares v2",
            ),
            // An SY feature (#333) without a version line, or under a line
            // that declares only the 4-grams' v3.
            ("UW1:a\t0.5\nSY1:hôm\t0.25\n0\n", "needs segmentation model format v4"),
            (
                "litsea-segmentation v3\nQW1:abcd\t0.5\nSY3:hôm nay\t0.25\n0\n",
                "the file declares v3",
            ),
        ];
        for (content, expected) in cases {
            match learner.load_model_from_reader(content.as_bytes()) {
                Err(LitseaError::InvalidData(msg)) => {
                    assert!(msg.contains(expected), "{content:?}: {msg}")
                }
                other => panic!("expected InvalidData for {content:?}, got {other:?}"),
            }
            assert_eq!(learner.features, features);
            assert_eq!(learner.model, model);
            assert_eq!(learner.bias(), bias);
        }
    }

    /// Helper: a single-attribute instance set.
    fn attrs_of(name: &str) -> HashSet<String> {
        let mut attrs = HashSet::new();
        attrs.insert(name.to_string());
        attrs
    }

    #[test]
    fn test_bias_feature_registered_at_index_zero() {
        // Regression test for #98: the bias feature "" must sit at index 0 on
        // every construction path, because train() and save_model() rely on it.

        // Path 1: a freshly constructed learner.
        let learner = AdaBoost::new(0.01, 10);
        assert_eq!(learner.features.first().map(String::as_str), Some(""));
        assert_eq!(learner.feature_index.get(""), Some(&0));

        // Path 2: after add_instance (the Segmenter::add_corpus path).
        let mut learner = AdaBoost::new(0.01, 10);
        learner.add_instance(attrs_of("A"), 1);
        assert_eq!(learner.features.first().map(String::as_str), Some(""));
        assert_eq!(learner.feature_index.get(""), Some(&0));

        // Path 3: after a fresh model load.
        let mut learner = AdaBoost::new(0.01, 10);
        learner.load_model_from_reader("feat1\t0.5\n0.0\n".as_bytes()).unwrap();
        assert_eq!(learner.features.first().map(String::as_str), Some(""));
        assert_eq!(learner.feature_index.get(""), Some(&0));
    }

    #[test]
    fn test_load_model_without_bias_line() {
        // #101 (supersedes the lenient #98 expectation): save_model always
        // writes a trailing bias line, so a file without one indicates
        // truncation (e.g. a partial download) and must be rejected instead
        // of loading silently with a wrong bias.
        let mut learner = AdaBoost::new(0.01, 10);
        let result = learner.load_model_from_reader("feat1\t0.5\nfeat2\t-0.25\n".as_bytes());
        assert!(matches!(result, Err(LitseaError::InvalidData(_))));
        // The learner state stays untouched on error.
        assert_eq!(learner.features, vec![String::new()]);
    }

    #[test]
    fn test_train_via_add_instance_learns() {
        // Regression test for #98: training through add_instance only (the
        // Segmenter::add_corpus path) must learn a separable dataset to 100%
        // training accuracy regardless of feature registration order.
        //
        // Dataset: "a" is the only discriminative feature (present <=> label
        // 1); "c" is shared noise. {a,c} and {c} are indistinguishable
        // without a weight on "a", so a learner that cannot select "a" as a
        // weak hypothesis (the index-0 bug) caps out below 100%.
        for order in [["a", "c"], ["c", "a"]] {
            let mut learner = AdaBoost::new(0.01, 100);
            // Register the features in the given order first (single-attribute
            // instances make the registration order deterministic).
            for name in order {
                let label = if name == "a" { 1 } else { -1 };
                learner.add_instance(attrs_of(name), label);
            }
            // Then the rest of the separable dataset.
            learner.add_instance(attrs_of("a"), 1);
            let mut both = HashSet::new();
            both.insert("a".to_string());
            both.insert("c".to_string());
            learner.add_instance(both.clone(), 1);
            learner.add_instance(both.clone(), 1);
            for _ in 0..3 {
                learner.add_instance(attrs_of("c"), -1);
            }

            learner.train(&AtomicBool::new(true));

            assert_eq!(learner.predict(&attrs_of("a")), 1, "order {:?}", order);
            assert_eq!(learner.predict(&both), 1, "order {:?}", order);
            assert_eq!(learner.predict(&attrs_of("c")), -1, "order {:?}", order);
            let metrics = learner.metrics();
            assert!(
                (metrics.accuracy - 100.0).abs() < 1e-9,
                "training accuracy {} for order {:?}",
                metrics.accuracy,
                order
            );
        }
    }

    #[test]
    fn test_save_load_roundtrip_add_instance_trained() -> Result<()> {
        // Regression test for #98: save_model() must not drop the feature at
        // index 0 for add_instance-trained models. The dataset is imbalanced
        // and inseparable so that no feature beats the all-negative baseline
        // and train() updates the bias bucket via the h_best default branch —
        // with the index-0 bug, that update lands on the real feature "A" and
        // is folded into the bias line on save, flipping predictions.
        let mut learner = AdaBoost::new(0.01, 1);
        learner.add_instance(attrs_of("A"), 1);
        for _ in 0..3 {
            learner.add_instance(attrs_of("A"), -1);
        }
        learner.train(&AtomicBool::new(true));

        let temp = NamedTempFile::new()?;
        learner.save_model(temp.path())?;

        let mut reloaded = AdaBoost::new(0.01, 1);
        reloaded.load_model_from_path(temp.path())?;

        let empty: HashSet<String> = HashSet::new();
        assert_eq!(learner.predict(&attrs_of("A")), reloaded.predict(&attrs_of("A")));
        assert_eq!(learner.predict(&empty), reloaded.predict(&empty));
        Ok(())
    }

    #[test]
    fn test_initialize_features_preserves_unicode_whitespace_features() -> Result<()> {
        // Regression test for #99: features embedding Unicode whitespace
        // (ideographic space U+3000, NBSP U+00A0) must survive both feature
        // file parsing passes intact.
        let mut features_file = NamedTempFile::new()?;
        writeln!(features_file, "1\tUW4:\u{3000}\tBW2:\u{a0}x")?;
        writeln!(features_file, "-1\tUW4:x")?;
        features_file.as_file().sync_all()?;

        let mut learner = AdaBoost::new(0.01, 10);
        learner.initialize_features(features_file.path())?;
        assert!(learner.feature_index.contains_key("UW4:\u{3000}"));
        assert!(learner.feature_index.contains_key("BW2:\u{a0}x"));
        assert!(learner.feature_index.contains_key("UW4:x"));

        learner.initialize_instances(features_file.path())?;
        assert_eq!(learner.instances.len(), 2);
        // The U+3000 feature is mapped into the first instance's features.
        let (start, end) = learner.instances[0];
        let idx = learner.feature_index["UW4:\u{3000}"];
        assert!(learner.instances_buf[start..end].contains(&idx));
        Ok(())
    }

    #[test]
    fn test_extract_train_roundtrip_preserves_unicode_whitespace() -> Result<()> {
        // Regression test for #99 (end-to-end): a corpus token containing an
        // ideographic space (U+3000) produces features embedding that
        // character, and the feature-file readers must preserve every one of
        // them so training matches inference.
        use crate::extractor::Extractor;

        let mut corpus_file = NamedTempFile::new()?;
        writeln!(corpus_file, "テ\u{3000}スト です")?;
        corpus_file.as_file().sync_all()?;

        let features_file = NamedTempFile::new()?;
        let extractor = Extractor::default();
        extractor.extract(corpus_file.path(), features_file.path())?;

        // The extractor emitted at least one feature embedding U+3000.
        let output = std::fs::read_to_string(features_file.path())?;
        assert!(output.contains('\u{3000}'), "expected U+3000 features in: {output:?}");

        // Every feature token in the file survives into the learner intact.
        let mut learner = AdaBoost::new(0.01, 10);
        learner.initialize_features(features_file.path())?;
        learner.initialize_instances(features_file.path())?;
        let mut checked = 0;
        for line in output.lines() {
            for feat in line.split('\t').skip(1).filter(|s| !s.is_empty()) {
                assert!(
                    learner.feature_index.contains_key(feat),
                    "feature {feat:?} was mangled during parsing"
                );
                checked += 1;
            }
        }
        assert!(checked > 0);
        Ok(())
    }

    #[test]
    fn test_model_roundtrip_preserves_unicode_whitespace_feature() -> Result<()> {
        // Regression test for #99: model files are tab-separated, so a
        // feature name embedding U+3000 must survive load -> save -> load.
        let mut learner = AdaBoost::new(0.01, 10);
        learner.load_model_from_reader("UW4:\u{3000}\t0.5\n0.0\n".as_bytes())?;
        assert!(learner.feature_index.contains_key("UW4:\u{3000}"));

        let temp = NamedTempFile::new()?;
        learner.save_model(temp.path())?;
        let mut reloaded = AdaBoost::new(0.01, 10);
        reloaded.load_model_from_path(temp.path())?;
        assert!(reloaded.feature_index.contains_key("UW4:\u{3000}"));
        let attrs = attrs_of("UW4:\u{3000}");
        assert_eq!(learner.predict(&attrs), reloaded.predict(&attrs));
        Ok(())
    }

    #[test]
    fn test_train_stops_at_convergence_threshold() {
        // Regression test for #106: training must stop via the
        // `(0.5 - best_error_rate).abs() < threshold` break, not by
        // exhausting num_iterations.
        //
        // Construction (threshold = 0.1): every instance carries the same
        // feature "f", 11 positive and 9 negative. Baseline error = 0.55 and
        // feature-f error = 0.45, both |0.5 - e| = 0.05, so h_best stays at
        // the bias bucket with best_error_rate = 0.55, and 0.05 < 0.1 fires
        // the break in round 1 BEFORE any model update. Without the break,
        // alpha = 0.5 * ln(0.45/0.55) ~ -0.10 accumulates on model[0] every
        // one of the 1000 iterations (~ -100), so the all-zero assertions
        // below fail loudly.
        let mut learner = AdaBoost::new(0.1, 1000);
        for _ in 0..11 {
            learner.add_instance(attrs_of("f"), 1);
        }
        for _ in 0..9 {
            learner.add_instance(attrs_of("f"), -1);
        }

        learner.train(&AtomicBool::new(true));

        assert!(
            learner.model.iter().all(|w| *w == 0.0),
            "model must stay untouched when the convergence break fires: {:?}",
            learner.model
        );
        assert_eq!(learner.bias(), 0.0);
    }

    #[test]
    fn test_train_empty_learner_does_not_panic() {
        // Regression test for #98: train() on a learner with no instances
        // must be a no-op instead of panicking via NaN error rates.
        let mut learner = AdaBoost::new(0.01, 10);
        learner.train(&AtomicBool::new(true));
        assert!(learner.instance_weights.is_empty());
    }
}

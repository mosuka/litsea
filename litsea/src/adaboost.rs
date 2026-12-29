//! AdaBoost, the learner behind [`train::adaboost`](crate::train::adaboost).
//!
//! The weak hypotheses are presence stumps over string features: each boosting
//! round adds weight to the one feature whose presence best tells the starts
//! of words from the other positions.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};

// FxHashMap: the keys are generated features, so there is no HashDoS exposure.
use rustc_hash::FxHashMap;

use crate::features::WriteFeatures;
use crate::metrics::BinaryMetrics;
use crate::model::boundary::BoundaryModel;

/// A boundary classifier in training, with its training instances.
#[derive(Debug)]
pub(crate) struct AdaBoost {
    /// The features. Index 0 is the bias bucket, the empty string, which no
    /// instance has.
    features: Vec<String>,
    /// The weight of each feature, parallel to `features`.
    weights: Vec<f64>,
    /// The boosting weight of each instance. They add up to 1 after a round.
    instance_weights: Vec<f64>,
    /// The label of each instance: 1 if a word starts there, or -1.
    labels: Vec<i8>,
    /// Where the features of each instance are in `instances_buf`.
    instances: Vec<(usize, usize)>,
    /// The indices of the features of every instance, sorted for each.
    instances_buf: Vec<usize>,
}

impl AdaBoost {
    /// Makes a learner with its training instances, which goes on from a model
    /// if there is one: the instances are weighed by how wrong that model is
    /// about them, so that training starts from its mistakes.
    ///
    /// # Arguments
    /// * `base` - The model to go on from.
    /// * `rows` - Calls its argument with every instance: what writes its
    ///   features, none of them empty, and whether a word starts there. It is
    ///   called twice, first for the names of the features, and must give the
    ///   same rows.
    ///
    /// # Returns
    /// The learner.
    pub(crate) fn from_rows(
        base: Option<&BoundaryModel>,
        rows: impl Fn(&mut dyn FnMut(WriteFeatures<'_>, bool)),
    ) -> Self {
        let mut names = BTreeSet::new();
        let (mut num_instances, mut num_occurrences) = (0, 0);
        rows(&mut |write, _| {
            num_instances += 1;
            write(&mut |feature| {
                num_occurrences += 1;
                if !names.contains(feature) {
                    names.insert(feature.to_string());
                }
            });
        });
        let mut features: Vec<String> = std::iter::once(String::new()).chain(names).collect();
        let mut index: FxHashMap<String, usize> =
            features.iter().enumerate().map(|(i, feature)| (feature.clone(), i)).collect();
        let mut weights = vec![0.0; features.len()];
        if let Some(base) = base {
            // The bias is -sum(weights) / 2, so the bucket is what is missing
            // to make it that of the model.
            weights[0] = -base.bias() * 2.0 - base.weights().map(|(_, w)| w).sum::<f64>();
            for (feature, weight) in base.weights() {
                let i = *index.entry(feature.to_string()).or_insert_with(|| {
                    features.push(feature.to_string());
                    weights.push(0.0);
                    features.len() - 1
                });
                weights[i] = weight;
            }
        }

        let mut learner = AdaBoost {
            features,
            weights,
            instance_weights: Vec::new(),
            labels: Vec::with_capacity(num_instances),
            instances: Vec::with_capacity(num_instances),
            instances_buf: Vec::with_capacity(num_occurrences),
        };
        let bias = learner.bias();
        // The logarithm of the weight of each instance.
        let mut exponents = Vec::with_capacity(num_instances);
        rows(&mut |write, starts| {
            let label = if starts { 1 } else { -1 };
            let start = learner.instances_buf.len();
            write(&mut |feature| learner.instances_buf.push(index[feature]));
            let instance = &mut learner.instances_buf[start..];
            // For the binary search in `train`, and so that the sum does not
            // depend on the order of the features.
            instance.sort_unstable();
            let score = instance.iter().fold(bias, |score, &i| score + learner.weights[i]);
            exponents.push(-2.0 * f64::from(label) * score);
            learner.instances.push((start, learner.instances_buf.len()));
            learner.labels.push(label);
        });
        // Only the ratios of the weights matter. The largest is 1, since a
        // model with large scores would give infinite ones.
        let largest = exponents.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        learner.instance_weights = exponents.iter().map(|e| (e - largest).exp()).collect();
        learner
    }

    /// Returns the bias: the negative half of the sum of the weights, since
    /// a stump votes against the start of a word when its feature is missing.
    fn bias(&self) -> f64 {
        -self.weights.iter().sum::<f64>() / 2.0
    }

    /// Returns the model of the present weights.
    pub(crate) fn model(&self) -> BoundaryModel {
        let weights = self.features.iter().cloned().zip(self.weights.iter().copied());
        BoundaryModel::new(weights.skip(1).collect(), self.bias())
    }

    /// Adds boosting rounds.
    ///
    /// # Arguments
    /// * `iterations` - The largest number of rounds.
    /// * `threshold` - Training stops when no feature is better than chance by
    ///   this much.
    /// * `running` - Training stops soon after this becomes `false`.
    pub(crate) fn train(&mut self, iterations: usize, threshold: f64, running: &AtomicBool) {
        // Reused across the rounds.
        let mut errors = vec![0.0f64; self.features.len()];

        for _ in 0..iterations {
            if !running.load(Ordering::SeqCst) {
                break;
            }

            errors.fill(0.0);
            let mut instance_weight_sum = 0.0;
            let mut positive_weight_sum = 0.0;

            // Calculate errors and sum of weights
            for ((&d, &label), &(start, end)) in
                self.instance_weights.iter().zip(&self.labels).zip(&self.instances)
            {
                instance_weight_sum += d;
                if label > 0 {
                    positive_weight_sum += d;
                }
                let delta = d * f64::from(label);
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
            for (h, error) in errors.iter().enumerate().skip(1) {
                let e = (error + positive_weight_sum) / instance_weight_sum;
                if (0.5 - e).abs() > (0.5 - best_error_rate).abs() {
                    h_best = h;
                    best_error_rate = e;
                }
            }

            if (0.5 - best_error_rate).abs() < threshold {
                break;
            }

            // Calculate alpha (weight for the weak learner)
            let alpha =
                0.5 * ((1.0 - best_error_rate).max(1e-10) / best_error_rate.max(1e-10)).ln();
            let alpha_exp = alpha.exp();
            self.weights[h_best] += alpha;

            // Update the instance weights
            for ((d, &label), &(start, end)) in
                self.instance_weights.iter_mut().zip(&self.labels).zip(&self.instances)
            {
                let hs = &self.instances_buf[start..end];
                let prediction = if hs.binary_search(&h_best).is_ok() { 1 } else { -1 };
                if label * prediction < 0 {
                    *d *= alpha_exp;
                } else {
                    *d /= alpha_exp;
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
    }

    /// Returns the metrics of the present weights on the training instances.
    pub(crate) fn metrics(&self) -> BinaryMetrics {
        let bias = self.bias();
        let (mut true_positives, mut false_positives) = (0, 0);
        let (mut false_negatives, mut true_negatives) = (0, 0);
        for (&label, &(start, end)) in self.labels.iter().zip(&self.instances) {
            let instance = &self.instances_buf[start..end];
            let score = instance.iter().fold(bias, |score, &h| score + self.weights[h]);
            *match (score >= 0.0, label > 0) {
                (true, true) => &mut true_positives,
                (true, false) => &mut false_positives,
                (false, true) => &mut false_negatives,
                (false, false) => &mut true_negatives,
            } += 1;
        }

        let num_instances = self.instances.len();
        let percentage = |part: usize, whole: usize| part as f64 / whole.max(1) as f64 * 100.0;
        BinaryMetrics {
            accuracy: percentage(true_positives + true_negatives, num_instances),
            precision: percentage(true_positives, true_positives + false_positives),
            recall: percentage(true_positives, true_positives + false_negatives),
            num_instances,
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

    /// Makes a learner of instances: the features of each, separated by
    /// spaces, and whether a word starts there.
    fn learner(base: Option<&BoundaryModel>, rows: &[(&str, bool)]) -> AdaBoost {
        AdaBoost::from_rows(base, |sink| {
            for (features, starts) in rows {
                sink(&|push| features.split_whitespace().for_each(push), *starts);
            }
        })
    }

    fn train(learner: &mut AdaBoost, iterations: usize, threshold: f64) {
        learner.train(iterations, threshold, &AtomicBool::new(true));
    }

    #[test]
    fn test_train_learns_a_separable_corpus() {
        // Only "a" tells the instances apart; every other one has "c" too.
        // The features come in either order.
        for (yes, no) in [("a", "c"), ("c", "a")] {
            let both = "a c";
            let mut learner = learner(
                None,
                &[(yes, true), (no, false), (both, true), (both, true), (no, false), (no, false)],
            );
            // With both features the label of "a c" is that of `yes`.
            train(&mut learner, 100, 0.01);
            let metrics = learner.metrics();
            assert_eq!(metrics.accuracy, 100.0, "{yes}: {:?}", learner.model());
            assert_eq!((metrics.true_positives, metrics.true_negatives), (3, 3));
        }
    }

    #[test]
    fn test_the_bias_bucket_takes_the_rounds_that_no_feature_wins() {
        // Every instance has the one feature, so it is worth no more than the
        // vote against every position, which comes first.
        let mut learner = learner(None, &[("a", true), ("a", false), ("a", false), ("a", false)]);
        train(&mut learner, 1, 0.01);
        assert_eq!(learner.model().num_features(), 0);
        assert!(learner.model().bias() < 0.0);
        // A round of weight w moves the bias by half of it.
        assert_eq!(learner.model().bias(), -learner.weights[0] / 2.0);
        assert_eq!(learner.metrics().true_negatives, 3);
    }

    #[test]
    fn test_train_stops() {
        let rows = [("a", true), ("c", false), ("a c", true)];
        // At once.
        let mut stopped = learner(None, &rows);
        stopped.train(100, 0.01, &AtomicBool::new(false));
        assert_eq!(stopped.model(), BoundaryModel::new(Vec::new(), 0.0));
        // When no feature is better than chance by the threshold: 11 of the 20
        // instances start a word.
        let rows: Vec<(&str, bool)> = (0..20).map(|i| ("a", i < 11)).collect();
        for (threshold, trained) in [(0.1, false), (0.04, true)] {
            let mut learner = learner(None, &rows);
            train(&mut learner, 1000, threshold);
            assert_eq!(learner.weights.iter().any(|&w| w != 0.0), trained, "{threshold}");
        }
        // Without instances.
        train(&mut learner(None, &[]), 10, 0.01);
    }

    #[test]
    fn test_a_base_gives_its_scores() {
        let base = BoundaryModel::from_text("a\t0.5\nz\t-0.25\n0.1\n");
        let rows = [("a c", true), ("c", false), ("c", true)];
        let learner = learner(Some(&base), &rows);
        // The model as it was, with a feature that no instance has.
        let model = learner.model();
        assert_eq!(model.weights().collect::<Vec<_>>(), [("a", 0.5), ("z", -0.25)]);
        assert!((model.bias() - 0.1).abs() < 1e-12, "{}", model.bias());
        // The scores are 0.6, 0.1 and 0.1, and the instance that the model
        // gets wrong weighs most.
        let expected = [(-2.0f64 * 0.6 - 0.2).exp(), 1.0, (-2.0f64 * 0.1 - 0.2).exp()];
        for (found, expected) in learner.instance_weights.iter().zip(expected) {
            assert!((found - expected).abs() < 1e-12, "{found} and {expected}");
        }
    }

    #[test]
    fn test_metrics() {
        let base = BoundaryModel::from_text("a\t1\n-0.5\n");
        let rows = [("a", true), ("a", true), ("a", false), ("b", true), ("b", false)];
        let metrics = learner(Some(&base), &rows).metrics();
        assert_eq!(metrics.num_instances, 5);
        assert_eq!((metrics.true_positives, metrics.false_positives), (2, 1));
        assert_eq!((metrics.false_negatives, metrics.true_negatives), (1, 1));
        assert!((metrics.accuracy - 60.0).abs() < 1e-9);
        assert!((metrics.precision - 200.0 / 3.0).abs() < 1e-9);
        assert!((metrics.recall - 200.0 / 3.0).abs() < 1e-9);

        // Without instances nothing is divided by zero.
        let metrics = learner(None, &[]).metrics();
        assert_eq!(metrics.num_instances, 0);
        assert_eq!((metrics.accuracy, metrics.precision, metrics.recall), (0.0, 0.0, 0.0));
    }
}

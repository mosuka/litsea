//! The averaged perceptron, the learner behind
//! [`train::segmentation`](crate::train::segmentation) and both parts of
//! [`train::pos`](crate::train::pos).
//!
//! For the words, the classes are `B` (a word starts here) and `O`; see
//! [`train`](crate::train) for how the two become one weight per feature. For
//! the tags, the classes are the UPOS tags.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};

// FxHashMap: the keys are generated features, so there is no HashDoS exposure.
use rustc_hash::FxHashMap;

use crate::metrics::MulticlassMetrics;

/// Per-feature training state, one entry per class: live weights (`w`),
/// averaging accumulators (`acc`), and the step at which each weight was
/// last updated (`ts`).
///
/// Keeping the three vectors in one slot means a weight update needs a
/// single hashed lookup instead of one per map (issue #104).
#[derive(Debug, Clone)]
struct FeatureSlot {
    w: Vec<f64>,
    acc: Vec<f64>,
    ts: Vec<usize>,
}

impl FeatureSlot {
    /// Creates a slot with zeroed weights for `n` classes.
    fn new(n: usize) -> Self {
        FeatureSlot {
            w: vec![0.0; n],
            acc: vec![0.0; n],
            ts: vec![0; n],
        }
    }

    /// Adds the live weight of a class to its accumulator for every step
    /// since the weight was last updated.
    fn catch_up(&mut self, class_idx: usize, step: usize) {
        let elapsed = step - self.ts[class_idx];
        if elapsed > 0 {
            self.acc[class_idx] += self.w[class_idx] * elapsed as f64;
        }
        self.ts[class_idx] = step;
    }
}

/// A multiclass classifier over sparse binary features in training, with its
/// training instances. The weights of the finished classifier are averages
/// over the training, which overfits less than the last ones would.
///
/// Weights are stored in a feature -> per-class vector layout, so one hashed
/// lookup yields the weights of every class at once.
#[derive(Debug)]
pub(crate) struct AveragedPerceptron {
    /// Per-feature training state: slots\[feature\] holds the live weights,
    /// averaging accumulators, and update timestamps for every class.
    slots: FxHashMap<String, FeatureSlot>,
    /// Current step count (total across all instances)
    step: usize,
    /// Known classes (always kept sorted)
    classes: Vec<String>,
    /// Training instances: (feature set, gold label)
    instances: Vec<(Vec<String>, String)>,
}

impl AveragedPerceptron {
    /// Creates a perceptron with no classes, weights, or training instances.
    pub(crate) fn new() -> Self {
        AveragedPerceptron {
            slots: FxHashMap::default(),
            step: 0,
            classes: Vec::new(),
            instances: Vec::new(),
        }
    }

    /// Registers a class and returns its index.
    /// New classes are inserted in sorted order, and a matching column is
    /// inserted into every existing feature slot.
    fn ensure_class(&mut self, label: &str) -> usize {
        match self.classes.binary_search_by(|c| c.as_str().cmp(label)) {
            Ok(i) => i,
            Err(i) => {
                self.classes.insert(i, label.to_string());
                for slot in self.slots.values_mut() {
                    slot.w.insert(i, 0.0);
                    slot.acc.insert(i, 0.0);
                    slot.ts.insert(i, 0);
                }
                i
            }
        }
    }

    /// Adds a training instance.
    ///
    /// The features are stored sorted: the updates depend on their order, and
    /// training is to be a function of its input alone.
    ///
    /// # Arguments
    /// * `features` - The features, in any order. One that is there twice
    ///   counts once.
    /// * `label` - The gold label.
    pub(crate) fn add_row(&mut self, mut features: Vec<String>, label: String) {
        self.ensure_class(&label);
        features.sort_unstable();
        features.dedup();
        self.instances.push((features, label));
    }

    /// Returns the index of the highest-scoring class for the features,
    /// reusing `scores` as a scratch buffer (cleared and resized here) to
    /// avoid one heap allocation per prediction.
    /// Returns None if no classes are registered.
    fn predict_idx_into(&self, features: &[String], scores: &mut Vec<f64>) -> Option<usize> {
        if self.classes.is_empty() {
            return None;
        }
        scores.clear();
        scores.resize(self.classes.len(), 0.0);
        for feat in features {
            if let Some(slot) = self.slots.get(feat) {
                for (s, w) in scores.iter_mut().zip(slot.w.iter()) {
                    *s += *w;
                }
            }
        }
        let mut best = 0;
        let mut best_score = f64::NEG_INFINITY;
        for (i, s) in scores.iter().enumerate() {
            if *s > best_score {
                best_score = *s;
                best = i;
            }
        }
        Some(best)
    }

    /// Returns every feature with its weights, one per class, in the order of
    /// [`class_names`](Self::class_names).
    pub(crate) fn feature_class_weights(&self) -> impl Iterator<Item = (&str, &[f64])> + '_ {
        self.slots.iter().map(|(feat, slot)| (feat.as_str(), slot.w.as_slice()))
    }

    /// Returns the names of the classes, sorted. Of the classes with the
    /// highest score, the first wins.
    pub(crate) fn class_names(&self) -> &[String] {
        &self.classes
    }

    /// Updates the weight of a single (feature, class) pair.
    /// Catches the accumulated weight up to the current step before adding
    /// `delta`. One hashed lookup, and no allocation when the feature is
    /// already known (get-then-insert instead of the owned-key entry API).
    fn update_single(&mut self, feat: &str, class_idx: usize, delta: f64) {
        let slot = match self.slots.get_mut(feat) {
            Some(slot) => slot,
            None => {
                let n = self.classes.len();
                self.slots.entry(feat.to_string()).or_insert_with(|| FeatureSlot::new(n))
            }
        };
        slot.catch_up(class_idx, self.step);
        slot.w[class_idx] += delta;
    }

    /// Updates the weights for one instance.
    ///
    /// When the prediction differs from the gold label:
    /// - the gold class weights are incremented by 1
    /// - the predicted class weights are decremented by 1
    fn update(&mut self, truth_idx: usize, guess_idx: usize, features: &[String]) {
        for feat in features {
            self.update_single(feat, truth_idx, 1.0);
            self.update_single(feat, guess_idx, -1.0);
        }
    }

    /// Writes the averaged weights into the final model.
    ///
    /// A single pass over the slots: each (feature, class) accumulator is
    /// caught up to the current step and the live weight is replaced by the
    /// average. Pairs are independent, so map iteration order cannot affect
    /// the result (same math as the previous per-key update_single loop,
    /// without cloning every key and re-looking each one up).
    fn average_weights(&mut self) {
        let step = self.step;
        for slot in self.slots.values_mut() {
            for class_idx in 0..slot.w.len() {
                slot.catch_up(class_idx, step);
                slot.w[class_idx] = slot.acc[class_idx] / step.max(1) as f64;
            }
        }
    }

    /// Returns the model that training would give if it ended now, without
    /// the training instances. Training can go on afterwards.
    ///
    /// # Returns
    /// The classes with their averaged weights.
    pub(crate) fn averaged(&self) -> AveragedPerceptron {
        let mut averaged = AveragedPerceptron {
            slots: self.slots.clone(),
            step: self.step,
            classes: self.classes.clone(),
            instances: Vec::new(),
        };
        averaged.average_weights();
        averaged
    }

    /// Whether the training has been through an instance. A model without
    /// weights can have been: one of a single class makes no mistake.
    pub(crate) fn has_trained(&self) -> bool {
        self.step > 0
    }

    /// Ends the training: averages the weights, measures the model on the
    /// training instances and drops them.
    ///
    /// # Returns
    /// The metrics of the finished model on the training instances.
    pub(crate) fn finish(&mut self) -> MulticlassMetrics {
        self.average_weights();
        let metrics = self.metrics();
        self.instances = Vec::new();
        metrics
    }

    /// Goes through the training instances once. The weights are the live
    /// ones afterwards; see [`averaged`](Self::averaged) and
    /// [`finish`](Self::finish) for the model.
    ///
    /// # Arguments
    /// * `running` - A flag for interrupting the epoch.
    pub(crate) fn train_epoch(&mut self, running: &AtomicBool) {
        // Temporarily move the instances out to avoid double borrows during
        // training (previously every instance was cloned).
        let instances = std::mem::take(&mut self.instances);
        // Scratch buffer reused across every prediction in the epoch.
        let mut scores: Vec<f64> = Vec::new();

        for (features, truth) in &instances {
            if !running.load(Ordering::SeqCst) {
                break;
            }

            // Invariant: add_row registers a class for every instance,
            // so classes cannot be empty here; degrade gracefully instead of
            // panicking if the invariant is ever broken.
            let Some(guess_idx) = self.predict_idx_into(features, &mut scores) else {
                break;
            };
            // Invariant: add_row registered the gold class.
            let Ok(truth_idx) = self.classes.binary_search_by(|c| c.as_str().cmp(truth)) else {
                continue;
            };
            if guess_idx != truth_idx {
                self.update(truth_idx, guess_idx, features);
            }
            self.step += 1;
        }

        self.instances = instances;
    }

    /// Computes evaluation metrics on the training data.
    ///
    /// # Returns
    /// The [`MulticlassMetrics`] (accuracy plus macro-averaged precision and
    /// recall) of the present weights on the training instances.
    fn metrics(&self) -> MulticlassMetrics {
        let mut correct_per_class: HashMap<String, usize> = HashMap::new();
        let mut predicted_per_class: HashMap<String, usize> = HashMap::new();
        let mut gold_per_class: HashMap<String, usize> = HashMap::new();
        let mut total_correct = 0usize;
        let mut scores: Vec<f64> = Vec::new();

        for (features, truth) in &self.instances {
            let guess = match self.predict_idx_into(features, &mut scores) {
                Some(i) => self.classes[i].as_str(),
                None => "",
            };

            *gold_per_class.entry(truth.clone()).or_insert(0) += 1;
            *predicted_per_class.entry(guess.to_string()).or_insert(0) += 1;

            if guess == truth {
                total_correct += 1;
                *correct_per_class.entry(truth.clone()).or_insert(0) += 1;
            }
        }

        let num_instances = self.instances.len();
        let accuracy = total_correct as f64 / num_instances.max(1) as f64 * 100.0;

        // Macro-averaged precision and recall
        let mut sum_precision = 0.0;
        let mut sum_recall = 0.0;
        let num_classes = self.classes.len().max(1);

        for class in &self.classes {
            let correct = correct_per_class.get(class).copied().unwrap_or(0) as f64;
            let predicted = predicted_per_class.get(class).copied().unwrap_or(0) as f64;
            let gold = gold_per_class.get(class).copied().unwrap_or(0) as f64;

            if predicted > 0.0 {
                sum_precision += correct / predicted;
            }
            if gold > 0.0 {
                sum_recall += correct / gold;
            }
        }

        MulticlassMetrics {
            accuracy,
            macro_precision: sum_precision / num_classes as f64 * 100.0,
            macro_recall: sum_recall / num_classes as f64 * 100.0,
            num_instances,
            correct_per_class,
            predicted_per_class,
            gold_per_class,
        }
    }
}

#[cfg(test)]
impl AveragedPerceptron {
    /// Returns the label of the features, separated by spaces.
    pub(crate) fn predict(&self, features: &str) -> &str {
        let features: Vec<String> = features.split_whitespace().map(str::to_string).collect();
        self.predict_idx_into(&features, &mut Vec::new())
            .map_or("", |i| &self.classes[i])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Makes a perceptron of instances: the features of each, separated by
    /// spaces, and its label.
    fn perceptron(rows: &[(&str, &str)]) -> AveragedPerceptron {
        let mut perceptron = AveragedPerceptron::new();
        for (features, label) in rows {
            let features = features.split_whitespace().map(str::to_string).collect();
            perceptron.add_row(features, (*label).to_string());
        }
        perceptron
    }

    fn train(perceptron: &mut AveragedPerceptron, epochs: usize) {
        for _ in 0..epochs {
            perceptron.train_epoch(&AtomicBool::new(true));
        }
    }

    #[test]
    fn test_add_row() {
        // The classes and the features stay sorted, and nothing is there
        // twice.
        let p = perceptron(&[("f2 f1 f2", "C"), ("f1", "A"), ("", "B"), ("f3", "A")]);
        assert_eq!(p.classes, ["A", "B", "C"]);
        assert_eq!(p.instances[0], (vec!["f1".to_string(), "f2".to_string()], "C".to_string()));
        assert_eq!(p.instances.len(), 4);
        assert!(!p.has_trained());
    }

    #[test]
    fn test_train() {
        let rows = [("a shared", "A"), ("b shared", "B"), ("c shared", "C")];
        let mut p = perceptron(&rows);
        train(&mut p, 10);
        assert!(p.has_trained());
        let metrics = p.finish();
        assert_eq!((metrics.accuracy, metrics.num_instances), (100.0, 3));
        for (features, label) in rows {
            assert_eq!(p.predict(features), label);
        }
        // Of equal scores the first class wins.
        assert_eq!(p.predict("unseen"), "A");
    }

    #[test]
    fn test_the_weights_are_averages() {
        // The first instance is taken for "A", the first class, which is
        // right; the second one for "A" too, which is wrong, so from there on
        // "f" speaks for "B". Then the first one is wrong, and so on.
        let mut p = perceptron(&[("f", "A"), ("f", "B")]);
        train(&mut p, 2);
        // Live weights of A after each step: 0, -1, 0, -1.
        assert_eq!(p.averaged().slots["f"].w, [-0.5, 0.5]);
        // The training goes on from the live weights.
        assert_eq!(p.slots["f"].w, [-1.0, 1.0]);
        p.finish();
        assert_eq!(p.slots["f"].w, [-0.5, 0.5]);
        assert!(p.instances.is_empty());
    }

    #[test]
    fn test_a_class_that_comes_later_has_no_weight() {
        let mut p = perceptron(&[("f", "B"), ("g", "C")]);
        train(&mut p, 1);
        assert_eq!(p.slots["g"].w, [-1.0, 1.0]);
        p.add_row(Vec::new(), "A".to_string());
        let slot = &p.slots["g"];
        assert_eq!(slot.w, [0.0, -1.0, 1.0]);
        assert_eq!((slot.acc.len(), slot.ts.len()), (3, 3));
    }

    #[test]
    fn test_train_immediate_stop() {
        let mut p = perceptron(&[("f1", "A")]);
        p.train_epoch(&AtomicBool::new(false));
        assert!(!p.has_trained());
        assert_eq!(p.instances.len(), 1);
    }

    #[test]
    fn test_metrics() {
        // Nothing is learned yet, so every instance is taken for "A".
        let metrics = perceptron(&[("f", "A"), ("f", "A"), ("g", "B")]).metrics();
        assert_eq!(metrics.num_instances, 3);
        assert!((metrics.accuracy - 200.0 / 3.0).abs() < 1e-9);
        assert!((metrics.macro_precision - 100.0 / 3.0).abs() < 1e-9);
        assert!((metrics.macro_recall - 50.0).abs() < 1e-9);
        assert_eq!(metrics.gold_per_class["B"], 1);
        assert_eq!(metrics.predicted_per_class.get("B"), None);
        assert_eq!(metrics.correct_per_class["A"], 2);

        let metrics = AveragedPerceptron::new().metrics();
        assert_eq!((metrics.num_instances, metrics.accuracy), (0, 0.0));
    }
}

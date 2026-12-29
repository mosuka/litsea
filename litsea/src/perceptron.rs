//! The averaged perceptron, the learner behind
//! [`train::segmentation`](crate::train::segmentation) and both parts of
//! [`train::pos`](crate::train::pos).
//!
//! For the words, the classes are `B` (a word starts here) and `O`; see
//! [`train`](crate::train) for how the two become one weight per feature. For
//! the tags, the classes are the UPOS tags.
//!
//! [`Instances`] collects what to learn from, [`AveragedPerceptron`] learns
//! it, and [`Averages`] are the weights that the training gives.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};

// FxHashMap: the keys are generated features, so there is no HashDoS exposure.
use rustc_hash::FxHashMap;

use crate::metrics::MulticlassMetrics;

/// The training instances of a perceptron: the features of each, and the
/// class that is right for it.
///
/// A corpus has the same features over and over: that of the largest bundled
/// model has 576 million, of which 430,000 are distinct. So the text of a
/// feature is kept once, and an instance has its number (issue #528).
#[derive(Debug, Default)]
pub(crate) struct Instances {
    /// The number of each feature: how many others came before it.
    numbers: FxHashMap<String, u32>,
    /// The names of the classes, sorted.
    classes: Vec<String>,
    /// The features of all instances, one instance after the other.
    features: Vec<u32>,
    /// The class of each instance, an index of `classes`, and where its
    /// features end in `features`.
    instances: Vec<(usize, usize)>,
}

impl Instances {
    /// Returns the index of a class, which is inserted in sorted order if it
    /// is a new one.
    fn class_index(&mut self, name: &str) -> usize {
        match self.classes.binary_search_by(|class| class.as_str().cmp(name)) {
            Ok(index) => index,
            Err(index) => {
                self.classes.insert(index, name.to_string());
                for (class, _) in &mut self.instances {
                    *class += usize::from(*class >= index);
                }
                index
            }
        }
    }

    /// Adds an instance.
    ///
    /// # Arguments
    /// * `class` - The name of the class that is right for it.
    /// * `write` - Calls its argument with every feature, with none of them
    ///   twice.
    ///
    /// # Panics
    /// Panics if there are more than 2^32 distinct features, which would take
    /// more than 100 GB of memory by themselves.
    pub(crate) fn add(&mut self, class: &str, write: impl FnOnce(&mut dyn FnMut(&str))) {
        let class = self.class_index(class);
        let (numbers, features) = (&mut self.numbers, &mut self.features);
        write(&mut |feature| {
            // Not the entry API, which needs an owned key for the features
            // that are known already.
            let number = numbers.get(feature).copied().unwrap_or_else(|| {
                let number = u32::try_from(numbers.len()).expect("at most 2^32 features");
                numbers.insert(feature.to_string(), number);
                number
            });
            features.push(number);
        });
        self.instances.push((class, features.len()));
    }

    /// Returns the class and the features of every instance.
    fn iter(&self) -> impl Iterator<Item = (usize, &[u32])> {
        let mut start = 0;
        self.instances.iter().map(move |&(class, end)| {
            let features = &self.features[start..end];
            start = end;
            (class, features)
        })
    }
}

/// Returns where the weights of a feature are: one per class.
fn weights_of(feature: u32, num_classes: usize) -> std::ops::Range<usize> {
    let start = feature as usize * num_classes;
    start..start + num_classes
}

/// Returns the index of the class with the highest score for the features, the
/// first one of equal scores.
///
/// # Arguments
/// * `weights` - The weights of all features; see [`weights_of`].
/// * `features` - The features.
/// * `scores` - One for each class. They are overwritten.
fn best_class(weights: &[f64], features: &[u32], scores: &mut [f64]) -> usize {
    scores.fill(0.0);
    for &feature in features {
        let weights = &weights[weights_of(feature, scores.len())];
        for (score, weight) in scores.iter_mut().zip(weights) {
            *score += weight;
        }
    }
    let mut best = 0;
    for (class, &score) in scores.iter().enumerate() {
        if score > scores[best] {
            best = class;
        }
    }
    best
}

/// A multiclass classifier over sparse binary features in training, with its
/// training instances. The weights of the finished classifier are averages
/// over the training, which overfits less than the last ones would.
#[derive(Debug)]
pub(crate) struct AveragedPerceptron {
    instances: Instances,
    /// The present weights; see [`weights_of`].
    weights: Vec<f64>,
    /// For each weight, the sum of what it was after every step up to its
    /// last update.
    sums: Vec<f64>,
    /// For each weight, the step of its last update.
    updated: Vec<usize>,
    /// How many instances the training has been through, those of all epochs
    /// together.
    step: usize,
}

impl AveragedPerceptron {
    /// Creates a perceptron that has not learned anything yet.
    pub(crate) fn new(instances: Instances) -> Self {
        let num_weights = instances.numbers.len() * instances.classes.len();
        AveragedPerceptron {
            instances,
            weights: vec![0.0; num_weights],
            sums: vec![0.0; num_weights],
            updated: vec![0; num_weights],
            step: 0,
        }
    }

    /// Goes through the training instances once.
    ///
    /// When an instance is taken for another class than its own, the weights
    /// of its features go up by 1 for its class and down by 1 for the other.
    ///
    /// # Arguments
    /// * `running` - A flag for interrupting the epoch.
    pub(crate) fn train_epoch(&mut self, running: &AtomicBool) {
        let num_classes = self.instances.classes.len();
        // Reused for every instance.
        let mut scores = vec![0.0; num_classes];
        for (class, features) in self.instances.iter() {
            if !running.load(Ordering::SeqCst) {
                break;
            }
            let guess = best_class(&self.weights, features, &mut scores);
            if guess != class {
                for &feature in features {
                    let start = weights_of(feature, num_classes).start;
                    for (class, change) in [(class, 1.0), (guess, -1.0)] {
                        let i = start + class;
                        self.sums[i] += self.weights[i] * (self.step - self.updated[i]) as f64;
                        self.updated[i] = self.step;
                        self.weights[i] += change;
                    }
                }
            }
            self.step += 1;
        }
    }

    /// Whether the training has been through an instance. A model without
    /// weights can have been: one of a single class makes no mistake.
    pub(crate) fn has_trained(&self) -> bool {
        self.step > 0
    }

    /// Returns the weights that the training gives if it ends now. It can go
    /// on afterwards.
    pub(crate) fn averages(&self) -> Averages<'_> {
        let weights = self.weights.iter().zip(&self.sums).zip(&self.updated);
        let steps = self.step.max(1) as f64;
        Averages {
            instances: &self.instances,
            weights: weights
                .map(|((weight, sum), &updated)| {
                    (sum + weight * (self.step - updated) as f64) / steps
                })
                .collect(),
        }
    }
}

/// The classes and features of a perceptron, with the averages of its weights
/// over the training.
#[derive(Debug)]
pub(crate) struct Averages<'a> {
    instances: &'a Instances,
    /// The averages; see [`weights_of`].
    weights: Vec<f64>,
}

impl Averages<'_> {
    /// Returns the names of the classes, sorted. Of the classes with the
    /// highest score, the first wins.
    pub(crate) fn class_names(&self) -> &[String] {
        &self.instances.classes
    }

    /// Returns every feature that has a weight other than zero, in any order,
    /// with its weights, one per class, in the order of
    /// [`class_names`](Self::class_names).
    pub(crate) fn feature_class_weights(&self) -> impl Iterator<Item = (&str, &[f64])> + '_ {
        let num_classes = self.instances.classes.len();
        self.instances
            .numbers
            .iter()
            .map(move |(feature, &number)| {
                (feature.as_str(), &self.weights[weights_of(number, num_classes)])
            })
            .filter(|(_, weights)| weights.iter().any(|&weight| weight != 0.0))
    }

    /// Computes evaluation metrics on the training data.
    ///
    /// # Returns
    /// The [`MulticlassMetrics`] (accuracy plus macro-averaged precision and
    /// recall) of these weights on the training instances.
    pub(crate) fn metrics(&self) -> MulticlassMetrics {
        let classes = self.class_names();
        let mut correct = vec![0usize; classes.len()];
        let mut predicted = vec![0usize; classes.len()];
        let mut gold = vec![0usize; classes.len()];
        let mut scores = vec![0.0; classes.len()];
        for (class, features) in self.instances.iter() {
            let guess = best_class(&self.weights, features, &mut scores);
            gold[class] += 1;
            predicted[guess] += 1;
            correct[class] += usize::from(guess == class);
        }

        let percentage = |part: usize, whole: usize| part as f64 / whole.max(1) as f64 * 100.0;
        // The mean over the classes of the share of the correct ones.
        let macro_average = |wholes: &[usize]| {
            let shares = correct.iter().zip(wholes);
            let sum: f64 =
                shares.map(|(&correct, &whole)| correct as f64 / whole.max(1) as f64).sum();
            sum / classes.len().max(1) as f64 * 100.0
        };
        // A class that was never counted is not in the map.
        let per_class = |counts: &[usize]| -> HashMap<String, usize> {
            let counted = classes.iter().zip(counts).filter(|&(_, &count)| count > 0);
            counted.map(|(class, &count)| (class.clone(), count)).collect()
        };
        let num_instances = self.instances.instances.len();
        MulticlassMetrics {
            accuracy: percentage(correct.iter().sum(), num_instances),
            macro_precision: macro_average(&predicted),
            macro_recall: macro_average(&gold),
            num_instances,
            correct_per_class: per_class(&correct),
            predicted_per_class: per_class(&predicted),
            gold_per_class: per_class(&gold),
        }
    }
}

#[cfg(test)]
impl Averages<'_> {
    /// Returns the class of the features, separated by spaces.
    pub(crate) fn predict(&self, features: &str) -> &str {
        let numbers = &self.instances.numbers;
        let features: Vec<u32> =
            features.split_whitespace().filter_map(|f| numbers.get(f).copied()).collect();
        let classes = self.class_names();
        &classes[best_class(&self.weights, &features, &mut vec![0.0; classes.len()])]
    }

    /// Returns the weights of a feature, one per class.
    fn weights(&self, feature: &str) -> &[f64] {
        &self.weights[weights_of(self.instances.numbers[feature], self.class_names().len())]
    }
}

/// Makes a perceptron of instances: the features of each, separated by
/// spaces, and its class.
#[cfg(test)]
pub(crate) fn perceptron(rows: &[(&str, &str)]) -> AveragedPerceptron {
    let mut instances = Instances::default();
    for (features, class) in rows {
        instances.add(class, |push| features.split_whitespace().for_each(push));
    }
    AveragedPerceptron::new(instances)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn train(perceptron: &mut AveragedPerceptron, epochs: usize) {
        for _ in 0..epochs {
            perceptron.train_epoch(&AtomicBool::new(true));
        }
    }

    #[test]
    fn test_instances() {
        // The classes stay sorted, and the instances keep theirs when one
        // comes in between. A feature has one number wherever it is.
        let rows = [("f2 f1", "C"), ("f1", "A"), ("", "B"), ("f3 f1", "A"), ("f2", "C")];
        let p = perceptron(&rows);
        let instances = &p.instances;
        assert_eq!(instances.classes, ["A", "B", "C"]);
        assert_eq!(instances.numbers.len(), 3);
        let number = |feature: &str| instances.numbers[feature];
        let expected: [(usize, &[u32]); 5] = [
            (2, &[number("f2"), number("f1")]),
            (0, &[number("f1")]),
            (1, &[]),
            (0, &[number("f3"), number("f1")]),
            (2, &[number("f2")]),
        ];
        assert_eq!(instances.iter().collect::<Vec<_>>(), expected);
        assert!(!p.has_trained());
    }

    #[test]
    fn test_train() {
        let rows = [("a shared", "A"), ("b shared", "B"), ("c shared", "C")];
        let mut p = perceptron(&rows);
        train(&mut p, 10);
        assert!(p.has_trained());
        let averages = p.averages();
        let metrics = averages.metrics();
        assert_eq!((metrics.accuracy, metrics.num_instances), (100.0, 3));
        for (features, class) in rows {
            assert_eq!(averages.predict(features), class);
        }
        // Of equal scores the first class wins.
        assert_eq!(averages.predict("unseen"), "A");
    }

    #[test]
    fn test_the_weights_are_averages() {
        // The first instance is taken for "A", the first class, which is
        // right; the second one for "A" too, which is wrong, so from there on
        // "f" speaks for "B". Then the first one is wrong, and so on. "g" is
        // in the first instance alone.
        let mut p = perceptron(&[("f g", "A"), ("f", "B")]);
        train(&mut p, 2);
        // The weights of A for "f" after each step are 0, -1, 0 and -1, and
        // for "g" 0, 0, 1 and 1.
        assert_eq!(p.averages().weights("f"), [-0.5, 0.5]);
        assert_eq!(p.averages().weights("g"), [0.5, -0.5]);
        // The training goes on from the present weights, not from these: "f"
        // has -1 for A, "g" has 1, and the first instance is right.
        train(&mut p, 1);
        assert_eq!(p.averages().weights("f"), [-4.0 / 6.0, 4.0 / 6.0]);
        assert_eq!(p.averages().weights("g"), [4.0 / 6.0, -4.0 / 6.0]);
    }

    #[test]
    fn test_only_features_with_a_weight_are_returned() {
        // "f" is in the instance that is right from the start, and in no
        // other one.
        let mut p = perceptron(&[("f", "A"), ("g", "B")]);
        assert_eq!(p.averages().feature_class_weights().count(), 0);
        train(&mut p, 1);
        let averages = p.averages();
        let weights: Vec<(&str, &[f64])> = averages.feature_class_weights().collect();
        assert_eq!(weights, [("g", &[-0.5, 0.5][..])]);
    }

    #[test]
    fn test_train_immediate_stop() {
        let mut p = perceptron(&[("f1", "B"), ("f2", "A")]);
        p.train_epoch(&AtomicBool::new(false));
        assert!(!p.has_trained());
        assert_eq!(p.averages().weights("f1"), [0.0, 0.0]);
        // The instances are still there.
        train(&mut p, 1);
        assert_eq!((p.has_trained(), p.averages().metrics().num_instances), (true, 2));
    }

    #[test]
    fn test_metrics() {
        // Nothing is learned yet, so every instance is taken for "A".
        let metrics = perceptron(&[("f", "A"), ("f", "A"), ("g", "B")]).averages().metrics();
        assert_eq!(metrics.num_instances, 3);
        assert!((metrics.accuracy - 200.0 / 3.0).abs() < 1e-9);
        assert!((metrics.macro_precision - 100.0 / 3.0).abs() < 1e-9);
        assert!((metrics.macro_recall - 50.0).abs() < 1e-9);
        assert_eq!(metrics.gold_per_class["B"], 1);
        assert_eq!(metrics.predicted_per_class.get("B"), None);
        assert_eq!(metrics.correct_per_class["A"], 2);

        let metrics = perceptron(&[]).averages().metrics();
        assert_eq!((metrics.num_instances, metrics.accuracy), (0, 0.0));
        assert_eq!((metrics.macro_precision, metrics.macro_recall), (0.0, 0.0));
    }
}

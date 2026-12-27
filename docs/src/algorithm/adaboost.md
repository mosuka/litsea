# AdaBoost Binary Classification

Litsea uses the **AdaBoost** (Adaptive Boosting) algorithm for binary classification to determine word boundaries. This chapter explains the algorithm as implemented in Litsea.

## Overview

AdaBoost combines many **weak learners** (simple classifiers) into a strong ensemble classifier. In Litsea:

- **Positive label (+1)** = word boundary
- **Negative label (-1)** = non-boundary (continuation of the current word)
- **Weak learners** = individual features (each feature is a binary "stump" -- present or absent)

## Training Algorithm

[`train::adaboost`](../litsea/train.md) works as follows:

### Initialization

1. Collect the features and the instances of the training corpus
2. Initialize each instance weight from the instance's initial score: `D[i] = exp(-2 * y[i] * score[i])`, where `score[i]` is the bias plus the weights of the instance's features (1.0 for every instance when the model starts at zero; not normalized)
3. All model weights start at zero

### Iterative Boosting

For each iteration *t* (up to `iterations`):

#### Step 1: Calculate weighted errors

For each feature *h*, compute its weighted error over all instances:

```text
error[h] -= D[i] * y[i]   (for each instance i that has feature h)
```

where *D[i]* is the instance weight and *y[i]* is the true label.

#### Step 2: Select the best weak learner

Find the feature whose weighted error rate is farthest from 0.5 (a feature with an error rate above 0.5 can also be selected; it gets a negative alpha in Step 4):

```text
error_rate(h) = (error[h] + positive_weight_sum) / instance_weight_sum
h_best = argmax_h |0.5 - error_rate(h)|
```

The baseline competitor is the "all-negative" classifier (always predicts -1), whose error rate equals the fraction of positive instances. Any real feature must beat this baseline.

#### Step 3: Check convergence

If `|0.5 - best_error_rate| < threshold`, stop early -- no feature can significantly improve the model.

#### Step 4: Compute the weak learner weight

```text
alpha = 0.5 * ln((1 - error_rate) / error_rate)
model[h_best] += alpha
```

A lower error rate produces a higher alpha, giving more influence to better features.

#### Step 5: Update instance weights

```text
For each instance i:
    prediction = +1 if h_best in features(i), else -1

    if y[i] * prediction < 0:  (misclassified)
        D[i] *= exp(alpha)     (increase weight)
    else:                       (correctly classified)
        D[i] /= exp(alpha)     (decrease weight)

Normalize: D[i] /= sum(D)
```

This ensures subsequent iterations focus on the instances that are still difficult to classify.

## Prediction

Given an input set of features (attributes), the prediction is:

```text
score = bias + sum(model[feature] for each feature in attributes)
prediction = +1 if score >= 0, else -1
```

### Bias Term

The bias is computed as:

```text
bias = -sum(all model weights) / 2.0
```

This centers the decision boundary. The bias is the last line of the
`[boundary]` section of a [model
file](../advanced/model-file-format.md#format-specification). When training
goes on from another model whose bias is not that sum, the difference is kept
as a weight of its own.

> **The bundled segmentation models are not trained this way.** As of issue
> #165, they are trained as a 2-class [Averaged
> Perceptron](averaged-perceptron.md), whose two weights per feature are
> losslessly collapsed to one (see [Pre-trained
> Models](../pre-trained-models.md#training-procedure)). A segmentation model
> has the same form either way.

## Hyperparameters

| Parameter | Default | Description |
|-----------|---------|-------------|
| `threshold` | 0.01 | Early stopping threshold. Lower values allow more iterations, potentially improving accuracy |
| `iterations` | 100 | Maximum number of boosting rounds. Higher values may improve accuracy at the cost of training time and model size |

#!/usr/bin/env python3
"""Collapse a 2-class (B/O) Averaged Perceptron model into scalar per-feature
weights in the existing AdaBoost model file format.

Context (issue #165): training a binary boundary classifier as an Averaged
Perceptron instead of AdaBoost reaches substantially higher held-out
segmentation quality on the same feature templates (see the pre-trained
models docs), because AdaBoost's presence-stump weak learners cannot express
the same decision boundaries a linear model can. The perceptron scores a
position purely as sum(matched-feature weights) per class (there is no
perceptron-level bias term), so score_B - score_O = sum(matched
(w_B[f] - w_O[f])) exactly. Writing "feat\\tweight" lines (weight = w_B - w_O,
skipping zero) plus a literal "0" bias line, then loading the result with
litsea's existing AdaBoost loader, reproduces this: the AdaBoost format
defines bias() to equal the written bias line verbatim regardless of the
feature weights (the algebraic inverse of AdaBoost's own bias computation),
so the collapsed model's `score >= 0.0` decision becomes exactly
`score_B >= score_O` -- including the tie case, which both the perceptron's
first-wins rule ("B" sorts before "O", so B is class index 0) and this
comparison resolve to B (boundary). This is the same derivation used for
two-stage stage-1 training (see litsea/src/trainer.rs's
collapse_boundary_perceptron, issue #168); this script performs the
identical transform outside the crate, so bundled segmentation models can be
upgraded with zero engine/code changes.

A model with a feature of a template added after the format was first fixed
starts with a version line, as litsea's own writer does: "litsea-segmentation
v2" for the TW1..TW4 character trigrams (issue #336), "litsea-segmentation
v3" for the QW1..QW3 character 4-grams (issue #343), "litsea-segmentation
v4" for the SY1..SY3 syllable templates (issue #333), "litsea-segmentation
v5" for the SY4..SY7 ones (issue #416), the highest version any feature
needs. litsea refuses such a feature in a file without the line (or with a
lower version), and engines that read only lower versions refuse the line
instead of scoring the model without those features. The rule mirrors
`format_version` of the templates in litsea/src/packed_model.rs.

Usage:
    litsea extract -l <language> [--format tsv] <corpus> <features.txt>
    # remap boundary labels 1/-1 -> B/O (tie-break correctness -- see above)
    sed -i 's/^1\\t/B\\t/; s/^-1\\t/O\\t/' <features.txt>
    litsea train --perceptron --num-epochs <N> <features.txt> <perceptron.model>
    scripts/collapse_binary_perceptron.py <perceptron.model> <out.model>
"""
import sys

# Template names that need a model format above v1, with that version
# (litsea/src/packed_model.rs: TemplateGroup::format_version). A feature's
# template is the part of its string before the first ':'.
FORMAT_VERSIONS = {
    "TW1": 2, "TW2": 2, "TW3": 2, "TW4": 2,  # TemplateGroup::Tw
    "QW1": 3, "QW2": 3, "QW3": 3,  # TemplateGroup::Qw
    "SY1": 4, "SY2": 4, "SY3": 4,  # TemplateGroup::Sy
    "SY4": 5, "SY5": 5, "SY6": 5, "SY7": 5,  # TemplateGroup::SyWide
}


def format_version(features):
    """The model-format version a model with these features needs."""
    version = 1
    for feature in features:
        template = feature.split(":", 1)[0]
        version = max(version, FORMAT_VERSIONS.get(template, 1))
    return version


def main():
    if len(sys.argv) != 3:
        sys.exit(f"usage: {sys.argv[0]} <perceptron.model> <out.model>")
    src, dst = sys.argv[1], sys.argv[2]

    with open(src, encoding="utf-8") as f:
        n = int(f.readline())
        classes = [f.readline().rstrip("\n") for _ in range(n)]
        if classes != ["B", "O"]:
            sys.exit(
                f"error: expected a 2-class model with classes ['B', 'O'], got {classes}\n"
                "(remap boundary labels 1/-1 -> B/O before training -- see this script's docstring)"
            )
        weights = {}
        for line in f:
            feat, cls, w = line.rstrip("\n").split("\t")
            weights.setdefault(feat, {})[cls] = float(w)

    collapsed = {}
    for feat, cw in weights.items():
        w = cw.get("B", 0.0) - cw.get("O", 0.0)
        if w != 0.0:
            collapsed[feat] = w

    version = format_version(collapsed)
    with open(dst, "w", encoding="utf-8") as out:
        if version > 1:
            out.write(f"litsea-segmentation v{version}\n")
        for feat in sorted(collapsed):
            out.write(f"{feat}\t{collapsed[feat]}\n")
        out.write("0\n")

    print(f"{src}: {len(weights)} features -> {dst}: {len(collapsed)} non-zero features")


if __name__ == "__main__":
    main()

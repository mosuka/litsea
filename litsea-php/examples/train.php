<?php

declare(strict_types=1);

/**
 * Train a segmentation model.
 *
 * Usage:
 *   php -d extension=../target/release/liblitsea_php.so \
 *       examples/train.php corpus.txt out.model
 *
 * The corpus is one sentence per line, with words separated by spaces:
 *
 *   これ は テスト です 。
 *
 * Run this from the CLI SAPI: training blocks the process, which is not
 * something a web request should do.
 */

if ($argc !== 3) {
    fwrite(STDERR, "usage: php examples/train.php <corpus> <model>\n");
    exit(2);
}

[, $corpus, $model] = $argv;

printf("training on %s ...\n", $corpus);
$metrics = Litsea\train_segmentation('japanese', $corpus, $model, epochs: 20);

printf("wrote %s\n", $model);
printf("  accuracy:  %.2f%%\n", $metrics->accuracy);
printf("  precision: %.2f%%\n", $metrics->macroPrecision);
printf("  recall:    %.2f%%\n", $metrics->macroRecall);
printf("  instances: %d\n", $metrics->numInstances);

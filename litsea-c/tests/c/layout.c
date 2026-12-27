/* The layout of the structs of the header, which is part of the binary
 * interface: a program in another language (Go, C#) reads these structs by
 * their offsets. Compiled as C11, for _Static_assert, and not run. The Rust
 * sources assert the same sizes.
 *
 * A change here goes with a new LITSEA_ABI_VERSION. */

#include <stddef.h>

#include "litsea.h"

#if UINTPTR_MAX == 0xffffffffffffffffu

_Static_assert(sizeof(LitseaStr) == 16, "LitseaStr");
_Static_assert(offsetof(LitseaStr, ptr) == 0, "LitseaStr.ptr");
_Static_assert(offsetof(LitseaStr, len) == 8, "LitseaStr.len");

_Static_assert(sizeof(LitseaToken) == 40, "LitseaToken");
_Static_assert(offsetof(LitseaToken, surface) == 0, "LitseaToken.surface");
_Static_assert(offsetof(LitseaToken, byte_start) == 16, "LitseaToken.byte_start");
_Static_assert(offsetof(LitseaToken, byte_end) == 24, "LitseaToken.byte_end");
_Static_assert(offsetof(LitseaToken, pos) == 32, "LitseaToken.pos");

_Static_assert(sizeof(LitseaTokens) == 16, "LitseaTokens");
_Static_assert(offsetof(LitseaTokens, ptr) == 0, "LitseaTokens.ptr");
_Static_assert(offsetof(LitseaTokens, len) == 8, "LitseaTokens.len");

_Static_assert(sizeof(LitseaBinaryMetrics) == 64, "LitseaBinaryMetrics");
_Static_assert(offsetof(LitseaBinaryMetrics, accuracy) == 0, "LitseaBinaryMetrics.accuracy");
_Static_assert(offsetof(LitseaBinaryMetrics, precision) == 8, "LitseaBinaryMetrics.precision");
_Static_assert(offsetof(LitseaBinaryMetrics, recall) == 16, "LitseaBinaryMetrics.recall");
_Static_assert(offsetof(LitseaBinaryMetrics, num_instances) == 24, "LitseaBinaryMetrics.num_instances");
_Static_assert(offsetof(LitseaBinaryMetrics, true_positives) == 32, "LitseaBinaryMetrics.true_positives");
_Static_assert(offsetof(LitseaBinaryMetrics, false_positives) == 40, "LitseaBinaryMetrics.false_positives");
_Static_assert(offsetof(LitseaBinaryMetrics, false_negatives) == 48, "LitseaBinaryMetrics.false_negatives");
_Static_assert(offsetof(LitseaBinaryMetrics, true_negatives) == 56, "LitseaBinaryMetrics.true_negatives");

_Static_assert(sizeof(LitseaMulticlassScores) == 32, "LitseaMulticlassScores");
_Static_assert(offsetof(LitseaMulticlassScores, accuracy) == 0, "LitseaMulticlassScores.accuracy");
_Static_assert(offsetof(LitseaMulticlassScores, macro_precision) == 8, "LitseaMulticlassScores.macro_precision");
_Static_assert(offsetof(LitseaMulticlassScores, macro_recall) == 16, "LitseaMulticlassScores.macro_recall");
_Static_assert(offsetof(LitseaMulticlassScores, num_instances) == 24, "LitseaMulticlassScores.num_instances");

_Static_assert(sizeof(LitseaClassCount) == 40, "LitseaClassCount");
_Static_assert(offsetof(LitseaClassCount, label) == 0, "LitseaClassCount.label");
_Static_assert(offsetof(LitseaClassCount, correct) == 16, "LitseaClassCount.correct");
_Static_assert(offsetof(LitseaClassCount, predicted) == 24, "LitseaClassCount.predicted");
_Static_assert(offsetof(LitseaClassCount, gold) == 32, "LitseaClassCount.gold");

_Static_assert(sizeof(LitseaClassCounts) == 16, "LitseaClassCounts");
_Static_assert(offsetof(LitseaClassCounts, ptr) == 0, "LitseaClassCounts.ptr");
_Static_assert(offsetof(LitseaClassCounts, len) == 8, "LitseaClassCounts.len");

_Static_assert(sizeof(LitseaSegmentationOptions) == 24, "LitseaSegmentationOptions");
_Static_assert(offsetof(LitseaSegmentationOptions, epochs) == 0, "LitseaSegmentationOptions.epochs");
_Static_assert(offsetof(LitseaSegmentationOptions, prune) == 8, "LitseaSegmentationOptions.prune");
_Static_assert(offsetof(LitseaSegmentationOptions, format) == 16, "LitseaSegmentationOptions.format");
_Static_assert(offsetof(LitseaSegmentationOptions, tag_free) == 20, "LitseaSegmentationOptions.tag_free");

_Static_assert(sizeof(LitseaPosOptions) == 24, "LitseaPosOptions");
_Static_assert(offsetof(LitseaPosOptions, epochs) == 0, "LitseaPosOptions.epochs");
_Static_assert(offsetof(LitseaPosOptions, dominance) == 8, "LitseaPosOptions.dominance");
_Static_assert(offsetof(LitseaPosOptions, feature_set) == 16, "LitseaPosOptions.feature_set");
_Static_assert(offsetof(LitseaPosOptions, format) == 20, "LitseaPosOptions.format");

_Static_assert(sizeof(LitseaAdaBoostOptions) == 24, "LitseaAdaBoostOptions");
_Static_assert(offsetof(LitseaAdaBoostOptions, iterations) == 0, "LitseaAdaBoostOptions.iterations");
_Static_assert(offsetof(LitseaAdaBoostOptions, threshold) == 8, "LitseaAdaBoostOptions.threshold");
_Static_assert(offsetof(LitseaAdaBoostOptions, format) == 16, "LitseaAdaBoostOptions.format");
_Static_assert(offsetof(LitseaAdaBoostOptions, tag_free) == 20, "LitseaAdaBoostOptions.tag_free");

#endif

/* The numbers, which padding can follow in a struct. */
_Static_assert(sizeof(((LitseaToken *)0)->pos) == 4, "LitseaToken.pos");
_Static_assert(sizeof(LitseaStatus) == 4, "LitseaStatus");
_Static_assert(sizeof(LitseaLanguage) == 4, "LitseaLanguage");
_Static_assert(sizeof(LitseaUpos) == 4, "LitseaUpos");
_Static_assert(sizeof(LitseaFeatureSet) == 4, "LitseaFeatureSet");
_Static_assert(sizeof(LitseaCorpusFormat) == 4, "LitseaCorpusFormat");

/* The constants a program in another language copies. */
_Static_assert(LITSEA_STATUS_OK == 0 && LITSEA_STATUS_PANIC == 8, "the statuses");
_Static_assert(LITSEA_LANGUAGE_JAPANESE == 1, "the languages");
_Static_assert(LITSEA_UPOS_NONE == 0 && LITSEA_UPOS_ADJ == 1 && LITSEA_UPOS_X == 17, "the tags");
_Static_assert(LITSEA_CORPUS_FORMAT_AUTO == 0 && LITSEA_CORPUS_FORMAT_SPACE == 1 &&
                   LITSEA_CORPUS_FORMAT_TSV == 2,
               "the corpus formats");
_Static_assert(LITSEA_FEATURE_SET_FULL == 1 && LITSEA_FEATURE_SET_BALANCED == 2 &&
                   LITSEA_FEATURE_SET_FAST == 3,
               "the feature sets");

/* Something for the object file to hold: ISO C forbids an empty unit. */
extern const unsigned int litsea_layout_abi;
const unsigned int litsea_layout_abi = LITSEA_ABI_VERSION;

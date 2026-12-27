/* From corpora to a model that segments: the three trainings, their options
 * and metrics, and a training another thread cancels. */

#include "check.h"
#include "thread.h"

#define CORPUS LITSEA_TEST_DATA "/corpus.txt"
#define CORPUS_POS LITSEA_TEST_DATA "/corpus_pos.txt"
#define SEGMENTATION_MODEL LITSEA_TEST_OUTPUT "/segmentation.model"
#define POS_MODEL LITSEA_TEST_OUTPUT "/pos.model"
#define BOOSTED_MODEL LITSEA_TEST_OUTPUT "/boosted.model"
#define FURTHER_MODEL LITSEA_TEST_OUTPUT "/further.model"
#define CANCELLED_MODEL LITSEA_TEST_OUTPUT "/cancelled.model"

/* A string literal as a string of the library. */
#define STR(literal) {(const uint8_t *)(literal), sizeof(literal) - 1}

/* The corpora: two files, trained on together. */
static const LitseaStr CORPORA[] = {STR(CORPUS), STR(CORPUS_POS)};

/* Segments a text with a model that was trained, and tells whether the tokens
 * cover it. */
static int model_works(const uint8_t *path, size_t path_len, bool with_pos) {
    LitseaSegmenter *segmenter = NULL;
    LitseaResult *result = NULL;
    LitseaError *error = NULL;
    LitseaTokens tokens = {NULL, 0};
    LitseaStatus status = litsea_segmenter_from_path(LITSEA_LANGUAGE_JAPANESE, path, path_len, NULL,
                                                     &segmenter, &error);

    CHECK(succeeded("litsea_segmenter_from_path", status, error));
    CHECK(litsea_segmenter_has_pos(segmenter) == with_pos);
    status = litsea_segmenter_segment(segmenter, UTF8("これはテストです。"), &result, &error);
    CHECK(succeeded("litsea_segmenter_segment", status, error));
    tokens = litsea_result_tokens(result, 0);
    CHECK(tokens.len > 0);
    CHECK(tokens.ptr[tokens.len - 1].byte_end == strlen("これはテストです。"));
    litsea_result_free(result);
    litsea_segmenter_free(segmenter);
    return 0;
}

/* Tells whether metrics are those of the boundaries, and frees them. */
static int boundary_metrics(LitseaMulticlassMetrics *metrics) {
    LitseaClassCounts classes = litsea_multiclass_metrics_classes(metrics);
    LitseaMulticlassScores scores = litsea_multiclass_metrics_scores(metrics);

    CHECK(classes.len == 2 && str_is(classes.ptr[0].label, "B") && str_is(classes.ptr[1].label, "O"));
    CHECK(classes.ptr[0].gold > 0 && classes.ptr[0].correct <= classes.ptr[0].predicted);
    CHECK(classes.ptr[0].gold + classes.ptr[1].gold == scores.num_instances);
    CHECK(scores.accuracy > 90.0 && scores.accuracy <= 100.0);
    litsea_multiclass_metrics_free(metrics);
    return 0;
}

static int segmentation(void) {
    static const LitseaStr missing[] = {STR("no/such.txt")};
    LitseaSegmentationOptions options = litsea_segmentation_options_default();
    LitseaMulticlassMetrics *metrics = NULL;
    LitseaError *error = NULL;
    LitseaStatus status = LITSEA_STATUS_OK;

    CHECK(options.epochs == 10 && options.prune == 0 && !options.tag_free);
    CHECK(options.format == LITSEA_CORPUS_FORMAT_AUTO);
    options.format = 9;
    status = litsea_train_segmentation(LITSEA_LANGUAGE_JAPANESE, CORPORA, 1,
                                       UTF8(SEGMENTATION_MODEL), &options, NULL, NULL, &error);
    CHECK(failed_with(LITSEA_STATUS_INVALID_ARGUMENT, status, &error));
    status = litsea_train_segmentation(LITSEA_LANGUAGE_JAPANESE, missing, 1,
                                       UTF8(SEGMENTATION_MODEL), NULL, NULL, NULL, &error);
    CHECK(failed_with(LITSEA_STATUS_IO, status, &error));
    status = litsea_train_segmentation(LITSEA_LANGUAGE_JAPANESE, NULL, 0,
                                       UTF8(SEGMENTATION_MODEL), NULL, NULL, NULL, &error);
    CHECK(failed_with(LITSEA_STATUS_INVALID_ARGUMENT, status, &error));

    /* The defaults, then other options without the metrics. */
    status = litsea_train_segmentation(LITSEA_LANGUAGE_JAPANESE, CORPORA, 1,
                                       UTF8(SEGMENTATION_MODEL), NULL, NULL, &metrics, &error);
    CHECK(succeeded("litsea_train_segmentation", status, error));
    CHECK(boundary_metrics(metrics) == 0);
    CHECK(model_works(UTF8(SEGMENTATION_MODEL), false) == 0);
    options.format = LITSEA_CORPUS_FORMAT_SPACE;
    options.epochs = 3;
    options.prune = 40;
    options.tag_free = true;
    status = litsea_train_segmentation(LITSEA_LANGUAGE_JAPANESE, CORPORA, 1,
                                       UTF8(SEGMENTATION_MODEL), &options, NULL, NULL, &error);
    CHECK(succeeded("litsea_train_segmentation", status, error));
    CHECK(model_works(UTF8(SEGMENTATION_MODEL), false) == 0);
    return 0;
}

static int pos(void) {
    LitseaPosOptions options = litsea_pos_options_default();
    LitseaMulticlassMetrics *stage1 = NULL;
    LitseaMulticlassMetrics *stage2 = NULL;
    LitseaError *error = NULL;
    LitseaStatus status = LITSEA_STATUS_OK;

    CHECK(options.epochs == 10 && options.dominance > 0.98 && options.dominance < 1.0);
    CHECK(options.feature_set == LITSEA_FEATURE_SET_FAST);
    /* The first corpus has no tags. */
    status = litsea_train_pos(LITSEA_LANGUAGE_JAPANESE, CORPORA, 2, UTF8(POS_MODEL), NULL, NULL,
                              NULL, NULL, &error);
    CHECK(failed_with(LITSEA_STATUS_INVALID_ARGUMENT, status, &error));

    options.epochs = 5;
    options.feature_set = LITSEA_FEATURE_SET_FULL;
    status = litsea_train_pos(LITSEA_LANGUAGE_JAPANESE, CORPORA + 1, 1, UTF8(POS_MODEL), &options,
                              NULL, &stage1, &stage2, &error);
    CHECK(succeeded("litsea_train_pos", status, error));
    CHECK(boundary_metrics(stage1) == 0);
    CHECK(litsea_multiclass_metrics_scores(stage2).num_instances > 0);
    CHECK(litsea_multiclass_metrics_classes(stage2).len > 2);
    litsea_multiclass_metrics_free(stage2);
    CHECK(model_works(UTF8(POS_MODEL), true) == 0);
    return 0;
}

static int boosting(void) {
    LitseaAdaBoostOptions options = litsea_adaboost_options_default();
    LitseaBinaryMetrics metrics = {0};
    LitseaError *error = NULL;
    LitseaStatus status = LITSEA_STATUS_OK;

    CHECK(options.iterations == 100 && options.threshold > 0.0 && options.threshold < 0.1);
    CHECK(!options.tag_free);
    options.iterations = 50;
    status = litsea_train_adaboost(LITSEA_LANGUAGE_JAPANESE, CORPORA, 1, UTF8(BOOSTED_MODEL),
                                   &options, NULL, 0, NULL, &metrics, &error);
    CHECK(succeeded("litsea_train_adaboost", status, error));
    CHECK(metrics.num_instances > 0);
    CHECK(metrics.accuracy > 50.0 && metrics.accuracy <= 100.0);
    CHECK(metrics.true_positives + metrics.false_positives + metrics.false_negatives +
              metrics.true_negatives == metrics.num_instances);
    CHECK(model_works(UTF8(BOOSTED_MODEL), false) == 0);
    /* On from the model, without the metrics. */
    status = litsea_train_adaboost(LITSEA_LANGUAGE_JAPANESE, CORPORA, 1, UTF8(FURTHER_MODEL), NULL,
                                   UTF8(BOOSTED_MODEL), NULL, NULL, &error);
    CHECK(succeeded("litsea_train_adaboost", status, error));
    CHECK(model_works(UTF8(FURTHER_MODEL), false) == 0);
    status = litsea_train_adaboost(LITSEA_LANGUAGE_JAPANESE, CORPORA, 1, UTF8(FURTHER_MODEL), NULL,
                                   UTF8("no/such.model"), NULL, NULL, &error);
    CHECK(failed_with(LITSEA_STATUS_IO, status, &error));
    return 0;
}

/* What the thread that trains works on. */
typedef struct Training {
    LitseaSegmentationOptions options;
    const LitseaCancelToken *cancel;
    LitseaStatus status;
    LitseaError *error;
} Training;

static THREAD_RETURN train_thread(void *argument) {
    Training *training = (Training *)argument;

    training->status = litsea_train_segmentation(LITSEA_LANGUAGE_JAPANESE, CORPORA, 1,
                                                 UTF8(CANCELLED_MODEL), &training->options,
                                                 training->cancel, NULL, &training->error);
    return THREAD_RESULT(0);
}

/* So many epochs that the test ends only because the token stops it. */
static int cancelling(void) {
    Training training = {{0, 0, 0, false}, NULL, LITSEA_STATUS_OK, NULL};
    LitseaCancelToken *cancel = NULL;
    LitseaError *error = NULL;
    Thread thread;

    CHECK(litsea_cancel_token_new(&cancel, &error) == LITSEA_STATUS_OK);
    training.options = litsea_segmentation_options_default();
    training.options.epochs = 1000000000;
    training.cancel = cancel;
    CHECK(thread_start(&thread, train_thread, &training) == 0);
    CHECK(!litsea_cancel_token_is_cancelled(cancel));
    litsea_cancel_token_cancel(cancel);
    CHECK(thread_join(thread) == 0);
    CHECK(litsea_cancel_token_is_cancelled(cancel));
    /* The model as far as it was trained, or, when the token was cancelled
     * before the training learned anything, an error. */
    if (training.status == LITSEA_STATUS_OK) {
        CHECK(training.error == NULL);
        CHECK(model_works(UTF8(CANCELLED_MODEL), false) == 0);
    } else {
        CHECK(failed_with(LITSEA_STATUS_RUNTIME, training.status, &training.error));
    }
    /* A training that is cancelled before it starts. */
    training.status = litsea_train_segmentation(LITSEA_LANGUAGE_JAPANESE, CORPORA, 1,
                                                UTF8(CANCELLED_MODEL), NULL, cancel, NULL, &error);
    CHECK(failed_with(LITSEA_STATUS_RUNTIME, training.status, &error));
    litsea_cancel_token_reset(cancel);
    CHECK(!litsea_cancel_token_is_cancelled(cancel));
    training.status = litsea_train_segmentation(LITSEA_LANGUAGE_JAPANESE, CORPORA, 1,
                                                UTF8(CANCELLED_MODEL), NULL, cancel, NULL, &error);
    CHECK(succeeded("litsea_train_segmentation", training.status, error));
    CHECK(model_works(UTF8(CANCELLED_MODEL), false) == 0);
    litsea_cancel_token_free(cancel);
    return 0;
}

int main(void) {
    CHECK(segmentation() == 0);
    CHECK(pos() == 0);
    CHECK(boosting() == 0);
    CHECK(cancelling() == 0);
    printf("training: ok\n");
    return 0;
}

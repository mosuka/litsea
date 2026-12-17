/* From a corpus to a model that segments: the three trainers, their metrics,
 * and a training another thread cancels. */

#include "check.h"
#include "thread.h"

#define CORPUS LITSEA_TEST_DATA "/corpus.txt"
#define CORPUS_POS LITSEA_TEST_DATA "/corpus_pos.txt"
#define FEATURES LITSEA_TEST_OUTPUT "/features.txt"
#define PREFIX LITSEA_TEST_OUTPUT "/two_stage"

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

static int segmentation(void) {
    LitseaExtractor *extractor = NULL;
    LitseaTrainer *trainer = NULL;
    LitseaError *error = NULL;
    LitseaBinaryMetrics metrics = {0};
    LitseaStatus status = LITSEA_STATUS_OK;

    CHECK(litsea_extractor_new(LITSEA_LANGUAGE_JAPANESE, &extractor, &error) == LITSEA_STATUS_OK);
    status = litsea_extractor_extract(extractor, UTF8(CORPUS), UTF8(FEATURES), 9, false, &error);
    CHECK(failed_with(LITSEA_STATUS_INVALID_ARGUMENT, status, &error));
    status = litsea_extractor_extract(extractor, UTF8("no/such.txt"), UTF8(FEATURES),
                                      LITSEA_CORPUS_FORMAT_PLAIN_TEXT, false, &error);
    CHECK(failed_with(LITSEA_STATUS_IO, status, &error));
    status = litsea_extractor_extract(extractor, UTF8(CORPUS), UTF8(FEATURES),
                                      LITSEA_CORPUS_FORMAT_PLAIN_TEXT, false, &error);
    CHECK(succeeded("litsea_extractor_extract", status, error));
    litsea_extractor_free(extractor);

    status = litsea_trainer_new(0.01, 50, UTF8(FEATURES), &trainer, &error);
    CHECK(succeeded("litsea_trainer_new", status, error));
    status = litsea_trainer_train(trainer, NULL, UTF8(LITSEA_TEST_OUTPUT "/seg.model"), &metrics, &error);
    CHECK(succeeded("litsea_trainer_train", status, error));
    CHECK(metrics.num_instances > 0);
    CHECK(metrics.accuracy > 50.0 && metrics.accuracy <= 100.0);
    CHECK(metrics.true_positives + metrics.false_positives + metrics.false_negatives +
              metrics.true_negatives == metrics.num_instances);
    /* On from the model, without the metrics. */
    status = litsea_trainer_load_model(trainer, UTF8(LITSEA_TEST_OUTPUT "/seg.model"), &error);
    CHECK(succeeded("litsea_trainer_load_model", status, error));
    status = litsea_trainer_train(trainer, NULL, UTF8(LITSEA_TEST_OUTPUT "/seg2.model"), NULL, &error);
    CHECK(succeeded("litsea_trainer_train", status, error));
    litsea_trainer_free(trainer);
    CHECK(model_works(UTF8(LITSEA_TEST_OUTPUT "/seg.model"), false) == 0);
    CHECK(model_works(UTF8(LITSEA_TEST_OUTPUT "/seg2.model"), false) == 0);
    return 0;
}

static int two_stage(void) {
    LitseaExtractor *extractor = NULL;
    LitseaTwoStageTrainer *trainer = NULL;
    LitseaMulticlassMetrics *stage1 = NULL;
    LitseaMulticlassMetrics *stage2 = NULL;
    LitseaError *error = NULL;
    LitseaClassCounts classes = {NULL, 0};
    LitseaStatus status = LITSEA_STATUS_OK;

    CHECK(litsea_extractor_new(LITSEA_LANGUAGE_JAPANESE, &extractor, &error) == LITSEA_STATUS_OK);
    status = litsea_extractor_extract_two_stage(extractor, UTF8(CORPUS_POS), UTF8(PREFIX),
                                                LITSEA_DEFAULT_FEATURE_SET,
                                                LITSEA_CORPUS_FORMAT_PLAIN_TEXT, &error);
    CHECK(succeeded("litsea_extractor_extract_two_stage", status, error));
    litsea_extractor_free(extractor);

    status = litsea_two_stage_trainer_new(5, LITSEA_DEFAULT_DOMINANCE, UTF8(PREFIX), &trainer, &error);
    CHECK(succeeded("litsea_two_stage_trainer_new", status, error));
    CHECK(litsea_two_stage_trainer_is_available(trainer));
    status = litsea_two_stage_trainer_train(trainer, NULL, UTF8(LITSEA_TEST_OUTPUT "/pos.model"),
                                            &stage1, &stage2, &error);
    CHECK(succeeded("litsea_two_stage_trainer_train", status, error));
    classes = litsea_multiclass_metrics_classes(stage1);
    CHECK(classes.len == 2 && str_is(classes.ptr[0].label, "B") && str_is(classes.ptr[1].label, "O"));
    CHECK(classes.ptr[0].gold > 0 && classes.ptr[0].correct <= classes.ptr[0].predicted);
    CHECK(litsea_multiclass_metrics_scores(stage2).num_instances > 0);
    litsea_multiclass_metrics_free(stage1);
    litsea_multiclass_metrics_free(stage2);
    /* It trains once. */
    CHECK(!litsea_two_stage_trainer_is_available(trainer));
    status = litsea_two_stage_trainer_train(trainer, NULL, UTF8(LITSEA_TEST_OUTPUT "/pos.model"),
                                            NULL, NULL, &error);
    CHECK(failed_with(LITSEA_STATUS_INVALID_ARGUMENT, status, &error));
    litsea_two_stage_trainer_free(trainer);
    CHECK(model_works(UTF8(LITSEA_TEST_OUTPUT "/pos.model"), true) == 0);
    return 0;
}

/* What the thread that trains works on. */
typedef struct Training {
    LitseaPerceptronTrainer *trainer;
    const LitseaCancelToken *cancel;
    LitseaMulticlassMetrics *metrics;
} Training;

static int train(Training *training) {
    LitseaError *error = NULL;
    LitseaStatus status = litsea_perceptron_trainer_train(
        training->trainer, training->cancel, UTF8(LITSEA_TEST_OUTPUT "/perceptron.model"),
        &training->metrics, &error);

    CHECK(succeeded("litsea_perceptron_trainer_train", status, error));
    return 0;
}

static THREAD_RETURN train_thread(void *argument) {
    return THREAD_RESULT(train((Training *)argument));
}

/* So many epochs that the test ends only because the token stops it. */
static int cancelling(void) {
    Training training = {NULL, NULL, NULL};
    LitseaCancelToken *cancel = NULL;
    LitseaError *error = NULL;
    LitseaStatus status = LITSEA_STATUS_OK;
    Thread thread;

    CHECK(litsea_cancel_token_new(&cancel, &error) == LITSEA_STATUS_OK);
    status = litsea_perceptron_trainer_new(1000000000, UTF8(FEATURES), &training.trainer, &error);
    CHECK(succeeded("litsea_perceptron_trainer_new", status, error));
    training.cancel = cancel;
    CHECK(thread_start(&thread, train_thread, &training) == 0);
    CHECK(!litsea_cancel_token_is_cancelled(cancel));
    litsea_cancel_token_cancel(cancel);
    CHECK(thread_join(thread) == 0);
    CHECK(litsea_cancel_token_is_cancelled(cancel));
    litsea_cancel_token_reset(cancel);
    CHECK(!litsea_cancel_token_is_cancelled(cancel));
    CHECK(training.metrics != NULL);
    litsea_multiclass_metrics_free(training.metrics);
    litsea_perceptron_trainer_free(training.trainer);
    litsea_cancel_token_free(cancel);
    return 0;
}

int main(void) {
    CHECK(segmentation() == 0);
    CHECK(two_stage() == 0);
    CHECK(cancelling() == 0);
    printf("training: ok\n");
    return 0;
}

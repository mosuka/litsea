/* Trains a Japanese segmentation model from a corpus, which has a sentence
 * per line with a space between the words, and segments a text with it.
 *
 *     train <corpus> <model>
 *
 * Writes the file <model>. Prints the tokens of the text, one per line. */

#include <stdio.h>
#include <string.h>

#include "litsea.h"

/* A C string as the two arguments a function takes for text. */
#define TEXT_ARG(string) (const uint8_t *)(string), strlen(string)

/* Prints the error of a call that failed, and frees it. */
static int fail(const char *what, LitseaStatus status, LitseaError *error) {
    LitseaStr message = litsea_error_message(error);
    fprintf(stderr, "%s: %s: %.*s\n", what, litsea_status_name(status), (int)message.len,
            message.ptr != NULL ? (const char *)message.ptr : "");
    litsea_error_free(error);
    return 1;
}

int main(int argc, char **argv) {
    /* "これはテストです。", in UTF-8. */
    const char *text = "\xe3\x81\x93\xe3\x82\x8c\xe3\x81\xaf\xe3\x83\x86\xe3\x82\xb9\xe3\x83\x88"
                       "\xe3\x81\xa7\xe3\x81\x99\xe3\x80\x82";
    LitseaSegmenter *segmenter = NULL;
    LitseaResult *result = NULL;
    LitseaError *error = NULL;
    LitseaStatus status = LITSEA_STATUS_OK;
    LitseaMulticlassMetrics *metrics = NULL;
    LitseaStr corpus = {NULL, 0};
    LitseaTokens tokens = {NULL, 0};
    size_t i = 0;

    if (argc != 3) {
        fprintf(stderr, "usage: train <corpus> <model>\n");
        return 2;
    }

    /* The model, from one corpus, with the default options. */
    corpus.ptr = (const uint8_t *)argv[1];
    corpus.len = strlen(argv[1]);
    status = litsea_train_segmentation(LITSEA_LANGUAGE_JAPANESE, &corpus, 1, TEXT_ARG(argv[2]),
                                       NULL, NULL, &metrics, &error);
    if (status != LITSEA_STATUS_OK) {
        return fail("the training", status, error);
    }
    fprintf(stderr, "accuracy: %.2f%%\n", litsea_multiclass_metrics_scores(metrics).accuracy);
    litsea_multiclass_metrics_free(metrics);

    /* A text. */
    status = litsea_segmenter_from_path(LITSEA_LANGUAGE_JAPANESE, TEXT_ARG(argv[2]), NULL,
                                        &segmenter, &error);
    if (status != LITSEA_STATUS_OK) {
        return fail("the model", status, error);
    }
    status = litsea_segmenter_segment(segmenter, TEXT_ARG(text), &result, &error);
    litsea_segmenter_free(segmenter);
    if (status != LITSEA_STATUS_OK) {
        return fail("the text", status, error);
    }
    tokens = litsea_result_tokens(result, 0);
    for (i = 0; i < tokens.len; i++) {
        printf("%.*s\n", (int)tokens.ptr[i].surface.len, (const char *)tokens.ptr[i].surface.ptr);
    }
    litsea_result_free(result);
    return 0;
}

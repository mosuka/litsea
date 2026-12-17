/* A model from a path, from bytes and from a URI; segmenting, tagging, a
 * batch, a user dictionary, and the errors of each. */

#include <stdlib.h>

#include "check.h"

#define MODEL LITSEA_TEST_MODELS "/japanese.model"

/* Reads a file whole. The caller frees the bytes. */
static uint8_t *read_file(const char *path, size_t *len) {
    FILE *file = fopen(path, "rb");
    uint8_t *bytes = NULL;
    long size = 0;

    if (file == NULL) {
        return NULL;
    }
    if (fseek(file, 0, SEEK_END) == 0 && (size = ftell(file)) > 0 && fseek(file, 0, SEEK_SET) == 0) {
        bytes = (uint8_t *)malloc((size_t)size);
        if (bytes != NULL && fread(bytes, 1, (size_t)size, file) != (size_t)size) {
            free(bytes);
            bytes = NULL;
        }
    }
    fclose(file);
    *len = (size_t)size;
    return bytes;
}

/* Segments a text with a segmenter, frees the segmenter, and compares. */
static int segments(LitseaSegmenter *segmenter) {
    LitseaResult *result = NULL;
    LitseaError *error = NULL;
    LitseaStatus status = litsea_segmenter_segment(segmenter, UTF8("これはテストです。"), &result, &error);

    litsea_segmenter_free(segmenter);
    CHECK(succeeded("litsea_segmenter_segment", status, error));
    CHECK(litsea_result_len(result) == 1);
    CHECK(tokens_are(litsea_result_tokens(result, 0), "これ は テスト です 。"));
    litsea_result_free(result);
    return 0;
}

static int loading(void) {
    LitseaSegmenter *segmenter = NULL;
    LitseaError *error = NULL;
    LitseaStatus status = LITSEA_STATUS_OK;
    uint8_t *bytes = NULL;
    size_t len = 0;

    segmenter = open_model("japanese.model", NULL);
    CHECK(segmenter != NULL);
    CHECK(litsea_segmenter_language(segmenter) == LITSEA_LANGUAGE_JAPANESE);
    CHECK(!litsea_segmenter_has_pos(segmenter));
    CHECK(segments(segmenter) == 0);

    bytes = read_file(MODEL, &len);
    CHECK(bytes != NULL);
    status = litsea_segmenter_from_bytes(LITSEA_LANGUAGE_JAPANESE, bytes, len, NULL, &segmenter, &error);
    /* The bytes are not needed after the call. */
    memset(bytes, 0, len);
    free(bytes);
    CHECK(succeeded("litsea_segmenter_from_bytes", status, error));
    CHECK(segments(segmenter) == 0);

    status = litsea_segmenter_from_uri(LITSEA_LANGUAGE_JAPANESE, UTF8("file://" MODEL), NULL,
                                       &segmenter, &error);
    CHECK(succeeded("litsea_segmenter_from_uri", status, error));
    CHECK(segments(segmenter) == 0);

    segmenter = NULL;
    status = litsea_segmenter_from_path(LITSEA_LANGUAGE_JAPANESE, UTF8("no/such.model"), NULL,
                                        &segmenter, &error);
    CHECK(failed_with(LITSEA_STATUS_IO, status, &error));
    status = litsea_segmenter_from_bytes(LITSEA_LANGUAGE_JAPANESE, UTF8("not a model\n"), NULL,
                                         &segmenter, &error);
    CHECK(failed_with(LITSEA_STATUS_PARSE, status, &error));
    status = litsea_segmenter_from_path(0, UTF8(MODEL), NULL, &segmenter, &error);
    CHECK(failed_with(LITSEA_STATUS_INVALID_ARGUMENT, status, &error));
    /* A host that does not resolve: the code of the downloads is there, and
     * its failure comes back as an error. */
    status = litsea_segmenter_from_uri(LITSEA_LANGUAGE_JAPANESE, UTF8("https://litsea.invalid/a.model"),
                                       NULL, &segmenter, &error);
    CHECK(failed_with(LITSEA_STATUS_MODEL, status, &error));
    CHECK(segmenter == NULL);
    return 0;
}

static int tagging(void) {
    const char *const strings[] = {"これはテストです。", "", "これは"};
    LitseaStr texts[3];
    LitseaSegmenter *segmenter = open_model("japanese_pos.model", NULL);
    LitseaResult *result = NULL;
    LitseaError *error = NULL;
    LitseaStatus status = LITSEA_STATUS_OK;
    LitseaTokens tokens = {NULL, 0};
    size_t i = 0;
    size_t end = 0;

    CHECK(segmenter != NULL);
    CHECK(litsea_segmenter_has_pos(segmenter));
    status = litsea_segmenter_segment_with_pos(segmenter, UTF8("これはテストです。"), &result, &error);
    CHECK(succeeded("litsea_segmenter_segment_with_pos", status, error));
    tokens = litsea_result_tokens(result, 0);
    CHECK(tokens_are(tokens, "これ/PRON は/ADP テスト/NOUN です/AUX 。/PUNCT"));
    for (i = 0; i < tokens.len; i++) {
        CHECK(tokens.ptr[i].byte_start == end);
        end = tokens.ptr[i].byte_end;
        CHECK(tokens.ptr[i].surface.len == end - tokens.ptr[i].byte_start);
    }
    CHECK(end == strlen("これはテストです。"));
    litsea_result_free(result);

    for (i = 0; i < 3; i++) {
        texts[i].ptr = (const uint8_t *)strings[i];
        texts[i].len = strlen(strings[i]);
    }
    status = litsea_segmenter_segment_with_pos_batch(segmenter, texts, 3, &result, &error);
    CHECK(succeeded("litsea_segmenter_segment_with_pos_batch", status, error));
    CHECK(litsea_result_len(result) == 3);
    CHECK(tokens_are(litsea_result_tokens(result, 0), "これ/PRON は/ADP テスト/NOUN です/AUX 。/PUNCT"));
    CHECK(litsea_result_tokens(result, 1).len == 0);
    CHECK(tokens_are(litsea_result_tokens(result, 2), "これ/PRON は/ADP"));
    CHECK(litsea_result_tokens(result, 3).ptr == NULL);
    litsea_result_free(result);
    status = litsea_segmenter_segment_batch(segmenter, texts, 3, &result, &error);
    CHECK(succeeded("litsea_segmenter_segment_batch", status, error));
    CHECK(tokens_are(litsea_result_tokens(result, 2), "これ は"));
    litsea_result_free(result);
    litsea_segmenter_free(segmenter);

    /* A model without tags, and a text that is not UTF-8. */
    result = NULL;
    segmenter = open_model("japanese.model", NULL);
    CHECK(segmenter != NULL);
    status = litsea_segmenter_segment_with_pos(segmenter, UTF8("これ"), &result, &error);
    CHECK(failed_with(LITSEA_STATUS_POS_UNAVAILABLE, status, &error));
    status = litsea_segmenter_segment(segmenter, UTF8("\xe3\x81"), &result, &error);
    CHECK(failed_with(LITSEA_STATUS_INVALID_ARGUMENT, status, &error));
    status = litsea_segmenter_segment(NULL, UTF8("これ"), &result, &error);
    CHECK(failed_with(LITSEA_STATUS_INVALID_ARGUMENT, status, &error));
    CHECK(result == NULL);
    litsea_segmenter_free(segmenter);
    return 0;
}

static int user_dictionary(void) {
    LitseaUserDictionary *dictionary = NULL;
    LitseaSegmenter *segmenter = NULL;
    LitseaResult *result = NULL;
    LitseaError *error = NULL;
    LitseaStatus status = LITSEA_STATUS_OK;

    CHECK(litsea_user_dictionary_new(&dictionary, &error) == LITSEA_STATUS_OK);
    CHECK(litsea_user_dictionary_add(dictionary, UTF8("雪だるま"), &error) == LITSEA_STATUS_OK);
    CHECK(litsea_user_dictionary_add_with_pos(dictionary, UTF8("チャットGPT"), LITSEA_UPOS_PROPN,
                                              &error) == LITSEA_STATUS_OK);
    status = litsea_user_dictionary_add_with_pos(dictionary, UTF8("ポケモン"), LITSEA_UPOS_NONE, &error);
    CHECK(failed_with(LITSEA_STATUS_INVALID_ARGUMENT, status, &error));
    status = litsea_user_dictionary_set_gate(dictionary, 1.5, &error);
    CHECK(failed_with(LITSEA_STATUS_INVALID_ARGUMENT, status, &error));
    CHECK(litsea_user_dictionary_set_gate(dictionary, 1.0, &error) == LITSEA_STATUS_OK);

    /* The segmenter has a copy. */
    segmenter = open_model("japanese_pos.model", dictionary);
    litsea_user_dictionary_free(dictionary);
    CHECK(segmenter != NULL);
    status = litsea_segmenter_segment_with_pos(segmenter, UTF8("チャットGPTに聞く"), &result, &error);
    CHECK(succeeded("litsea_segmenter_segment_with_pos", status, error));
    CHECK(tokens_are(litsea_result_tokens(result, 0), "チャットGPT/PROPN に/ADP 聞く/VERB"));
    litsea_result_free(result);
    status = litsea_segmenter_segment(segmenter, UTF8("雪だるまを作る"), &result, &error);
    CHECK(succeeded("litsea_segmenter_segment", status, error));
    CHECK(tokens_are(litsea_result_tokens(result, 0), "雪だるま を 作る"));
    litsea_result_free(result);
    litsea_segmenter_free(segmenter);
    return 0;
}

int main(void) {
    CHECK(loading() == 0);
    CHECK(tagging() == 0);
    CHECK(user_dictionary() == 0);
    printf("segment: ok\n");
    return 0;
}

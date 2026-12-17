/* Segments a text with a model and, when the model is one for tagging, tags
 * its tokens.
 *
 *     segment <language> <model> <text>
 *
 * Prints a token per line: where it is in the text, in bytes, the token and
 * its tag. */

#include <stdio.h>
#include <string.h>

#include "litsea.h"

/* Prints the error of a call that failed, and frees it. */
static int fail(const char *what, LitseaStatus status, LitseaError *error) {
    LitseaStr message = litsea_error_message(error);
    fprintf(stderr, "%s: %s: %.*s\n", what, litsea_status_name(status), (int)message.len,
            message.ptr != NULL ? (const char *)message.ptr : "");
    litsea_error_free(error);
    return 1;
}

int main(int argc, char **argv) {
    LitseaLanguage language = 0;
    LitseaSegmenter *segmenter = NULL;
    LitseaResult *result = NULL;
    LitseaError *error = NULL;
    LitseaStatus status = LITSEA_STATUS_OK;
    LitseaTokens tokens = {NULL, 0};
    const uint8_t *text = NULL;
    size_t i = 0;

    if (argc != 4) {
        fprintf(stderr, "usage: segment <language> <model> <text>\n");
        return 2;
    }
    if (litsea_abi_version() != LITSEA_ABI_VERSION) {
        fprintf(stderr, "the library and the header do not belong together\n");
        return 1;
    }

    status = litsea_language_parse((const uint8_t *)argv[1], strlen(argv[1]), &language, &error);
    if (status != LITSEA_STATUS_OK) {
        return fail("the language", status, error);
    }
    status = litsea_segmenter_from_path(language, (const uint8_t *)argv[2], strlen(argv[2]), NULL,
                                        &segmenter, &error);
    if (status != LITSEA_STATUS_OK) {
        return fail("the model", status, error);
    }

    text = (const uint8_t *)argv[3];
    if (litsea_segmenter_has_pos(segmenter)) {
        status = litsea_segmenter_segment_with_pos(segmenter, text, strlen(argv[3]), &result, &error);
    } else {
        status = litsea_segmenter_segment(segmenter, text, strlen(argv[3]), &result, &error);
    }
    litsea_segmenter_free(segmenter);
    if (status != LITSEA_STATUS_OK) {
        return fail("the text", status, error);
    }

    tokens = litsea_result_tokens(result, 0);
    for (i = 0; i < tokens.len; i++) {
        const LitseaToken *token = &tokens.ptr[i];
        const char *tag = litsea_upos_name(token->pos);
        printf("%lu-%lu\t%.*s\t%s\n", (unsigned long)token->byte_start,
               (unsigned long)token->byte_end, (int)token->surface.len,
               (const char *)token->surface.ptr, tag != NULL ? tag : "-");
    }
    litsea_result_free(result);
    return 0;
}

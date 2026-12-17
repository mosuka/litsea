/* What the C tests of litsea-c share. */

#ifndef LITSEA_TESTS_CHECK_H
#define LITSEA_TESTS_CHECK_H

#include <stdio.h>
#include <string.h>

#include "litsea.h"

/* The function of the feature `test-hooks`, which is in no header: it panics
 * inside the guard every exported function runs in. */
LitseaStatus litsea_test_panic(LitseaError **error);

/* Fails the test, with the place and the condition, when the condition does
 * not hold. For `int main(void)` and for functions that return 0 on success. */
#define CHECK(condition)                                                    \
    do {                                                                    \
        if (!(condition)) {                                                 \
            fprintf(stderr, "%s:%d: CHECK(%s) failed\n", __FILE__, __LINE__, \
                    #condition);                                            \
            return 1;                                                       \
        }                                                                   \
    } while (0)

/* The helpers below are `static inline`, so that a test that does not use
 * one of them compiles without a warning. */

/* A string literal as the two arguments a function takes for text. (Not
 * `TEXT`, which <windows.h> defines.) */
#define UTF8(literal) (const uint8_t *)(literal), (sizeof(literal) - 1)

/* Tells whether a string of the library is the bytes of a C string. */
static inline int str_is(LitseaStr string, const char *expected) {
    size_t expected_len = strlen(expected);
    return string.ptr != NULL && string.len == expected_len &&
           memcmp(string.ptr, expected, expected_len) == 0;
}

/* Prints the error of a call, if it has one, frees it, and tells whether the
 * call succeeded. */
static inline int succeeded(const char *what, LitseaStatus status, LitseaError *error) {
    LitseaStr message = litsea_error_message(error);
    if (status == LITSEA_STATUS_OK && error == NULL) {
        return 1;
    }
    fprintf(stderr, "%s: %s: %.*s\n", what, litsea_status_name(status), (int)message.len,
            message.ptr != NULL ? (const char *)message.ptr : "");
    litsea_error_free(error);
    return 0;
}

/* Tells whether a call failed with the status, and stored an error that has
 * it and a message. Frees the error. */
static inline int failed_with(LitseaStatus expected, LitseaStatus status, LitseaError **error) {
    int as_expected = status == expected && *error != NULL &&
                      litsea_error_status(*error) == expected &&
                      litsea_error_message(*error).len > 0;
    litsea_error_free(*error);
    *error = NULL;
    return as_expected;
}

/* Loads the model `name` of the repository for Japanese. Returns NULL, after
 * printing why, when it fails. */
static inline LitseaSegmenter *open_model(const char *name, const LitseaUserDictionary *dictionary) {
    char path[4096] = {0};
    LitseaSegmenter *segmenter = NULL;
    LitseaError *error = NULL;
    LitseaStatus status = LITSEA_STATUS_OK;

    snprintf(path, sizeof(path), "%s/%s", LITSEA_TEST_MODELS, name);
    status = litsea_segmenter_from_path(LITSEA_LANGUAGE_JAPANESE, (const uint8_t *)path,
                                        strlen(path), dictionary, &segmenter, &error);
    return succeeded(path, status, error) ? segmenter : NULL;
}

/* Tells whether tokens are those given, separated by spaces, with "/TAG" after
 * a tagged one. */
static inline int tokens_are(LitseaTokens tokens, const char *expected) {
    char printed[4096] = {0};
    size_t used = 0;
    size_t i = 0;

    for (i = 0; i < tokens.len; i++) {
        const LitseaToken *token = &tokens.ptr[i];
        const char *tag = litsea_upos_name(token->pos);
        int written = snprintf(printed + used, sizeof(printed) - used, "%s%.*s%s%s",
                               i == 0 ? "" : " ", (int)token->surface.len,
                               (const char *)token->surface.ptr, tag != NULL ? "/" : "",
                               tag != NULL ? tag : "");
        if (written < 0 || (size_t)written >= sizeof(printed) - used) {
            return 0;
        }
        used += (size_t)written;
    }
    if (strcmp(printed, expected) != 0) {
        fprintf(stderr, "tokens: %s\nexpected: %s\n", printed, expected);
        return 0;
    }
    return 1;
}

#endif /* LITSEA_TESTS_CHECK_H */

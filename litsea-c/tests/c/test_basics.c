/* The versions, the names, the errors, and a panic, which must not leave the
 * library. */

#include "check.h"

int main(void) {
    LitseaError *error = NULL;
    LitseaLanguage language = 0;
    LitseaUpos tag = LITSEA_UPOS_NONE;
    LitseaFeatureSet set = 0;
    uint32_t i = 0;

    CHECK(litsea_abi_version() == LITSEA_ABI_VERSION);
    CHECK(strcmp(litsea_version(), LITSEA_VERSION) == 0);

    CHECK(strcmp(litsea_status_name(LITSEA_STATUS_POS_UNAVAILABLE), "pos_unavailable") == 0);
    CHECK(strcmp(litsea_status_name(99), "unknown") == 0);

    /* Each language and each tag is read back from its name. */
    CHECK(litsea_language_count() == LITSEA_LANGUAGE_VIETNAMESE);
    for (i = 1; i <= litsea_language_count(); i++) {
        const char *name = litsea_language_name(i);
        CHECK(name != NULL);
        CHECK(litsea_language_parse((const uint8_t *)name, strlen(name), &language, &error) ==
              LITSEA_STATUS_OK);
        CHECK(language == i);
    }
    CHECK(litsea_language_name(0) == NULL);
    for (i = LITSEA_UPOS_ADJ; i <= LITSEA_UPOS_X; i++) {
        const char *name = litsea_upos_name(i);
        CHECK(name != NULL);
        CHECK(litsea_upos_parse((const uint8_t *)name, strlen(name), &tag, &error) ==
              LITSEA_STATUS_OK);
        CHECK(tag == i);
    }
    CHECK(litsea_upos_name(LITSEA_UPOS_NONE) == NULL);
    CHECK(litsea_feature_set_parse(UTF8("fast"), &set, &error) == LITSEA_STATUS_OK);
    CHECK(set == LITSEA_DEFAULT_FEATURE_SET);
    CHECK(strcmp(litsea_feature_set_name(set), "fast") == 0);

    /* An error has the status of the call and a message. */
    CHECK(litsea_language_parse(UTF8("klingon"), &language, &error) ==
          LITSEA_STATUS_INVALID_ARGUMENT);
    CHECK(error != NULL);
    CHECK(litsea_error_status(error) == LITSEA_STATUS_INVALID_ARGUMENT);
    CHECK(litsea_error_message(error).len > 0);
    litsea_error_free(error);
    error = NULL;
    /* A caller that does not want it passes NULL. */
    CHECK(litsea_language_parse(UTF8("klingon"), &language, NULL) ==
          LITSEA_STATUS_INVALID_ARGUMENT);
    CHECK(litsea_error_status(NULL) == LITSEA_STATUS_OK);
    CHECK(litsea_error_message(NULL).ptr == NULL);
    litsea_error_free(NULL);

    /* The process goes on after a panic. */
    CHECK(litsea_test_panic(&error) == LITSEA_STATUS_PANIC);
    CHECK(litsea_error_status(error) == LITSEA_STATUS_PANIC);
    CHECK(str_is(litsea_error_message(error), "a panic forced by a test"));
    litsea_error_free(error);

    printf("basics: ok\n");
    return 0;
}

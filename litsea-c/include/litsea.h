/*
 * litsea.h: the C API of Litsea, a word segmentation and part-of-speech
 * tagging library.
 *
 * The rules every function follows:
 *
 * - An object is an opaque struct behind a pointer. A function that stores
 *   such a pointer through its `out` argument makes an object, which the
 *   caller frees with litsea_<type>_free. Freeing NULL does nothing. No other
 *   function takes the ownership of an argument.
 * - A function that can fail returns a LitseaStatus (LITSEA_STATUS_OK is 0)
 *   and takes `LitseaError **error` as its last argument. When it fails and
 *   `error` is not NULL, it stores an error object there, which the caller
 *   frees with litsea_error_free; its `out` arguments are left as they were.
 *   Nothing is kept per thread.
 * - Text goes in as a pointer and a length: UTF-8, with no NUL needed at the
 *   end. Text that is not UTF-8 is LITSEA_STATUS_INVALID_ARGUMENT. Paths are
 *   text too.
 * - Text comes out as a LitseaStr, which borrows from the object it was read
 *   from: it is valid until that object is freed, and does not end with a
 *   NUL. Only static text (a version, the name of a status, of a language or
 *   of a tag) is a `const char *`.
 * - Any thread may use or free any object. Functions that take a `const`
 *   pointer may run at the same time on the same object; the others need the
 *   caller to keep them apart, and so does freeing.
 * - A panic inside the library does not leave it: the function returns
 *   LITSEA_STATUS_PANIC, or the value its comment gives.
 *
 * The interface is experimental: it can change in a minor version of Litsea,
 * and LITSEA_ABI_VERSION changes with it. Compare litsea_abi_version() with
 * LITSEA_ABI_VERSION when the program starts.
 */

#ifndef LITSEA_H
#define LITSEA_H

/* Made by cbindgen from the sources of litsea-c (make header-litsea-c). Do not edit. */

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

/**
 * The version of Litsea this header belongs to.
 */
#define LITSEA_VERSION "0.20.0"

/**
 * The `dominance` of a two-stage trainer that the other bindings use when
 * none is given.
 */
#define LITSEA_DEFAULT_DOMINANCE 0.99

/**
 * The version of the binary interface this header describes. A library
 * agrees with the header when `litsea_abi_version` returns this value. It
 * changes when a function is removed or changes its arguments, or when a
 * struct or a constant of the header changes.
 */
#define LITSEA_ABI_VERSION 1

/**
 * Asks a training to stop. One thread passes it to the function that trains,
 * and another calls `litsea_cancel_token_cancel`. It can be used, and freed,
 * while a training that was given it runs.
 */
typedef struct LitseaCancelToken LitseaCancelToken;

/**
 * An error: the status of the failed call and a message. A function gives
 * one through its `error` argument, and `litsea_error_free` frees it.
 */
typedef struct LitseaError LitseaError;

/**
 * Writes the features of a corpus, which a trainer reads.
 */
typedef struct LitseaExtractor LitseaExtractor;

/**
 * How well a model with several classes fits its training data. Freed with
 * `litsea_multiclass_metrics_free`.
 */
typedef struct LitseaMulticlassMetrics LitseaMulticlassMetrics;

/**
 * Trains a model with any labels (averaged perceptron).
 */
typedef struct LitseaPerceptronTrainer LitseaPerceptronTrainer;

/**
 * What a segmentation gives: the tokens of each text of the call. Freed with
 * `litsea_result_free`.
 */
typedef struct LitseaResult LitseaResult;

/**
 * A model that segments texts and, when it is a model for tagging, gives
 * each token a part-of-speech tag. Several threads can use one at the same
 * time, and no call waits for another.
 */
typedef struct LitseaSegmenter LitseaSegmenter;

/**
 * Trains a segmentation model (AdaBoost).
 */
typedef struct LitseaTrainer LitseaTrainer;

/**
 * Trains a two-stage model, which segments and tags. It trains once.
 */
typedef struct LitseaTwoStageTrainer LitseaTwoStageTrainer;

/**
 * Words that a segmenter gives as one token where they occur. It is passed
 * when a segmenter is made, which takes a copy of it: it can be changed or
 * freed afterwards without a change of that segmenter.
 */
typedef struct LitseaUserDictionary LitseaUserDictionary;

/**
 * What a function that can fail returns: `LITSEA_STATUS_OK`, or the kind
 * of the failure (one of the `LITSEA_STATUS_*` constants).
 */
typedef uint32_t LitseaStatus;

/**
 * A string: `len` bytes of UTF-8 at `ptr`, with no NUL at the end.
 *
 * One the library gives is lent: it is valid until the object it was read
 * from is freed, and `ptr` is null, with a `len` of 0, when there is no
 * string. One a caller passes (the texts of a batch) is read during the call
 * alone.
 */
typedef struct LitseaStr {
    /**
     * The first byte, or null when there is no string.
     */
    const uint8_t *ptr;
    /**
     * The number of bytes.
     */
    size_t len;
} LitseaStr;

/**
 * A language: one of the `LITSEA_LANGUAGE_*` constants, which run from 1 to
 * `litsea_language_count()`. 0 is no language.
 */
typedef uint32_t LitseaLanguage;

/**
 * The numbers of a training with several classes as a whole.
 */
typedef struct LitseaMulticlassScores {
    /**
     * The share of right predictions, in percent.
     */
    double accuracy;
    /**
     * The mean of the precisions of the classes, in percent.
     */
    double macro_precision;
    /**
     * The mean of the recalls of the classes, in percent.
     */
    double macro_recall;
    /**
     * The number of instances.
     */
    size_t num_instances;
} LitseaMulticlassScores;

/**
 * The numbers of one class.
 */
typedef struct LitseaClassCount {
    /**
     * The label of the class. It is valid until the metrics are freed.
     */
    struct LitseaStr label;
    /**
     * The number of instances of the class that were predicted as it.
     */
    size_t correct;
    /**
     * The number of instances that were predicted as the class.
     */
    size_t predicted;
    /**
     * The number of instances of the class.
     */
    size_t gold;
} LitseaClassCount;

/**
 * The numbers of the classes: `len` of them at `ptr`, in the order of their
 * labels. They are valid until the metrics are freed. `ptr` is null, with a
 * `len` of 0, when there is none.
 */
typedef struct LitseaClassCounts {
    /**
     * The first class, or null when there is none.
     */
    const struct LitseaClassCount *ptr;
    /**
     * The number of classes.
     */
    size_t len;
} LitseaClassCounts;

/**
 * A part-of-speech tag of Universal Dependencies: one of the `LITSEA_UPOS_*`
 * constants. `LITSEA_UPOS_NONE` is no tag.
 */
typedef uint32_t LitseaUpos;

/**
 * A token.
 */
typedef struct LitseaToken {
    /**
     * The text of the token. It is valid until the result is freed, as the
     * result has a copy of the texts.
     */
    struct LitseaStr surface;
    /**
     * Where the token starts in the text that was passed, in bytes. The
     * tokens cover the text without gaps: the first one starts at 0, and
     * each starts where the one before it ends.
     */
    size_t byte_start;
    /**
     * Where the token ends in the text that was passed, in bytes.
     */
    size_t byte_end;
    /**
     * The tag, or `LITSEA_UPOS_NONE` when tags were not asked for.
     */
    LitseaUpos pos;
} LitseaToken;

/**
 * The tokens of one text: `len` tokens at `ptr`. They are valid until the
 * result is freed. `ptr` is null, with a `len` of 0, when there is none.
 */
typedef struct LitseaTokens {
    /**
     * The first token, or null when there is none.
     */
    const struct LitseaToken *ptr;
    /**
     * The number of tokens.
     */
    size_t len;
} LitseaTokens;

/**
 * The features the second stage of a two-stage model uses: one of the
 * `LITSEA_FEATURE_SET_*` constants.
 */
typedef uint32_t LitseaFeatureSet;

/**
 * How a corpus is written: one of the `LITSEA_CORPUS_FORMAT_*` constants.
 */
typedef uint32_t LitseaCorpusFormat;

/**
 * How well a segmentation model fits its training data: each instance is a
 * place in the corpus, and a positive is a boundary.
 */
typedef struct LitseaBinaryMetrics {
    /**
     * The share of right predictions, in percent.
     */
    double accuracy;
    /**
     * The share of right ones among the predicted boundaries, in percent.
     */
    double precision;
    /**
     * The share of the boundaries that were predicted, in percent.
     */
    double recall;
    /**
     * The number of instances.
     */
    size_t num_instances;
    /**
     * The number of boundaries that were predicted.
     */
    size_t true_positives;
    /**
     * The number of predicted boundaries that are none.
     */
    size_t false_positives;
    /**
     * The number of boundaries that were not predicted.
     */
    size_t false_negatives;
    /**
     * The number of places without a boundary that were predicted so.
     */
    size_t true_negatives;
} LitseaBinaryMetrics;

/**
 * The call succeeded.
 */
#define LITSEA_STATUS_OK 0

/**
 * An argument is not valid.
 */
#define LITSEA_STATUS_INVALID_ARGUMENT 1

/**
 * A model could not be obtained, or is not of the kind the call needs.
 */
#define LITSEA_STATUS_MODEL 2

/**
 * An input or output operation failed.
 */
#define LITSEA_STATUS_IO 3

/**
 * A model or training data could not be parsed.
 */
#define LITSEA_STATUS_PARSE 4

/**
 * The operation is not supported in this build or environment.
 */
#define LITSEA_STATUS_UNSUPPORTED 5

/**
 * Tags were asked of a segmenter whose model has none.
 */
#define LITSEA_STATUS_POS_UNAVAILABLE 6

/**
 * A failure of no other kind.
 */
#define LITSEA_STATUS_RUNTIME 7

/**
 * The library panicked, which is a bug of the library. What the call did
 * before the panic is not undone; the objects it was given can still be
 * freed.
 */
#define LITSEA_STATUS_PANIC 8

/**
 * Japanese.
 */
#define LITSEA_LANGUAGE_JAPANESE 1

/**
 * Chinese, Simplified and Traditional.
 */
#define LITSEA_LANGUAGE_CHINESE 2

/**
 * Korean.
 */
#define LITSEA_LANGUAGE_KOREAN 3

/**
 * English.
 */
#define LITSEA_LANGUAGE_ENGLISH 4

/**
 * Thai.
 */
#define LITSEA_LANGUAGE_THAI 5

/**
 * Classical Chinese.
 */
#define LITSEA_LANGUAGE_CLASSICAL_CHINESE 6

/**
 * Vietnamese.
 */
#define LITSEA_LANGUAGE_VIETNAMESE 7

/**
 * Cantonese.
 */
#define LITSEA_LANGUAGE_CANTONESE 8

/**
 * Lao.
 */
#define LITSEA_LANGUAGE_LAO 9

/**
 * French.
 */
#define LITSEA_LANGUAGE_FRENCH 10

/**
 * Classical Tibetan.
 */
#define LITSEA_LANGUAGE_CLASSICAL_TIBETAN 11

/**
 * Spanish.
 */
#define LITSEA_LANGUAGE_SPANISH 12

/**
 * Portuguese.
 */
#define LITSEA_LANGUAGE_PORTUGUESE 13

/**
 * One sentence per line, with a space between the words.
 */
#define LITSEA_CORPUS_FORMAT_PLAIN_TEXT 0

/**
 * One sentence per line, with a tab between the words, which can be or hold
 * spaces.
 */
#define LITSEA_CORPUS_FORMAT_TSV 1

/**
 * Every feature.
 */
#define LITSEA_FEATURE_SET_FULL 1

/**
 * The features of `LITSEA_FEATURE_SET_FAST` and some more.
 */
#define LITSEA_FEATURE_SET_BALANCED 2

/**
 * The fewest features.
 */
#define LITSEA_FEATURE_SET_FAST 3

/**
 * The set the other bindings use when none is given.
 */
#define LITSEA_DEFAULT_FEATURE_SET LITSEA_FEATURE_SET_FAST

/**
 * No tag: that of a token that was segmented and not tagged.
 */
#define LITSEA_UPOS_NONE 0

/**
 * Adjective.
 */
#define LITSEA_UPOS_ADJ 1

/**
 * Adposition.
 */
#define LITSEA_UPOS_ADP 2

/**
 * Adverb.
 */
#define LITSEA_UPOS_ADV 3

/**
 * Auxiliary.
 */
#define LITSEA_UPOS_AUX 4

/**
 * Coordinating conjunction.
 */
#define LITSEA_UPOS_CCONJ 5

/**
 * Determiner.
 */
#define LITSEA_UPOS_DET 6

/**
 * Interjection.
 */
#define LITSEA_UPOS_INTJ 7

/**
 * Noun.
 */
#define LITSEA_UPOS_NOUN 8

/**
 * Numeral.
 */
#define LITSEA_UPOS_NUM 9

/**
 * Particle.
 */
#define LITSEA_UPOS_PART 10

/**
 * Pronoun.
 */
#define LITSEA_UPOS_PRON 11

/**
 * Proper noun.
 */
#define LITSEA_UPOS_PROPN 12

/**
 * Punctuation.
 */
#define LITSEA_UPOS_PUNCT 13

/**
 * Subordinating conjunction.
 */
#define LITSEA_UPOS_SCONJ 14

/**
 * Symbol.
 */
#define LITSEA_UPOS_SYM 15

/**
 * Verb.
 */
#define LITSEA_UPOS_VERB 16

/**
 * Other.
 */
#define LITSEA_UPOS_X 17

#ifdef __cplusplus
extern "C" {
#endif // __cplusplus

/**
 * Makes a cancel token, and stores it in `out`.
 *
 * # Safety
 *
 * `out` and `error` are each null or a pointer the function may write
 * through.
 */
LitseaStatus litsea_cancel_token_new(struct LitseaCancelToken **out, struct LitseaError **error);

/**
 * Frees a cancel token. Null does nothing. A training it was given to goes
 * on.
 *
 * # Safety
 *
 * `token` is null or a token that was not freed.
 */
void litsea_cancel_token_free(struct LitseaCancelToken *token);

/**
 * Asks the trainings the token was given to to stop. Null does nothing.
 *
 * It is no error for them: each stops at its next check, writes the model as
 * far as it was trained, and returns `LITSEA_STATUS_OK`.
 *
 * # Safety
 *
 * `token` is null or a token that was not freed.
 */
void litsea_cancel_token_cancel(const struct LitseaCancelToken *token);

/**
 * Takes a cancellation back, so that the token can serve another training.
 * Null does nothing.
 *
 * # Safety
 *
 * `token` is null or a token that was not freed.
 */
void litsea_cancel_token_reset(const struct LitseaCancelToken *token);

/**
 * Tells whether a token is cancelled. `false` for null.
 *
 * # Safety
 *
 * `token` is null or a token that was not freed.
 */
bool litsea_cancel_token_is_cancelled(const struct LitseaCancelToken *token);

/**
 * Frees an error. Null does nothing.
 *
 * # Safety
 *
 * `error` is null or an error a function of this library gave, which was
 * not freed before.
 */
void litsea_error_free(struct LitseaError *error);

/**
 * The status of an error: the one the failed call returned.
 * `LITSEA_STATUS_OK` for null.
 *
 * # Safety
 *
 * `error` is null or an error that was not freed.
 */
LitseaStatus litsea_error_status(const struct LitseaError *error);

/**
 * The message of an error. It is valid until the error is freed. No string
 * for null.
 *
 * # Safety
 *
 * `error` is null or an error that was not freed.
 */
struct LitseaStr litsea_error_message(const struct LitseaError *error);

/**
 * The name of a status, in lower case (`"ok"`, `"invalid_argument"`,
 * `"model"`, `"io"`, `"parse"`, `"unsupported"`, `"pos_unavailable"`,
 * `"runtime"`, `"panic"`), or `"unknown"` for a value that is no status. The
 * text ends with a NUL and is static.
 */
const char *litsea_status_name(LitseaStatus status);

/**
 * The number of languages: their numbers run from 1 to it.
 */
uint32_t litsea_language_count(void);

/**
 * The name of a language (`"japanese"`), as text that ends with a NUL and is
 * static. `NULL` for a number that is no language.
 */
const char *litsea_language_name(LitseaLanguage language);

/**
 * Reads a language from its name (`"japanese"`) or its code (`"ja"`), in any
 * case, and stores it in `out`.
 *
 * # Safety
 *
 * `name` is null with a `name_len` of 0, or points to `name_len` readable
 * bytes. `out` and `error` are each null or a pointer the function may write
 * through.
 */
LitseaStatus litsea_language_parse(const uint8_t *name,
                                   size_t name_len,
                                   LitseaLanguage *out,
                                   struct LitseaError **error);

/**
 * Frees metrics, and with them their classes and labels. Null does nothing.
 *
 * # Safety
 *
 * `metrics` is null or metrics that were not freed.
 */
void litsea_multiclass_metrics_free(struct LitseaMulticlassMetrics *metrics);

/**
 * The numbers of the training as a whole. Zeros for null.
 *
 * # Safety
 *
 * `metrics` is null or metrics that were not freed.
 */
struct LitseaMulticlassScores litsea_multiclass_metrics_scores(const struct LitseaMulticlassMetrics *metrics);

/**
 * The numbers of each class. They are valid until the metrics are freed. None
 * for null.
 *
 * # Safety
 *
 * `metrics` is null or metrics that were not freed.
 */
struct LitseaClassCounts litsea_multiclass_metrics_classes(const struct LitseaMulticlassMetrics *metrics);

/**
 * Frees a result, and with it its tokens and their surfaces. Null does
 * nothing.
 *
 * # Safety
 *
 * `result` is null or a result that was not freed.
 */
void litsea_result_free(struct LitseaResult *result);

/**
 * The number of texts a result has the tokens of: 1 after the segmentation
 * of one text, and that of the texts after a batch. 0 for null.
 *
 * # Safety
 *
 * `result` is null or a result that was not freed.
 */
size_t litsea_result_len(const struct LitseaResult *result);

/**
 * The tokens of the text number `index`, from 0, of a result. They are valid
 * until the result is freed. No tokens for null, for an index past the last
 * text, and for an empty text.
 *
 * # Safety
 *
 * `result` is null or a result that was not freed.
 */
struct LitseaTokens litsea_result_tokens(const struct LitseaResult *result, size_t index);

/**
 * Loads a model from a file, and stores the segmenter in `out`.
 *
 * `language` is the language the model was trained for. `user_dictionary` is
 * copied, and can be `NULL`.
 *
 * # Safety
 *
 * `path` is null with a `path_len` of 0, or points to `path_len` readable
 * bytes. `user_dictionary` is null or a dictionary that was not freed and
 * that nothing changes during the call. `out` and `error` are each null or a
 * pointer the function may write through.
 */
LitseaStatus litsea_segmenter_from_path(LitseaLanguage language,
                                        const uint8_t *path,
                                        size_t path_len,
                                        const struct LitseaUserDictionary *user_dictionary,
                                        struct LitseaSegmenter **out,
                                        struct LitseaError **error);

/**
 * Loads a model from its bytes (the contents of a model file), and stores the
 * segmenter in `out`. The bytes are read during the call alone.
 *
 * The other arguments are those of `litsea_segmenter_from_path`.
 *
 * # Safety
 *
 * `model` is null with a `model_len` of 0, or points to `model_len` readable
 * bytes. The rest is as for `litsea_segmenter_from_path`.
 */
LitseaStatus litsea_segmenter_from_bytes(LitseaLanguage language,
                                         const uint8_t *model,
                                         size_t model_len,
                                         const struct LitseaUserDictionary *user_dictionary,
                                         struct LitseaSegmenter **out,
                                         struct LitseaError **error);

/**
 * Loads a model from a URI (a path, `file://<path>`, or an `http://` or
 * `https://` URL), and stores the segmenter in `out`. The call returns when
 * the model is there. A library built without the feature `remote_model`
 * returns `LITSEA_STATUS_UNSUPPORTED` for a URL.
 *
 * The other arguments are those of `litsea_segmenter_from_path`.
 *
 * # Safety
 *
 * `uri` is null with a `uri_len` of 0, or points to `uri_len` readable bytes.
 * The rest is as for `litsea_segmenter_from_path`.
 */
LitseaStatus litsea_segmenter_from_uri(LitseaLanguage language,
                                       const uint8_t *uri,
                                       size_t uri_len,
                                       const struct LitseaUserDictionary *user_dictionary,
                                       struct LitseaSegmenter **out,
                                       struct LitseaError **error);

/**
 * Frees a segmenter. Null does nothing. The results it gave stay valid.
 *
 * # Safety
 *
 * `segmenter` is null or a segmenter that was not freed and that no other
 * thread uses.
 */
void litsea_segmenter_free(struct LitseaSegmenter *segmenter);

/**
 * The language a segmenter was made for. 0 for null.
 *
 * # Safety
 *
 * `segmenter` is null or a segmenter that was not freed.
 */
LitseaLanguage litsea_segmenter_language(const struct LitseaSegmenter *segmenter);

/**
 * Tells whether a segmenter gives tags: whether its model is one for tagging.
 * `false` for null.
 *
 * # Safety
 *
 * `segmenter` is null or a segmenter that was not freed.
 */
bool litsea_segmenter_has_pos(const struct LitseaSegmenter *segmenter);

/**
 * Segments a text, and stores the result, which has one text, in `out`.
 *
 * # Safety
 *
 * `segmenter` is null or a segmenter that was not freed. `text` is null with
 * a `text_len` of 0, or points to `text_len` readable bytes. `out` and
 * `error` are each null or a pointer the function may write through.
 */
LitseaStatus litsea_segmenter_segment(const struct LitseaSegmenter *segmenter,
                                      const uint8_t *text,
                                      size_t text_len,
                                      struct LitseaResult **out,
                                      struct LitseaError **error);

/**
 * Segments a text and tags its tokens, and stores the result, which has one
 * text, in `out`. `LITSEA_STATUS_POS_UNAVAILABLE` when the model has no tags.
 *
 * # Safety
 *
 * As for `litsea_segmenter_segment`.
 */
LitseaStatus litsea_segmenter_segment_with_pos(const struct LitseaSegmenter *segmenter,
                                               const uint8_t *text,
                                               size_t text_len,
                                               struct LitseaResult **out,
                                               struct LitseaError **error);

/**
 * Segments several texts in one call, and stores the result, which has the
 * tokens of each text, in `out`. `texts` is an array of `texts_len` strings.
 *
 * # Safety
 *
 * `segmenter` is null or a segmenter that was not freed. `texts` is null with
 * a `texts_len` of 0, or points to `texts_len` strings, each of which is null
 * with a length of 0 or points to that many readable bytes. `out` and
 * `error` are each null or a pointer the function may write through.
 */
LitseaStatus litsea_segmenter_segment_batch(const struct LitseaSegmenter *segmenter,
                                            const struct LitseaStr *texts,
                                            size_t texts_len,
                                            struct LitseaResult **out,
                                            struct LitseaError **error);

/**
 * Segments several texts in one call and tags their tokens, and stores the
 * result in `out`. `LITSEA_STATUS_POS_UNAVAILABLE` when the model has no
 * tags.
 *
 * # Safety
 *
 * As for `litsea_segmenter_segment_batch`.
 */
LitseaStatus litsea_segmenter_segment_with_pos_batch(const struct LitseaSegmenter *segmenter,
                                                     const struct LitseaStr *texts,
                                                     size_t texts_len,
                                                     struct LitseaResult **out,
                                                     struct LitseaError **error);

/**
 * The name of a feature set (`"fast"`), as text that ends with a NUL and is
 * static. `NULL` for a number that is no set.
 */
const char *litsea_feature_set_name(LitseaFeatureSet feature_set);

/**
 * Reads a feature set from its name (`"full"`, `"balanced"`, `"fast"`), in
 * any case, and stores it in `out`.
 *
 * # Safety
 *
 * `name` is null with a `name_len` of 0, or points to `name_len` readable
 * bytes. `out` and `error` are each null or a pointer the function may write
 * through.
 */
LitseaStatus litsea_feature_set_parse(const uint8_t *name,
                                      size_t name_len,
                                      LitseaFeatureSet *out,
                                      struct LitseaError **error);

/**
 * Makes an extractor for a language, and stores it in `out`.
 *
 * # Safety
 *
 * `out` and `error` are each null or a pointer the function may write
 * through.
 */
LitseaStatus litsea_extractor_new(LitseaLanguage language,
                                  struct LitseaExtractor **out,
                                  struct LitseaError **error);

/**
 * Frees an extractor. Null does nothing.
 *
 * # Safety
 *
 * `extractor` is null or an extractor that was not freed.
 */
void litsea_extractor_free(struct LitseaExtractor *extractor);

/**
 * Reads the corpus at `corpus_path` and writes the features of a segmentation
 * model to the file `features_path`.
 *
 * With `tag_free`, the features that depend on the boundaries found before a
 * place are left out, which makes a smaller and faster model.
 *
 * # Safety
 *
 * `extractor` is null or an extractor that was not freed. Each path is null
 * with a length of 0, or points to that many readable bytes. `error` is null
 * or a pointer the function may write through.
 */
LitseaStatus litsea_extractor_extract(const struct LitseaExtractor *extractor,
                                      const uint8_t *corpus_path,
                                      size_t corpus_path_len,
                                      const uint8_t *features_path,
                                      size_t features_path_len,
                                      LitseaCorpusFormat format,
                                      bool tag_free,
                                      struct LitseaError **error);

/**
 * Reads the tagged corpus at `corpus_path` and writes the features of a
 * two-stage model, which segments and tags, to the files
 * `<output_prefix>.stage1`, `<output_prefix>.stage2` and
 * `<output_prefix>.lexicon`.
 *
 * # Safety
 *
 * As for `litsea_extractor_extract`.
 */
LitseaStatus litsea_extractor_extract_two_stage(const struct LitseaExtractor *extractor,
                                                const uint8_t *corpus_path,
                                                size_t corpus_path_len,
                                                const uint8_t *output_prefix,
                                                size_t output_prefix_len,
                                                LitseaFeatureSet feature_set,
                                                LitseaCorpusFormat format,
                                                struct LitseaError **error);

/**
 * Reads the features at `features_path`, and stores a trainer in `out`. The
 * training stops after `num_iterations` rounds, or when the best feature that
 * is left is not better than `threshold`.
 *
 * # Safety
 *
 * `features_path` is null with a `features_path_len` of 0, or points to
 * `features_path_len` readable bytes. `out` and `error` are each null or a
 * pointer the function may write through.
 */
LitseaStatus litsea_trainer_new(double threshold,
                                size_t num_iterations,
                                const uint8_t *features_path,
                                size_t features_path_len,
                                struct LitseaTrainer **out,
                                struct LitseaError **error);

/**
 * Frees a trainer. Null does nothing.
 *
 * # Safety
 *
 * `trainer` is null or a trainer that was not freed and that no other thread
 * uses.
 */
void litsea_trainer_free(struct LitseaTrainer *trainer);

/**
 * Loads a model, from a path or a URI, for the training to go on from.
 *
 * # Safety
 *
 * `trainer` is null or a trainer that was not freed and that nothing else
 * uses during the call. `model_uri` is null with a `model_uri_len` of 0, or
 * points to `model_uri_len` readable bytes. `error` is null or a pointer the
 * function may write through.
 */
LitseaStatus litsea_trainer_load_model(struct LitseaTrainer *trainer,
                                       const uint8_t *model_uri,
                                       size_t model_uri_len,
                                       struct LitseaError **error);

/**
 * Trains the model, writes it to the file `model_path`, and stores the
 * metrics in `out_metrics`, which can be `NULL`.
 *
 * `cancel` can be `NULL`. When the token is cancelled, the training stops at
 * its next round, and the model is written as far as it was trained, which is
 * no error.
 *
 * # Safety
 *
 * `trainer` is null or a trainer that was not freed and that nothing else
 * uses during the call. `cancel` is null or a token that was not freed before
 * the call. `model_path` is null with a `model_path_len` of 0, or points to
 * `model_path_len` readable bytes. `out_metrics` and `error` are each null or
 * a pointer the function may write through.
 */
LitseaStatus litsea_trainer_train(struct LitseaTrainer *trainer,
                                  const struct LitseaCancelToken *cancel,
                                  const uint8_t *model_path,
                                  size_t model_path_len,
                                  struct LitseaBinaryMetrics *out_metrics,
                                  struct LitseaError **error);

/**
 * Reads the features at `features_path`, and stores a trainer in `out`. The
 * training goes over them `num_epochs` times.
 *
 * # Safety
 *
 * As for `litsea_trainer_new`.
 */
LitseaStatus litsea_perceptron_trainer_new(size_t num_epochs,
                                           const uint8_t *features_path,
                                           size_t features_path_len,
                                           struct LitseaPerceptronTrainer **out,
                                           struct LitseaError **error);

/**
 * Frees a trainer. Null does nothing.
 *
 * # Safety
 *
 * As for `litsea_trainer_free`.
 */
void litsea_perceptron_trainer_free(struct LitseaPerceptronTrainer *trainer);

/**
 * Loads a model, from a path or a URI, for the training to go on from.
 *
 * # Safety
 *
 * As for `litsea_trainer_load_model`.
 */
LitseaStatus litsea_perceptron_trainer_load_model(struct LitseaPerceptronTrainer *trainer,
                                                  const uint8_t *model_uri,
                                                  size_t model_uri_len,
                                                  struct LitseaError **error);

/**
 * Trains the model, writes it to the file `model_path`, and stores new
 * metrics in `out_metrics`, which can be `NULL`.
 *
 * `cancel` is as for `litsea_trainer_train`; it is looked at for each
 * instance.
 *
 * # Safety
 *
 * As for `litsea_trainer_train`.
 */
LitseaStatus litsea_perceptron_trainer_train(struct LitseaPerceptronTrainer *trainer,
                                             const struct LitseaCancelToken *cancel,
                                             const uint8_t *model_path,
                                             size_t model_path_len,
                                             struct LitseaMulticlassMetrics **out_metrics,
                                             struct LitseaError **error);

/**
 * Reads the features `litsea_extractor_extract_two_stage` wrote with the
 * prefix `features_prefix`, and stores a trainer in `out`.
 *
 * `dominance` is more than 0.5 and at most 1.0: a word that has one tag in at
 * least this share of its places in the corpus always gets that tag
 * (`LITSEA_DEFAULT_DOMINANCE`).
 *
 * # Safety
 *
 * As for `litsea_trainer_new`.
 */
LitseaStatus litsea_two_stage_trainer_new(size_t num_epochs,
                                          double dominance,
                                          const uint8_t *features_prefix,
                                          size_t features_prefix_len,
                                          struct LitseaTwoStageTrainer **out,
                                          struct LitseaError **error);

/**
 * Frees a trainer. Null does nothing.
 *
 * # Safety
 *
 * As for `litsea_trainer_free`.
 */
void litsea_two_stage_trainer_free(struct LitseaTwoStageTrainer *trainer);

/**
 * Tells whether a trainer can still train: `false` once it has, and for null.
 *
 * # Safety
 *
 * `trainer` is null or a trainer that was not freed and that does not train
 * during the call.
 */
bool litsea_two_stage_trainer_is_available(const struct LitseaTwoStageTrainer *trainer);

/**
 * Trains the two stages, writes the model to the file `model_path`, and
 * stores new metrics of the segmentation in `out_stage1` and of the tagging
 * in `out_stage2`, each of which can be `NULL`.
 *
 * A second call returns `LITSEA_STATUS_INVALID_ARGUMENT`: make a new trainer
 * to train again. `cancel` is as for `litsea_perceptron_trainer_train`.
 *
 * # Safety
 *
 * As for `litsea_trainer_train`.
 */
LitseaStatus litsea_two_stage_trainer_train(struct LitseaTwoStageTrainer *trainer,
                                            const struct LitseaCancelToken *cancel,
                                            const uint8_t *model_path,
                                            size_t model_path_len,
                                            struct LitseaMulticlassMetrics **out_stage1,
                                            struct LitseaMulticlassMetrics **out_stage2,
                                            struct LitseaError **error);

/**
 * The name of a tag (`"NOUN"`), as text that ends with a NUL and is static.
 * `NULL` for `LITSEA_UPOS_NONE` and for a number that is no tag.
 */
const char *litsea_upos_name(LitseaUpos tag);

/**
 * Reads a tag from its name (`"NOUN"`) and stores it in `out`.
 *
 * # Safety
 *
 * `name` is null with a `name_len` of 0, or points to `name_len` readable
 * bytes. `out` and `error` are each null or a pointer the function may write
 * through.
 */
LitseaStatus litsea_upos_parse(const uint8_t *name,
                               size_t name_len,
                               LitseaUpos *out,
                               struct LitseaError **error);

/**
 * Makes a user dictionary without words, and stores it in `out`.
 *
 * # Safety
 *
 * `out` and `error` are each null or a pointer the function may write
 * through.
 */
LitseaStatus litsea_user_dictionary_new(struct LitseaUserDictionary **out,
                                        struct LitseaError **error);

/**
 * Frees a user dictionary. Null does nothing.
 *
 * # Safety
 *
 * `dictionary` is null or a dictionary that was not freed.
 */
void litsea_user_dictionary_free(struct LitseaUserDictionary *dictionary);

/**
 * Adds a word. A word of one character or less is left out: it has no inside
 * to keep together. A word that is there already keeps its tag.
 *
 * # Safety
 *
 * `dictionary` is null or a dictionary that was not freed and that nothing
 * else uses during the call. `word` is null with a `word_len` of 0, or points
 * to `word_len` readable bytes. `error` is null or a pointer the function may
 * write through.
 */
LitseaStatus litsea_user_dictionary_add(struct LitseaUserDictionary *dictionary,
                                        const uint8_t *word,
                                        size_t word_len,
                                        struct LitseaError **error);

/**
 * Adds a word with a tag, which its tokens get when a text is tagged. The tag
 * replaces the one of a word that is there already. A word of one character
 * changes no boundary: it only gives its tag to a token that is this
 * character.
 *
 * # Safety
 *
 * As for `litsea_user_dictionary_add`.
 */
LitseaStatus litsea_user_dictionary_add_with_pos(struct LitseaUserDictionary *dictionary,
                                                 const uint8_t *word,
                                                 size_t word_len,
                                                 LitseaUpos pos,
                                                 struct LitseaError **error);

/**
 * Sets the gate, from 0.0 to 1.0: a word is applied only where the model is
 * not too sure of the boundaries it changes. At 0.0 a word is applied only
 * where the model agrees, and at 1.0, or without a gate, wherever it occurs.
 *
 * # Safety
 *
 * `dictionary` is null or a dictionary that was not freed and that nothing
 * else uses during the call. `error` is null or a pointer the function may
 * write through.
 */
LitseaStatus litsea_user_dictionary_set_gate(struct LitseaUserDictionary *dictionary,
                                             double gate,
                                             struct LitseaError **error);

/**
 * The version of Litsea, as text that ends with a NUL (for example
 * `"1.2.3"`), which is `LITSEA_VERSION` of the header the library was built
 * with. The text is static.
 */
const char *litsea_version(void);

/**
 * The version of the binary interface of the library. A program compares it
 * with `LITSEA_ABI_VERSION` of the header it was compiled with, and does not
 * use a library that returns another value.
 */
uint32_t litsea_abi_version(void);

#ifdef __cplusplus
}  // extern "C"
#endif  // __cplusplus

#endif  /* LITSEA_H */

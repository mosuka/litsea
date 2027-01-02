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
 * The version of the binary interface this header describes. A library
 * agrees with the header when `litsea_abi_version` returns this value. It
 * changes when a function is removed or changes its arguments, or when a
 * struct or a constant of the header changes.
 */
#define LITSEA_ABI_VERSION 2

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
 * How well a model with several classes fits its training data. Freed with
 * `litsea_multiclass_metrics_free`.
 */
typedef struct LitseaMulticlassMetrics LitseaMulticlassMetrics;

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
 * What separates the words of a corpus, which has one sentence per line: one
 * of the `LITSEA_CORPUS_FORMAT_*` constants.
 */
typedef uint32_t LitseaCorpusFormat;

/**
 * How `litsea_train_segmentation` trains. Take the defaults from
 * `litsea_segmentation_options_default`, and change what you need.
 */
typedef struct LitseaSegmentationOptions {
    /**
     * How many times to go through the corpora.
     */
    size_t epochs;
    /**
     * How many features to keep, those with the largest weights. The model
     * is then trained a second time, with these alone. 0 keeps all of them.
     */
    size_t prune;
    /**
     * How the corpora are written.
     */
    LitseaCorpusFormat format;
    /**
     * Whether to leave out the features that read the boundaries decided
     * before. The model is then faster, and for a language written with
     * spaces about as good.
     */
    bool tag_free;
} LitseaSegmentationOptions;

/**
 * The features of the tagger of a POS model: one of the
 * `LITSEA_FEATURE_SET_*` constants.
 */
typedef uint32_t LitseaFeatureSet;

/**
 * How `litsea_train_pos` trains. Take the defaults from
 * `litsea_pos_options_default`, and change what you need.
 */
typedef struct LitseaPosOptions {
    /**
     * How many times to go through the corpora.
     */
    size_t epochs;
    /**
     * The share of its occurrences, more than 0.5 and at most 1.0, that the
     * most frequent tag of a word needs for the word to be tagged without
     * the classifier.
     */
    double dominance;
    /**
     * The features of the tagger.
     */
    LitseaFeatureSet feature_set;
    /**
     * How the corpora are written.
     */
    LitseaCorpusFormat format;
} LitseaPosOptions;

/**
 * How `litsea_train_adaboost` trains. Take the defaults from
 * `litsea_adaboost_options_default`, and change what you need.
 */
typedef struct LitseaAdaBoostOptions {
    /**
     * The largest number of rounds.
     */
    size_t iterations;
    /**
     * The training stops when no feature is better than chance by this much.
     */
    double threshold;
    /**
     * How the corpora are written.
     */
    LitseaCorpusFormat format;
    /**
     * As in `LitseaSegmentationOptions`.
     */
    bool tag_free;
} LitseaAdaBoostOptions;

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
 * Russian.
 */
#define LITSEA_LANGUAGE_RUSSIAN 14

/**
 * German.
 */
#define LITSEA_LANGUAGE_GERMAN 15

/**
 * Persian.
 */
#define LITSEA_LANGUAGE_PERSIAN 16

/**
 * Indonesian.
 */
#define LITSEA_LANGUAGE_INDONESIAN 17

/**
 * Hebrew.
 */
#define LITSEA_LANGUAGE_HEBREW 18

/**
 * Turkish.
 */
#define LITSEA_LANGUAGE_TURKISH 19

/**
 * Romanian.
 */
#define LITSEA_LANGUAGE_ROMANIAN 20

/**
 * Dutch.
 */
#define LITSEA_LANGUAGE_DUTCH 21

/**
 * Czech.
 */
#define LITSEA_LANGUAGE_CZECH 22

/**
 * Italian.
 */
#define LITSEA_LANGUAGE_ITALIAN 23

/**
 * Hindi.
 */
#define LITSEA_LANGUAGE_HINDI 24

/**
 * Arabic.
 */
#define LITSEA_LANGUAGE_ARABIC 25

/**
 * Afrikaans.
 */
#define LITSEA_LANGUAGE_AFRIKAANS 26

/**
 * Marathi.
 */
#define LITSEA_LANGUAGE_MARATHI 27

/**
 * Polish.
 */
#define LITSEA_LANGUAGE_POLISH 28

/**
 * Read it from each file: a corpus with a tab is separated by tabs.
 */
#define LITSEA_CORPUS_FORMAT_AUTO 0

/**
 * A space.
 */
#define LITSEA_CORPUS_FORMAT_SPACE 1

/**
 * A tab. A word can be or hold a space.
 */
#define LITSEA_CORPUS_FORMAT_TSV 2

/**
 * Every feature: the best quality.
 */
#define LITSEA_FEATURE_SET_FULL 1

/**
 * The features of `LITSEA_FEATURE_SET_FAST` and some more.
 */
#define LITSEA_FEATURE_SET_BALANCED 2

/**
 * The fewest features: the best throughput.
 */
#define LITSEA_FEATURE_SET_FAST 3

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
 * The model says what language it is for, and whether it gives tags.
 * `user_dictionary` is copied, and can be `NULL`.
 *
 * # Safety
 *
 * `path` is null with a `path_len` of 0, or points to `path_len` readable
 * bytes. `user_dictionary` is null or a dictionary that was not freed and
 * that nothing changes during the call. `out` and `error` are each null or a
 * pointer the function may write through.
 */
LitseaStatus litsea_segmenter_from_path(const uint8_t *path,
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
LitseaStatus litsea_segmenter_from_bytes(const uint8_t *model,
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
LitseaStatus litsea_segmenter_from_uri(const uint8_t *uri,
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
 * The language of the model of a segmenter. 0 for null.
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
 * The options `litsea_train_segmentation` uses for `NULL`.
 */
struct LitseaSegmentationOptions litsea_segmentation_options_default(void);

/**
 * The options `litsea_train_pos` uses for `NULL`.
 */
struct LitseaPosOptions litsea_pos_options_default(void);

/**
 * The options `litsea_train_adaboost` uses for `NULL`.
 */
struct LitseaAdaBoostOptions litsea_adaboost_options_default(void);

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
 * Trains a segmentation model with an averaged perceptron, and writes it to
 * the file `model_path`. The bundled segmentation models are trained this
 * way.
 *
 * `corpora` is an array of `corpora_len` paths of corpus files, trained on in
 * this order. `options` can be `NULL`, for the defaults. New metrics of the
 * model on the corpora, with the classes `B` (a word starts here) and `O`,
 * are stored in `out_metrics`, which can be `NULL`.
 *
 * `cancel` can be `NULL`. When the token is cancelled, the training stops
 * soon, and the model is written as far as it was trained, which is no error.
 * When it has learned nothing by then, no model is written, and the function
 * returns `LITSEA_STATUS_RUNTIME`.
 *
 * A model that is in the place of the new one stays until that is complete. A
 * file that is no model is not replaced: `LITSEA_STATUS_INVALID_ARGUMENT`.
 *
 * # Safety
 *
 * `corpora` is null with a `corpora_len` of 0, or points to `corpora_len`
 * strings, each of which is null with a length of 0 or points to that many
 * readable bytes. `model_path` is null with a `model_path_len` of 0, or
 * points to `model_path_len` readable bytes. `options` is null or points to
 * options. `cancel` is null or a token that was not freed before the call.
 * `out_metrics` and `error` are each null or a pointer the function may write
 * through.
 */
LitseaStatus litsea_train_segmentation(LitseaLanguage language,
                                       const struct LitseaStr *corpora,
                                       size_t corpora_len,
                                       const uint8_t *model_path,
                                       size_t model_path_len,
                                       const struct LitseaSegmentationOptions *options,
                                       const struct LitseaCancelToken *cancel,
                                       struct LitseaMulticlassMetrics **out_metrics,
                                       struct LitseaError **error);

/**
 * Trains a model that segments and tags, and writes it to the file
 * `model_path`. Every word of the corpora must have a UPOS tag (`word/NOUN`).
 *
 * New metrics of the boundaries are stored in `out_stage1`, and of the tags
 * in `out_stage2`, each of which can be `NULL`. The rest is as for
 * `litsea_train_segmentation`.
 *
 * # Safety
 *
 * As for `litsea_train_segmentation`.
 */
LitseaStatus litsea_train_pos(LitseaLanguage language,
                              const struct LitseaStr *corpora,
                              size_t corpora_len,
                              const uint8_t *model_path,
                              size_t model_path_len,
                              const struct LitseaPosOptions *options,
                              const struct LitseaCancelToken *cancel,
                              struct LitseaMulticlassMetrics **out_stage1,
                              struct LitseaMulticlassMetrics **out_stage2,
                              struct LitseaError **error);

/**
 * Trains a segmentation model by boosting (AdaBoost), one feature per round,
 * and writes it to the file `model_path`. It is better than the other
 * training for a model of a few kilobytes.
 *
 * `base_model` is a model to go on from, a path or a URI as for
 * `litsea_segmenter_from_uri`, or `NULL` with a `base_model_len` of 0. It must
 * come from this function: any other model, as the bundled ones, gets worse.
 *
 * The metrics of the model on the corpora are stored in `out_metrics`, which
 * can be `NULL`. `cancel` is looked at once per round. The rest is as for
 * `litsea_train_segmentation`.
 *
 * # Safety
 *
 * `base_model` is null with a `base_model_len` of 0, or points to
 * `base_model_len` readable bytes. The rest is as for
 * `litsea_train_segmentation`.
 */
LitseaStatus litsea_train_adaboost(LitseaLanguage language,
                                   const struct LitseaStr *corpora,
                                   size_t corpora_len,
                                   const uint8_t *model_path,
                                   size_t model_path_len,
                                   const struct LitseaAdaBoostOptions *options,
                                   const uint8_t *base_model,
                                   size_t base_model_len,
                                   const struct LitseaCancelToken *cancel,
                                   struct LitseaBinaryMetrics *out_metrics,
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

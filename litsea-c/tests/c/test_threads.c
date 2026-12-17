/* Any thread may use or free any object: eight threads segment with one
 * segmenter at the same time, each result is freed by another thread than the
 * one that made it, and the segmenter is freed by a thread that did not load
 * it. */

#include "check.h"
#include "thread.h"

#define THREADS 8
#define ROUNDS 50

/* What a thread works on. */
typedef struct Work {
    const LitseaSegmenter *segmenter;
    LitseaResult *results[ROUNDS];
} Work;

static int segment_rounds(Work *work) {
    int round = 0;

    for (round = 0; round < ROUNDS; round++) {
        CHECK(litsea_segmenter_segment_with_pos(work->segmenter, UTF8("これはテストです。"),
                                                &work->results[round], NULL) == LITSEA_STATUS_OK);
    }
    return 0;
}

static THREAD_RETURN segment_thread(void *argument) {
    return THREAD_RESULT(segment_rounds((Work *)argument));
}

static THREAD_RETURN free_thread(void *argument) {
    litsea_segmenter_free((LitseaSegmenter *)argument);
    return THREAD_RESULT(0);
}

int main(void) {
    static Work works[THREADS];
    Thread threads[THREADS];
    Thread freeing;
    LitseaSegmenter *segmenter = open_model("japanese_pos.model", NULL);
    int i = 0;
    int round = 0;

    CHECK(segmenter != NULL);
    for (i = 0; i < THREADS; i++) {
        works[i].segmenter = segmenter;
        CHECK(thread_start(&threads[i], segment_thread, &works[i]) == 0);
    }
    for (i = 0; i < THREADS; i++) {
        CHECK(thread_join(threads[i]) == 0);
    }
    CHECK(thread_start(&freeing, free_thread, segmenter) == 0);
    CHECK(thread_join(freeing) == 0);
    /* The results outlive the segmenter. */
    for (i = 0; i < THREADS; i++) {
        for (round = 0; round < ROUNDS; round++) {
            CHECK(tokens_are(litsea_result_tokens(works[i].results[round], 0),
                             "これ/PRON は/ADP テスト/NOUN です/AUX 。/PUNCT"));
            litsea_result_free(works[i].results[round]);
        }
    }
    printf("threads: ok\n");
    return 0;
}

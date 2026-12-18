package io.github.mosuka.litsea;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.ExecutionException;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;
import java.util.concurrent.TimeUnit;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.Timeout;

/** One segmenter used by several threads at once, and closed while they use it. */
class SegmenterThreadTest {
  private static final int THREADS = 8;

  private static final List<String> TEXTS =
      List.of("東京都に住んでいます。", "すもももももももものうち。", "これはテストです。", "今日はいい天気ですね。");

  @Test
  @Timeout(120)
  void threadsSharingASegmenterGetWhatOneThreadGets() throws Exception {
    try (Segmenter segmenter =
        Segmenter.open(Language.JAPANESE, TestSupport.model("japanese_pos.model"))) {
      List<List<Token>> expected = new ArrayList<>();
      for (String text : TEXTS) {
        expected.add(segmenter.segmentWithPos(text));
      }
      ExecutorService executor = Executors.newFixedThreadPool(THREADS);
      try {
        CountDownLatch start = new CountDownLatch(1);
        List<Future<?>> calls = new ArrayList<>();
        for (int t = 0; t < THREADS; t++) {
          int first = t;
          calls.add(
              executor.submit(() -> {
                start.await();
                for (int i = 0; i < 500; i++) {
                  int n = (first + i) % TEXTS.size();
                  assertEquals(expected.get(n), segmenter.segmentWithPos(TEXTS.get(n)));
                }
                return null;
              }));
        }
        start.countDown();
        for (Future<?> call : calls) {
          call.get(1, TimeUnit.MINUTES);
        }
      } finally {
        executor.shutdownNow();
      }
    }
  }

  /**
   * A close while threads segment does not free the segmenter under them: each call either ends
   * with its tokens or is refused with an {@link IllegalStateException}, and a call after the close
   * is refused.
   */
  @Test
  @Timeout(120)
  void aCloseDuringCallsLetsThemEnd() throws Exception {
    Segmenter segmenter = Segmenter.open(Language.JAPANESE, TestSupport.model("japanese.model"));
    String text = "東京都に住んでいます。".repeat(200);
    List<String> expected = segmenter.segment(text);
    ExecutorService executor = Executors.newFixedThreadPool(THREADS);
    try {
      CountDownLatch running = new CountDownLatch(THREADS);
      List<Future<Integer>> calls = new ArrayList<>();
      for (int t = 0; t < THREADS; t++) {
        calls.add(
            executor.submit(() -> {
              running.countDown();
              int ended = 0;
              while (true) {
                try {
                  assertEquals(expected, segmenter.segment(text));
                  ended++;
                } catch (IllegalStateException closed) {
                  return ended;
                }
              }
            }));
      }
      running.await();
      Thread.sleep(200);
      segmenter.close();
      int ended = 0;
      for (Future<Integer> call : calls) {
        try {
          ended += call.get(1, TimeUnit.MINUTES);
        } catch (ExecutionException e) {
          throw new AssertionError("a call failed after the close", e.getCause());
        }
      }
      assertTrue(ended > 0, "no call ended before the close");
    } finally {
      executor.shutdownNow();
    }
  }
}

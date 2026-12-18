package io.github.mosuka.litsea;

import java.lang.ref.Cleaner;
import java.util.concurrent.locks.ReentrantLock;
import java.util.function.LongFunction;
import org.jspecify.annotations.Nullable;

/**
 * The handle of a trainer and the lock of its calls: a call changes the trainer (loading a model,
 * training), so the calls on one trainer take turns. {@link #close} does not wait for them: a
 * training that is running keeps the trainer, as {@link NativeHandle} does.
 */
final class TrainerHandle {
  /** A training: the address of the trainer and of the token, and the metrics it gives. */
  @FunctionalInterface
  interface Training {
    byte[] train(long trainer, long cancel);
  }

  private final NativeHandle handle;
  private final Cleaner.Cleanable cleanable;
  private final ReentrantLock lock = new ReentrantLock();

  /** The handle of a trainer the native library made, closed when its owner is unreachable. */
  TrainerHandle(Object owner, long address, NativeHandle.Free free) {
    this.handle = new NativeHandle(address, free, "trainer");
    this.cleanable = handle.register(owner);
  }

  /**
   * Calls the library with the address, in turn with the other calls.
   *
   * @throws IllegalStateException the trainer is closed
   */
  <T> T call(LongFunction<T> call) {
    lock.lock();
    try {
      return handle.apply(call);
    } finally {
      lock.unlock();
    }
  }

  /**
   * Trains with a token, or with a token of its own when {@code cancel} is null.
   *
   * @throws IllegalStateException the trainer or the token is closed
   */
  byte[] train(@Nullable CancelToken cancel, Training training) {
    if (cancel == null) {
      try (CancelToken own = new CancelToken()) {
        return train(own, training);
      }
    }
    NativeHandle token = cancel.handle();
    return call(trainer -> token.apply(address -> training.train(trainer, address)));
  }

  /** Closes the trainer, now or when its running call returns. */
  void close() {
    cleanable.clean();
  }

  /** Whether a call holds the turn of the trainer, for the tests. */
  boolean isCalled() {
    return lock.isLocked();
  }
}

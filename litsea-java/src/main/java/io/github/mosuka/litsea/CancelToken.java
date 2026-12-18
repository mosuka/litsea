package io.github.mosuka.litsea;

import java.lang.ref.Cleaner;

/**
 * A token that stops a training early: pass it to {@code train}, and call {@link #cancel()} from
 * another thread. The AdaBoost trainer checks it once per round, the perceptron trainers per epoch
 * and per instance.
 *
 * <p>A token can be passed to several trainings; {@link #reset()} makes a cancelled token usable
 * again. Its methods may be called from any thread. A token that is not closed is freed when it is
 * no longer reachable.
 */
public final class CancelToken implements AutoCloseable {
  private final NativeHandle handle;
  private final Cleaner.Cleanable cleanable;

  /** A token in the state that lets a training run. */
  public CancelToken() {
    this.handle = new NativeHandle(Native.cancelNew(), Native::cancelFree, "cancel token");
    this.cleanable = handle.register(this);
  }

  /**
   * Asks the trainings that use this token to stop.
   *
   * @throws IllegalStateException the token is closed
   */
  public void cancel() {
    handle.accept(Native::cancelCancel);
  }

  /**
   * Lets the trainings that use this token run again.
   *
   * @throws IllegalStateException the token is closed
   */
  public void reset() {
    handle.accept(Native::cancelReset);
  }

  /**
   * Whether {@link #cancel()} was called since the token was made or reset.
   *
   * @return whether the token is cancelled
   * @throws IllegalStateException the token is closed
   */
  public boolean isCancelled() {
    return handle.apply(Native::cancelIsCancelled);
  }

  /** Frees the token, now or when the training that uses it returns. */
  @Override
  public void close() {
    cleanable.clean();
  }

  /** The handle, for a training. */
  NativeHandle handle() {
    return handle;
  }
}

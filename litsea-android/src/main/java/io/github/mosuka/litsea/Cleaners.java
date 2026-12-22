package io.github.mosuka.litsea;

import java.lang.ref.PhantomReference;
import java.lang.ref.ReferenceQueue;
import java.util.Set;
import java.util.concurrent.ConcurrentHashMap;

/**
 * Runs an action when an object is no longer reachable, as {@code java.lang.ref.Cleaner} does,
 * which Android has only from API level 33. (The desktop library has a class of the same name of
 * its own, which uses it.)
 */
final class Cleaners {
  /** The references whose owner is no longer reachable. */
  private static final ReferenceQueue<Object> QUEUE = new ReferenceQueue<>();

  /**
   * The references whose action has not run: the collector enqueues a reference only while it is
   * itself reachable.
   */
  private static final Set<Reference> PENDING = ConcurrentHashMap.newKeySet();

  static {
    Thread thread = new Thread(Cleaners::run, "litsea-cleaner");
    thread.setDaemon(true);
    thread.start();
  }

  private Cleaners() {}

  /**
   * Runs an action once, when the owner is no longer reachable or when the {@link Cleanable} is
   * cleaned.
   *
   * @param owner the object; the action must not refer to it
   * @param action the action
   * @return what runs the action now
   */
  static Cleanable register(Object owner, Runnable action) {
    Reference reference = new Reference(owner, action);
    PENDING.add(reference);
    return reference;
  }

  /** The thread: runs the actions of the owners the collector finds unreachable. */
  private static void run() {
    while (true) {
      try {
        ((Reference) QUEUE.remove()).clean();
      } catch (Throwable e) {
        // As with java.lang.ref.Cleaner, an action that fails does not end the thread, nor the
        // app: nobody could catch the failure here.
      }
    }
  }

  /** An action and the owner it waits for. */
  private static final class Reference extends PhantomReference<Object> implements Cleanable {
    private final Runnable action;

    Reference(Object owner, Runnable action) {
      super(owner, QUEUE);
      this.action = action;
    }

    @Override
    public void clean() {
      if (PENDING.remove(this)) {
        clear();
        action.run();
      }
    }
  }
}

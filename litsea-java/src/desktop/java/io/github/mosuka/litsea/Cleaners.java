package io.github.mosuka.litsea;

import java.lang.ref.Cleaner;

/**
 * Runs an action when an object is no longer reachable: on the desktop, the {@link Cleaner} of
 * Java. The Android library has a class of the same name of its own (litsea-android), as Android
 * has no {@code Cleaner} below API level 33.
 */
final class Cleaners {
  private static final Cleaner CLEANER = Cleaner.create();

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
    return CLEANER.register(owner, action)::clean;
  }
}

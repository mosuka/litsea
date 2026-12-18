/**
 * Litsea, an extremely compact word segmenter and part-of-speech tagger, for Java and the other
 * languages of the JVM.
 *
 * <p>Load a model with {@link io.github.mosuka.litsea.Segmenter}, segment and tag texts with it,
 * and train models with {@link io.github.mosuka.litsea.FeatureExtractor} and the trainers.
 *
 * <p>The library calls Litsea through a native library, which the jar carries for each platform it
 * supports and loads when it is first used. On Java 24 and later, a program that uses it enables
 * the native access of its module, or the JVM warns: {@code --enable-native-access=ALL-UNNAMED} on
 * the class path, or {@code --enable-native-access=io.github.mosuka.litsea} on the module path.
 *
 * <p>Every type of this package is non-null unless it is annotated otherwise.
 */
@NullMarked
package io.github.mosuka.litsea;

import org.jspecify.annotations.NullMarked;

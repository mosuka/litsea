package io.github.mosuka.litsea;

import java.nio.BufferUnderflowException;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.charset.StandardCharsets;
import java.util.HashMap;
import java.util.Map;
import org.jspecify.annotations.Nullable;

/**
 * Reads the metrics of a training from the bytes the native library gives (the format is in {@code
 * litsea-java/src/train.rs}), in little-endian order.
 */
final class MetricsReader {
  private final ByteBuffer buffer;

  private MetricsReader(byte[] bytes) {
    this.buffer = ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN);
  }

  /** The metrics of {@link Trainer#trainAdaBoost}. */
  static BinaryMetrics binary(byte[] bytes) {
    MetricsReader reader = new MetricsReader(bytes);
    try {
      BinaryMetrics metrics =
          new BinaryMetrics(
              reader.buffer.getDouble(),
              reader.buffer.getDouble(),
              reader.buffer.getDouble(),
              reader.buffer.getLong(),
              reader.buffer.getLong(),
              reader.buffer.getLong(),
              reader.buffer.getLong(),
              reader.buffer.getLong());
      reader.end();
      return metrics;
    } catch (BufferUnderflowException e) {
      throw reader.malformed(e);
    }
  }

  /** The metrics of {@link Trainer#trainSegmentation}. */
  static MulticlassMetrics multiclass(byte[] bytes) {
    MetricsReader reader = new MetricsReader(bytes);
    try {
      MulticlassMetrics metrics = reader.multiclass();
      reader.end();
      return metrics;
    } catch (BufferUnderflowException e) {
      throw reader.malformed(e);
    }
  }

  /** The metrics of {@link Trainer#trainPos}. */
  static TwoStageMetrics twoStage(byte[] bytes) {
    MetricsReader reader = new MetricsReader(bytes);
    try {
      TwoStageMetrics metrics = new TwoStageMetrics(reader.multiclass(), reader.multiclass());
      reader.end();
      return metrics;
    } catch (BufferUnderflowException e) {
      throw reader.malformed(e);
    }
  }

  private MulticlassMetrics multiclass() {
    double accuracy = buffer.getDouble();
    double macroPrecision = buffer.getDouble();
    double macroRecall = buffer.getDouble();
    long numInstances = buffer.getLong();
    int classes = buffer.getInt();
    if (classes < 0) {
      throw malformed(null);
    }
    Map<String, Long> correct = new HashMap<>();
    Map<String, Long> predicted = new HashMap<>();
    Map<String, Long> gold = new HashMap<>();
    for (int i = 0; i < classes; i++) {
      int length = buffer.getInt();
      if (length < 0 || length > buffer.remaining()) {
        throw malformed(null);
      }
      byte[] label = new byte[length];
      buffer.get(label);
      String name = new String(label, StandardCharsets.UTF_8);
      correct.put(name, buffer.getLong());
      predicted.put(name, buffer.getLong());
      gold.put(name, buffer.getLong());
    }
    return new MulticlassMetrics(
        accuracy, macroPrecision, macroRecall, numInstances, correct, predicted, gold);
  }

  /** Checks that every byte was read. */
  private void end() {
    if (buffer.hasRemaining()) {
      throw malformed(null);
    }
  }

  private LitseaException malformed(@Nullable BufferUnderflowException cause) {
    LitseaException error =
        new LitseaException(
            LitseaException.Kind.RUNTIME,
            "The native library gave metrics this library cannot read");
    if (cause != null) {
      error.initCause(cause);
    }
    return error;
  }
}

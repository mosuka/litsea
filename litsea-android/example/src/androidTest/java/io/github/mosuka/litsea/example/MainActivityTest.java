package io.github.mosuka.litsea.example;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertTrue;

import android.app.Activity;
import android.app.Instrumentation;
import android.content.Intent;
import android.view.View;
import android.widget.TextView;
import androidx.test.ext.junit.runners.AndroidJUnit4;
import androidx.test.platform.app.InstrumentationRegistry;
import org.junit.Test;
import org.junit.runner.RunWith;

/** The app shrunk by R8 loads the library and tags: the rules of the AAR keep what it needs. */
@RunWith(AndroidJUnit4.class)
public class MainActivityTest {
  @Test
  public void theShrunkAppTags() throws InterruptedException {
    Instrumentation instrumentation = InstrumentationRegistry.getInstrumentation();
    Intent intent =
        new Intent(Intent.ACTION_MAIN)
            .setClassName(
                instrumentation.getTargetContext(), "io.github.mosuka.litsea.example.MainActivity")
            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
    Activity activity = instrumentation.startActivitySync(intent);
    TextView view = activity.findViewById(android.R.id.text1);
    String[] shown = {""};
    long deadline = System.nanoTime() + 30_000_000_000L;
    while (shown[0].isEmpty() && System.nanoTime() < deadline) {
      Thread.sleep(50);
      instrumentation.runOnMainSync(() -> shown[0] = view.getText().toString());
    }
    assertEquals("0-2 これ PRON\n2-3 は ADP\n3-6 テスト NOUN\n6-8 です AUX\n8-9 。 PUNCT", shown[0]);

    // Android 15 and later draw an app under the bars of the system: the first line is below them.
    int id = activity.getResources().getIdentifier("action_bar_container", "id", "android");
    View bar = activity.findViewById(id);
    int[] barAt = new int[2];
    int[] viewAt = new int[2];
    instrumentation.runOnMainSync(() -> {
      bar.getLocationOnScreen(barAt);
      view.getLocationOnScreen(viewAt);
    });
    int barBottom = barAt[1] + bar.getHeight();
    int textTop = viewAt[1] + view.getTotalPaddingTop();
    assertTrue(
        "the text starts at " + textTop + ", under the bar, which ends at " + barBottom,
        textTop >= barBottom);
  }
}

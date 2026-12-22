package io.github.mosuka.litsea.example;

import static org.junit.Assert.assertEquals;

import android.app.Activity;
import android.app.Instrumentation;
import android.content.Intent;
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
  }
}

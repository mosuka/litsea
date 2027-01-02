package io.github.mosuka.litsea.example.test;

import android.os.SystemClock;
import androidx.test.ext.junit.runners.AndroidJUnit4;
import androidx.test.platform.app.InstrumentationRegistry;
import java.io.IOException;
import org.junit.Test;
import org.junit.runner.RunWith;

/** The server of the tests itself. */
@RunWith(AndroidJUnit4.class)
public class ModelServerTest {
  /** As {@link DemoTest} does from one test to the next; the port was in use now and then. */
  @Test
  public void aServerStartsRightAfterAnother() throws IOException {
    for (int i = 0; i < 500; i++) {
      try (ModelServer server =
          new ModelServer(InstrumentationRegistry.getInstrumentation().getContext().getAssets())) {
        // Its thread is to wait for a request by now.
        SystemClock.sleep(2);
      }
    }
  }
}

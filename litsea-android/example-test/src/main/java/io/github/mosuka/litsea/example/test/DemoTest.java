package io.github.mosuka.litsea.example.test;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertNotNull;
import static org.junit.Assert.assertNull;
import static org.junit.Assert.assertTrue;

import android.content.Context;
import android.content.Intent;
import android.os.RemoteException;
import android.os.SystemClock;
import androidx.test.ext.junit.runners.AndroidJUnit4;
import androidx.test.platform.app.InstrumentationRegistry;
import androidx.test.uiautomator.By;
import androidx.test.uiautomator.BySelector;
import androidx.test.uiautomator.Direction;
import androidx.test.uiautomator.UiDevice;
import androidx.test.uiautomator.UiObject2;
import androidx.test.uiautomator.Until;
import io.github.mosuka.litsea.example.test.ModelServer.Answer;
import java.io.IOException;
import java.util.List;
import java.util.regex.Pattern;
import org.junit.After;
import org.junit.Before;
import org.junit.Test;
import org.junit.runner.RunWith;

/** The example, as R8 left it, used from outside: by what it shows and by touch. */
@RunWith(AndroidJUnit4.class)
public class DemoTest {
  private static final String APP = "io.github.mosuka.litsea.example";

  /** How long a model may take to load, and a screen to change, in milliseconds. */
  private static final long TIMEOUT = 20_000;

  /** The words of the sample in English. */
  private static final String ENGLISH =
      "The/DET  quick/ADJ  brown/NOUN  fox/NOUN  jumps/VERB  over/ADP  the/DET  lazy/ADJ  dog/NOUN"
          + "  ./PUNCT";

  private final Context context = InstrumentationRegistry.getInstrumentation().getContext();
  private final UiDevice device =
      UiDevice.getInstance(InstrumentationRegistry.getInstrumentation());

  private ModelServer server;

  @Before
  public void start() throws IOException {
    server = new ModelServer(context.getAssets());
    // Neither on the screen that the test before left, nor with its models.
    device.executeShellCommand("pm clear " + APP);
    open();
    find(By.res("statistics"));
    assertEquals(
        "the example is to be built with " + ModelServer.OPTION,
        List.of("japanese_pos.model"),
        server.requests());
  }

  private void open() {
    context.startActivity(
        new Intent(Intent.ACTION_MAIN)
            .setClassName(APP, APP + ".MainActivity")
            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_CLEAR_TASK));
  }

  @After
  public void stop() throws IOException {
    if (server != null) {
      server.close();
    }
  }

  @After
  public void turnBack() throws RemoteException {
    device.setOrientationNatural();
    device.unfreezeRotation();
  }

  /** The part of the app that scrolls, or null while the app is not there. */
  private UiObject2 screen() {
    UiObject2 screen = device.findObject(By.res("screen").pkg(APP));
    if (screen != null) {
      // A swipe that starts at the edge of a small screen is a gesture for the system.
      screen.setGestureMarginPercentage(0.25f);
    }
    return screen;
  }

  /** What a selector finds, down the screen when it is below its end. */
  private UiObject2 find(BySelector selector) {
    long deadline = System.nanoTime() + TIMEOUT * 1_000_000;
    BySelector inApp = selector.pkg(APP);
    boolean atEnd = false;
    while (true) {
      UiObject2 found = device.wait(Until.findObject(inApp), 1_000);
      if (found != null) {
        return found;
      }
      assertTrue("the app does not show " + inApp, System.nanoTime() < deadline);
      UiObject2 screen = screen();
      if (screen == null) {
        continue;
      }
      if (atEnd) {
        screen.scroll(Direction.UP, 5f);
        atEnd = false;
      } else {
        atEnd = !screen.scroll(Direction.DOWN, 0.5f);
      }
    }
  }

  /** The card of a word, with its tag; a word of a text can be there more than once. */
  private UiObject2 card(String word, String tag) {
    return find(By.clickable(true).hasChild(By.text(word)).hasChild(By.text(tag)));
  }

  private void top() {
    screen().scroll(Direction.UP, 5f);
  }

  private void choose(String language) {
    top();
    UiObject2 languages = find(By.res("languages"));
    languages.scroll(Direction.LEFT, 5f);
    UiObject2 chip =
        languages.scrollUntil(Direction.RIGHT, Until.findObject(By.text(language).pkg(APP)));
    assertNotNull("there is no language " + language, chip);
    chip.click();
  }

  private void type(String text) throws IOException {
    top();
    find(By.clazz("android.widget.EditText")).setText(text);
    if (isKeyboardShown()) {
      device.pressBack();
      waitForKeyboard(false);
    }
  }

  private boolean isKeyboardShown() throws IOException {
    return device.executeShellCommand("dumpsys input_method").contains("mInputShown=true");
  }

  private void waitForKeyboard(boolean shown) throws IOException {
    long deadline = System.nanoTime() + TIMEOUT * 1_000_000;
    while (isKeyboardShown() != shown) {
      assertTrue(
          "the keyboard is " + (shown ? "not " : "") + "shown", System.nanoTime() < deadline);
      SystemClock.sleep(100);
    }
  }

  /** The tokens of a sample, as {@code litsea segment --pos} prints them. */
  private void assertShows(String tokens) {
    int words = 0;
    for (String token : tokens.split("  ")) {
      int slash = token.lastIndexOf('/');
      card(token.substring(0, slash), token.substring(slash + 1));
      words++;
    }
    // The number of the words, whatever the language of the device.
    assertEquals(
        String.valueOf(words), find(By.res("statistics")).getText().replaceFirst("\\D.*", ""));
  }

  /**
   * A language with words of one character and more, one that writes spaces, and one with marks.
   * The tests of the library compare every model with the command.
   */
  @Test
  public void aLanguageTagsItsSample() {
    assertShows(
        "昨日/ADV  、/PUNCT  友達/NOUN  と/ADP  新しい/ADJ  レストラン/NOUN  で/ADP  食事/NOUN  を/ADP  し/VERB"
            + "  た/AUX  。/PUNCT");
    choose("English");
    assertShows(ENGLISH);
    choose("ไทย");
    assertShows(
        "วัน/NOUN  นี้/DET  อากาศ/NOUN  ดี/VERB  มาก/ADV  ฉัน/PRON  จะ/AUX  ไป/VERB  เดิน/VERB"
            + "  เล่น/VERB");
  }

  /** The cards of a language that is written from right to left start at the right. */
  @Test
  public void theWordsGoInTheDirectionOfTheLanguage() {
    choose("English");
    assertTrue(leftOf("The", "DET") < leftOf("quick", "ADJ"));
    choose("فارسی");
    assertTrue(leftOf("کتاب", "NOUN") > leftOf("ش", "PRON"));
  }

  private int leftOf(String word, String tag) {
    return card(word, tag).getVisibleBounds().left;
  }

  @Test
  public void aModelIsDownloadedOnce() throws IOException {
    choose("English");
    card("fox", "NOUN");
    server.close();
    device.executeShellCommand("am force-stop " + APP);
    open();
    card("レストラン", "NOUN");
    choose("English");
    card("fox", "NOUN");
    // The server is not there for the others.
    choose("ไทย");
    find(By.res("failed"));
  }

  @Test
  public void aDownloadThatBreaksOffCanBeTriedAgain() {
    server.answer(Answer.HALF);
    choose("English");
    find(By.res("failed"));
    server.answer(Answer.MODEL);
    find(By.res("again")).click();
    assertShows(ENGLISH);
  }

  /** As the models of a language that is newer than the release. */
  @Test
  public void aModelThatIsNotThereIsNamedSo() {
    server.answer(Answer.NOT_FOUND);
    choose("English");
    find(By.res("missing"));
    choose("日本語");
    card("レストラン", "NOUN");
  }

  @Test
  public void anotherLanguageDoesNotWaitForADownload() {
    server.answer(Answer.STALL);
    choose("English");
    find(By.res("progress"));
    server.waitForRequests(2);
    server.answer(Answer.MODEL);
    choose("ไทย");
    card("อากาศ", "NOUN");
    // Half of a model is not taken for one.
    choose("English");
    assertShows(ENGLISH);
  }

  @Test
  public void anErrorIsNotShownForALaterDownload() {
    server.answer(Answer.HALF);
    choose("English");
    find(By.res("failed"));
    server.answer(Answer.SILENCE);
    choose("ไทย");
    server.waitForRequests(3);
    choose("English");
    server.waitForRequests(4);
    device.waitForIdle();
    find(By.res("progress"));
    assertNull(
        "the error of the first download is shown", device.findObject(By.res("failed").pkg(APP)));
  }

  @Test
  public void whatIsNoModelIsNotKept() {
    server.answer(Answer.PAGE);
    choose("English");
    find(By.res("failed"));
    server.answer(Answer.MODEL);
    find(By.res("again")).click();
    assertShows(ENGLISH);
  }

  @Test
  public void aTypedTextIsSegmentedAgain() throws IOException {
    type("東京都に住んでいます。");
    assertShows("東京/PROPN  都/NOUN  に/ADP  住ん/VERB  で/SCONJ  い/VERB  ます/AUX  。/PUNCT");
    type("");
    find(By.res("empty"));
  }

  @Test
  public void aTapShowsWhereAWordIs() {
    card("レストラン", "NOUN").click();
    // 9 characters of 3 bytes are before the word, which has 5.
    find(By.res("details"));
    find(By.text(Pattern.compile(".*\\b9–14\\b.*\\b27–42\\b.*")));
  }

  @Test
  public void aRotationKeepsTheText() throws IOException, RemoteException {
    choose("English");
    type("I live in New York.");
    card("York", "PROPN");
    device.setOrientationLeft();
    card("York", "PROPN");
    top();
    assertEquals("I live in New York.", find(By.clazz("android.widget.EditText")).getText());
  }

  /** From Android 15 the system draws an app under its bars. */
  @Test
  public void theTitleIsBelowTheStatusBar() {
    UiObject2 status = device.findObject(By.res("com.android.systemui", "status_bar"));
    assertNotNull("there is no status bar", status);
    int bar = status.getVisibleBounds().bottom;
    int title = find(By.res("title")).getVisibleBounds().top;
    assertTrue("the title starts at " + title + ", and the bar ends at " + bar, title >= bar);
  }

  /** The keyboard would cover the words: it is there only for one who types. */
  @Test
  public void theKeyboardIsShownOnlyForTheText() throws IOException {
    assertFalse("the keyboard is shown at the start", isKeyboardShown());
    find(By.clazz("android.widget.EditText")).click();
    waitForKeyboard(true);
    choose("English");
    waitForKeyboard(false);
    card("fox", "NOUN");
    assertFalse("the keyboard is shown for another language", isKeyboardShown());
  }
}

package io.github.mosuka.litsea.example

import android.app.Activity
import android.os.Bundle
import android.widget.TextView
import io.github.mosuka.litsea.Language
import io.github.mosuka.litsea.Segmenter
import kotlin.concurrent.thread

/** Tags a text with a model that the app carries in its assets, and shows the tokens. */
class MainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val view = TextView(this)
        view.id = android.R.id.text1
        // Android 15 and later draw an app under the bars of the system: keep the text clear of
        // them.
        view.fitsSystemWindows = true
        setContentView(view)

        // Loading a model takes a while: not on the main thread.
        thread {
            val model = assets.open("japanese_pos.model").use { it.readBytes() }
            // `use` closes the segmenter, which frees the memory of the library.
            val lines =
                Segmenter.fromBytes(Language.JAPANESE, model).use { segmenter ->
                    segmenter.segmentWithPos("これはテストです。").map { token ->
                        "${token.start()}-${token.end()} ${token.surface()} ${token.pos()}"
                    }
                }
            runOnUiThread { view.text = lines.joinToString("\n") }
        }
    }
}

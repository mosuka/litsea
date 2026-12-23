package io.github.mosuka.litsea.example

import android.app.Application
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import io.github.mosuka.litsea.Segmenter
import io.github.mosuka.litsea.Token
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.conflate
import kotlinx.coroutines.launch

/** The tokens of a text, with the language of the model and the time the call took. */
data class Result(val sample: Sample, val tokens: List<Token>, val nanoseconds: Long)

/** The language, the text and its tokens, which outlive a rotation of the device. */
class DemoViewModel(application: Application) : AndroidViewModel(application) {
    /** The language chosen. */
    var sample by mutableStateOf(Sample.JAPANESE)
        private set

    /** The text of the field. */
    var text by mutableStateOf(sample.text)

    private var lastResult by mutableStateOf<Result?>(null)

    /** The tokens of the text, or null while the model of the language loads. */
    val result: Result?
        get() = lastResult?.takeIf { it.sample == sample }

    init {
        val assets = application.assets
        // Loading a model and segmenting a long text take a while: not on the main thread.
        viewModelScope.launch(Dispatchers.Default) {
            snapshotFlow { sample }
                .collectLatest { sample ->
                    val model = assets.open(sample.model).use { it.readBytes() }
                    // `use` closes the segmenter when another language is chosen or the app ends.
                    Segmenter.fromBytes(sample.language, model).use { segmenter ->
                        // The last text alone counts, however fast one types.
                        snapshotFlow { text }
                            .conflate()
                            .collect { text ->
                                val start = System.nanoTime()
                                val tokens = segmenter.segmentWithPos(text)
                                lastResult = Result(sample, tokens, System.nanoTime() - start)
                            }
                    }
                }
        }
    }

    /** Chooses a language, with its text. */
    fun choose(sample: Sample) {
        this.sample = sample
        text = sample.text
    }
}

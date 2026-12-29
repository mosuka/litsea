package io.github.mosuka.litsea.example

import android.app.Application
import android.util.Log
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import io.github.mosuka.litsea.LitseaException
import io.github.mosuka.litsea.Segmenter
import io.github.mosuka.litsea.Token
import java.io.IOException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.conflate
import kotlinx.coroutines.launch

/** What there is to show for a language. */
sealed interface State

/** The model loads: the part of it that is downloaded, from 0 to 1, or null when none is yet. */
data class Loading(val progress: Float? = null) : State

/** There is no model: the server does not have it ([isMissing]), or it did not get here. */
data class Failure(val isMissing: Boolean) : State

/** The tokens of the text, with the time the call took. */
data class Result(val tokens: List<Token>, val nanoseconds: Long) : State

/** The language, the text and its tokens, which outlive a rotation of the device. */
class DemoViewModel(application: Application) : AndroidViewModel(application) {
    /**
     * A language that was chosen, or tried again. Each has a state of its own, so that what an
     * earlier one still does is not shown.
     */
    private class Choice(val sample: Sample) {
        var state by mutableStateOf<State>(Loading())
    }

    private var choice by mutableStateOf(Choice(Sample.JAPANESE))

    /** The language chosen. */
    val sample: Sample
        get() = choice.sample

    /** What there is to show for it. */
    val state: State
        get() = choice.state

    /** The text of the field. */
    var text by mutableStateOf(sample.text)

    private val models =
        ModelStore(
            application.cacheDir.resolve("models/${BuildConfig.VERSION_NAME}"),
        ) { name ->
            BuildConfig.MODEL_URL.replace("{model}", name.removeSuffix(".model"))
        }

    init {
        // Loading a model and segmenting a long text take a while: not on the main thread.
        viewModelScope.launch(Dispatchers.Default) {
            snapshotFlow { choice }
                .collectLatest { choice ->
                    // `use` closes the segmenter when another language is chosen or the app ends.
                    load(choice)?.use { segmenter ->
                        // The last text alone counts, however fast one types.
                        snapshotFlow { text }
                            .conflate()
                            .collect { text ->
                                val start = System.nanoTime()
                                val tokens = segmenter.segmentWithPos(text)
                                choice.state = Result(tokens, System.nanoTime() - start)
                            }
                    }
                }
        }
    }

    /** Chooses a language, with its text. */
    fun choose(sample: Sample) {
        choice = Choice(sample)
        text = sample.text
    }

    /** Loads the model again, after a [Failure]. */
    fun tryAgain() {
        choice = Choice(choice.sample)
    }

    /** The segmenter of a language, or null after a failure, which the screen then shows. */
    private suspend fun load(choice: Choice): Segmenter? =
        try {
            val model = models.load(choice.sample.model) { choice.state = Loading(it) }
            Segmenter.fromBytes(model)
        } catch (e: IOException) {
            // (Android leaves the stack trace of an unknown host out.)
            Log.w("Litsea", "The model is not there: $e", e)
            choice.state = Failure(isMissing = e is NoSuchModelException)
            null
        } catch (e: LitseaException) {
            // Something else than a model came, such as the page of a network that asks to log in.
            Log.w("Litsea", "The model cannot be loaded", e)
            models.remove(choice.sample.model)
            choice.state = Failure(isMissing = false)
            null
        }
}

package io.github.mosuka.litsea

import android.content.Context
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

/**
 * The Kotlin code of the documentation (docs/src/bindings/android.md), run on a device: DocsTest
 * checks that each block of the pages is lines of this file, of DocsJavaExamplesTest.java or of the
 * example.
 */
@RunWith(AndroidJUnit4::class)
class DocsExamplesTest {
    /** The context of the app of the tests, which has the models in its assets. */
    private val context: Context = InstrumentationRegistry.getInstrumentation().context

    @Test
    fun aModelOfTheAssets() {
        val printed = TestFiles.printed {
            val model = context.assets.open("japanese.model").use { it.readBytes() }
            Segmenter.fromBytes(Language.JAPANESE, model).use { segmenter ->
                println(segmenter.segment("東京都に住んでいます。").joinToString(" / "))
            }
        }
        assertEquals("東京 / 都 / に / 住ん / で / い / ます / 。\n", printed)
    }

    @Test
    fun tags() {
        val printed = TestFiles.printed {
            val model = context.assets.open("japanese_pos.model").use { it.readBytes() }
            Segmenter.fromBytes(Language.JAPANESE, model).use { segmenter ->
                for (token in segmenter.segmentWithPos("これはテストです。")) {
                    println("${token.start()}-${token.end()} ${token.surface()} ${token.pos()}")
                }
            }
        }
        assertEquals("0-2 これ PRON\n2-3 は ADP\n3-6 テスト NOUN\n6-8 です AUX\n8-9 。 PUNCT\n", printed)
    }

    @Test
    fun userWords() {
        val model = TestFiles.bytes("japanese.model")
        val printed = TestFiles.printed {
            val options = SegmenterOptions.builder().userWords(listOf("雪だるま", "新幹線")).build()
            Segmenter.fromBytes(Language.JAPANESE, model, options).use { segmenter ->
                println(segmenter.segment("雪だるまを作る").joinToString(" / "))
            }
        }
        assertEquals("雪だるま / を / 作る\n", printed)
    }

    @Test
    fun errors() {
        val model = "this is not a model".toByteArray()
        val printed = TestFiles.printed {
            try {
                Segmenter.fromBytes(Language.JAPANESE, model).use { it.segment("これはテストです。") }
            } catch (e: LitseaException) {
                println(e.kind())
            }
        }
        assertEquals("PARSE\n", printed)
    }

    @Test
    fun training() {
        val filesDir = TestFiles.directory().toFile()
        TestFiles.file(filesDir.toPath(), "corpus.txt")
        val model = File(filesDir, "japanese.model").toPath()
        val printed = TestFiles.printed {
            val corpus = File(filesDir, "corpus.txt").toPath()
            val features = File(filesDir, "features.txt").toPath()
            FeatureExtractor(Language.JAPANESE).extract(corpus, features)
            // At most 100 rounds.
            Trainer(0.01, 100, features).use { trainer ->
                val metrics = trainer.train(model)
                println("Accuracy: ${metrics.accuracy()}%")
            }
        }
        assertTrue(
            printed,
            Regex("""Accuracy: [5-9]\d\.\d+%\n|Accuracy: 100\.0%\n""").containsMatchIn(printed),
        )
        Segmenter.open(Language.JAPANESE, model).use { assertTrue(!it.hasPos()) }
    }
}

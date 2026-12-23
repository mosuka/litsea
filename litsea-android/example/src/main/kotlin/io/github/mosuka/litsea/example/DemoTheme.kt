package io.github.mosuka.litsea.example

import androidx.annotation.StringRes
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import io.github.mosuka.litsea.Upos

private val Light =
    lightColorScheme(
        primary = Color(0xFF2F6B4F),
        onPrimary = Color.White,
        secondaryContainer = Color(0xFFCFE8D9),
        onSecondaryContainer = Color(0xFF0B2A1C),
        background = Color(0xFFF7F8F4),
        surface = Color(0xFFF7F8F4),
        surfaceContainerHigh = Color.White,
    )

private val Dark =
    darkColorScheme(
        primary = Color(0xFF8FD3AE),
        onPrimary = Color(0xFF00391F),
        secondaryContainer = Color(0xFF264D3A),
        onSecondaryContainer = Color(0xFFCFE8D9),
        background = Color(0xFF111512),
        surface = Color(0xFF111512),
        surfaceContainerHigh = Color(0xFF1C221E),
    )

/** The colours of the app, light or dark as the system is. */
@Composable
fun DemoTheme(content: @Composable () -> Unit) {
    MaterialTheme(colorScheme = if (isSystemInDarkTheme()) Dark else Light) {
        Surface(color = MaterialTheme.colorScheme.background, content = content)
    }
}

/** The groups the words are coloured by. A word also shows its tag, which the colour repeats. */
enum class TagGroup(
    @param:StringRes val label: Int,
    private val light: Color,
    private val dark: Color,
) {
    NOUNS(R.string.group_nouns, Color(0xFFD6E4FF), Color(0xFF26406B)),
    VERBS(R.string.group_verbs, Color(0xFFFFDCD0), Color(0xFF6B3423)),
    MODIFIERS(R.string.group_modifiers, Color(0xFFFFEDB8), Color(0xFF5C4A12)),
    FUNCTION_WORDS(R.string.group_function_words, Color(0xFFE6DCF8), Color(0xFF453465)),
    OTHER(R.string.group_other, Color(0xFFE4E7E3), Color(0xFF343A36));

    /** The colour of the group in the theme. */
    val color: Color
        @Composable get() = if (isSystemInDarkTheme()) dark else light

    companion object {
        /** The group of a tag. */
        fun of(tag: Upos?): TagGroup =
            when (tag) {
                Upos.NOUN,
                Upos.PROPN,
                Upos.PRON,
                Upos.NUM -> NOUNS
                Upos.VERB,
                Upos.AUX -> VERBS
                Upos.ADJ,
                Upos.ADV,
                Upos.DET -> MODIFIERS
                Upos.ADP,
                Upos.PART,
                Upos.CCONJ,
                Upos.SCONJ -> FUNCTION_WORDS
                Upos.INTJ,
                Upos.PUNCT,
                Upos.SYM,
                Upos.X,
                null -> OTHER
            }
    }
}

/** The name of a tag. */
@StringRes
fun nameOf(tag: Upos?): Int =
    when (tag) {
        Upos.ADJ -> R.string.tag_adj
        Upos.ADP -> R.string.tag_adp
        Upos.ADV -> R.string.tag_adv
        Upos.AUX -> R.string.tag_aux
        Upos.CCONJ -> R.string.tag_cconj
        Upos.DET -> R.string.tag_det
        Upos.INTJ -> R.string.tag_intj
        Upos.NOUN -> R.string.tag_noun
        Upos.NUM -> R.string.tag_num
        Upos.PART -> R.string.tag_part
        Upos.PRON -> R.string.tag_pron
        Upos.PROPN -> R.string.tag_propn
        Upos.PUNCT -> R.string.tag_punct
        Upos.SCONJ -> R.string.tag_sconj
        Upos.SYM -> R.string.tag_sym
        Upos.VERB -> R.string.tag_verb
        Upos.X,
        null -> R.string.tag_x
    }

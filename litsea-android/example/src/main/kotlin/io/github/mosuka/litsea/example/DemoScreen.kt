package io.github.mosuka.litsea.example

import android.text.TextUtils
import android.view.View
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.focusable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.testTagsAsResourceId
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.intl.LocaleList
import androidx.compose.ui.text.style.TextDirection
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.viewmodel.compose.viewModel
import io.github.mosuka.litsea.Litsea
import io.github.mosuka.litsea.Token
import java.util.Locale

private val Margin = 20.dp

/** The screen: a language, a text, and the words of the text with their tags. */
@Composable
fun DemoScreen(demo: DemoViewModel = viewModel()) {
    val screen = remember { FocusRequester() }
    Box(Modifier.fillMaxSize().safeDrawingPadding(), contentAlignment = Alignment.TopCenter) {
        Column(
            Modifier.semantics { testTagsAsResourceId = true }
                .testTag("screen")
                .focusRequester(screen)
                .focusable()
                .verticalScroll(rememberScrollState())
                .widthIn(max = 640.dp)
                .padding(vertical = Margin),
            verticalArrangement = Arrangement.spacedBy(Margin),
        ) {
            Title(Modifier.padding(horizontal = Margin))
            Languages(demo.sample) {
                // From the text to the screen: this closes the keyboard, which would cover the
                // words.
                // (When a focus is cleared, Android 8 gives it to the text again.)
                screen.requestFocus()
                demo.choose(it)
            }
            Field(demo.text, { demo.text = it }, demo.sample, Modifier.padding(horizontal = Margin))
            when (val state = demo.state) {
                is Loading -> Progress(state.progress, Modifier.padding(horizontal = Margin))
                is Failure -> Failed(state, demo::tryAgain, Modifier.padding(horizontal = Margin))
                is Result -> Words(state, demo.sample, Modifier.padding(horizontal = Margin))
            }
            Legend(Modifier.padding(horizontal = Margin))
            Text(
                "Litsea ${remember { Litsea.version() }}",
                Modifier.padding(horizontal = Margin),
                style = MaterialTheme.typography.labelSmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
    }
}

@Composable
private fun Title(modifier: Modifier) {
    Column(modifier) {
        Text(
            stringResource(R.string.app_name),
            Modifier.testTag("title"),
            style = MaterialTheme.typography.headlineLarge,
            fontWeight = FontWeight.Bold,
            color = MaterialTheme.colorScheme.primary,
        )
        Text(
            stringResource(R.string.tagline),
            style = MaterialTheme.typography.bodyMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
    }
}

@Composable
private fun Languages(chosen: Sample, choose: (Sample) -> Unit) {
    LazyRow(
        Modifier.testTag("languages"),
        contentPadding = PaddingValues(horizontal = Margin),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        items(Sample.entries) { sample ->
            FilterChip(
                selected = sample == chosen,
                onClick = { choose(sample) },
                label = { Text(sample.label, style = textStyleOf(sample)) },
            )
        }
    }
}

@Composable
private fun Field(text: String, change: (String) -> Unit, sample: Sample, modifier: Modifier) {
    OutlinedTextField(
        value = text,
        onValueChange = change,
        modifier = modifier.fillMaxWidth().testTag("text"),
        minLines = 2,
        shape = RoundedCornerShape(16.dp),
        textStyle = MaterialTheme.typography.titleMedium.merge(textStyleOf(sample)),
        label = { Text(stringResource(R.string.text)) },
        trailingIcon = {
            if (text.isNotEmpty()) {
                IconButton(onClick = { change("") }) {
                    Icon(painterResource(R.drawable.ic_clear), stringResource(R.string.clear))
                }
            }
        },
    )
}

/** The part of the model that is downloaded, when it is known. */
@Composable
private fun Progress(progress: Float?, modifier: Modifier) {
    val bar = modifier.fillMaxWidth().testTag("progress")
    if (progress == null) {
        LinearProgressIndicator(bar)
    } else {
        LinearProgressIndicator({ progress }, bar)
    }
}

/** Why there are no words, with a way to try again. */
@Composable
private fun Failed(failure: Failure, tryAgain: () -> Unit, modifier: Modifier) {
    Column(modifier, verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Text(
            stringResource(if (failure.isMissing) R.string.missing else R.string.failed),
            Modifier.testTag(if (failure.isMissing) "missing" else "failed"),
            color = MaterialTheme.colorScheme.error,
        )
        Button(tryAgain, Modifier.testTag("again")) { Text(stringResource(R.string.again)) }
    }
}

/** The words as cards, what is known of the one that is tapped, and the time of the call. */
@Composable
private fun Words(result: Result, sample: Sample, modifier: Modifier) {
    // In a language that writes spaces, a space is a token too, with nothing to show.
    val words = remember(result) { result.tokens.filter { it.surface().isNotBlank() } }
    var tapped by remember(result) { mutableStateOf<Token?>(null) }
    if (words.isEmpty()) {
        Text(
            stringResource(R.string.empty),
            modifier.testTag("empty"),
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
        return
    }
    CompositionLocalProvider(LocalLayoutDirection provides directionOf(sample)) {
        FlowRow(
            modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(6.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            for (word in words) {
                Word(word, sample, word == tapped) { tapped = word.takeIf { it != tapped } }
            }
        }
    }
    tapped?.let { Details(it, sample, modifier) }
    Text(
        pluralStringResource(
            R.plurals.statistics,
            words.size,
            words.size,
            result.nanoseconds / 1e6,
        ),
        modifier.testTag("statistics"),
        style = MaterialTheme.typography.labelLarge,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
    )
}

@Composable
private fun Word(token: Token, sample: Sample, tapped: Boolean, tap: () -> Unit) {
    Surface(
        onClick = tap,
        shape = RoundedCornerShape(12.dp),
        color = TagGroup.of(token.pos()).color,
        border = if (tapped) BorderStroke(2.dp, MaterialTheme.colorScheme.primary) else null,
    ) {
        Column(
            Modifier.padding(horizontal = 12.dp, vertical = 8.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            Text(
                token.surface(),
                style = MaterialTheme.typography.titleLarge.merge(textStyleOf(sample)),
            )
            Text(token.pos()?.name.orEmpty(), fontSize = 11.sp, fontWeight = FontWeight.Medium)
        }
    }
}

@Composable
private fun Details(token: Token, sample: Sample, modifier: Modifier) {
    val colors =
        CardDefaults.cardColors(
            containerColor = MaterialTheme.colorScheme.surfaceContainerHigh,
        )
    Card(modifier.fillMaxWidth().testTag("details"), colors = colors) {
        Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
            Text(
                token.surface(),
                style = MaterialTheme.typography.titleLarge.merge(textStyleOf(sample)),
            )
            Text("${stringResource(nameOf(token.pos()))} (${token.pos()})")
            Text(
                stringResource(
                    R.string.position,
                    token.start(),
                    token.end(),
                    token.byteStart(),
                    token.byteEnd(),
                ),
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
    }
}

@Composable
private fun Legend(modifier: Modifier) {
    FlowRow(
        modifier,
        horizontalArrangement = Arrangement.spacedBy(14.dp),
        verticalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        for (group in TagGroup.entries) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                Box(Modifier.size(12.dp).background(group.color, RoundedCornerShape(4.dp)))
                Text(
                    stringResource(group.label),
                    style = MaterialTheme.typography.labelMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        }
    }
}

/**
 * The locale of the texts of a language: one character has other shapes in another language. A text
 * goes in its own direction, not in that of the language of the device.
 */
private fun textStyleOf(sample: Sample) =
    TextStyle(localeList = LocaleList(sample.locale), textDirection = TextDirection.Content)

/** The direction in which the words of a language follow each other. */
private fun directionOf(sample: Sample): LayoutDirection {
    val locale = Locale.forLanguageTag(sample.locale)
    return when (TextUtils.getLayoutDirectionFromLocale(locale)) {
        View.LAYOUT_DIRECTION_RTL -> LayoutDirection.Rtl
        else -> LayoutDirection.Ltr
    }
}

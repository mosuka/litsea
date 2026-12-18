using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

[assembly: DisableRuntimeMarshalling]

namespace Litsea.Interop;

/// <summary>
/// The functions of the C API (litsea.h), declared with source-generated
/// P/Invoke. Each declaration has the name of the C function, and the types of
/// the header: a <c>bool</c> of C is a <see cref="byte"/>, a <c>size_t</c> a
/// <see cref="nuint"/>, and an object a <see cref="SafeHandle"/> where .NET
/// owns it beyond the call. An object that lives within one call (a result,
/// metrics, an error) is an <see cref="nint"/>, which the caller frees.
/// </summary>
internal static unsafe partial class Native
{
    /// <summary>The name of the library: liblitsea.so, liblitsea.dylib or litsea.dll.</summary>
    internal const string Library = "litsea";

    /// <summary>The interface of the C API this layer is written for (<c>LITSEA_ABI_VERSION</c>).</summary>
    internal const uint AbiVersion = 1;

    static Native() => LibraryResolver.Register();

    // ── The library ──────────────────────────────────────────────────────

    [LibraryImport(Library)]
    internal static partial byte* litsea_version();

    [LibraryImport(Library)]
    internal static partial uint litsea_abi_version();

    [LibraryImport(Library)]
    internal static partial byte* litsea_status_name(uint status);

    // ── Errors ───────────────────────────────────────────────────────────

    [LibraryImport(Library)]
    internal static partial LitseaStr litsea_error_message(nint error);

    [LibraryImport(Library)]
    internal static partial void litsea_error_free(nint error);

    // ── Languages, tags and feature sets ─────────────────────────────────

    [LibraryImport(Library)]
    internal static partial uint litsea_language_count();

    [LibraryImport(Library)]
    internal static partial byte* litsea_language_name(uint language);

    [LibraryImport(Library)]
    internal static partial uint litsea_language_parse(byte* name, nuint nameLen, uint* language, out nint error);

    [LibraryImport(Library)]
    internal static partial byte* litsea_upos_name(uint tag);

    [LibraryImport(Library)]
    internal static partial uint litsea_upos_parse(byte* name, nuint nameLen, uint* tag, out nint error);

    [LibraryImport(Library)]
    internal static partial byte* litsea_feature_set_name(uint featureSet);

    [LibraryImport(Library)]
    internal static partial uint litsea_feature_set_parse(byte* name, nuint nameLen, uint* featureSet, out nint error);

    // ── User dictionaries ────────────────────────────────────────────────

    [LibraryImport(Library)]
    internal static partial uint litsea_user_dictionary_new(out UserDictionaryHandle dictionary, out nint error);

    [LibraryImport(Library)]
    internal static partial void litsea_user_dictionary_free(nint dictionary);

    [LibraryImport(Library)]
    internal static partial uint litsea_user_dictionary_add(UserDictionaryHandle dictionary, byte* word, nuint wordLen, out nint error);

    [LibraryImport(Library)]
    internal static partial uint litsea_user_dictionary_add_with_pos(UserDictionaryHandle dictionary, byte* word, nuint wordLen, uint pos, out nint error);

    [LibraryImport(Library)]
    internal static partial uint litsea_user_dictionary_set_gate(UserDictionaryHandle dictionary, double gate, out nint error);

    // ── Segmenters ───────────────────────────────────────────────────────
    // The user dictionary of a segmenter is a pointer, null for none: the
    // caller keeps its handle alive for the call.

    [LibraryImport(Library)]
    internal static partial uint litsea_segmenter_from_path(uint language, byte* path, nuint pathLen, nint userDictionary, out SegmenterHandle segmenter, out nint error);

    [LibraryImport(Library)]
    internal static partial uint litsea_segmenter_from_bytes(uint language, byte* model, nuint modelLen, nint userDictionary, out SegmenterHandle segmenter, out nint error);

    [LibraryImport(Library)]
    internal static partial uint litsea_segmenter_from_uri(uint language, byte* uri, nuint uriLen, nint userDictionary, out SegmenterHandle segmenter, out nint error);

    [LibraryImport(Library)]
    internal static partial void litsea_segmenter_free(nint segmenter);

    [LibraryImport(Library)]
    internal static partial uint litsea_segmenter_language(SegmenterHandle segmenter);

    [LibraryImport(Library)]
    internal static partial byte litsea_segmenter_has_pos(SegmenterHandle segmenter);

    [LibraryImport(Library)]
    internal static partial uint litsea_segmenter_segment(SegmenterHandle segmenter, byte* text, nuint textLen, out nint result, out nint error);

    [LibraryImport(Library)]
    internal static partial uint litsea_segmenter_segment_with_pos(SegmenterHandle segmenter, byte* text, nuint textLen, out nint result, out nint error);

    [LibraryImport(Library)]
    internal static partial uint litsea_segmenter_segment_batch(SegmenterHandle segmenter, LitseaStr* texts, nuint textsLen, out nint result, out nint error);

    [LibraryImport(Library)]
    internal static partial uint litsea_segmenter_segment_with_pos_batch(SegmenterHandle segmenter, LitseaStr* texts, nuint textsLen, out nint result, out nint error);

    // ── Results ──────────────────────────────────────────────────────────

    [LibraryImport(Library)]
    internal static partial void litsea_result_free(nint result);

    [LibraryImport(Library)]
    internal static partial nuint litsea_result_len(nint result);

    [LibraryImport(Library)]
    internal static partial LitseaTokens litsea_result_tokens(nint result, nuint index);

    // ── Features ─────────────────────────────────────────────────────────

    [LibraryImport(Library)]
    internal static partial uint litsea_extractor_new(uint language, out ExtractorHandle extractor, out nint error);

    [LibraryImport(Library)]
    internal static partial void litsea_extractor_free(nint extractor);

    [LibraryImport(Library)]
    internal static partial uint litsea_extractor_extract(ExtractorHandle extractor, byte* corpusPath, nuint corpusPathLen, byte* featuresPath, nuint featuresPathLen, uint format, byte tagFree, out nint error);

    [LibraryImport(Library)]
    internal static partial uint litsea_extractor_extract_two_stage(ExtractorHandle extractor, byte* corpusPath, nuint corpusPathLen, byte* outputPrefix, nuint outputPrefixLen, uint featureSet, uint format, out nint error);

    // ── Cancel tokens ────────────────────────────────────────────────────

    [LibraryImport(Library)]
    internal static partial uint litsea_cancel_token_new(out CancelTokenHandle token, out nint error);

    [LibraryImport(Library)]
    internal static partial void litsea_cancel_token_free(nint token);

    [LibraryImport(Library)]
    internal static partial void litsea_cancel_token_cancel(CancelTokenHandle token);

    // ── Trainers ─────────────────────────────────────────────────────────

    [LibraryImport(Library)]
    internal static partial uint litsea_trainer_new(double threshold, nuint numIterations, byte* featuresPath, nuint featuresPathLen, out TrainerHandle trainer, out nint error);

    [LibraryImport(Library)]
    internal static partial void litsea_trainer_free(nint trainer);

    [LibraryImport(Library)]
    internal static partial uint litsea_trainer_load_model(TrainerHandle trainer, byte* modelUri, nuint modelUriLen, out nint error);

    [LibraryImport(Library)]
    internal static partial uint litsea_trainer_train(TrainerHandle trainer, CancelTokenHandle cancel, byte* modelPath, nuint modelPathLen, LitseaBinaryMetrics* metrics, out nint error);

    [LibraryImport(Library)]
    internal static partial uint litsea_perceptron_trainer_new(nuint numEpochs, byte* featuresPath, nuint featuresPathLen, out PerceptronTrainerHandle trainer, out nint error);

    [LibraryImport(Library)]
    internal static partial void litsea_perceptron_trainer_free(nint trainer);

    [LibraryImport(Library)]
    internal static partial uint litsea_perceptron_trainer_load_model(PerceptronTrainerHandle trainer, byte* modelUri, nuint modelUriLen, out nint error);

    [LibraryImport(Library)]
    internal static partial uint litsea_perceptron_trainer_train(PerceptronTrainerHandle trainer, CancelTokenHandle cancel, byte* modelPath, nuint modelPathLen, out nint metrics, out nint error);

    [LibraryImport(Library)]
    internal static partial uint litsea_two_stage_trainer_new(nuint numEpochs, double dominance, byte* featuresPrefix, nuint featuresPrefixLen, out TwoStageTrainerHandle trainer, out nint error);

    [LibraryImport(Library)]
    internal static partial void litsea_two_stage_trainer_free(nint trainer);

    [LibraryImport(Library)]
    internal static partial byte litsea_two_stage_trainer_is_available(TwoStageTrainerHandle trainer);

    [LibraryImport(Library)]
    internal static partial uint litsea_two_stage_trainer_train(TwoStageTrainerHandle trainer, CancelTokenHandle cancel, byte* modelPath, nuint modelPathLen, out nint segmentation, out nint tagging, out nint error);

    // ── Metrics ──────────────────────────────────────────────────────────

    [LibraryImport(Library)]
    internal static partial void litsea_multiclass_metrics_free(nint metrics);

    [LibraryImport(Library)]
    internal static partial LitseaMulticlassScores litsea_multiclass_metrics_scores(nint metrics);

    [LibraryImport(Library)]
    internal static partial LitseaClassCounts litsea_multiclass_metrics_classes(nint metrics);
}

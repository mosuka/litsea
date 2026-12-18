using System.Globalization;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Text.RegularExpressions;
using Litsea.Interop;
using static Litsea.Tests.TestSupport;

namespace Litsea.Tests;

/// <summary>
/// The package and the C API agree: every function of the C API
/// (litsea-c/abi/symbols.txt) is declared by the package, or listed here with
/// the reason it is not, and every constant of the header has its value in
/// the package. A function or a constant the C API gains fails the test
/// until the package has it or lists it.
/// </summary>
public partial class CApiTests
{
    /// <summary>The functions the package does not call, with the reason.</summary>
    private static readonly Dictionary<string, string> NotUsed = new()
    {
        ["litsea_error_status"] = "the status a function returns is the kind; the error is read for its message alone",
        ["litsea_cancel_token_reset"] = "a training makes a cancel token of its own, which a CancellationToken cancels",
        ["litsea_cancel_token_is_cancelled"] = "the CancellationToken tells whether the training was cancelled",
    };

    /// <summary>
    /// The constants of the header and their values, as the header writes
    /// them, in the package. The values of the enumerations are listed after
    /// these: <c>LITSEA_LANGUAGE_CLASSICAL_CHINESE</c> is
    /// <see cref="Language.ClassicalChinese"/>.
    /// </summary>
    private static Dictionary<string, string> Constants()
    {
        var constants = new Dictionary<string, string>(StringComparer.Ordinal)
        {
            ["LITSEA_VERSION"] = $"\"{LitseaLibrary.PackageVersion}\"",
            ["LITSEA_ABI_VERSION"] = Native.AbiVersion.ToString(CultureInfo.InvariantCulture),
            ["LITSEA_DEFAULT_DOMINANCE"] = TwoStageTrainer.DefaultDominance.ToString(CultureInfo.InvariantCulture),
            ["LITSEA_DEFAULT_FEATURE_SET"] = "LITSEA_FEATURE_SET_" + Upper(FeatureSets.Default),
            // A success is no exception.
            ["LITSEA_STATUS_OK"] = "0",
        };
        void Add<T>(string prefix, IEnumerable<T> values)
            where T : struct, Enum
        {
            foreach (T value in values)
            {
                constants[prefix + Upper(value)] = Convert.ToUInt32(value, CultureInfo.InvariantCulture).ToString(CultureInfo.InvariantCulture);
            }
        }
        // IncompatibleLibrary is a failure of the package, which the library
        // does not have.
        Add("LITSEA_STATUS_", Enum.GetValues<LitseaErrorKind>().Where(k => k != LitseaErrorKind.IncompatibleLibrary));
        Add("LITSEA_LANGUAGE_", Enum.GetValues<Language>());
        Add("LITSEA_CORPUS_FORMAT_", Enum.GetValues<CorpusFormat>());
        Add("LITSEA_FEATURE_SET_", Enum.GetValues<FeatureSet>());
        Add("LITSEA_UPOS_", Enum.GetValues<Upos>());
        return constants;
    }

    [GeneratedRegex("(?<=[a-z])(?=[A-Z])")]
    private static partial Regex WordStart();

    /// <summary>The name of a value as the header writes it: <c>POS_UNAVAILABLE</c> for <c>PosUnavailable</c>.</summary>
    private static string Upper<T>(T value)
        where T : struct, Enum => WordStart().Replace(value.ToString(), "_").ToUpperInvariant();

    private static HashSet<string> FunctionsOfTheCApi()
    {
        var names = File.ReadAllLines(RepositoryFile("litsea-c", "abi", "symbols.txt"))
            .Select(l => l.Trim())
            .Where(l => l.Length > 0 && !l.StartsWith('#'))
            .ToHashSet(StringComparer.Ordinal);
        Assert.True(names.Count >= 50, $"symbols.txt lists {names.Count} functions");
        return names;
    }

    /// <summary>The entry points the package declares: the P/Invoke methods the source generator made for <see cref="Native"/>.</summary>
    private static HashSet<string> FunctionsOfThePackage() =>
        typeof(Native)
            .GetMethods(BindingFlags.NonPublic | BindingFlags.Public | BindingFlags.Static | BindingFlags.DeclaredOnly)
            .Where(m => m.Attributes.HasFlag(MethodAttributes.PinvokeImpl))
            .Select(m => m.GetCustomAttribute<DllImportAttribute>()!.EntryPoint ?? m.Name)
            .ToHashSet(StringComparer.Ordinal);

    [Fact]
    public void Every_function_of_the_C_API_is_declared_or_listed()
    {
        HashSet<string> c = FunctionsOfTheCApi();
        HashSet<string> declared = FunctionsOfThePackage();

        Assert.True(declared.Count >= 50, $"the package declares {declared.Count} functions");
        Assert.Empty(declared.Except(c));
        Assert.Empty(c.Except(declared).Except(NotUsed.Keys));
        // A stale entry of the list fails too.
        Assert.Empty(NotUsed.Keys.Except(c));
        Assert.Empty(NotUsed.Keys.Intersect(declared));
    }

    [GeneratedRegex(@"^#define (LITSEA_\w+) (\S+)", RegexOptions.Multiline)]
    private static partial Regex Define();

    [Fact]
    public void Every_constant_of_the_header_has_its_value_in_the_package()
    {
        string header = File.ReadAllText(RepositoryFile("litsea-c", "include", "litsea.h"));
        var defines = Define().Matches(header)
            .ToDictionary(m => m.Groups[1].Value, m => m.Groups[2].Value, StringComparer.Ordinal);
        Assert.True(defines.Count >= 40, $"the header defines {defines.Count} constants");
        Assert.Equal(defines.OrderBy(d => d.Key, StringComparer.Ordinal), Constants().OrderBy(d => d.Key, StringComparer.Ordinal));
    }

    /// <summary>The library that was loaded is the one this package is written for.</summary>
    [Fact]
    public void The_library_is_of_the_version_of_the_package()
    {
        Assert.Equal(LitseaLibrary.PackageVersion.ToString(), LitseaLibrary.Version);
        Assert.Equal(Native.AbiVersion, Native.litsea_abi_version());
    }

    /// <summary>The names the library reads and gives are those of the values of the package.</summary>
    [Fact]
    public void The_names_of_the_values()
    {
        Assert.Equal(Enum.GetValues<Language>(), Languages.All);
        foreach (Language language in Languages.All)
        {
            string name = Languages.GetName(language)!;
            Assert.Equal(Upper(language).ToLowerInvariant(), name);
            Assert.Equal(language, Languages.Parse(name));
        }
        Assert.Null(Languages.GetName(0));
        AssertKind(LitseaErrorKind.InvalidArgument, () => Languages.Parse("klingon"));
        Assert.Throws<ArgumentException>(() => Languages.Parse("\uD800"));

        foreach (Upos tag in Enum.GetValues<Upos>().Where(t => t != Upos.None))
        {
            Assert.Equal(Upper(tag), UposTags.GetName(tag));
            Assert.Equal(tag, UposTags.Parse(UposTags.GetName(tag)!));
        }
        Assert.Null(UposTags.GetName(Upos.None));
        Assert.Null(UposTags.GetName((Upos)99));
        AssertKind(LitseaErrorKind.InvalidArgument, () => UposTags.Parse("NONE"));

        foreach (FeatureSet set in Enum.GetValues<FeatureSet>())
        {
            Assert.Equal(Upper(set).ToLowerInvariant(), FeatureSets.GetName(set));
            Assert.Equal(set, FeatureSets.Parse(FeatureSets.GetName(set)!));
        }
        AssertKind(LitseaErrorKind.InvalidArgument, () => FeatureSets.Parse("slow"));
    }

    /// <summary>A panic in the library is a failure of the kind <see cref="LitseaErrorKind.Panic"/>, and the process goes on.</summary>
    [Fact]
    public void A_panic_is_a_failure()
    {
        uint status = TestHooks.litsea_test_panic(out nint error);
        LitseaException e = LitseaException.Take(status, error);
        Assert.Equal(LitseaErrorKind.Panic, e.Kind);
        Assert.Contains("a panic forced by a test", e.Message, StringComparison.Ordinal);
    }
}

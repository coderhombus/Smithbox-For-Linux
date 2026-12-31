using SoulsFormats;
using Xunit;

namespace SmithboxTests.Linux;

/// <summary>
/// Runs only where Smithbox's Oodle-compatible library is what Oodle calls use (macOS, and Linux on arm64 such as
/// Asahi Linux): elsewhere a real Oodle (or the Linux bridge) is used instead
/// </summary>
public sealed class CompatOodleFactAttribute : FactAttribute
{
    public CompatOodleFactAttribute()
    {
        if (!Oodle.NeedsCompatLibrary)
            Skip = "macOS and Linux arm64 only";
    }
}

/// <summary>
/// macOS and Linux arm64 ports: with no native Oodle, SoulsFormats loads Smithbox's Oodle-compatible library
/// (src/native/OodleCompat), the way the app does. All data here is SYNTHETIC: the vector was made by real Oodle 2.9
/// from a generated pattern (src/native/OodleCompat/tests), and the DCX payload is generated text.
/// </summary>
public class MacOodleCompatTests
{
    [CompatOodleFact]
    public void CompatLibrary_IsUsed_WhenNoNativeOodle()
    {
        Assert.True(Oodle.UsesCompatLibrary, $"{Oodle.CompatLibraryFileName} should be found in {AppContext.BaseDirectory}");
    }

    [CompatOodleFact]
    public void RealOodleStream_Decodes()
    {
        // Kraken, level 8, seek chunk reset as Smithbox and the games use it, 700000 bytes of the repeating pattern
        var vector = Path.Combine(TestPaths.TestProjectFolder, "..", "native", "OodleCompat", "tests", "vectors",
            "c8_l8_r1_k2_n700000.oodle");
        var expected = new byte[700000];
        for (var i = 0; i < expected.Length; i++)
            expected[i] = (byte)(i % 64 < 16 ? i / 64 : 0);

        var decoded = Oodle.GetOodleCompressor().Decompress(File.ReadAllBytes(vector), expected.Length);

        Assert.Equal(expected, decoded.ToArray());
    }

    [CompatOodleFact]
    public void DcxKraken_RoundTrips_AsStoredBlocks()
    {
        var text = string.Concat(Enumerable.Range(0, 40000).Select(i => $"row {i} param EquipParamGem value {i % 97}\n"));
        var data = System.Text.Encoding.ASCII.GetBytes(text);

        var dcx = DCX.Compress(data, DCX.Type.DCX_KRAK);
        var back = DCX.Decompress(dcx, out var type);

        Assert.Equal(DCX.Type.DCX_KRAK, type);
        Assert.Equal(data, back.ToArray());
        // Stored: the payload is the data plus two bytes per 256 KiB block (and the DCX header)
        Assert.True(dcx.Length >= data.Length, "expected an uncompressed (stored) payload");
    }
}

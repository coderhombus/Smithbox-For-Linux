using StudioCore.Application;
using Xunit;

namespace SmithboxTests.Linux;

public class DpiTests
{
    [Theory]
    // A Retina display reports its physical pixel density, which macOS already accounts for by laying out in points
    [InlineData(0, 254f, true, 96f)]
    [InlineData(0, 218f, true, 96f)]
    [InlineData(-1, 0f, true, 96f)]
    // Elsewhere the reported density sets the scale
    [InlineData(0, 144f, false, 144f)]
    [InlineData(0, 96f, false, 96f)]
    // Failures or nonsense values (e.g. Xvfb with no physical size) fall back to 96
    [InlineData(-1, 144f, false, 96f)]
    [InlineData(0, 0f, false, 96f)]
    [InlineData(0, float.NaN, false, 96f)]
    [InlineData(0, float.PositiveInfinity, false, 96f)]
    public void EffectiveDpi(int sdlResult, float reported, bool macOS, float expected)
    {
        Assert.Equal(expected, DPI.EffectiveDpi(sdlResult, reported, macOS));
    }
}

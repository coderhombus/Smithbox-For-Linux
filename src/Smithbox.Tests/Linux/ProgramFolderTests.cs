using StudioCore.Platforms;
using Xunit;

namespace SmithboxTests.Linux;

/// <summary>
/// macOS port: Smithbox never writes into its own app bundle (that would break the bundle's code signature), so
/// <see cref="ProgramFolder.IsInsideAppBundle"/> has to recognise Smithbox.app/Contents/MacOS, and nothing else.
/// </summary>
public class ProgramFolderTests
{
    [Theory]
    [InlineData("/Applications/Smithbox.app/Contents/MacOS/", true)]
    [InlineData("/Applications/Smithbox.app/Contents/MacOS", true)]
    [InlineData("/Users/me/Downloads/Smithbox 3.app/Contents/MacOS/", true)]
    [InlineData("/Applications/Smithbox.APP/Contents/MacOS/", true)]
    [InlineData("/opt/smithbox/", false)]
    [InlineData("/Users/me/Smithbox/MacOS/", false)]
    [InlineData("/Users/me/Smithbox/Contents/MacOS/", false)]
    [InlineData("/Applications/Smithbox.app/Contents/Resources/", false)]
    [InlineData("", false)]
    public void RecognisesAppBundleProgramFolder(string folder, bool expected)
    {
        Assert.Equal(expected, ProgramFolder.IsInsideAppBundle(folder));
    }
}

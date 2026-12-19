using Andre.IO.VFS;

namespace SmithboxTests.Linux;

/// <summary>
/// Linux port: game and mod files are found whatever the letter case Smithbox spells them with
/// (Andre.IO/VFS/CaseInsensitivePath.cs), and a write reuses an existing folder of another case.
/// </summary>
public sealed class CaseInsensitivePathTests : IDisposable
{
    private readonly string _root = Path.Combine(Path.GetTempPath(), "SmithboxCaseTest_" + Guid.NewGuid().ToString("N"));

    public CaseInsensitivePathTests()
    {
        Directory.CreateDirectory(Path.Combine(_root, "param", "gameparam"));
        File.WriteAllText(Path.Combine(_root, "param", "gameparam", "gameparam.parambnd.dcx"), "data");
    }

    public void Dispose() => Directory.Delete(_root, true);

    [Fact]
    public void ExactPath_IsReturnedAsIs()
    {
        var expected = Path.Combine(_root, "param", "gameparam", "gameparam.parambnd.dcx");
        Assert.Equal(expected, CaseInsensitivePath.Combine(_root, "param/gameparam/gameparam.parambnd.dcx"));
    }

    [Fact]
    public void OtherCase_ResolvesToTheFileOnDisk()
    {
        var resolved = CaseInsensitivePath.Combine(_root, "param/GameParam/GameParam.parambnd.dcx");
        Assert.True(File.Exists(resolved));
    }

    [Fact]
    public void BackslashSeparators_AreAccepted()
    {
        var resolved = CaseInsensitivePath.Combine(_root, @"\param\GameParam\GameParam.parambnd.dcx");
        Assert.True(File.Exists(resolved));
    }

    [Fact]
    public void NewFile_LandsInTheExistingFolderOfAnotherCase()
    {
        // Checked by where the file ends up, not by the path's spelling: on a case-insensitive file system (macOS)
        // the path may keep the caller's case, and it is still the same folder
        var resolved = CaseInsensitivePath.Combine(_root, "PARAM/GameParam/new.txt");
        File.WriteAllText(resolved, "x");

        Assert.Single(Directory.GetDirectories(_root));
        Assert.Single(Directory.GetDirectories(Path.Combine(_root, "param")));
        Assert.Contains("new.txt", Directory.GetFiles(Path.Combine(_root, "param", "gameparam")).Select(Path.GetFileName));
    }

    [Fact]
    public void FileAddedLater_IsFound()
    {
        // The folder listing is cached: a file added afterwards must still be found
        Assert.False(File.Exists(CaseInsensitivePath.Combine(_root, "param/GameParam/Later.txt")));
        File.WriteAllText(Path.Combine(_root, "param", "gameparam", "later.txt"), "x");
        Assert.True(File.Exists(CaseInsensitivePath.Combine(_root, "param/GameParam/Later.txt")));
    }

    [Fact]
    public void RealVirtualFileSystem_FindsReadsAndOverwritesFilesOfAnotherCase()
    {
        var fs = new RealVirtualFileSystem(_root, false);

        Assert.True(fs.FileExists("param/GameParam/GameParam.parambnd.dcx"));
        Assert.True(fs.DirectoryExists("PARAM/GAMEPARAM"));
        Assert.Equal("data"u8.ToArray(), fs.GetFile("param/GameParam/GameParam.parambnd.dcx").GetData().ToArray());

        fs.WriteFile("param/GameParam/GameParam.parambnd.dcx", "new"u8.ToArray());

        // Overwritten in place: no second "GameParam" folder beside "gameparam"
        Assert.Single(Directory.GetDirectories(Path.Combine(_root, "param")));
        Assert.Equal("new", File.ReadAllText(Path.Combine(_root, "param", "gameparam", "gameparam.parambnd.dcx")));
    }
}

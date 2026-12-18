namespace SmithboxTests.Linux;

/// <summary>
/// Linux port: StudioCore.Path (Smithbox.Program/Platforms/Path.cs) treats '\' as a separator in the name functions,
/// so archive entry names like "N:\GR\data\Param\param\GameParam\EquipParamWeapon.param" give the same results on
/// Linux as on Windows. Everything else must behave exactly like System.IO.Path.
/// </summary>
public class PathShimTests
{
    private const string EntryName = @"N:\GR\data\Param\param\GameParam\EquipParamWeapon.param";

    [Fact]
    public void GetFileName_OfAnArchiveEntryName_IsTheLastPart()
    {
        Assert.Equal("EquipParamWeapon.param", StudioCore.Path.GetFileName(EntryName));
        Assert.Equal("EquipParamWeapon", StudioCore.Path.GetFileNameWithoutExtension(EntryName));
        Assert.Equal(".param", StudioCore.Path.GetExtension(EntryName));
        Assert.True(StudioCore.Path.HasExtension(EntryName));
    }

    [Fact]
    public void GetFileName_SpanOverloads_MatchTheStringOnes()
    {
        Assert.Equal("EquipParamWeapon.param", StudioCore.Path.GetFileName(EntryName.AsSpan()).ToString());
        Assert.Equal("EquipParamWeapon", StudioCore.Path.GetFileNameWithoutExtension(EntryName.AsSpan()).ToString());
    }

    [Fact]
    public void GetDirectoryName_OfAWindowsStyleName_KeepsItsSeparators()
    {
        Assert.Equal(@"N:\GR\data\Param\param\GameParam", StudioCore.Path.GetDirectoryName(EntryName));
    }

    [Theory]
    [InlineData("/home/user/game/param/GameParam/GameParam.parambnd.dcx")]
    [InlineData("relative/folder/file.txt")]
    [InlineData("file")]
    [InlineData("")]
    public void OrdinaryPaths_BehaveLikeSystemIOPath(string path)
    {
        Assert.Equal(System.IO.Path.GetFileName(path), StudioCore.Path.GetFileName(path));
        Assert.Equal(System.IO.Path.GetFileNameWithoutExtension(path), StudioCore.Path.GetFileNameWithoutExtension(path));
        Assert.Equal(System.IO.Path.GetDirectoryName(path), StudioCore.Path.GetDirectoryName(path));
        Assert.Equal(System.IO.Path.GetExtension(path), StudioCore.Path.GetExtension(path));
    }

    [Fact]
    public void Null_BehavesLikeSystemIOPath()
    {
        Assert.Null(StudioCore.Path.GetFileName((string?)null));
        Assert.Null(StudioCore.Path.GetDirectoryName((string?)null));
    }

    [Fact]
    public void JoinAndCombine_AreUnchanged()
    {
        Assert.Equal(System.IO.Path.Join("a", "b", "c"), StudioCore.Path.Join("a", "b", "c"));
        Assert.Equal(System.IO.Path.Combine("/a", "b"), StudioCore.Path.Combine("/a", "b"));
        Assert.Equal(System.IO.Path.DirectorySeparatorChar, StudioCore.Path.DirectorySeparatorChar);
    }
}

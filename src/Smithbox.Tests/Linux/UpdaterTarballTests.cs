using System.Formats.Tar;
using System.IO.Compression;
using StudioCore.Application;

namespace SmithboxTests.Linux;

/// <summary>
/// Linux port: the updater installs the Linux release from a "-linux-x64.tar.gz" asset. The tarballs here are
/// synthetic, built by the test; they only mimic the release layout (one top-level Smithbox/ folder).
/// </summary>
public class UpdaterTarballTests : IDisposable
{
    private readonly string _folder = System.IO.Path.Join(System.IO.Path.GetTempPath(), $"smithbox-updater-test-{Guid.NewGuid():N}");

    public UpdaterTarballTests()
    {
        TestLogging.Init();
        Directory.CreateDirectory(_folder);
    }

    public void Dispose()
    {
        try { Directory.Delete(_folder, true); } catch (IOException) { }
    }

    private string MakeTarball(Action<TarWriter> write)
    {
        var path = System.IO.Path.Join(_folder, "release-linux-x64.tar.gz");
        using var file = File.Create(path);
        using var gzip = new GZipStream(file, CompressionLevel.Fastest);
        using (var writer = new TarWriter(gzip, TarEntryFormat.Pax))
            write(writer);
        return path;
    }

    private static void AddFile(TarWriter writer, string name, string content, UnixFileMode mode)
    {
        var entry = new PaxTarEntry(TarEntryType.RegularFile, name)
        {
            DataStream = new MemoryStream(System.Text.Encoding.UTF8.GetBytes(content)),
            Mode = mode,
        };
        writer.WriteEntry(entry);
    }

    private const UnixFileMode Executable = UnixFileMode.UserRead | UnixFileMode.UserWrite | UnixFileMode.UserExecute
        | UnixFileMode.GroupRead | UnixFileMode.GroupExecute | UnixFileMode.OtherRead | UnixFileMode.OtherExecute;

    private const UnixFileMode Regular = UnixFileMode.UserRead | UnixFileMode.UserWrite | UnixFileMode.GroupRead
        | UnixFileMode.OtherRead;

    [Fact]
    public async Task Extract_DropsTheTopFolder_KeepsExecutableBitsAndLinks()
    {
        var tarball = MakeTarball(writer =>
        {
            writer.WriteEntry(new PaxTarEntry(TarEntryType.Directory, "Smithbox/") { Mode = Executable });
            AddFile(writer, "Smithbox/Smithbox.Vulkan", "synthetic apphost", Executable);
            AddFile(writer, "Smithbox/Assets/readme.txt", "synthetic asset", Regular);
            writer.WriteEntry(new PaxTarEntry(TarEntryType.SymbolicLink, "Smithbox/smithbox") { LinkName = "Smithbox.Vulkan" });
        });

        var install = System.IO.Path.Join(_folder, "install");
        var reported = new List<string>();
        await ProgramUpdater.ExtractTarGzAsync(tarball, install, (name, _) => reported.Add(name));

        var exe = System.IO.Path.Join(install, "Smithbox.Vulkan");
        Assert.Equal("synthetic apphost", File.ReadAllText(exe));
        Assert.Equal("synthetic asset", File.ReadAllText(System.IO.Path.Join(install, "Assets", "readme.txt")));
        Assert.False(Directory.Exists(System.IO.Path.Join(install, "Smithbox")));

        if (!OperatingSystem.IsWindows())
        {
            Assert.True(File.GetUnixFileMode(exe).HasFlag(UnixFileMode.UserExecute));
            Assert.Equal("Smithbox.Vulkan", new FileInfo(System.IO.Path.Join(install, "smithbox")).LinkTarget);
        }

        Assert.Contains("Smithbox.Vulkan", reported);
    }

    [Fact]
    public async Task Extract_ReplacesExistingFiles()
    {
        var install = System.IO.Path.Join(_folder, "install");
        Directory.CreateDirectory(install);
        File.WriteAllText(System.IO.Path.Join(install, "Smithbox.Vulkan"), "old version");

        var tarball = MakeTarball(writer => AddFile(writer, "Smithbox/Smithbox.Vulkan", "new version", Executable));
        await ProgramUpdater.ExtractTarGzAsync(tarball, install);

        Assert.Equal("new version", File.ReadAllText(System.IO.Path.Join(install, "Smithbox.Vulkan")));
    }

    [Theory]
    [InlineData("Smithbox/../../escaped.txt")]
    [InlineData("Smithbox/Assets/../../../escaped.txt")]
    public async Task Extract_RefusesEntriesOutsideTheFolder(string entryName)
    {
        var tarball = MakeTarball(writer => AddFile(writer, entryName, "should not be written", Regular));
        var install = System.IO.Path.Join(_folder, "a", "install");

        await Assert.ThrowsAsync<Exception>(() => ProgramUpdater.ExtractTarGzAsync(tarball, install));
        Assert.False(File.Exists(System.IO.Path.Join(_folder, "a", "escaped.txt")));
        Assert.False(File.Exists(System.IO.Path.Join(_folder, "escaped.txt")));
    }

    [Fact]
    public async Task Extract_RefusesLinksPointingOutsideTheFolder()
    {
        var tarball = MakeTarball(writer =>
            writer.WriteEntry(new PaxTarEntry(TarEntryType.SymbolicLink, "Smithbox/evil") { LinkName = "../../outside" }));
        var install = System.IO.Path.Join(_folder, "install");

        await Assert.ThrowsAsync<Exception>(() => ProgramUpdater.ExtractTarGzAsync(tarball, install));
        Assert.False(File.Exists(System.IO.Path.Join(install, "evil")));
    }
}

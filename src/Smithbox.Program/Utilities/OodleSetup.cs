using SoulsFormats;
using StudioCore.Platforms;
using System;
using System.IO;
using System.Linq;

namespace StudioCore.Utilities;

/// <summary>
/// Oodle (oo2core) is proprietary and is not shipped with Smithbox.
/// Each Oodle-using game ships its own copy next to its executable, so on project load
/// any oo2core library found in the game directory is copied into the Smithbox program directory,
/// where the SoulsFormats Oodle bindings load it from. The file names come from the platform
/// (<see cref="IPlatform.OodleLibraryNames"/>).
/// </summary>
public static class OodleSetup
{
    /// <summary>
    /// Copies every oo2core library present in <paramref name="gameDirectory"/> that the
    /// program directory does not already have. Works for any project type.
    /// </summary>
    public static void CopyFromGameDirectory(string gameDirectory)
    {
        if (string.IsNullOrEmpty(gameDirectory) || !Directory.Exists(gameDirectory))
            return;

        var platform = PlatformServices.Current;

        // Linux port: the program folder when it can be written, otherwise the per-user Oodle folder
        var targetFolder = TargetFolder;

        foreach (var fileName in platform.OodleLibraryNames)
        {
            var sourcePath = Path.Join(gameDirectory, fileName);
            var targetPath = Path.Join(targetFolder, fileName);

            if (File.Exists(sourcePath) && !File.Exists(targetPath))
            {
                CopyFile(sourcePath, targetPath);
            }
        }

        if (OperatingSystem.IsWindows())
            return;

        if (OperatingSystem.IsLinux())
            CopyWindowsDllsForBridge(gameDirectory);

        if (!Directory.EnumerateFiles(gameDirectory, "oo2core_*_win64.dll").Any())
            return;

        // Say so once per project load when an Oodle game can't be opened until an Oodle library is supplied
        if (!new[] { 6, 8, 9 }.Any(Oodle.IsAvailable))
        {
            Smithbox.LogWarning(typeof(OodleSetup), LOC.Get("PLATFORM_Oodle_Missing", platform.Name, gameDirectory));
        }
        // macOS and Linux arm64 ports: files open through Smithbox's Oodle-compatible library, but are saved uncompressed
        else if (Oodle.UsesCompatLibrary)
        {
            var where = OperatingSystem.IsMacOS()
                ? platform.Name
                : $"{platform.Name} on {System.Runtime.InteropServices.RuntimeInformation.ProcessArchitecture}";
            Smithbox.Log(typeof(OodleSetup), LOC.Get("PLATFORM_Oodle_Compat_In_Use", where));
        }
    }

    private static void CopyWindowsDllsForBridge(string gameDirectory)
    {
        // Linux port: the games are Windows builds, so the game folder (e.g. under Proton) only has the Windows DLL.
        // The Smithbox Oodle bridge (liboo2corelinux64.so.6/.8, src/native/OodleBridge) runs that DLL natively; it
        // looks for it beside itself and in the per-user Oodle folder, so copy it there, as Windows copies the DLL.
        foreach (var version in BridgeVersions)
        {
            var dllName = $"oo2core_{version}_win64.dll";
            var sourcePath = Path.Join(gameDirectory, dllName);
            var bridge = Oodle.FindLibrary(version);

            if (bridge == null || !File.Exists(sourcePath))
                continue;

            var besideBridge = Path.GetDirectoryName(bridge);
            var folder = IsWritableFolder(besideBridge) ? besideBridge : UserOodleFolder;
            var targetPath = Path.Join(folder, dllName);

            if (!File.Exists(targetPath) && !File.Exists(Path.Join(besideBridge, dllName)))
            {
                CopyFile(sourcePath, targetPath);
            }
        }
    }

    /// <summary>The Oodle versions the Linux bridge is built for</summary>
    private static readonly int[] BridgeVersions = { 6, 8 };

    /// <summary>Linux port: the per-user folder for Oodle, used when the program folder is read-only</summary>
    public static string UserOodleFolder => Path.Join(AppDataFolder.Root, "Oodle");

    /// <summary>Where Oodle libraries copied from the game folder go</summary>
    private static string TargetFolder =>
        OperatingSystem.IsWindows() || ProgramFolder.IsWritable ? AppContext.BaseDirectory : UserOodleFolder;

    /// <summary>
    /// Linux port: lets the SoulsFormats Oodle bindings find a library in the per-user Oodle folder. Called once at
    /// startup, before anything uses Oodle.
    /// </summary>
    public static void RegisterSearchFolders()
    {
        if (!OperatingSystem.IsWindows())
            Oodle.AddSearchFolder(UserOodleFolder);
    }

    private static void CopyFile(string source, string target)
    {
        try
        {
            Directory.CreateDirectory(Path.GetDirectoryName(target));
            File.Copy(source, target);
        }
        catch (Exception e)
        {
            Smithbox.LogWarning(typeof(OodleSetup), $"Couldn't copy {Path.GetFileName(source)} to {target}: {e.Message}");
        }
    }

    private static bool IsWritableFolder(string folder)
    {
        if (string.IsNullOrEmpty(folder))
            return false;

        if (Path.TrimEndingDirectorySeparator(Path.GetFullPath(folder))
            == Path.TrimEndingDirectorySeparator(Path.GetFullPath(AppContext.BaseDirectory)))
            return ProgramFolder.IsWritable;

        try
        {
            var probe = Path.Join(folder, $".smithbox-write-test-{Environment.ProcessId}");
            using (File.Create(probe, 1, FileOptions.DeleteOnClose))
            {
            }

            return true;
        }
        catch (Exception)
        {
            return false;
        }
    }
}

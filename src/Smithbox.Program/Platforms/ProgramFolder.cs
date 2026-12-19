using Hexa.NET.ImGui;
using StudioCore.Utilities;
using System;
using System.IO;
using System.Runtime.InteropServices;

namespace StudioCore.Platforms;

/// <summary>
/// Linux port: where Smithbox writes the files it keeps beside the program (the docking layout in imgui.ini, the copied
/// Oodle library, Camera Clips).
///
/// Run from a folder the user owns (the portable build, or a build from source) that is the program folder, as on
/// Windows. An installed package (/opt/smithbox), an AppImage or a Flatpak is read-only, so there the files go to a
/// folder of the same name under the per-user data folder (~/.local/share/Smithbox/v3) instead. On Windows the program
/// folder is always used, as upstream does.
///
/// macOS: inside an app bundle (Smithbox.app/Contents/MacOS) the program folder is never written, even when the user
/// owns it, because a changed bundle no longer matches its code signature; the per-user folder
/// (~/Library/Application Support/Smithbox/v3) is used instead.
/// </summary>
public static class ProgramFolder
{
    private static readonly Lazy<bool> _isWritable = new(CheckWritable);

    /// <summary>Whether files can be created in the program folder</summary>
    public static bool IsWritable => _isWritable.Value;

    /// <summary>
    /// The folder to write a file or folder that lives beside the program: the program folder where it can be written
    /// (always on Windows), otherwise the per-user data folder.
    /// </summary>
    public static string WritableRoot =>
        OperatingSystem.IsWindows() || IsWritable ? AppContext.BaseDirectory : AppDataFolder.Root;

    /// <summary>
    /// <see cref="WritableRoot"/> joined with <paramref name="relativePath"/>
    /// </summary>
    public static string Writable(string relativePath) => Path.Join(WritableRoot, relativePath);

    private static bool CheckWritable()
    {
        if (OperatingSystem.IsMacOS() && IsInsideAppBundle(AppContext.BaseDirectory))
            return false;

        try
        {
            var probe = Path.Join(AppContext.BaseDirectory, $".smithbox-write-test-{Environment.ProcessId}");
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

    /// <summary>Whether <paramref name="folder"/> is the Contents/MacOS folder of a macOS app bundle</summary>
    public static bool IsInsideAppBundle(string folder)
    {
        var trimmed = Path.TrimEndingDirectorySeparator(folder ?? "");
        var contents = Path.GetDirectoryName(trimmed);
        var bundle = Path.GetDirectoryName(contents ?? "");

        return Path.GetFileName(trimmed) == "MacOS"
            && Path.GetFileName(contents) == "Contents"
            && bundle != null
            && bundle.EndsWith(".app", StringComparison.OrdinalIgnoreCase);
    }

    // Kept for the life of the ImGui context, which only stores the pointer
    private static IntPtr _iniPath;

    /// <summary>
    /// Points ImGui's imgui.ini (window and docking layout) at the per-user folder when the program folder is read-only,
    /// starting from the layout shipped with the program. Call right after creating the ImGui context.
    /// </summary>
    public static unsafe void ConfigureImGuiIni()
    {
        if (OperatingSystem.IsWindows() || IsWritable)
            return; // imgui.ini in the working directory, which the apps set to the program folder

        try
        {
            var target = Path.Join(AppDataFolder.Root, "imgui.ini");

            if (!File.Exists(target))
            {
                var shipped = Path.Join(AppContext.BaseDirectory, "imgui.ini");

                Directory.CreateDirectory(AppDataFolder.Root);

                if (File.Exists(shipped))
                    File.Copy(shipped, target);
            }

            if (_iniPath == IntPtr.Zero)
                _iniPath = Marshal.StringToCoTaskMemUTF8(target);

            var io = ImGui.GetIO();
            io.IniFilename = (byte*)_iniPath;
        }
        catch (Exception e)
        {
            Smithbox.LogWarning(typeof(ProgramFolder), $"The window layout can't be saved: {e.Message}");
        }
    }
}

using System;
using System.Diagnostics;
using System.IO;

namespace StudioCore.Platforms;

/// <summary>
/// Linux port: <see cref="UnixPlatform"/> with Linux desktop integration. Revealing a file selects it in the file
/// manager through the freedesktop FileManager1 D-Bus interface (Nautilus, Dolphin, Nemo, Thunar, Caja, ...) and falls
/// back to opening its folder when no file manager provides it.
/// </summary>
public class LinuxPlatform : UnixPlatform
{
    public LinuxPlatform() : base(isMac: false)
    {
    }

    public override void RevealFile(string file)
    {
        if (!PlatformProcess.TryFullPath(file, out var full))
            return;

        if (File.Exists(full) && TryShowItem(full))
            return;

        base.RevealFile(file);
    }

    private static bool TryShowItem(string fullPath)
    {
        try
        {
            var info = new ProcessStartInfo("dbus-send")
            {
                UseShellExecute = false,
                RedirectStandardOutput = true,
                RedirectStandardError = true,
            };
            info.ArgumentList.Add("--session");
            info.ArgumentList.Add("--print-reply");
            info.ArgumentList.Add("--dest=org.freedesktop.FileManager1");
            info.ArgumentList.Add("--type=method_call");
            info.ArgumentList.Add("/org/freedesktop/FileManager1");
            info.ArgumentList.Add("org.freedesktop.FileManager1.ShowItems");
            info.ArgumentList.Add($"array:string:{new Uri(fullPath).AbsoluteUri}");
            info.ArgumentList.Add("string:");

            using var process = Process.Start(info);
            if (process == null)
                return false;

            // A file manager answers within a moment; don't hold up the UI if the bus is slow or absent
            if (!process.WaitForExit(3000))
            {
                try { process.Kill(); } catch (Exception) { }
                return false;
            }

            return process.ExitCode == 0;
        }
        catch (Exception)
        {
            // dbus-send not installed, or no session bus
            return false;
        }
    }
}

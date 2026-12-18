using System;
using System.IO;
using IOPath = System.IO.Path;

namespace StudioCore;

/// <summary>
/// Linux port: a drop-in for <see cref="System.IO.Path"/> inside the StudioCore namespaces.
///
/// FromSoftware archives store entry names as Windows paths ("N:\GR\data\Param\param\GameParam\EquipParamWeapon.param").
/// On Windows, <see cref="System.IO.Path"/> treats '\' as a separator, so Path.GetFileName on such a name gives
/// "EquipParamWeapon.param". On Linux '\' is an ordinary character, so the same call returns the whole string. Upstream
/// Smithbox calls Path.GetFileName / GetFileNameWithoutExtension / GetDirectoryName on archive entry names in hundreds of
/// places (params, havok, emevd, lua, textures, gparams...). On Linux that made, for example, saved params never match
/// their binder entries, so regulation.bin was written unchanged.
///
/// C# resolves a type in an enclosing namespace (StudioCore) before the ones imported by using directives, so every
/// "Path.X" in Smithbox.Program binds to this class without touching the call sites. The name functions below also treat
/// '\' as a separator when the OS doesn't; everything else forwards to <see cref="System.IO.Path"/> unchanged. On
/// Windows every member behaves exactly like <see cref="System.IO.Path"/>.
///
/// A real Linux file name containing '\' is legal but practically never seen; such a name would be split here.
/// </summary>
public static class Path
{
    public static readonly char DirectorySeparatorChar = IOPath.DirectorySeparatorChar;
    public static readonly char AltDirectorySeparatorChar = IOPath.AltDirectorySeparatorChar;
    public static readonly char VolumeSeparatorChar = IOPath.VolumeSeparatorChar;
    public static readonly char PathSeparator = IOPath.PathSeparator;

    /// <summary>True where the OS itself doesn't treat '\' as a separator (Linux, macOS)</summary>
    private static readonly bool NeedsBackslashHandling = IOPath.DirectorySeparatorChar != '\\';

    /// <summary>
    /// The path with '\' turned into '/', where that matters (the OS doesn't treat '\' as a separator and the path has
    /// one). Returns the original string otherwise, so Windows and ordinary Linux paths take the plain route.
    /// </summary>
    private static string Normalize(string path)
    {
        if (!NeedsBackslashHandling || path == null || path.IndexOf('\\') < 0)
            return path;

        return path.Replace('\\', '/');
    }

    // --- Name functions: '\' is a separator ---

    public static string GetFileName(string path) => IOPath.GetFileName(Normalize(path));

    public static ReadOnlySpan<char> GetFileName(ReadOnlySpan<char> path) =>
        NeedsBackslashHandling && path.IndexOf('\\') >= 0
            ? IOPath.GetFileName(Normalize(path.ToString()).AsSpan())
            : IOPath.GetFileName(path);

    public static string GetFileNameWithoutExtension(string path) =>
        IOPath.GetFileNameWithoutExtension(Normalize(path));

    public static ReadOnlySpan<char> GetFileNameWithoutExtension(ReadOnlySpan<char> path) =>
        NeedsBackslashHandling && path.IndexOf('\\') >= 0
            ? IOPath.GetFileNameWithoutExtension(Normalize(path.ToString()).AsSpan())
            : IOPath.GetFileNameWithoutExtension(path);

    public static string GetExtension(string path) => IOPath.GetExtension(Normalize(path));

    public static ReadOnlySpan<char> GetExtension(ReadOnlySpan<char> path) => IOPath.GetExtension(path);

    public static bool HasExtension(string path) => IOPath.HasExtension(Normalize(path));

    /// <summary>
    /// The directory part. For a Windows-style name ('\' and no '/') the result keeps '\' separators, as on Windows,
    /// so it can be put back into an archive entry name.
    /// </summary>
    public static string GetDirectoryName(string path)
    {
        var normalized = Normalize(path);

        if (ReferenceEquals(normalized, path))
            return IOPath.GetDirectoryName(path);

        var result = IOPath.GetDirectoryName(normalized);

        if (result != null && path.IndexOf('/') < 0)
            result = result.Replace('/', '\\');

        return result;
    }

    public static string ChangeExtension(string path, string extension) => IOPath.ChangeExtension(path, extension);

    // --- Everything else: unchanged ---

    public static string Combine(string path1, string path2) => IOPath.Combine(path1, path2);
    public static string Combine(string path1, string path2, string path3) => IOPath.Combine(path1, path2, path3);
    public static string Combine(string path1, string path2, string path3, string path4) =>
        IOPath.Combine(path1, path2, path3, path4);
    public static string Combine(params string[] paths) => IOPath.Combine(paths);

    public static string Join(string path1, string path2) => IOPath.Join(path1, path2);
    public static string Join(string path1, string path2, string path3) => IOPath.Join(path1, path2, path3);
    public static string Join(string path1, string path2, string path3, string path4) =>
        IOPath.Join(path1, path2, path3, path4);
    public static string Join(params string[] paths) => IOPath.Join(paths);
    public static string Join(ReadOnlySpan<char> path1, ReadOnlySpan<char> path2) => IOPath.Join(path1, path2);
    public static string Join(ReadOnlySpan<char> path1, ReadOnlySpan<char> path2, ReadOnlySpan<char> path3) =>
        IOPath.Join(path1, path2, path3);

    public static bool Exists(string path) => IOPath.Exists(path);
    public static string GetFullPath(string path) => IOPath.GetFullPath(path);
    public static string GetFullPath(string path, string basePath) => IOPath.GetFullPath(path, basePath);
    public static string GetRelativePath(string relativeTo, string path) => IOPath.GetRelativePath(relativeTo, path);
    public static string GetPathRoot(string path) => IOPath.GetPathRoot(path);
    public static bool IsPathRooted(string path) => IOPath.IsPathRooted(path);
    public static bool IsPathFullyQualified(string path) => IOPath.IsPathFullyQualified(path);
    public static string TrimEndingDirectorySeparator(string path) => IOPath.TrimEndingDirectorySeparator(path);
    public static bool EndsInDirectorySeparator(string path) => IOPath.EndsInDirectorySeparator(path);
    public static char[] GetInvalidFileNameChars() => IOPath.GetInvalidFileNameChars();
    public static char[] GetInvalidPathChars() => IOPath.GetInvalidPathChars();
    public static string GetTempPath() => IOPath.GetTempPath();
    public static string GetTempFileName() => IOPath.GetTempFileName();
    public static string GetRandomFileName() => IOPath.GetRandomFileName();
}

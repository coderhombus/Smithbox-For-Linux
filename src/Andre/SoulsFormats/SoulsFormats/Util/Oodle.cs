using System;
using System.IO;
using System.Runtime.InteropServices;
using System.Threading;

namespace SoulsFormats;

public class Oodle
{
    public class NoOodleFoundException : Exception
    {
        public NoOodleFoundException(string message) : base(message) { }
    }

    // Logical library names for the Oodle26/28/29 DllImports. The resolver below maps each to the file this OS uses,
    // so one build works on every platform (no #if per OS).
    internal const string Lib6 = "oo2core_6";
    internal const string Lib8 = "oo2core_8";
    internal const string Lib9 = "oo2core_9";

    /// <summary>The Oodle library file for a version (6, 8 or 9) on the running OS, as the games ship it</summary>
    public static string LibraryFileName(int version)
    {
        if (OperatingSystem.IsWindows())
            return $"oo2core_{version}_win64.dll";

        if (OperatingSystem.IsMacOS())
            return $"liboo2coremac64.2.{version}.dylib";

        return $"liboo2corelinux64.so.{version}";
    }

    private static int _resolverRegistered;

    /// <summary>
    /// Maps the logical names to this OS's file, loading it from the program folder first (where OodleSetup copies it;
    /// in a release the SoulsFormats assembly itself sits in Libs) and then by the normal search. Called from the
    /// Oodle26/28/29 static constructors, so it is in place before their first P/Invoke. Once per assembly.
    /// </summary>
    internal static void RegisterResolver()
    {
        if (Interlocked.Exchange(ref _resolverRegistered, 1) == 1)
            return;

        NativeLibrary.SetDllImportResolver(typeof(Oodle).Assembly, (libraryName, assembly, searchPath) =>
        {
            int version = libraryName switch { Lib6 => 6, Lib8 => 8, Lib9 => 9, _ => 0 };
            if (version == 0)
                return IntPtr.Zero; // not Oodle: default probing

            var fileName = LibraryFileName(version);
            var found = FindLibrary(version);

            if (found != null && NativeLibrary.TryLoad(found, out var handle))
                return handle;

            return NativeLibrary.TryLoad(fileName, assembly, searchPath, out handle) ? handle : IntPtr.Zero;
        });
    }

    // Linux port: where the Oodle library may be, in order. The program folder, then the folders the app adds with
    // AddSearchFolder: an installed Linux package or AppImage can't write to its program folder, so Smithbox copies
    // the game's Oodle to a per-user folder instead.
    private static string[] _searchFolders = { AppContext.BaseDirectory };

    /// <summary>Folders searched for the Oodle library, the program folder first</summary>
    public static System.Collections.Generic.IReadOnlyList<string> SearchFolders => Volatile.Read(ref _searchFolders);

    /// <summary>Adds a folder to search for the Oodle library, after the ones already listed</summary>
    public static void AddSearchFolder(string folder)
    {
        if (string.IsNullOrEmpty(folder))
            return;

        lock (typeof(Oodle))
        {
            if (Array.IndexOf(_searchFolders, folder) >= 0)
                return;

            var folders = new string[_searchFolders.Length + 1];
            _searchFolders.CopyTo(folders, 0);
            folders[^1] = folder;
            Volatile.Write(ref _searchFolders, folders);
        }
    }

    /// <summary>The full path of this OS's Oodle library for a version, from the first search folder that has it</summary>
    public static string FindLibrary(int version)
    {
        var path = FindInSearchFolders(LibraryFileName(version));

        // macOS and Linux arm64 ports: no Oodle for these comes with the games, so a missing 2.9 library is stood in
        // for by Smithbox's own (src/native/OodleCompat), which takes the same calls. On Linux arm64 a
        // liboo2corelinux64.so.9 found is most likely the x86-64 one, which can't load, so it is skipped then.
        if (version == 9 && NeedsCompatLibrary && (path == null || !IsLibraryUsable(path)))
            path = FindInSearchFolders(CompatLibraryFileName) ?? path;

        return path;
    }

    private static string FindInSearchFolders(string fileName)
    {
        foreach (var folder in SearchFolders)
        {
            var path = Path.Join(folder, fileName);
            if (File.Exists(path))
                return path;
        }

        return null;
    }

    /// <summary>
    /// macOS and Linux arm64 ports: Smithbox's Oodle-compatible library (src/native/OodleCompat). It decompresses with
    /// the open-source ooz decoder and "compresses" by storing: what it writes any Oodle reads, but uncompressed.
    /// </summary>
    public static string CompatLibraryFileName =>
        OperatingSystem.IsMacOS() ? "libSmithboxOodleCompat.dylib" : "libSmithboxOodleCompat.so";

    /// <summary>
    /// Whether this platform has no Oodle of its own to use: macOS, and Linux on anything but x86-64 (such as Asahi
    /// Linux on Apple Silicon), where neither the Linux bridge (it runs the games' Windows x86-64 DLL) nor Oodle's
    /// x86-64 Linux library can run. Smithbox's compatible library stands in there.
    /// </summary>
    public static bool NeedsCompatLibrary =>
        OperatingSystem.IsMacOS()
        || (OperatingSystem.IsLinux() && RuntimeInformation.ProcessArchitecture != Architecture.X64);

    /// <summary>
    /// Whether Oodle calls go to Smithbox's compatible library (see <see cref="CompatLibraryFileName"/>) rather than
    /// to a real Oodle library: reading works, and files saved with Oodle compression are stored uncompressed.
    /// </summary>
    public static bool UsesCompatLibrary
    {
        get
        {
            if (!NeedsCompatLibrary || IsAvailableNative(6) || IsAvailableNative(8))
                return false;

            var path = FindLibrary(9);
            return path != null && Path.GetFileName(path) == CompatLibraryFileName && IsLibraryUsable(path);
        }
    }

    private static bool IsAvailableNative(int version)
    {
        var path = FindInSearchFolders(LibraryFileName(version));
        return path != null && IsLibraryUsable(path);
    }

    /// <summary>
    /// Linux port: the Smithbox Oodle bridge (src/native/OodleBridge) is a liboo2corelinux64.so.N that forwards to the
    /// game's Windows DLL. It reports through SmithboxOodleBridge_IsReady whether that DLL is there, so a bridge
    /// without its DLL isn't preferred over a native Oodle library that works. Any other library is usable as is.
    /// </summary>
    private static unsafe bool IsLibraryUsable(string path)
    {
        if (OperatingSystem.IsWindows())
            return true;

        if (!NativeLibrary.TryLoad(path, out var handle))
            return false;

        if (!NativeLibrary.TryGetExport(handle, "SmithboxOodleBridge_IsReady", out var isReady))
            return true;

        return ((delegate* unmanaged<int>)isReady)() != 0;
    }

    static bool Oodle6Exists = false;
    static bool Oodle8Exists = false;
    static bool Oodle9Exists = false;

    /// <summary>Whether a usable Oodle library for this version (6, 8 or 9) is in a search folder</summary>
    public static bool IsAvailable(int version) => OodleFileExists(version);

    private static bool OodleFileExists(int version)
    {
        var path = FindLibrary(version);
        return path != null && IsLibraryUsable(path);
    }

    private static bool CanUseOodle6()
    {
        if (!Oodle6Exists && OodleFileExists(6))
            Oodle6Exists = true;

        return Oodle6Exists;
    }

    private static bool CanUseOodle8()
    {
        if (!Oodle8Exists && OodleFileExists(8))
            Oodle8Exists = true;

        return Oodle8Exists;
    }

    private static bool CanUseOodle9()
    {
        if (!Oodle9Exists && OodleFileExists(9))
            Oodle9Exists = true;

        return Oodle9Exists;
    }

    /// <summary>
    /// Returns oodle class to use for compression and decompression.
    /// </summary>
    /// <param name="compressionLevel">Used to determine preferred oodle. If not applicable, any available oodle will be used.</param>
    public static IOodleCompressor GetOodleCompressor(int compressionLevel = -1)
    {
        if (compressionLevel != -1)
        {
            // Try to get preferred oodle using compressionLevel.
            if (compressionLevel == 9)
            {
                if (CanUseOodle6())
                    return new Oodle26();

                if (CanUseOodle8())
                    return new Oodle28();

                if (CanUseOodle9())
                    return new Oodle29();
            }
            else if (compressionLevel == 6)
            {
                if (CanUseOodle6())
                    return new Oodle26();

                if (CanUseOodle8())
                    return new Oodle28();

                if (CanUseOodle9())
                    return new Oodle29();
            }
        }
        else
        {
            if (CanUseOodle6())
                return new Oodle26();

            if (CanUseOodle8())
                return new Oodle28();

            if (CanUseOodle9())
                return new Oodle29();
        }
        // macOS and Linux arm64 ports: the games ship only Windows x86-64 Oodle DLLs, which can't run there, so the
        // upstream advice to copy the library from the game folder can't work
        if (OperatingSystem.IsMacOS())
            throw new NoOodleFoundException($"No Oodle library could be loaded. The game's oo2core_*_win64.dll can't run on macOS, "
                + $"and Smithbox's own Oodle-compatible library ({CompatLibraryFileName}) is missing from the program folder, "
                + $"so this Smithbox build is incomplete: rebuild it with 'make publish-macos' on a Mac. "
                + $"A native {LibraryFileName(9)} in the program folder or in the Smithbox Oodle folder is used instead if present.");

        if (NeedsCompatLibrary)
            throw new NoOodleFoundException($"No Oodle library could be loaded. The game's oo2core_*_win64.dll can't run on "
                + $"{RuntimeInformation.ProcessArchitecture} Linux, and Smithbox's own Oodle-compatible library ({CompatLibraryFileName}) "
                + $"is missing from the program folder, so this Smithbox build is incomplete: rebuild it with 'make publish' on this machine.");

        throw new NoOodleFoundException($"Could not find a supported version of oo2core. "
            + $"Oodle is not distributed with Smithbox. Load a Sekiro, Elden Ring, Armored Core VI or Nightreign project so it is copied from the game folder, "
            + $"or copy {LibraryFileName(6)}, {LibraryFileName(8)} or {LibraryFileName(9)} from one of those game folders into the Smithbox program directory");
    }

    [StructLayout(LayoutKind.Sequential)]
    public struct OodleLZ_CompressOptions
    {
        public uint verbosity;
        public int minMatchLen;
        [MarshalAs(UnmanagedType.Bool)]
        public bool seekChunkReset;
        public int seekChunkLen;
        public Oodle.OodleLZ_Profile profile;
        public int dictionarySize;
        public int spaceSpeedTradeoffBytes;
        public int maxHuffmansPerChunk;
        [MarshalAs(UnmanagedType.Bool)]
        public bool sendQuantumCRCs;
        public int maxLocalDictionarySize;
        public int makeLongRangeMatcher;
        public int matchTableSizeLog2;
    }

    public enum OodleLZ_CompressionLevel : int
    {
        OodleLZ_CompressionLevel_None = 0,
        OodleLZ_CompressionLevel_SuperFast = 1,
        OodleLZ_CompressionLevel_VeryFast = 2,
        OodleLZ_CompressionLevel_Fast = 3,
        OodleLZ_CompressionLevel_Normal = 4,

        OodleLZ_CompressionLevel_Optimal1 = 5,
        OodleLZ_CompressionLevel_Optimal2 = 6,
        OodleLZ_CompressionLevel_Optimal3 = 7,
        OodleLZ_CompressionLevel_Optimal4 = 8,
        OodleLZ_CompressionLevel_Optimal5 = 9,

        OodleLZ_CompressionLevel_HyperFast1 = -1,
        OodleLZ_CompressionLevel_HyperFast2 = -2,
        OodleLZ_CompressionLevel_HyperFast3 = -3,
        OodleLZ_CompressionLevel_HyperFast4 = -4,

        OodleLZ_CompressionLevel_HyperFast = OodleLZ_CompressionLevel_HyperFast1,
        OodleLZ_CompressionLevel_Optimal = OodleLZ_CompressionLevel_Optimal2,
        OodleLZ_CompressionLevel_Max = OodleLZ_CompressionLevel_Optimal5,
        OodleLZ_CompressionLevel_Min = OodleLZ_CompressionLevel_HyperFast4,

        OodleLZ_CompressionLevel_Force32 = 0x40000000,
        OodleLZ_CompressionLevel_Invalid = OodleLZ_CompressionLevel_Force32
    }

    public enum OodleLZ_Compressor : int
    {
        OodleLZ_Compressor_Invalid = -1,
        OodleLZ_Compressor_None = 3,

        OodleLZ_Compressor_Kraken = 8,
        OodleLZ_Compressor_Leviathan = 13,
        OodleLZ_Compressor_Mermaid = 9,
        OodleLZ_Compressor_Selkie = 11,
        OodleLZ_Compressor_Hydra = 12,

        OodleLZ_Compressor_BitKnit = 10,
        OodleLZ_Compressor_LZB16 = 4,
        OodleLZ_Compressor_LZNA = 7,
        OodleLZ_Compressor_LZH = 0,
        OodleLZ_Compressor_LZHLW = 1,
        OodleLZ_Compressor_LZNIB = 2,
        OodleLZ_Compressor_LZBLW = 5,
        OodleLZ_Compressor_LZA = 6,

        OodleLZ_Compressor_Count = 14,
        OodleLZ_Compressor_Force32 = 0x40000000
    }

    public enum OodleLZ_CheckCRC : int
    {
        OodleLZ_CheckCRC_No = 0,
        OodleLZ_CheckCRC_Yes = 1,
        OodleLZ_CheckCRC_Force32 = 0x40000000
    }

    public enum OodleLZ_Decode_ThreadPhase : int
    {
        OodleLZ_Decode_ThreadPhase1 = 1,
        OodleLZ_Decode_ThreadPhase2 = 2,
        OodleLZ_Decode_ThreadPhaseAll = 3,
        OodleLZ_Decode_Unthreaded = OodleLZ_Decode_ThreadPhaseAll
    }

    public enum OodleLZ_FuzzSafe : int
    {
        OodleLZ_FuzzSafe_No = 0,
        OodleLZ_FuzzSafe_Yes = 1
    }

    public enum OodleLZ_Profile : int
    {
        OodleLZ_Profile_Main = 0,
        OodleLZ_Profile_Reduced = 1,
        OodleLZ_Profile_Force32 = 0x40000000
    }

    public enum OodleLZ_Verbosity : int
    {
        OodleLZ_Verbosity_None = 0,
        OodleLZ_Verbosity_Minimal = 1,
        OodleLZ_Verbosity_Some = 2,
        OodleLZ_Verbosity_Lots = 3,
        OodleLZ_Verbosity_Force32 = 0x40000000
    }
}

// Smithbox Oodle bridge (Linux port).
//
// FromSoftware's Windows games ship Oodle only as a Windows DLL (oo2core_6_win64.dll, oo2core_8_win64.dll). Oodle is
// proprietary, so Smithbox can't ship it, and there is no Linux build of these versions. This library is built as
// liboo2corelinux64.so.<N>, the name Smithbox loads on Linux (SoulsFormats/Util/Oodle.cs), and forwards every Oodle
// function Smithbox calls to the game's own Windows DLL, loaded with linoodle's PE loader (no Wine involved).
//
// It contains no Oodle code: the DLL is read at run time from the user's game install (Smithbox copies it next to
// this library when a project is loaded).
//
// Smithbox imports five functions, with signatures that differ between Oodle versions (see Oodle26/28/29.cs). Every
// argument is an integer or a pointer, so each export forwards a fixed number of 64-bit slots through a Microsoft x64
// ABI function pointer: the callee reads the arguments it has and ignores the rest, and the caller owns the stack in
// both ABIs. That keeps one source for every version.
//
// Build: scripts/build-oodle-bridge.sh (clones linoodle at a pinned commit and builds .so.6 and .so.8).

#include "windows_library.h"

#include <dlfcn.h>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <mutex>
#include <string>

#ifndef OODLE_DLL_NAME
#error "Define OODLE_DLL_NAME, e.g. -DOODLE_DLL_NAME=\"oo2core_6_win64.dll\""
#endif

namespace {

typedef uint64_t a64;
typedef __attribute__((ms_abi)) a64 (*tForward)(a64, a64, a64, a64, a64, a64, a64, a64, a64, a64, a64, a64, a64, a64);

// Returned when the DLL can't be loaded. Smithbox treats a result <= 0 from Compress/Decompress as a failure, and
// a negative buffer size makes the managed array allocation throw, so a missing DLL becomes a managed error instead
// of a write into a zero-length buffer.
const a64 kFailure = static_cast<a64>(-1);

struct Bridge {
    WindowsLibrary* library = nullptr;
    tForward compress = nullptr;
    tForward decompress = nullptr;
    tForward compressedBufferSizeNeeded = nullptr;
    tForward decodeBufferSize = nullptr;
    tForward compressOptionsGetDefault = nullptr;
};

Bridge g_bridge;
std::mutex g_loadMutex;

// The folder this library was loaded from, with a trailing '/'
std::string OwnFolder()
{
    Dl_info info{};
    if (dladdr(reinterpret_cast<void*>(&OwnFolder), &info) == 0 || info.dli_fname == nullptr)
        return "";

    std::string path(info.dli_fname);
    auto slash = path.rfind('/');
    return slash == std::string::npos ? "" : path.substr(0, slash + 1);
}

bool FileExists(const std::string& path)
{
    FILE* file = std::fopen(path.c_str(), "rb");
    if (file == nullptr)
        return false;
    std::fclose(file);
    return true;
}

// The DLL beside this library first (where Smithbox puts it), then SMITHBOX_OODLE_DLL_DIR, then Smithbox's per-user
// Oodle folder, then the working directory
std::string FindDll()
{
    std::string beside = OwnFolder() + OODLE_DLL_NAME;
    if (FileExists(beside))
        return beside;

    if (const char* dir = std::getenv("SMITHBOX_OODLE_DLL_DIR"); dir != nullptr && *dir != '\0') {
        std::string fromEnv = std::string(dir) + "/" + OODLE_DLL_NAME;
        if (FileExists(fromEnv))
            return fromEnv;
    }

    // Smithbox's per-user Oodle folder (Utilities/OodleSetup.cs), used when the program folder is read-only
    // (an installed package or AppImage): $XDG_DATA_HOME/Smithbox/v3/Oodle, or ~/.local/share/Smithbox/v3/Oodle
    std::string dataHome;
    if (const char* xdg = std::getenv("XDG_DATA_HOME"); xdg != nullptr && *xdg == '/')
        dataHome = xdg;
    else if (const char* home = std::getenv("HOME"); home != nullptr && *home != '\0')
        dataHome = std::string(home) + "/.local/share";

    if (!dataHome.empty()) {
        std::string userFolder = dataHome + "/Smithbox/v3/Oodle/" + OODLE_DLL_NAME;
        if (FileExists(userFolder))
            return userFolder;
    }

    return OODLE_DLL_NAME;
}

tForward Export(const char* name)
{
    auto address = reinterpret_cast<tForward>(g_bridge.library->GetExport(name));
    if (address == nullptr)
        std::fprintf(stderr, "[smithbox-oodle-bridge] %s has no export %s\n", OODLE_DLL_NAME, name);
    return address;
}

// Loads the DLL if it isn't loaded yet. Retried on each call until it succeeds, since Smithbox may copy the DLL in
// after this library was first used (when a project for the game is loaded).
void EnsureLoaded()
{
    std::lock_guard<std::mutex> lock(g_loadMutex);

    if (g_bridge.library != nullptr)
        return;

    std::string path = FindDll();

    if (!FileExists(path)) {
        // Normal until an Oodle game's project is loaded (Smithbox checks whether the bridge is ready at startup and
        // logs its own warning when a game needs Oodle), so only reported when asked for
        static bool warned = false; // once: this is retried on every call
        if (warned || std::getenv("SMITHBOX_OODLE_DEBUG") == nullptr)
            return;
        warned = true;
        std::fprintf(stderr,
            "[smithbox-oodle-bridge] %s not found in '%s'. Smithbox copies it there from the game folder when a "
            "project for that game is loaded.\n", OODLE_DLL_NAME, OwnFolder().c_str());
        return;
    }

    try {
        // Kept for the life of the process: the mapped code must stay valid while Smithbox runs
        g_bridge.library = new WindowsLibrary(WindowsLibrary::Load(path.c_str()));
    }
    catch (const std::exception& e) {
        std::fprintf(stderr, "[smithbox-oodle-bridge] failed to load %s: %s\n", path.c_str(), e.what());
        g_bridge.library = nullptr;
        return;
    }

    g_bridge.compress = Export("OodleLZ_Compress");
    g_bridge.decompress = Export("OodleLZ_Decompress");
    g_bridge.compressedBufferSizeNeeded = Export("OodleLZ_GetCompressedBufferSizeNeeded");
    g_bridge.decodeBufferSize = Export("OodleLZ_GetDecodeBufferSize");
    g_bridge.compressOptionsGetDefault = Export("OodleLZ_CompressOptions_GetDefault");
}

a64 Forward(tForward Bridge::*function, a64 a0, a64 a1, a64 a2, a64 a3, a64 a4, a64 a5, a64 a6, a64 a7, a64 a8,
            a64 a9, a64 a10, a64 a11, a64 a12, a64 a13, a64 onFailure)
{
    EnsureLoaded();

    tForward target = g_bridge.*function;
    if (g_bridge.library == nullptr || target == nullptr)
        return onFailure;

    // The DLL reads Windows thread state (TEB) through gs: set it up for the calling thread
    WindowsLibrary::SetupCall();
    return target(a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13);
}

} // namespace

#define BRIDGE_EXPORT extern "C" __attribute__((visibility("default")))
#define BRIDGE_PARAMS a64 a0, a64 a1, a64 a2, a64 a3, a64 a4, a64 a5, a64 a6, a64 a7, a64 a8, a64 a9, a64 a10, \
                      a64 a11, a64 a12, a64 a13
#define BRIDGE_ARGS a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13

BRIDGE_EXPORT a64 OodleLZ_Compress(BRIDGE_PARAMS)
{
    return Forward(&Bridge::compress, BRIDGE_ARGS, kFailure);
}

BRIDGE_EXPORT a64 OodleLZ_Decompress(BRIDGE_PARAMS)
{
    return Forward(&Bridge::decompress, BRIDGE_ARGS, kFailure);
}

BRIDGE_EXPORT a64 OodleLZ_GetCompressedBufferSizeNeeded(BRIDGE_PARAMS)
{
    return Forward(&Bridge::compressedBufferSizeNeeded, BRIDGE_ARGS, kFailure);
}

BRIDGE_EXPORT a64 OodleLZ_GetDecodeBufferSize(BRIDGE_PARAMS)
{
    return Forward(&Bridge::decodeBufferSize, BRIDGE_ARGS, kFailure);
}

// A null options pointer makes Smithbox's Marshal.PtrToStructure throw, a managed error
BRIDGE_EXPORT a64 OodleLZ_CompressOptions_GetDefault(BRIDGE_PARAMS)
{
    return Forward(&Bridge::compressOptionsGetDefault, BRIDGE_ARGS, 0);
}

// For Smithbox (SoulsFormats/Util/Oodle.cs): 1 when the game's DLL is loaded and has every export Smithbox calls, so
// a bridge without its DLL isn't picked over a native Oodle library that works.
BRIDGE_EXPORT int SmithboxOodleBridge_IsReady()
{
    EnsureLoaded();

    return g_bridge.library != nullptr && g_bridge.compress != nullptr && g_bridge.decompress != nullptr
        && g_bridge.compressedBufferSizeNeeded != nullptr && g_bridge.decodeBufferSize != nullptr
        && g_bridge.compressOptionsGetDefault != nullptr;
}

#pragma once

#ifdef _WIN32
#define WIN32_LEAN_AND_MEAN             // Exclude rarely-used stuff from Windows headers
// Windows Header Files
#include <windows.h>

#define DllExport extern "C"  __declspec( dllexport )
#else
// Linux port: built as libNavGen.so with CMakeLists.txt
#include <cstring>
#define DllExport extern "C" __attribute__((visibility("default")))
#endif

# Smithbox Oodle bridge (Linux). Builds liboo2corelinux64.so.6 and liboo2corelinux64.so.8, which forward to the
# games' own oo2core_6_win64.dll / oo2core_8_win64.dll through linoodle's PE loader. See oodle_bridge.cpp.
#
#   cmake -S src/native/OodleBridge -B build/oodle -DLINOODLE_DIR=/path/to/linoodle -DCMAKE_BUILD_TYPE=Release
#   cmake --build build/oodle
#
# scripts/build-oodle-bridge.sh does this, fetching linoodle at a pinned commit.
cmake_minimum_required(VERSION 3.12)
project(smithbox_oodle_bridge C CXX ASM)

set(LINOODLE_DIR "" CACHE PATH "Checkout of https://github.com/McSimp/linoodle (with its pe-parse submodule)")
if(NOT EXISTS "${LINOODLE_DIR}/windows_library.cpp")
    message(FATAL_ERROR "LINOODLE_DIR must point to a linoodle checkout (got '${LINOODLE_DIR}')")
endif()

find_package(Threads REQUIRED)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_POSITION_INDEPENDENT_CODE ON)

# pe-parse as a static library inside the bridge; its own warnings must not fail the build on newer compilers
set(BUILD_SHARED_LIBS OFF CACHE BOOL "" FORCE)
set(PEPARSE_ENABLE_TESTING OFF CACHE BOOL "" FORCE)
set(BUILD_COMMAND_LINE_TOOLS OFF CACHE BOOL "" FORCE)
add_subdirectory("${LINOODLE_DIR}/pe-parse" pe-parse EXCLUDE_FROM_ALL)
foreach(target pe-parser-library pe-parse)
    if(TARGET ${target})
        target_compile_options(${target} PRIVATE -Wno-error)
    endif()
endforeach()

# linoodle's loader. Not part of linoodle upstream: <utility> for std::exchange on newer standard libraries
add_library(linoodle_loader STATIC
    "${LINOODLE_DIR}/windows_api.cpp"
    "${LINOODLE_DIR}/windows_library.cpp")
target_include_directories(linoodle_loader PUBLIC "${LINOODLE_DIR}")
target_compile_options(linoodle_loader PRIVATE -include utility -Wno-error)
if(TARGET pe-parser-library)
    target_link_libraries(linoodle_loader PUBLIC pe-parser-library)
else()
    target_link_libraries(linoodle_loader PUBLIC pe-parse)
endif()
target_link_libraries(linoodle_loader PUBLIC Threads::Threads ${CMAKE_DL_LIBS})

function(add_oodle_bridge version dll)
    set(target oodle_bridge_${version})
    add_library(${target} SHARED oodle_bridge.cpp)
    target_compile_definitions(${target} PRIVATE OODLE_DLL_NAME="${dll}")
    target_link_libraries(${target} PRIVATE linoodle_loader)
    # Exactly the file name Smithbox loads (SoulsFormats/Util/Oodle.cs): no "lib" prefix added, no ".so" suffix
    set_target_properties(${target} PROPERTIES
        CXX_VISIBILITY_PRESET hidden
        PREFIX ""
        OUTPUT_NAME "liboo2corelinux64"
        SUFFIX ".so.${version}"
        LINK_FLAGS "-Wl,--no-undefined")
endfunction()

add_oodle_bridge(6 oo2core_6_win64.dll)
add_oodle_bridge(8 oo2core_8_win64.dll)

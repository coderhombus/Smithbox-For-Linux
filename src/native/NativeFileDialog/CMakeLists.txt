# Linux arm64 port: builds libnfd.so, nativefiledialog (zlib license, Michael Labbe) with its GTK 3 back end, which
# the NativeFileDialogSharp NuGet package ships for linux-x64 but not for linux-arm64. Same source as that package's
# (its nativefiledialog submodule, milleniumbug/nativefiledialog commit 258a8850), not committed:
# scripts/build-native-arm64-deps.sh fetches it.
#
#   cmake -S src/native/NativeFileDialog -B build/nfd -DNFD_SOURCE_DIR=.../nativefiledialog
#
# Needs GTK 3's development files (Arch Linux ARM: gtk3; Debian/Ubuntu: libgtk-3-dev) and pkg-config.
cmake_minimum_required(VERSION 3.16)
project(nfd C)

if(NOT CMAKE_BUILD_TYPE)
  set(CMAKE_BUILD_TYPE Release)
endif()

set(NFD_SOURCE_DIR "" CACHE PATH "nativefiledialog checkout")
if(NOT EXISTS "${NFD_SOURCE_DIR}/src/nfd_gtk.c")
  message(FATAL_ERROR "NFD_SOURCE_DIR must point at a nativefiledialog checkout")
endif()

find_package(PkgConfig REQUIRED)
pkg_check_modules(GTK3 REQUIRED IMPORTED_TARGET gtk+-3.0)

add_library(nfd SHARED "${NFD_SOURCE_DIR}/src/nfd_common.c" "${NFD_SOURCE_DIR}/src/nfd_gtk.c")
target_include_directories(nfd PRIVATE "${NFD_SOURCE_DIR}/src" "${NFD_SOURCE_DIR}/src/include")
target_link_libraries(nfd PRIVATE PkgConfig::GTK3)
target_compile_options(nfd PRIVATE -w)
target_link_options(nfd PRIVATE -Wl,--no-undefined)

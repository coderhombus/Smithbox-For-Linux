cmake_minimum_required(VERSION 3.16)
project(SmithboxOodleCompat C CXX)

# Smithbox's Oodle-compatible library for macOS and Linux arm64 (see oodle_compat.cpp). Builds on x86-64 Linux too,
# for the tests.
set(CMAKE_CXX_STANDARD 14)
if(NOT CMAKE_BUILD_TYPE)
  set(CMAKE_BUILD_TYPE Release)
endif()

add_library(SmithboxOodleCompat SHARED
  oodle_compat.cpp
  lzb16.cpp
  third_party/ooz/kraken.cpp
  third_party/ooz/lzna.cpp
  third_party/ooz/bitknit.cpp)

set_target_properties(SmithboxOodleCompat PROPERTIES CXX_VISIBILITY_PRESET hidden)

# ooz was written for MSVC on x86: signed char, unaligned and type-punned loads, and wrapping arithmetic
target_compile_options(SmithboxOodleCompat PRIVATE
  -fsigned-char -fno-strict-aliasing -fwrapv -w)
if(CMAKE_SYSTEM_PROCESSOR MATCHES "x86_64|AMD64")
  target_compile_options(SmithboxOodleCompat PRIVATE -msse4.1)
endif()

if(APPLE)
  target_link_options(SmithboxOodleCompat PRIVATE -Wl,-undefined,error)
else()
  target_link_options(SmithboxOodleCompat PRIVATE -Wl,--no-undefined)
endif()

# Tests (tests/README.md): checkvec decodes the committed vectors made by real Oodle from synthetic data
option(SMITHBOX_OODLE_COMPAT_TESTS "Build the Oodle compatibility tests" OFF)
if(SMITHBOX_OODLE_COMPAT_TESTS)
  add_executable(checkvec tests/checkvec.cpp)
  target_include_directories(checkvec PRIVATE tests)
  target_link_libraries(checkvec PRIVATE SmithboxOodleCompat)
  if(NOT APPLE)
    # crosscheck runs against a real Oodle library, which exists only for x86-64 Linux here
    add_executable(crosscheck tests/crosscheck.c)
    target_include_directories(crosscheck PRIVATE tests)
    target_link_libraries(crosscheck PRIVATE ${CMAKE_DL_LIBS})
  endif()
endif()

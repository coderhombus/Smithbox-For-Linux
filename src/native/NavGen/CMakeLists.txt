# Linux port: builds libNavGen.so (navmesh generation for the Map Editor) from the same sources as NavGen.vcxproj.
#   cmake -S src/native/NavGen -B build/navgen -DCMAKE_BUILD_TYPE=Release && cmake --build build/navgen
# scripts/build-native.sh builds it and copies it to src/Smithbox.Data/Native/linux-x64.
cmake_minimum_required(VERSION 3.16)
project(NavGen CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_POSITION_INDEPENDENT_CODE ON)

file(GLOB RECAST_SOURCES ${CMAKE_CURRENT_SOURCE_DIR}/Recast/Source/*.cpp)

add_library(NavGen SHARED dllmain.cpp bvhbuilder.cpp ${RECAST_SOURCES})
target_include_directories(NavGen PRIVATE
    ${CMAKE_CURRENT_SOURCE_DIR}
    ${CMAKE_CURRENT_SOURCE_DIR}/Recast/Include)
set_target_properties(NavGen PROPERTIES CXX_VISIBILITY_PRESET hidden)
if(APPLE)
    # macOS port: libNavGen.dylib; Apple's linker spells "no undefined symbols" differently
    target_link_options(NavGen PRIVATE -Wl,-undefined,error)
else()
    target_link_options(NavGen PRIVATE -Wl,--no-undefined)
endif()

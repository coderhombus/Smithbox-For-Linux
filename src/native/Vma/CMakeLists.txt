# Linux arm64 port: builds libvma.so, the Vulkan Memory Allocator (MIT, AMD) library that the Vortice.VulkanMemoryAllocator
# NuGet package ships for linux-x64 but not for linux-arm64. Same header as that package's (Vortice.Vulkan commit
# 0b0a2e9c, src/Generator/headers/vk_mem_alloc.h) and the Vulkan headers its bindings were generated from (1.3.283),
# so the structures match the C# side. Neither is committed: scripts/build-native-arm64-deps.sh fetches both.
#
#   cmake -S src/native/Vma -B build/vma -DVMA_HEADER_DIR=... -DVULKAN_HEADERS_DIR=.../include
#
# Vulkan functions are looked up at run time through the vkGetInstanceProcAddr / vkGetDeviceProcAddr that the C#
# wrapper passes in, so the library doesn't link against the Vulkan loader, like the package's.
cmake_minimum_required(VERSION 3.16)
project(Vma CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
if(NOT CMAKE_BUILD_TYPE)
  set(CMAKE_BUILD_TYPE Release)
endif()

set(VMA_HEADER_DIR "" CACHE PATH "Folder holding vk_mem_alloc.h")
set(VULKAN_HEADERS_DIR "" CACHE PATH "Folder holding vulkan/vulkan.h")
if(NOT EXISTS "${VMA_HEADER_DIR}/vk_mem_alloc.h")
  message(FATAL_ERROR "VMA_HEADER_DIR must point at a folder with vk_mem_alloc.h")
endif()
if(NOT EXISTS "${VULKAN_HEADERS_DIR}/vulkan/vulkan.h")
  message(FATAL_ERROR "VULKAN_HEADERS_DIR must point at a folder with vulkan/vulkan.h")
endif()

add_library(vma SHARED vma.cpp)
target_include_directories(vma PRIVATE "${VMA_HEADER_DIR}" "${VULKAN_HEADERS_DIR}")
target_compile_options(vma PRIVATE -w)
target_link_options(vma PRIVATE -Wl,--no-undefined)

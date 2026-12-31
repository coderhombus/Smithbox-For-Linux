// Linux arm64 port: the Vulkan Memory Allocator implementation, exported as the C API that
// Vortice.VulkanMemoryAllocator calls (see CMakeLists.txt). Vulkan functions come from the
// vkGetInstanceProcAddr / vkGetDeviceProcAddr the caller passes in VmaAllocatorCreateInfo.pVulkanFunctions.
#define VMA_STATIC_VULKAN_FUNCTIONS 0
#define VMA_DYNAMIC_VULKAN_FUNCTIONS 1
// As the package's linux-x64 libvma.so, which has no vmaBuildStatsString & co.
#define VMA_STATS_STRING_ENABLED 0
#define VMA_IMPLEMENTATION
#include "vk_mem_alloc.h"

using Vortice.Vulkan;
using Veldrid.SPIRV;

namespace SmithboxTests.Linux;

/// <summary>
/// Linux port: libveldrid-spirv.so (from the Veldrid.SPIRV NuGet package) loads and compiles GLSL to SPIR-V, the
/// fallback the 3D views use for a shader without a precompiled .spv. The shader is a minimal one written here.
/// </summary>
public class ShaderCompilerTests
{
    /// <summary>The package has no arm64 Linux build, so arm64 Linux builds of Smithbox go without it</summary>
    public sealed class ShaderCompilerFactAttribute : FactAttribute
    {
        public ShaderCompilerFactAttribute()
        {
            if (OperatingSystem.IsLinux()
                && System.Runtime.InteropServices.RuntimeInformation.ProcessArchitecture
                != System.Runtime.InteropServices.Architecture.X64)
                Skip = "libveldrid-spirv isn't available for this Linux architecture";
        }
    }

    [ShaderCompilerFact]
    public void CompileGlslToSpirv_ProducesSpirv()
    {
        const string source = "#version 450\nlayout(location = 0) in vec3 pos;\nvoid main() { gl_Position = vec4(pos, 1.0); }\n";

        var result = SpirvCompilation.CompileGlslToSpirv(source, "test.vert", VkShaderStageFlags.Vertex,
            new GlslCompileOptions(false));

        Assert.True(result.SpirvBytes.Length > 20);
        Assert.Equal(0x07230203u, BitConverter.ToUInt32(result.SpirvBytes, 0)); // SPIR-V magic number
    }
}

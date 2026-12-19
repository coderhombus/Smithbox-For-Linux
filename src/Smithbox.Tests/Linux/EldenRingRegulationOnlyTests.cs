using Andre.Formats;
using SoulsFormats;
using StudioCore.Application;
using StudioCore.Editors.ParamEditor;
using Xunit.Abstractions;

namespace SmithboxTests.Linux;

/// <summary>
/// An Elden Ring project made from only regulation.bin (no param/systemparam/systemparam.parambnd.dcx), as on macOS,
/// where the system params can't be read anyway: they are Oodle (Kraken) compressed and there is no Oodle library
/// for macOS. The bank used to report a failed load, and every save stopped with "Can't find the system param files".
/// This runs the real load, edit of EquipParamGem, save and reload.
///
/// The regulation.bin is SYNTHETIC: built and encrypted here from Smithbox's own ER paramdef for EquipParamGem, with
/// two rows of zeroed values and zlib compression. It is not game data.
/// </summary>
[Collection("Linux param save")] // shares the copied assets in the output folder with the DS1R test
public class EldenRingRegulationOnlyTests
{
    private readonly ITestOutputHelper _output;

    public EldenRingRegulationOnlyTests(ITestOutputHelper output) => _output = output;

    [Fact]
    public async Task EquipParamGemEdit_SavesWithoutSystemParams()
    {
        TestLogging.Init();
        CFG.Current ??= new CFG();

        var root = Path.Combine(Path.GetTempPath(), "SmithboxErRegulationOnly_" + Guid.NewGuid().ToString("N"));
        var gameFolder = Path.Combine(root, "game");
        var projectFolder = Path.Combine(root, "project");
        Directory.CreateDirectory(gameFolder);
        Directory.CreateDirectory(projectFolder);

        try
        {
            CopyAssets();
            File.WriteAllBytes(Path.Combine(gameFolder, "eldenring.exe"), Array.Empty<byte>());
            File.WriteAllBytes(Path.Combine(gameFolder, "regulation.bin"), BuildSyntheticRegulation());

            var first = await LoadProject(gameFolder, projectFolder);
            var bank = first.Handler.ParamData.PrimaryBank;
            Assert.Contains("EquipParamGem", bank.Params.Keys);

            var gem = bank.Params["EquipParamGem"];
            var row = gem.Rows.First(r => r.ID == 10000);
            var column = gem.Columns.First(c => c.Def.BitSize == -1 && row[c].Value is int or uint or short or ushort);
            var newValue = Convert.ChangeType(7, row[column].Value.GetType());
            var cell = row[column];
            cell.Value = newValue;
            ParamDirtyTracker.MarkDirty(gem);
            _output.WriteLine($"EquipParamGem row 10000 {column.Def.InternalName} = {newValue}");

            Assert.True(await bank.Save(), "Save reported failure");

            // Only regulation.bin is written: there were no system params to write
            var saved = Directory.GetFiles(projectFolder, "*", SearchOption.AllDirectories)
                .Select(f => Path.GetRelativePath(projectFolder, f))
                .Where(f => !f.EndsWith(".json") && !f.Contains(".smithbox", StringComparison.OrdinalIgnoreCase))
                .ToList();
            _output.WriteLine("saved: " + string.Join(", ", saved));
            Assert.Contains("regulation.bin", saved);
            Assert.DoesNotContain(saved, f => f.Contains("systemparam", StringComparison.OrdinalIgnoreCase));

            using (var bnd = SFUtil.DecryptERRegulation(File.ReadAllBytes(Path.Combine(projectFolder, "regulation.bin"))))
            {
                var param = Param.Read(bnd.Files.Single(f => f.Name.EndsWith(@"\EquipParamGem.param")).Bytes);
                param.ApplyParamdef(first.Handler.ParamData.ParamDefs[param.ParamType!]);
                Assert.Equal(newValue, param.Rows.First(r => r.ID == 10000)[column.Def.InternalName]!.Value.Value);
            }

            var second = await LoadProject(gameFolder, projectFolder);
            var reloaded = second.Handler.ParamData.PrimaryBank.Params["EquipParamGem"];
            Assert.Equal(newValue, reloaded.Rows.First(r => r.ID == 10000)[column.Def.InternalName]!.Value.Value);
        }
        finally
        {
            Directory.Delete(root, true);
        }
    }

    private static byte[] BuildSyntheticRegulation()
    {
        var def = PARAMDEF.XmlDeserialize(
            Path.Combine(AppContext.BaseDirectory, "Assets", "PARAM", "ER", "Defs", "EquipParamGem.xml"), true);
        var param = new Param(def);
        foreach (var rowId in new[] { 10000, 10100 })
            param.AddRow(new Param.Row(rowId, $"Synthetic row {rowId}", param));

        var bnd = new BND4
        {
            Version = "11601000",
            Format = Binder.Format.IDs | Binder.Format.Names1 | Binder.Format.Names2 | Binder.Format.Compression,
            Unicode = true,
            Extended = 4
        };
        bnd.Files.Add(new BinderFile(Binder.FileFlags.Flag1, 0,
            @"N:\GR\data\Param\param\GameParam\EquipParamGem.param", param.Write()));

        return SFUtil.EncryptERRegulation(bnd, DCX.Type.DCX_DFLT_11000_44_9);
    }

    private static void CopyAssets()
    {
        var target = Path.Combine(AppContext.BaseDirectory, "Assets");

        void CopyFolder(string relative)
        {
            var from = Path.Combine(TestPaths.AssetsFolder, relative);
            foreach (var file in Directory.EnumerateFiles(from, "*", SearchOption.AllDirectories))
            {
                var to = Path.Combine(target, relative, Path.GetRelativePath(from, file));
                if (File.Exists(to) && File.GetLastWriteTimeUtc(to) >= File.GetLastWriteTimeUtc(file))
                    continue;
                Directory.CreateDirectory(Path.GetDirectoryName(to)!);
                File.Copy(file, to, true);
            }
        }

        CopyFolder("UXM Dictionaries");
        CopyFolder(Path.Combine("PARAM", "ER"));
        foreach (var file in Directory.EnumerateFiles(Path.Combine(TestPaths.AssetsFolder, "PARAM"), "*.json"))
        {
            var to = Path.Combine(target, "PARAM", Path.GetFileName(file));
            Directory.CreateDirectory(Path.GetDirectoryName(to)!);
            File.Copy(file, to, true);
        }
    }

    private static async Task<ProjectEntry> LoadProject(string dataFolder, string projectFolder)
    {
        var project = new ProjectEntry
        {
            Descriptor = new ProjectDescriptor
            {
                ProjectName = "ErRegulationOnlyTest",
                ProjectType = ProjectType.ER,
                ProjectPath = projectFolder,
                DataPath = dataFolder
            }
        };

        project.VFS = new ProjectVFS(project);
        project.VFS.Initialize();

        project.Handler = new ProjectEditorHandler(project);
        project.Handler.ParamData = new ParamData(project);
        Assert.True(await project.Handler.ParamData.Setup(), "ParamData.Setup failed");

        return project;
    }
}

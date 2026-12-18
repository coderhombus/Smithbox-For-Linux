using Andre.Formats;
using SoulsFormats;
using StudioCore.Application;
using StudioCore.Editors.ParamEditor;
using Xunit.Abstractions;

namespace SmithboxTests.Linux;

/// <summary>
/// Linux port, end to end: params in a parambnd are named with Windows paths
/// ("N:\FRPG\data\INTERROOT_x64\param\GameParam\EquipParamWeapon.param"). The save matched them to the loaded params
/// with Path.GetFileNameWithoutExtension, which on Linux returned the whole name, so no param matched and the saved
/// file was the unchanged original ("regulation.bin not written"). StudioCore.Path fixes the name functions; this runs
/// the real load, edit, save and reload of a DS1R project to check it.
///
/// The game folder is SYNTHETIC: a GameParam.parambnd.dcx built here from Smithbox's own DS1R paramdefs, with a few
/// rows of made-up values. It is not game data. DS1R is used because its params are zlib-compressed (no Oodle).
/// The "lower-case folders" case also checks that a game folder spelled differently from Smithbox's paths
/// ("param/gameparam" for "param/GameParam") loads and saves (Andre.IO/VFS/CaseInsensitivePath.cs).
/// </summary>
[Collection("Linux param save")] // the tests share the copied assets in the output folder
public class ParamSaveWindowsEntryNamesTests
{
    private readonly ITestOutputHelper _output;

    public ParamSaveWindowsEntryNamesTests(ITestOutputHelper output) => _output = output;

    private static readonly string[] ParamTypesToBuild = { "EQUIP_PARAM_WEAPON_ST", "EQUIP_PARAM_PROTECTOR_ST", "NPC_PARAM_ST" };

    [Theory]
    [InlineData(false)]
    [InlineData(true)]
    public async Task EditedParam_IsWrittenAndLoadsBack(bool lowerCaseFolders)
    {
        TestLogging.Init();
        CFG.Current ??= new CFG();

        var root = Path.Combine(Path.GetTempPath(), "SmithboxLinuxParamSave_" + Guid.NewGuid().ToString("N"));
        var gameFolder = Path.Combine(root, "game");
        var projectFolder = Path.Combine(root, "project");
        Directory.CreateDirectory(projectFolder);

        try
        {
            CopyAssets();
            var built = BuildSyntheticGameParam(gameFolder, lowerCaseFolders);

            // Load, change one value, save
            var first = await LoadProject(gameFolder, projectFolder);
            var bank = first.Handler.ParamData.PrimaryBank;
            Assert.Equal(built.OrderBy(n => n), bank.Params.Keys.OrderBy(n => n));

            var (paramName, rowId, field, newValue) = ChangeOneValue(bank);
            _output.WriteLine($"{paramName} row {rowId} {field} = {newValue}");

            Assert.True(await bank.Save(), "Save reported failure");

            // The saved file is in the project folder, under the game folder's own spelling of the path
            var saved = Directory.GetFiles(projectFolder, "*.parambnd.dcx", SearchOption.AllDirectories);
            Assert.Single(saved);
            _output.WriteLine($"saved: {Path.GetRelativePath(projectFolder, saved[0])}");

            // The saved binder itself has the new value (the bug wrote the original bytes back)
            using (var bnd = BND3.Read(File.ReadAllBytes(saved[0])))
            {
                var entry = bnd.Files.Single(f => f.Name.EndsWith($@"\{paramName}.param"));
                var param = Param.Read(entry.Bytes);
                param.ApplyParamdef(first.Handler.ParamData.ParamDefs[param.ParamType!]);
                Assert.Equal(newValue, param.Rows.First(r => r.ID == rowId)[field]!.Value.Value);
            }

            // A fresh project over the same folders reads the saved params
            var second = await LoadProject(gameFolder, projectFolder);
            var reloaded = second.Handler.ParamData.PrimaryBank;

            Assert.Equal(bank.Params.Keys.OrderBy(n => n), reloaded.Params.Keys.OrderBy(n => n));
            Assert.Equal(newValue, reloaded.Params[paramName].Rows.First(r => r.ID == rowId)[field]!.Value.Value);
        }
        finally
        {
            Directory.Delete(root, true);
        }
    }

    /// <summary>
    /// Writes param/GameParam/GameParam.parambnd.dcx (or param/gameparam/gameparam.parambnd.dcx) with an empty param
    /// per paramdef in <see cref="ParamTypesToBuild"/>, each with two rows. Returns the param names.
    /// </summary>
    private static List<string> BuildSyntheticGameParam(string gameFolder, bool lowerCaseFolders)
    {
        var defsFolder = Path.Combine(AppContext.BaseDirectory, "Assets", "PARAM", "DS1R", "Defs");
        var defs = Directory.GetFiles(defsFolder, "*.xml")
            .Select(f => (File: f, Def: PARAMDEF.XmlDeserialize(f, true)))
            .Where(d => ParamTypesToBuild.Contains(d.Def.ParamType))
            .ToList();

        Assert.Equal(ParamTypesToBuild.Length, defs.Count);

        var bnd = new BND3 { Version = "07D7R6", Format = Binder.Format.IDs | Binder.Format.Names1 | Binder.Format.Compression };
        var names = new List<string>();
        int id = 0;

        foreach (var (file, def) in defs)
        {
            var name = Path.GetFileNameWithoutExtension(file);
            var param = new Param(def);

            foreach (var rowId in new[] { 100, 200 })
                param.AddRow(new Param.Row(rowId, $"Synthetic row {rowId}", param));

            bnd.Files.Add(new BinderFile(Binder.FileFlags.Flag1, id++,
                $@"N:\FRPG\data\INTERROOT_x64\param\GameParam\{name}.param", param.Write()));
            names.Add(name);
        }

        var relative = lowerCaseFolders
            ? Path.Combine("param", "gameparam", "gameparam.parambnd.dcx")
            : Path.Combine("param", "GameParam", "GameParam.parambnd.dcx");

        var path = Path.Combine(gameFolder, relative);
        Directory.CreateDirectory(Path.GetDirectoryName(path)!);
        File.WriteAllBytes(path, bnd.Write(DCX.Type.DCX_DFLT_10000_24_9));

        return names;
    }

    /// <summary>Smithbox reads its assets from the program folder: copy the ones a DS1R param load needs</summary>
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
        CopyFolder(Path.Combine("PARAM", "DS1R"));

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
                ProjectName = "LinuxParamSaveTest",
                ProjectType = ProjectType.DS1R,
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

    /// <summary>The first plain number field of the first param, set to a different value and marked dirty</summary>
    private static (string Param, int RowId, string Field, object Value) ChangeOneValue(ParamBank bank)
    {
        foreach (var (name, param) in bank.Params.OrderBy(p => p.Key))
        {
            var row = param.Rows.First();

            foreach (var column in param.Columns)
            {
                if (column.Def.BitSize != -1)
                    continue;

                var cell = row[column];
                if (cell.Value is not (int or uint or short or ushort or float))
                    continue;

                var changed = Convert.ChangeType(Convert.ToDouble(cell.Value) == 0 ? 7 : 0, cell.Value.GetType());
                cell.Value = changed;
                ParamDirtyTracker.MarkDirty(param);

                return (name, row.ID, column.Def.InternalName, changed);
            }
        }

        throw new InvalidOperationException("No plain number field found in any param");
    }
}

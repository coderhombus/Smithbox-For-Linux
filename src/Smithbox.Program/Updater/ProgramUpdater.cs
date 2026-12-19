using Hexa.NET.ImGui;
using StudioCore.Editors.ParamEditor;
using StudioCore.Utilities;
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO.Compression;
using System.Net.Http.Headers;
using System.Numerics;
using System.Text;
using System.Text.Json;

namespace StudioCore.Application;

public class ProgramUpdater
{
    // Linux port: Linux and macOS builds are published by the Smithbox-For-Linux fork. Linux installs the
    // "-linux-x64.tar.gz" release asset; macOS opens the release page instead (see DownloadLatestRelease).
    private static readonly string Owner = OperatingSystem.IsWindows() ? "vawser" : "coderhombus";
    private static readonly string Repo = OperatingSystem.IsWindows() ? "Smithbox" : "Smithbox-For-Linux";
    private const string LinuxAssetSuffix = "-linux-x64.tar.gz";

    private readonly HttpClient _httpClient;

    public UpdaterProgress LoadProgress;
    public Action<UpdaterProgress> ReportProgress;

    public ProgramUpdater()
    {
        _httpClient = CreateHttpClient();
        ReportProgress = SetProgress;
    }

    private void SetProgress(UpdaterProgress progress)
    {
        lock (_progressLock)
        {
            LoadProgress = progress;
        }
    }

    public readonly object _progressLock = new();

    public bool DisplayModal = false;
    public bool InitialLayout = false;

    private HttpClient CreateHttpClient()
    {
        var client = new HttpClient();
        // GitHub API requires a User-Agent header
        client.DefaultRequestHeaders.UserAgent.Add(new ProductInfoHeaderValue("Smithbox-Updater", "1.0"));
        client.DefaultRequestHeaders.Accept.Add(new MediaTypeWithQualityHeaderValue("application/vnd.github+json"));
        return client;
    }

    public unsafe void Display(float dt, uint mainDockspaceID)
    {
        CheckForUpdate();

        if (Smithbox.Instance._context.Device == null)
        {
            ImGui.PushStyleColor(ImGuiCol.WindowBg, *ImGui.GetStyleColorVec4(ImGuiCol.WindowBg));
        }
        else
        {
            ImGui.PushStyleColor(ImGuiCol.WindowBg, new Vector4(0.0f, 0.0f, 0.0f, 0.0f));
        }

        ImGui.PushStyleVar(ImGuiStyleVar.WindowPadding, new Vector2(0.0f, 0.0f));

        ImGui.SetNextWindowDockID(mainDockspaceID, ImGuiCond.FirstUseEver);
        ImGui.SetNextWindowClass(ref GUI.DockGroup_EditorView);

        if (ImGui.Begin($"{LOC.Get("UPDATER_Window_Title")}###ProgramUpdater", GUI.GetInnerWindowFlags()))
        {
            ImGui.PopStyleColor(1);
            ImGui.PopStyleVar(1);

            DisplayUpdater();

            ImGui.End();
        }
        else
        {
            ImGui.PopStyleColor(1);
            ImGui.PopStyleVar(1);
            ImGui.End();
        }

        DisplayUpdaterModal();
    }

    public void DisplayUpdater()
    {
        var baseDir = AppContext.BaseDirectory;

        // Linux port: the apphosts are ELF files with no version resource, so read the version from the assemblies
        var executableExtension = OperatingSystem.IsWindows() ? ".exe" : ".dll";
        var vulkanExecutable = Path.Join(baseDir, "Smithbox.Vulkan" + executableExtension);
        var openGLExecutable = Path.Join(baseDir, "Smithbox.OpenGL" + executableExtension);
        var updaterExecutable = Path.Join(baseDir, "Smithbox.Updater" + executableExtension);

        ImGui.BeginChild("UpdaterSection", ImGuiChildFlags.Borders);

        GUI.WrappedText(LOC.Get("UPDATER_Update_Hint"));

        // --- Out-of-date warning ---
        if (_isOutOfDate)
        {
            GUI.Spacer();
            ImGui.PushStyleColor(ImGuiCol.Text, new Vector4(1.0f, 0.55f, 0.2f, 1.0f));
            GUI.WrappedText(LOC.Get("UPDATER_OutOfDate_Warning",
                _latestVersionTag, Smithbox.Instance._version));
            ImGui.PopStyleColor(1);
        }
        else if (_hasCheckedForUpdate && string.IsNullOrEmpty(_versionCheckError))
        {
            GUI.Spacer();
            GUI.WrappedText(LOC.Get("UPDATER_UpToDate_Message"));
        }
        else if (!string.IsNullOrEmpty(_versionCheckError))
        {
            GUI.Spacer();
            GUI.WrappedText(LOC.Get("UPDATER_VersionCheck_Failed", _versionCheckError));
        }

        if (File.Exists(updaterExecutable))
        {
            var updaterExeInfo = FileVersionInfo.GetVersionInfo(updaterExecutable);

            GUI.Spacer();
            GUI.SimpleHeader(
                LOC.Get("UPDATER_Updater_Version_Header"),
                LOC.Get("UPDATER_Updater_Version_Header_TT"));

            GUI.WrappedText($"{LOC.Get("UPDATER_File_Version", updaterExeInfo.FileVersion)}");
            GUI.WrappedText($"{LOC.Get("UPDATER_Is_Debug_Build", updaterExeInfo.IsDebug)}");
        }


        if (File.Exists(vulkanExecutable))
        {
            var vulkanExeInfo = FileVersionInfo.GetVersionInfo(vulkanExecutable);

            GUI.Spacer();
            GUI.SimpleHeader(
                LOC.Get("UPDATER_Vulkan_Version_Header"),
                LOC.Get("UPDATER_Vulkan_Version_Header_TT"));

            GUI.WrappedText($"{LOC.Get("UPDATER_File_Version", vulkanExeInfo.FileVersion)}");
            GUI.WrappedText($"{LOC.Get("UPDATER_Is_Debug_Build", vulkanExeInfo.IsDebug)}");
        }

        if (File.Exists(openGLExecutable))
        {
            var openGLExeInfo = FileVersionInfo.GetVersionInfo(openGLExecutable);

            GUI.Spacer();
            GUI.SimpleHeader(
                LOC.Get("UPDATER_OpenGL_Version_Header"),
                LOC.Get("UPDATER_OpenGL_Version_Header_TT"));

            GUI.WrappedText($"{LOC.Get("UPDATER_File_Version", openGLExeInfo.FileVersion)}");
            GUI.WrappedText($"{LOC.Get("UPDATER_Is_Debug_Build", openGLExeInfo.IsDebug)}");
        }

        GUI.Spacer();
        GUI.SimpleHeader(
            LOC.Get("UPDATER_Actions_Header"),
            LOC.Get("UPDATER_Actions_Header_TT"));

        GUI.MultiButtonInput("updaterActions",
            "downloadLatest",
            LOC.Get("UPDATER_Download_Latest_Action"),
            LOC.Get("UPDATER_Download_Latest_Action_TT"),
            DownloadLatestRelease);

        ImGui.EndChild();
    }

    public void DownloadLatestRelease()
    {
        // macOS port: Smithbox.app's signature covers every file, partly in extended attributes that an unpacked
        // archive doesn't keep, so the app isn't installed from here: the release page offers the .dmg instead
        if (OperatingSystem.IsMacOS())
        {
            StudioCore.Platforms.PlatformServices.Current.OpenUrl($"https://github.com/{Owner}/{Repo}/releases/latest");
            return;
        }

        var success = PlatformUtils.Instance.OpenFolderDialog(
            LOC.Get("DIALOG_Select_Directory"), out var path);

        if (success)
        {
            InitialLayout = false;
            DisplayModal = true;

            ReportProgress(new UpdaterProgress
            {
                PhaseLabel = LOC.Get("UPDATER_Phase_Starting"),
                StepLabel = "",
                Percent = 0f
            });

            _ = DownloadLatestReleaseAsync(path);
        }
    }
    private async Task DownloadLatestReleaseAsync(string destinationFolder)
    {
        try
        {
            // --- 1. Get latest release metadata ---
            ReportProgress(new UpdaterProgress
            {
                PhaseLabel = LOC.Get("UPDATER_Phase_Checking"),
                StepLabel = LOC.Get("UPDATER_Step_FetchingMetadata"),
                Percent = 0.02f
            });

            var apiUrl = $"https://api.github.com/repos/{Owner}/{Repo}/releases/latest";
            var json = await _httpClient.GetStringAsync(apiUrl);

            using var doc = JsonDocument.Parse(json);
            var root = doc.RootElement;

            var tagName = root.GetProperty("tag_name").GetString();
            var assets = root.GetProperty("assets");

            if (assets.GetArrayLength() == 0)
                throw new Exception(LOC.Get("UPDATER_Log_No_Assets_Found"));

            JsonElement? zipAsset = null;
            foreach (var asset in assets.EnumerateArray())
            {
                var name = asset.GetProperty("name").GetString();
                var wanted = OperatingSystem.IsWindows()
                    ? name != null && name.EndsWith(".zip", StringComparison.OrdinalIgnoreCase)
                    : name != null && name.EndsWith(LinuxAssetSuffix, StringComparison.OrdinalIgnoreCase);

                if (wanted)
                {
                    zipAsset = asset;
                    break;
                }
            }

            if (zipAsset == null)
                throw new Exception(LOC.Get("UPDATER_Log_No_Zip_Asset_Found"));

            var downloadUrl = zipAsset.Value.GetProperty("browser_download_url").GetString();
            // File name only, so a name with path parts can't place the download outside the temp folder
            var assetName = Path.GetFileName(zipAsset.Value.GetProperty("name").GetString());
            var tempZipPath = Path.Combine(Path.GetTempPath(), assetName);

            // GitHub publishes a "sha256:<hex>" digest per asset; older assets have none (null or missing)
            string expectedSha256 = null;
            if (zipAsset.Value.TryGetProperty("digest", out var digestProp) && digestProp.ValueKind == JsonValueKind.String)
            {
                var digest = digestProp.GetString();
                if (digest != null && digest.StartsWith("sha256:", StringComparison.OrdinalIgnoreCase))
                    expectedSha256 = digest.Substring("sha256:".Length);
            }

            // --- 2. Download with byte-level progress ---
            // Download phase occupies 0.05 -> 0.80 of the overall bar
            const float downloadStart = 0.05f;
            const float downloadEnd = 0.80f;

            using (var response = await _httpClient.GetAsync(downloadUrl, HttpCompletionOption.ResponseHeadersRead))
            {
                response.EnsureSuccessStatusCode();

                var totalBytes = response.Content.Headers.ContentLength ?? -1L;
                var totalRead = 0L;
                var buffer = new byte[81920];

                await using var httpStream = await response.Content.ReadAsStreamAsync();
                await using var fs = new FileStream(tempZipPath, FileMode.Create, FileAccess.Write, FileShare.None);

                int bytesRead;
                while ((bytesRead = await httpStream.ReadAsync(buffer)) > 0)
                {
                    await fs.WriteAsync(buffer.AsMemory(0, bytesRead));
                    totalRead += bytesRead;

                    float percent = downloadStart;
                    string step;

                    if (totalBytes > 0)
                    {
                        var fraction = (float)totalRead / totalBytes;
                        percent = downloadStart + fraction * (downloadEnd - downloadStart);
                        step = LOC.Get("UPDATER_Step_Downloading_Known",
                            FormatBytes(totalRead), FormatBytes(totalBytes));
                    }
                    else
                    {
                        // No Content-Length header: show bytes downloaded without a percent target
                        step = LOC.Get("UPDATER_Step_Downloading_Unknown", FormatBytes(totalRead));
                    }

                    ReportProgress(new UpdaterProgress
                    {
                        PhaseLabel = LOC.Get("UPDATER_Phase_Downloading"),
                        StepLabel = step,
                        Percent = percent
                    });
                }
            }

            // --- 2b. Check the download against the release's published checksum before touching the install ---
            if (expectedSha256 != null)
            {
                ReportProgress(new UpdaterProgress
                {
                    PhaseLabel = LOC.Get("UPDATER_Phase_Verifying"),
                    StepLabel = assetName,
                    Percent = downloadEnd
                });

                string actualSha256;
                await using (var zipStream = File.OpenRead(tempZipPath))
                {
                    actualSha256 = Convert.ToHexString(await System.Security.Cryptography.SHA256.HashDataAsync(zipStream));
                }

                if (!string.Equals(actualSha256, expectedSha256, StringComparison.OrdinalIgnoreCase))
                {
                    File.Delete(tempZipPath);
                    throw new Exception(LOC.Get("UPDATER_Log_Digest_Mismatch"));
                }
            }
            else
            {
                Smithbox.Log(typeof(ProgramUpdater), LOC.Get("UPDATER_Log_No_Digest"));
            }

            // --- 3. Extract with entry-level progress ---
            // Extraction phase occupies 0.80 -> 1.0 of the overall bar
            const float extractStart = 0.80f;
            const float extractEnd = 0.98f;

            if (!Directory.Exists(destinationFolder))
                Directory.CreateDirectory(destinationFolder);

            if (assetName.EndsWith(".tar.gz", StringComparison.OrdinalIgnoreCase))
            {
                await ExtractTarGzAsync(tempZipPath, destinationFolder, (fileName, fraction) =>
                    ReportProgress(new UpdaterProgress
                    {
                        PhaseLabel = LOC.Get("UPDATER_Phase_Extracting"),
                        StepLabel = LOC.Get("UPDATER_Step_Extracting_File", fileName),
                        Percent = extractStart + fraction * (extractEnd - extractStart)
                    }));
            }
            else
            await using (var archive = await ZipFile.OpenReadAsync(tempZipPath))
            {
                var totalEntries = archive.Entries.Count;
                var processed = 0;

                foreach (var entry in archive.Entries)
                {
                    var destPath = Path.GetFullPath(Path.Combine(destinationFolder, entry.FullName));

                    // Guard against zip-slip / path traversal
                    if (!destPath.StartsWith(Path.GetFullPath(destinationFolder) + Path.DirectorySeparatorChar,
                        StringComparison.OrdinalIgnoreCase))
                    {
                        throw new Exception(LOC.Get("UPDATER_Log_Entry_Outside_of_Dest_Folder", entry.FullName));
                    }

                    if (string.IsNullOrEmpty(entry.Name))
                    {
                        // Directory entry
                        Directory.CreateDirectory(destPath);
                    }
                    else
                    {
                        Directory.CreateDirectory(Path.GetDirectoryName(destPath)!);
                        await entry.ExtractToFileAsync(destPath, overwrite: true);
                    }

                    processed++;
                    var fraction = totalEntries > 0 ? (float)processed / totalEntries : 1f;

                    ReportProgress(new UpdaterProgress
                    {
                        PhaseLabel = LOC.Get("UPDATER_Phase_Extracting"),
                        StepLabel = LOC.Get("UPDATER_Step_Extracting_File", entry.Name),
                        Percent = extractStart + fraction * (extractEnd - extractStart)
                    });
                }
            }

            // --- 4. Clean up ---
            File.Delete(tempZipPath);

            ReportProgress(new UpdaterProgress
            {
                PhaseLabel = LOC.Get("UPDATER_Phase_Complete"),
                StepLabel = LOC.Get("UPDATER_Step_Complete", tagName),
                Percent = 1f
            });

            // Give the user a moment to see the "complete" state before closing
            await Task.Delay(1000);
            DisplayModal = false;
        }
        catch (Exception ex)
        {
            ReportProgress(new UpdaterProgress
            {
                PhaseLabel = LOC.Get("UPDATER_Phase_Failed"),
                StepLabel = ex.Message,
                Percent = 0f
            });

            // Leave modal open briefly so the error is visible, then close.
            // Swap this for a manual "close" button in DisplayUpdaterModal if you'd rather
            // the user dismiss errors themselves.
            await Task.Delay(3000);
            DisplayModal = false;
        }
    }
    /// <summary>
    /// Linux port: extracts a release tarball, keeping file permissions (the executables) and symbolic links inside
    /// the folder. The tarball holds one top-level folder (Smithbox/), which is dropped so the files land directly in
    /// the chosen folder, as with the Windows zip.
    /// </summary>
    public static async Task ExtractTarGzAsync(string archivePath, string destinationFolder, Action<string, float> onEntry = null)
    {
        var root = Path.GetFullPath(destinationFolder);
        var rootWithSeparator = Path.EndsInDirectorySeparator(root) ? root : root + Path.DirectorySeparatorChar;

        await using var file = File.OpenRead(archivePath);
        await using var gzip = new System.IO.Compression.GZipStream(file, System.IO.Compression.CompressionMode.Decompress);
        await using var reader = new System.Formats.Tar.TarReader(gzip);

        System.Formats.Tar.TarEntry entry;
        while ((entry = await reader.GetNextEntryAsync()) != null)
        {
            var name = entry.Name.Replace('\\', '/').TrimStart('/');
            if (name.StartsWith("./"))
                name = name.Substring(2);

            // Drop the top-level folder
            var slash = name.IndexOf('/');
            name = slash >= 0 ? name.Substring(slash + 1) : "";
            if (string.IsNullOrEmpty(name))
                continue;

            var destPath = Path.GetFullPath(Path.Join(root, name));
            if (!destPath.StartsWith(rootWithSeparator, StringComparison.Ordinal))
                throw new Exception(LOC.Get("UPDATER_Log_Entry_Outside_of_Dest_Folder", entry.Name));

            switch (entry.EntryType)
            {
                case System.Formats.Tar.TarEntryType.Directory:
                    Directory.CreateDirectory(destPath);
                    break;
                case System.Formats.Tar.TarEntryType.RegularFile:
                case System.Formats.Tar.TarEntryType.V7RegularFile:
                    Directory.CreateDirectory(Path.GetDirectoryName(destPath)!);
                    if (File.Exists(destPath))
                        File.Delete(destPath); // replace, rather than write into, a file a running copy has open
                    await entry.ExtractToFileAsync(destPath, overwrite: true);
                    break;
                case System.Formats.Tar.TarEntryType.SymbolicLink:
                    var target = Path.GetFullPath(Path.Join(Path.GetDirectoryName(destPath)!, entry.LinkName));
                    if (!target.StartsWith(rootWithSeparator, StringComparison.Ordinal))
                        throw new Exception(LOC.Get("UPDATER_Log_Entry_Outside_of_Dest_Folder", entry.Name));
                    Directory.CreateDirectory(Path.GetDirectoryName(destPath)!);
                    if (File.Exists(destPath) || Directory.Exists(destPath))
                        File.Delete(destPath);
                    File.CreateSymbolicLink(destPath, entry.LinkName);
                    break;
                default:
                    continue;
            }

            onEntry?.Invoke(Path.GetFileName(destPath), file.Length > 0 ? (float)file.Position / file.Length : 1f);
        }
    }

    private string FormatBytes(long bytes)
    {
        string[] sizes = { "B", "KB", "MB", "GB" };
        double len = bytes;
        int order = 0;
        while (len >= 1024 && order < sizes.Length - 1)
        {
            order++;
            len /= 1024;
        }
        return $"{len:0.##} {sizes[order]}";
    }

    public void DisplayUpdaterModal()
    {
        if (!DisplayModal)
            return;

        var displayName = LOC.Get("UPDATER_Modal_Title");
        var popupName = $"{displayName}###UpdaterModal";

        ImGui.OpenPopup(popupName);

        if (!InitialLayout)
        {
            GUI.SetupPopupWindow();
            InitialLayout = true;
        }

        if (ImGui.BeginPopupModal(popupName,
            ImGuiWindowFlags.AlwaysAutoResize | ImGuiWindowFlags.NoMove))
        {
            UpdaterProgress progress;
            lock (_progressLock)
                progress = LoadProgress;

            if (!string.IsNullOrEmpty(progress.PhaseLabel))
            {
                ImGui.Text(progress.PhaseLabel);
                ImGui.Spacing();
            }

            ImGui.ProgressBar(
                Math.Clamp(progress.Percent, 0f, 1f),
                new Vector2(400, 0),
                $"{(int)(progress.Percent * 100)}%"
            );

            if (!string.IsNullOrEmpty(progress.StepLabel))
            {
                ImGui.Spacing();
                ImGui.TextDisabled(progress.StepLabel);
            }

            ImGui.EndPopup();
        }
    }

    private bool _hasCheckedForUpdate = false;
    private bool _isCheckingForUpdate = false;
    private bool _isOutOfDate = false;
    private string _latestVersionTag = "";
    private string _versionCheckError = "";

    public void CheckForUpdate()
    {
        if (_hasCheckedForUpdate || _isCheckingForUpdate)
            return;

        _isCheckingForUpdate = true;
        _ = CheckForUpdateAsync();
    }

    private async Task CheckForUpdateAsync()
    {
        try
        {
            var apiUrl = $"https://api.github.com/repos/{Owner}/{Repo}/releases/latest";
            var json = await _httpClient.GetStringAsync(apiUrl);

            using var doc = JsonDocument.Parse(json);
            var root = doc.RootElement;

            var tagName = root.GetProperty("tag_name").GetString() ?? "";
            _latestVersionTag = tagName;

            var curVersion = Smithbox.Instance._version;

            if (TryParseVersion(tagName, out var latestVersion) &&
                TryParseVersion(curVersion, out var currentVersion))
            {
                _isOutOfDate = latestVersion > currentVersion;
            }
            else
            {
                // Couldn't parse one or both versions as a System.Version.
                // Fall back to a simple string inequality so we don't silently hide a mismatch.
                _isOutOfDate = !string.Equals(
                    NormalizeVersionString(tagName),
                    NormalizeVersionString(curVersion),
                    StringComparison.OrdinalIgnoreCase);

                _versionCheckError = LOC.Get("UPDATER_VersionCheck_ParseWarning");
            }
        }
        catch (Exception ex)
        {
            _versionCheckError = ex.Message;
            _isOutOfDate = false;
        }
        finally
        {
            _isCheckingForUpdate = false;
            _hasCheckedForUpdate = true;
        }
    }

    private static string NormalizeVersionString(string version)
    {
        if (string.IsNullOrWhiteSpace(version))
            return "";

        return version.Trim().TrimStart('v', 'V');
    }

    private static bool TryParseVersion(string raw, out Version version)
    {
        version = null;
        var normalized = NormalizeVersionString(raw);

        if (string.IsNullOrEmpty(normalized))
            return false;

        // Linux port: fork release tags carry a suffix (v3.0.0-linux.1); compare the Smithbox version part
        var suffix = normalized.IndexOfAny(new[] { '-', '+' });
        if (suffix > 0)
            normalized = normalized.Substring(0, suffix);

        // System.Version requires at least a Major.Minor format;
        // pad single-number versions like "3" to "3.0"
        var parts = normalized.Split('.');
        if (parts.Length == 1)
            normalized += ".0";

        return Version.TryParse(normalized, out version);
    }
}

using System.Collections.Concurrent;

namespace Andre.IO.VFS
{
    /// <summary>
    /// Linux port: resolves a path inside a folder without regard to letter case, as Windows (and Wine/Proton) do.
    ///
    /// Smithbox names game files the way they are spelled in the game's code and its file lists, which isn't always the
    /// spelling on disk ("param/GameParam" for "param/gameparam", "DrawParam" for "drawparam"). Windows doesn't mind;
    /// Linux file names are case-sensitive, so a loose-file game (DS1, DS2, DeS, an unpacked game folder) or a mod folder
    /// would show files as missing, and a save could create "GameParam" beside an existing "gameparam".
    ///
    /// The exact path is used when it exists, which is the usual case and costs one check. Otherwise each part is matched
    /// against the folder's entries ignoring case; parts that match nothing are kept as given, so a path for a new file
    /// lands in the existing folders. Folder listings are cached and re-read when the folder changes. On Windows the path
    /// is returned as is.
    /// </summary>
    public static class CaseInsensitivePath
    {
        private static readonly bool Enabled = !OperatingSystem.IsWindows();

        private static readonly char[] Separators = { '/', '\\' };

        // Folder -> (lower-case entry name -> entry name), with the folder's modified time when it was read
        private static readonly ConcurrentDictionary<string, (DateTime Modified, Dictionary<string, string> Entries)> Listings = new();

        /// <summary>
        /// <paramref name="root"/> joined with <paramref name="relativePath"/>, with each part of the relative path spelled
        /// as it is on disk where a match exists. '/' and '\' both separate parts.
        /// </summary>
        public static string Combine(string root, string relativePath)
        {
            relativePath = relativePath.TrimStart(Separators);

            if (!Enabled)
                return Path.Combine(root, relativePath);

            var parts = relativePath.Split(Separators, StringSplitOptions.RemoveEmptyEntries);
            var direct = parts.Length == 0 ? root : Path.Combine(root, Path.Combine(parts));

            if (File.Exists(direct) || Directory.Exists(direct))
                return direct;

            var current = root;

            for (int i = 0; i < parts.Length; i++)
            {
                var exact = Path.Combine(current, parts[i]);

                if (File.Exists(exact) || Directory.Exists(exact))
                {
                    current = exact;
                    continue;
                }

                var match = FindEntry(current, parts[i]);

                if (match == null)
                {
                    // Nothing further can exist: keep the rest as given
                    return Path.Combine(current, Path.Combine(parts[i..]));
                }

                current = Path.Combine(current, match);
            }

            return current;
        }

        /// <summary>The entry of <paramref name="folder"/> named <paramref name="name"/> ignoring case, or null</summary>
        private static string? FindEntry(string folder, string name)
        {
            DateTime modified;
            try
            {
                if (!Directory.Exists(folder))
                    return null;

                modified = Directory.GetLastWriteTimeUtc(folder);
            }
            catch (Exception)
            {
                return null;
            }

            if (!Listings.TryGetValue(folder, out var listing) || listing.Modified != modified)
            {
                var entries = new Dictionary<string, string>(StringComparer.Ordinal);

                try
                {
                    foreach (var entry in Directory.EnumerateFileSystemEntries(folder))
                    {
                        var entryName = Path.GetFileName(entry);
                        // The first spelling wins when names differ only in case
                        entries.TryAdd(entryName.ToLowerInvariant(), entryName);
                    }
                }
                catch (Exception)
                {
                    return null;
                }

                listing = (modified, entries);
                Listings[folder] = listing;
            }

            return listing.Entries.TryGetValue(name.ToLowerInvariant(), out var found) ? found : null;
        }
    }
}

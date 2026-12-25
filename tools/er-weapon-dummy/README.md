# er-weapon-dummy

Adds dummy polygon `800` to every Elden Ring weapon model that lacks it, so that effects such as Onze's Line of
Stars (`SpawnOneShotFFX`, FFXID 450970, DummyPolyID 10800) have something to attach to on any weapon.
For [Mod Engine 3](https://github.com/garyttierney/me3).

It reads the weapon models from *your* game and from your other me3 packages, and writes patched copies into a
package of its own. It installs no hooks, touches no game memory and never changes game files or other mods.

> **Status:** reads every weapon of a real game installation (1.17.2, with DLC). The effect itself is **not yet
> confirmed in the running game**.
> See [docs/RESEARCH.md](docs/RESEARCH.md) for what is verified and what is not.

## Install

1. Unpack the release next to your mods. You get `er-weapon-dummy.me3` and a folder `er-weapon-dummy`.
2. **Using your own profile?** Copy the `[[packages]]` and `[[natives]]` entries from `er-weapon-dummy.me3`
   into it. Keep the package **last**. The profile is found by itself if it is next to the `er-weapon-dummy`
   folder; otherwise set `profile` in `er-weapon-dummy/er-weapon-dummy.toml`.
3. Generate the models once:

   ```bash
   er-weapon-dummy.exe generate --game "C:\Program Files (x86)\Steam\steamapps\common\ELDEN RING\Game"
   ```

4. Start the game with me3 as usual.

You can skip step 3. The DLL then generates everything at the first start and asks you to restart the game,
because me3 only notices new files when it starts.

After that it looks after itself. At each start the DLL checks for game updates, new or changed weapon
mods and changed settings, and rebuilds only what is affected.

The TAE event itself is not part of this tool. You still need the mod that plays the effect.

### Without the DLL

Leave out the `[[natives]]` entry and run `er-weapon-dummy generate` after changing mods, or start the game with
`er-weapon-dummy launch`, which does both. There is also a Linux build of the program; the DLL is meant to work under Proton
like any other me3 native, but that is untested.

## Commands

| | |
|---|---|
| `generate` | Create or refresh the package. `--force` rebuilds everything |
| `launch` | `generate`, then `me3 launch` |
| `inspect FILE...` | Show the dummies in weapon files and what would be added |
| `survey --game DIR` | The same for every weapon in the game, as CSV |
| `patch IN OUT` | Patch one file |

## Settings

Everything is in `er-weapon-dummy.toml`, with comments. If the effect sits in the wrong place on one weapon,
add an override for its model number (`EquipModelId`, four digits):

```toml
[models.0550]
blade_distance = 0.25            # metres from the start of the blade
# or: position = [0.0, -0.2, 0.0]
# or: skip = true
```

Weapons that share a model share the override.

## Checking that it works

- `er-weapon-dummy.log`, next to the DLL, lists each model, what was done, where the dummy went, and all errors.
- me3's own log has an `override` line for each weapon loaded from the package.
- `survey` shows which rule placed each dummy. Look at `blade` and `donor-unchecked` first: they are the least certain.

One damaged or unsupported file is logged and skipped; the rest still work. If the DLL fails altogether,
it shows the reason in a message and the game starts normally with the package as it was.

## Limitations

- An effect with DummyPolyID `10800` targets the **right** hand. The left hand would need `20800` in the TAE event.
- The placement rule comes from two swords. Unusual weapons may need an override.
- Weapons added or replaced through me3 packages are covered. Files overridden in other ways (an unpacked game,
  packages given to me3 on the command line) are not seen.
- Generated files are not compressed. Expect roughly 1 to 2 GB for the whole game (estimate from about 100 files).
- Do not share the generated package: it contains the game's models.
- Only the current file formats are supported (FLVER `0x2001A`; DCX `KRAK` or `DFLT`). Anything else is
  reported and left alone.

## Compatibility

| | |
|---|---|
| Mod Engine 3 | Checked against the source of 0.14.0 |
| Mod Engine 2, Elden Mod Loader | Not supported |
| Game version | No version-specific addresses. A new archive key or file format would need an update |
| DLC | Included if installed |
| Other weapon model mods | Their models are patched, provided their package comes before this one |

## Build

Built and tested with Rust 1.97. For Windows, on Windows:

```bash
cargo build --release
```

For Windows, from Linux (needs `mingw-w64`), including the release archive:

```bash
./package.sh
```

Tests:

```bash
cargo test --workspace
```

The tests build their own files. To also compare with real weapons, set `ER_WEAPON_DUMMY_FIXTURES` (see
`crates/core/tests/patching.rs`).

## Code

| | |
|---|---|
| `crates/native` | DLL: entry point for me3 |
| `crates/cli` | Command-line program |
| `core/src/profile.rs` | me3 profile and package order |
| `core/src/archive.rs`, `keys.rs` | Game archives |
| `core/src/dcx.rs`, `bnd4.rs`, `flver.rs` | File formats |
| `core/src/placement.rs` | Position and parent node of the new dummy |
| `core/src/patch.rs` | Weapon detection by name, patching one file |
| `core/src/generate.rs` | The package, its cache, and replacement of outdated files |
| `core/src/config.rs`, `log.rs` | Settings and log |

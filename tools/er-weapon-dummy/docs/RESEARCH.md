# Research report

How the design of `er-weapon-dummy` was reached. Each statement carries one of three labels:

- **[V]** verified: read in source code, or measured on real files.
- **[T]** taken from another tool's behaviour or data. Not checked against the game itself.
- **[H]** hypothesis. Needs a test in the game.

No game installation and no `eldenring.exe` were available during development. What is known from a real
installation was reported by the requester: the hand-edited Uchigatana works, and the survey in section 7.

## 1. Sources

| Project | Commit | What was used |
|---|---|---|
| This repository (Smithbox) | – | `Andre.SoulsFormats` (DCX, BND4, FLVER2, BHD5), `ArchiveKeys.cs`, `EldenRingDictionary.txt`, param definitions, `Parts.json` |
| [me3](https://github.com/garyttierney/me3) | `df0fb3b7c2` (0.14.0) | profile format, file overrides, native loading |
| [EldenRing-Modding](https://github.com/imCioco/EldenRing-Modding) | `861d4bdac3` | libER-based DLL mods; OmniCaster ships edited `wp_a_*` files |
| [glorious-merchant](https://github.com/ThomasJClark/elden-ring-glorious-merchant) | `cee7e3d337` | DLL structure, signature scans |
| [transmog](https://github.com/ThomasJClark/elden-ring-transmog) | `1ebc7223f4` | how an SFX is spawned on a dummy at runtime |
| [qwop](https://github.com/ThomasJClark/elden-ring-qwop) | `cbb9464abc` | Rust native with version-specific addresses |
| [dyes](https://github.com/ThomasJClark/elden-ring-dyes) | `88f3d78911` | hook on the player update, material changes at runtime |
| [fromsoftware-rs](https://github.com/ThomasJClark/fromsoftware-rs) | `99d320504f` | character/model structures, resource system |
| [elden-x](https://github.com/ThomasJClark/elden-x) | `363961dac2` | structures, task groups |
| [libER](https://github.com/ThomasJClark/libER) | `b7f4160d8f` | resource repositories, symbols |
| [DSAnimStudio](https://github.com/Meowmaritus/DSAnimStudio) | `f1bff06cd4` | dummy ID offsets (10000/20000) |
| [SoulsFormats](https://github.com/JKAnderson/SoulsFormats), [DSMapStudio](https://github.com/soulsmods/DSMapStudio) | `9c0da6b072`, `97bc264cbc` | format cross-check |
| fstools-rs ([soulsmods](https://github.com/soulsmods/fstools-rs), [vswarte](https://github.com/vswarte/fstools-rs)) | `1931951a99`, `fa3b8e3559` | independent BHD5 layout and RSA padding |

## 2. Questions

### A. How is a weapon tied to its model?

- **[V]** `EquipParamWeapon.equipModelId` (u16) names the model, e.g. 550 → `wp_a_0550`, 271 → `wp_a_0271`.
  Several weapons can share one model, so a per-model setting affects all of them.
- **[V]** The files are `/parts/wp_a_XXXX.partsbnd.dcx` plus a `_l` variant. The dictionary lists 502
  of each, all under `data0`, including DLC models such as the Star-Lined Sword (0271).
- **[T]** Smithbox calls `_l` the low-detail version. When the game picks it is unknown, so both are patched.
- **[V]** The prefix `wp_a_` is enough to tell weapons from everything else in `parts/`
  (`am_`, `bd_`, `hd_`, `lg_`, `fc_`, `hr_`...). Shields, staves, bows and torches are `wp_a_` too.

### B. How are models loaded?

- **[V]** me3 redirects the game's virtual path to a file on disk when the game opens it
  (`mod-host/src/asset_hooks.rs:184`, `filesystem.rs:98`). It does not matter when or how often a
  weapon is loaded, so weapon swaps, late loads and reloads need no special handling.
- **[V]** libER lists `PartsbndRepository` and `FlverRepository` (`resource_repositories.inl:5,43`) with
  known instance addresses. fromsoftware-rs documents the generic resource capsules
  (`fd4/resource.rs`): reference-counted, loaded asynchronously.
- **[H]** Whether the FLVER bytes stay in memory after parsing is unknown. There is a task called
  `FlverResDelayDelectiionBegin`, which hints at delayed release, but none of the sources explain it.

### C. Which runtime structures hold dummies?

- **[V]** The closest thing in any source is `CSFD4ModelItem.flver_model_data` and
  `default_dmypoly_location_modifier` (fromsoftware-rs `cs/chr_ins.rs:1623,1628`). Both are typed as
  plain `usize`: location known, contents not. The weapon models hang off
  `chr_asm_model_res`/`chr_asm_model_ins` (`:1677-1678`), also opaque.
- **None of the sources document** the runtime dummy table, its allocation, or its parser.

### D. How does an effect find its dummy?

- **[T]** DSAnimStudio adds `(left hand ? 20000 : 10000) + modelIndex * 1000` to weapon dummy IDs
  (`NewChrAsm.cs:1538`). So `10800` = right hand, first model, dummy `800`. This fits the Star-Lined
  Sword and the hand-edited Uchigatana.
- **[V]** The runtime spawns by number: transmog calls `SpawnOneShotSFXOnChr(ChrIns*, dummy_poly_id, sfx_id, ...)`
  (`utils/players.cpp:63`). An effect therefore needs a dummy with the right ID and nothing else.
- **[H]** Consequence: `DummyPolyID 10800` always means the *right* hand. A left-hand weapon would
  need `20800` in the TAE event. No model edit can change that.

## 3. The files

Measured on the supplied weapons and on 18 seal files from OmniCaster:

- **[V]** The manual edit adds one 64-byte dummy to the main FLVER, raises the count and moves the
  absolute offsets behind it. Nothing else differs. The scabbard FLVER is untouched.
- **[V]** The added 800 is an exact copy of the Uchigatana's *own* dummy 120, apart from the ID.
- **[V]** The Star-Lined Sword's vanilla 800 sits 0.0815 m beyond its dummy 300, along the line 300 → 301,
  on node `dymmy` and with a facing of its own.
- **[H]** 120 is a general weapon SFX point, 300/301 mark the blade's start and end. This comes from
  two swords only. The seals already differ: most have no 300, and all their other dummies are at the origin.

## 4. Approaches

| | A. Change the model at runtime | B. Add to the parsed dummy table | C. Generate patched files |
|---|---|---|---|
| Feasible today | Needs the FLVER load function, which no source gives | Needs the dummy table layout and allocator, which no source gives | Yes, every format is documented |
| Stability | A wrong hook or size crashes the game | Same, plus ownership of game memory | No hooks, no game memory |
| Game updates | Signatures can break with any patch | Offsets can break with any patch | Unaffected unless file formats change |
| me3 | Works beside it, has no resource API for natives | Same | Uses me3's main feature |
| Runtime cost | Work on every load | Work on every load | None beyond a check at start |
| Other weapon mods | Sees their files automatically | Sees them automatically | Handled by reading the other packages |
| Installation | One DLL | One DLL | Package + DLL; disk space; a restart after the first run |
| Can be tested without the game | No | No | Yes |

**Chosen: C**, with a small native that keeps the files current. A and B would have needed invented
offsets. C's real costs are disk space and the restart after new files appear. Precedent: OmniCaster
also ships edited `wp_a_*` files.

### What A or B would need

1. The function that turns a partsbnd's FLVER bytes into a resource. Start from `PartsbndRepository`
   (instance known to libER), find the resource class by its RTTI name, and follow its virtual parse method.
2. The dummy container. Break on access to the memory behind `CSFD4ModelItem.flver_model_data` for an
   equipped Star-Lined Sword and search for the ID 800 next to the position (0, -0.1686, 0).
3. The 10000/20000 resolver. Follow the dummy ID argument from transmog's `SpawnOneShotSFXOnChr` signature.

## 5. How me3 shaped the design

All **[V]** in the me3 source:

- Packages are listed once, before natives load (`mod-host/src/lib.rs:117`), and a later package wins.
  File *contents* are read only when the game asks for them.
- Early natives run in `before_game_main` (`lib.rs:159`), after that listing and before game code.
- So the DLL can still update listed files, but new files count only from the next start, and a listed file
  must not vanish. If a file is no longer needed, the DLL replaces it with a plain copy of its source;
  the command-line tool, which runs before me3, deletes it.
- An initializer that returns `false` is logged and the game goes on (`host.rs:99-103`).

This was replayed with me3's own profile parser and file scanner under Wine: after the first run the new files
were not mapped, after the second they were, and the Star-Lined Sword kept coming from the game archive.

## 6. Placement rule

The new dummy is always a clone of one in the *same* model, so parent node, attach node, flags and unknown
fields are valid there. No bone index is ever carried from one model to another.

1. `donor`: 120 lies between 0 and 25 % of the way from 300 to 301, and not far off that line → clone it.
2. `blade`: otherwise clone 300 and move it 0.0815 m towards 301, at most 25 % of the blade.
3. `donor-unchecked`: no 300/301 pair → clone 120 where it is.
4. Nothing usable → the model is left alone and reported as `no-anchor`.

The 25 % limit is a judgement call. The 0.0815 m comes from the Star-Lined Sword, so reproducing that
sword's position below is a consistency check, not independent evidence.

## 7. Test results

| Test | Result |
|---|---|
| Original Uchigatana → patched | Byte-identical to the hand-edited file, whole `.dcx` |
| Star-Lined Sword | Left alone |
| Star-Lined Sword with its 800 renumbered | New 800 within 0.01 mm of the vanilla one, same parent node |
| Patched Uchigatana in SoulsFormats | Reads; without the new dummy its rewrite equals the original's |
| 18 seal files (compressed Kraken, incl. `_l`) | All decoded and patched, all read by SoulsFormats |
| Damaged files (every byte of a synthetic file, three values each) | No panic |
| Real game archives (1.17.2 with DLC, `survey` run by the requester) | All 1004 weapon files read and decoded, no errors |
| Windows DLL and EXE | Run under Wine, 100 fake weapons: first start 1.2 s, later starts 0.05 s |

The survey counts each high-detail model file once per FLVER: 355 `blade`, 139 `donor-unchecked`, 18 `donor`,
2 already have an 800 (Star-Lined Sword, Ansbach's Longbow), 77 `no-anchor`. The last group is scabbards, ammunition,
quivers, a blank model, Dryleaf Arts and all crossbows. `blade` is therefore the normal case and the
Uchigatana's cloned 120 the exception.

## 8. To be tested in the game

1. The effect appears on a patched weapon other than the Uchigatana.
2. Placement looks right on other weapon types: axes, spears, bows, fists, shields, whips.
3. Left hand, two-handing and paired weapons (see D).
4. The DLL inside the real game process.

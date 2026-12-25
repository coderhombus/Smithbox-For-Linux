mod common;

use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

use common::{weapon, write_archive, STAR_LINED, SWORD};
use er_weapon_dummy_core::{
    config::{ModelOverride, Rules},
    generate::{self, Options, Summary},
    log::Log,
    patch::patch_partsbnd,
};

const A: &str = "wp_a_0001.partsbnd.dcx";

struct Setup {
    dir: tempfile::TempDir,
    rules: Rules,
    models: BTreeMap<String, ModelOverride>,
    keep_files: bool,
}

impl Setup {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        for folder in ["game", "mod/parts", "out"] {
            fs::create_dir_all(dir.path().join(folder)).unwrap();
        }
        let profile = "profileVersion = \"v1\"\n[[packages]]\npath = 'mod'\n\
                       [[packages]]\nid = \"er-weapon-dummy\"\npath = 'out'\n";
        fs::write(dir.path().join("test.me3"), profile).unwrap();
        let armour = ("/parts/bd_m_0001.partsbnd.dcx", weapon(SWORD));
        write_archive(
            &dir.path().join("game"),
            "Data0",
            &[
                ("/parts/wp_a_0001.partsbnd.dcx", weapon(SWORD)),
                ("/parts/wp_a_0001_l.partsbnd.dcx", weapon(SWORD)),
                ("/parts/wp_a_0002.partsbnd.dcx", weapon(STAR_LINED)),
                armour,
            ],
        );
        let dlc = [("/parts/wp_a_9999.partsbnd.dcx", weapon(SWORD))];
        write_archive(&dir.path().join("game"), "DLC", &dlc);
        Self {
            dir,
            rules: Rules::default(),
            models: BTreeMap::new(),
            keep_files: false,
        }
    }

    fn path(&self, path: &str) -> PathBuf {
        self.dir.path().join(path)
    }
    fn output(&self, name: &str) -> PathBuf {
        self.path("out/parts").join(name)
    }

    fn run(&self) -> Summary {
        generate::run(
            &Options {
                profile: &self.path("test.me3"),
                game_dir: Some(&self.path("game")),
                rules: &self.rules,
                models: &self.models,
                force: false,
                keep_files: self.keep_files,
            },
            &Log::default(),
        )
        .unwrap()
    }
}

#[track_caller]
fn counts(summary: &Summary, patched: usize, unchanged: usize, failed: usize, written: usize) {
    assert_eq!(
        (
            summary.patched,
            summary.unchanged,
            summary.failed,
            summary.written
        ),
        (patched, unchanged, failed, written),
        "{summary:?}"
    );
}

fn patched(input: &[u8]) -> Vec<u8> {
    let patched = patch_partsbnd(input, &Rules::default(), None).unwrap();
    patched.data.unwrap()
}

fn names(dir: &Path) -> Vec<String> {
    let entries = fs::read_dir(dir).unwrap();
    let mut names: Vec<_> = entries
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

#[test]
fn patches_game_weapons_and_caches_the_result() {
    let setup = Setup::new();
    let first = setup.run();
    counts(&first, 3, 1, 0, 3);
    assert_eq!(first.created, 3);
    assert_eq!(
        names(&setup.path("out/parts")),
        [A, "wp_a_0001_l.partsbnd.dcx", "wp_a_9999.partsbnd.dcx"]
    );
    assert_eq!(fs::read(setup.output(A)).unwrap(), patched(&weapon(SWORD)));

    // Nothing changed: the archives are not even opened (the data file is gone).
    let bdt = setup.path("game/Data0.bdt");
    fs::rename(&bdt, setup.path("gone")).unwrap();
    counts(&setup.run(), 3, 1, 0, 0);
    fs::rename(setup.path("gone"), &bdt).unwrap();

    // A deleted output comes back.
    fs::remove_file(setup.output(A)).unwrap();
    let again = setup.run();
    counts(&again, 3, 1, 0, 1);
    assert_eq!(again.created, 1);
}

#[test]
fn builds_on_other_mods() {
    let setup = Setup::new();
    setup.run();
    // Me3 ignores the case of names, and so must we.
    let theirs = setup.path("mod/parts/WP_A_0001.partsbnd.dcx");
    let model = weapon(&[(120, 0, [0.0, -9.0, 0.0])]);
    fs::write(&theirs, &model).unwrap();
    // A model that is not in the game at all.
    fs::write(setup.path("mod/parts/wp_a_0777.partsbnd.dcx"), &model).unwrap();
    counts(&setup.run(), 4, 1, 0, 2);
    assert_eq!(fs::read(setup.output(A)).unwrap(), patched(&model));

    // The other mod now has the dummy itself: ours must get out of the way.
    fs::write(&theirs, weapon(STAR_LINED)).unwrap();
    counts(&setup.run(), 3, 2, 0, 0);
    assert!(!setup.output(A).exists());

    // The other mod is gone.
    fs::remove_dir_all(setup.path("mod/parts")).unwrap();
    counts(&setup.run(), 3, 1, 0, 1);
    assert_eq!(fs::read(setup.output(A)).unwrap(), patched(&weapon(SWORD)));
    assert!(!setup.output("wp_a_0777.partsbnd.dcx").exists());
}

#[test]
fn never_deletes_files_me3_has_already_listed() {
    let mut setup = Setup::new();
    setup.run();
    setup.keep_files = true;
    let theirs = weapon(STAR_LINED);
    fs::write(setup.path("mod/parts").join(A), &theirs).unwrap();
    counts(&setup.run(), 2, 2, 0, 1);
    assert_eq!(fs::read(setup.output(A)).unwrap(), theirs);
    counts(&setup.run(), 2, 2, 0, 0);
    // The next run outside the game cleans up.
    setup.keep_files = false;
    counts(&setup.run(), 2, 2, 0, 0);
    assert!(!setup.output(A).exists());
}

#[test]
fn configuration_changes_take_effect() {
    let mut setup = Setup::new();
    setup.run();
    let skip = ModelOverride {
        skip: true,
        ..Default::default()
    };
    setup.models.insert("0001".to_owned(), skip);
    counts(&setup.run(), 1, 3, 0, 0);
    setup.models.clear();
    setup.rules.low_detail_models = false;
    counts(&setup.run(), 2, 2, 0, 2);
}

#[test]
fn one_bad_file_does_not_stop_the_rest() {
    let setup = Setup::new();
    let bad = setup.path("mod/parts").join(A);
    fs::write(&bad, b"nonsense").unwrap();
    counts(&setup.run(), 2, 1, 1, 2);
    counts(&setup.run(), 2, 1, 1, 0); // tried again, still bad
    fs::write(&bad, weapon(SWORD)).unwrap();
    counts(&setup.run(), 3, 1, 0, 1);
    // It breaks later on: the outdated result must not stay in effect.
    fs::write(&bad, b"nonsense").unwrap();
    counts(&setup.run(), 2, 1, 1, 0);
    assert!(!setup.output(A).exists());
}

#[test]
fn foreign_files_are_never_overwritten() {
    let setup = Setup::new();
    fs::create_dir_all(setup.path("out/parts")).unwrap();
    fs::write(setup.output(A), b"precious").unwrap();
    counts(&setup.run(), 2, 1, 1, 2);
    counts(&setup.run(), 2, 1, 1, 0);
    assert_eq!(fs::read(setup.output(A)).unwrap(), b"precious");
}

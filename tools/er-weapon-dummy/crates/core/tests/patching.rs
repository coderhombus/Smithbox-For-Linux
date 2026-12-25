mod common;

use common::{bnd, flver, get32, weapon, NODE_1_SHIFT, STAR_LINED, SWORD};
use er_weapon_dummy_core::{
    bnd4,
    config::{ModelOverride, Orientation, Rules},
    dcx,
    flver::Flver,
    patch::{patch_partsbnd, ModelStatus, WeaponFile},
};

fn patch(input: &[u8], rule: Option<&ModelOverride>) -> (Option<Vec<u8>>, Vec<ModelStatus>) {
    let patched = patch_partsbnd(input, &Rules::default(), rule).unwrap();
    let statuses = patched.models.into_iter().map(|m| m.status).collect();
    (patched.data, statuses)
}

fn file(dcx: &[u8], id: u32) -> Vec<u8> {
    let bnd = dcx::decompress(dcx).unwrap();
    let entries = bnd4::entries(&bnd).unwrap();
    let entry = entries.iter().find(|entry| entry.id == id).unwrap();
    bnd[entry.offset..entry.offset + entry.len].to_vec()
}

fn placed(dummies: &[common::TestDummy], rule: Option<&ModelOverride>) -> ([f32; 3], i16, String) {
    let (data, mut statuses) = patch(&weapon(dummies), rule);
    let ModelStatus::Added { method, .. } = statuses.swap_remove(0) else {
        panic!("not added");
    };
    let main = file(&data.unwrap(), 200);
    let main = Flver::parse(&main).unwrap();
    let dummy = main.dummy(800).unwrap();
    (dummy.position(), dummy.parent_node(), method)
}

#[track_caller]
fn close(a: [f32; 3], b: [f32; 3]) {
    let same = a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-5);
    assert!(same, "{a:?} != {b:?}");
}

#[test]
fn adds_the_dummy_and_changes_nothing_else() {
    let input = weapon(SWORD);
    let (data, statuses) = patch(&input, None);
    let data = data.unwrap();
    assert!(matches!(&statuses[0], ModelStatus::Added { method, .. } if method == "donor"));
    assert_eq!(statuses[1], ModelStatus::NoAnchor);
    for id in [100, 201, 400] {
        assert_eq!(file(&input, id), file(&data, id), "file {id}");
    }

    let (old, new) = (file(&input, 200), file(&data, 200));
    let (a, b) = (Flver::parse(&old).unwrap(), Flver::parse(&new).unwrap());
    assert_eq!(a.dummies, b.dummies[..3]);
    // The clone differs from its donor in nothing but the ID.
    let mut clone = b.dummies[3].clone();
    assert_eq!(clone.id(), 800);
    clone.set_id(120);
    assert_eq!(clone, a.dummies[0]);

    // Walk the file: every offset still leads to the same bytes, everything else is identical.
    let table_end = 0x80 + 3 * 0x40;
    assert_eq!(new.len(), old.len() + 0x40);
    let data_start = get32(&old, 0x0C);
    assert_eq!(get32(&new, 0x0C), data_start + 0x40);
    assert_eq!(old[data_start..], new[data_start + 0x40..]);
    let mut moved = 0;
    for at in (table_end..data_start).step_by(4) {
        let (before, after) = (get32(&old, at), get32(&new, at + 0x40));
        if before != after {
            assert_eq!(after, before + 0x40, "at {at:#x}");
            assert_eq!(old[before..data_start], new[after..data_start + 0x40]);
            moved += 1;
        }
    }
    assert_eq!(moved, 14, "one per offset field in the synthetic model");
}

#[test]
fn leaves_models_with_the_dummy_alone() {
    let (data, statuses) = patch(&weapon(STAR_LINED), None);
    assert!(data.is_none());
    assert_eq!(statuses[0], ModelStatus::AlreadyPresent);

    let once = patch(&weapon(SWORD), None).0.unwrap();
    assert!(patch(&once, None).0.is_none(), "must be idempotent");
}

#[test]
fn placement_rules() {
    // 120 on the grip: use the blade instead.
    let grip = [(120, 1, [0.0, 0.3, 0.0]), SWORD[1], SWORD[2]];
    let (position, parent, method) = placed(&grip, None);
    close(position, [0.0, -0.05 - 0.0815, 0.0]);
    assert_eq!((parent, method.as_str()), (1, "blade"));

    // The same donor position given in another node's space is still recognised.
    let y = -0.1 + NODE_1_SHIFT[1];
    let (position, parent, method) = placed(&[(120, 0, [0.0, y, 0.0]), SWORD[1], SWORD[2]], None);
    close(position, [0.0, y, 0.0]);
    assert_eq!((parent, method.as_str()), (0, "donor"));

    // A short blade gets it at a quarter of its length at most.
    let (position, ..) = placed(&[SWORD[1], (301, 1, [0.0, -0.15, 0.0])], None);
    close(position, [0.0, -0.075, 0.0]);

    let (position, _, method) = placed(&[(120, 1, [0.1, 0.2, 0.3])], None);
    close(position, [0.1, 0.2, 0.3]);
    assert_eq!(method, "donor-unchecked");

    let (data, statuses) = patch(&weapon(&[(7, 1, [0.0; 3])]), None);
    assert!(data.is_none());
    assert_eq!(statuses[0], ModelStatus::NoAnchor);
}

#[test]
fn overrides() {
    let exact = ModelOverride {
        position: Some([1.0, 2.0, 3.0]),
        ..Default::default()
    };
    // Works even without a usable donor.
    for dummies in [SWORD, &[(7, 0, [0.0; 3])]] {
        let (position, parent, method) = placed(dummies, Some(&exact));
        close(position, [1.0, 2.0, 3.0]);
        assert_eq!((parent, method.as_str()), (dummies[0].1, "override"));
    }
    let distance = ModelOverride {
        blade_distance: Some(0.2),
        ..Default::default()
    };
    close(placed(SWORD, Some(&distance)).0, [0.0, -0.25, 0.0]);
    let donor = ModelOverride {
        donor_id: Some(301),
        ..Default::default()
    };
    close(placed(SWORD, Some(&donor)).0, SWORD[2].2);
    let missing = ModelOverride {
        donor_id: Some(999),
        ..Default::default()
    };
    assert!(patch_partsbnd(&weapon(SWORD), &Rules::default(), Some(&missing)).is_err());
}

#[test]
fn star_lined_orientation() {
    let rules = Rules {
        orientation: Orientation::StarLined,
        ..Default::default()
    };
    let data = patch_partsbnd(&weapon(SWORD), &rules, None).unwrap().data;
    let main = file(&data.unwrap(), 200);
    let main = Flver::parse(&main).unwrap();
    let dummy = main.dummy(800).unwrap();
    close(dummy.forward(), [0.0, -0.2, 0.0]);
    close(dummy.upward(), [0.1, 0.0, 0.0]);
}

#[test]
fn unsupported_files_are_refused() {
    let refuse = |input: &[u8]| patch_partsbnd(input, &Rules::default(), None).is_err();
    let mut version = flver(SWORD);
    version[8] = 0x1B;
    let version = bnd(&[(200, "wp.flver", &version)]);
    assert!(refuse(&dcx::compress_stored(&version).unwrap()));
    let mut zstd = weapon(SWORD);
    zstd[0x28..0x2C].copy_from_slice(b"ZSTD");
    assert!(refuse(&zstd));
    assert!(refuse(b""));
}

/// Damaged input may be refused or accepted, but must never panic.
#[test]
fn damaged_files_do_not_panic() {
    let input = weapon(SWORD);
    let try_it = |input: &[u8]| drop(patch_partsbnd(input, &Rules::default(), None));
    for len in (0..input.len()).step_by(7) {
        try_it(&input[..len]);
    }
    let raw = dcx::decompress(&input).unwrap();
    for at in 0..raw.len() {
        for value in [0x00, 0x7F, 0xFF] {
            let mut raw = raw.clone();
            raw[at] = value;
            try_it(&dcx::compress_stored(&raw).unwrap());
        }
    }
    for at in 0..0x60 {
        let mut input = input.clone();
        input[at] ^= 0xFF;
        try_it(&input);
    }
}

#[test]
fn only_weapon_models_are_recognised() {
    for name in ["wp_a_0550.partsbnd.dcx", "WP_A_0550_L.partsbnd.dcx"] {
        assert_eq!(WeaponFile::parse(name).unwrap().number(), "0550");
    }
    for name in [
        "bd_m_0550.partsbnd.dcx",
        "am_a_0550.partsbnd.dcx",
        "wp_a_550.partsbnd.dcx",
        "wp_a_0550.partsbnd.dcx.bak",
        "wp_a_0550_x.partsbnd.dcx",
        "wp_a_0550.tpf.dcx",
        "c0000.chrbnd.dcx",
    ] {
        assert!(WeaponFile::parse(name).is_none(), "{name}");
    }
}

/// Runs on real files if `ER_WEAPON_DUMMY_FIXTURES` names a folder with `original/`, `modified/` and
/// `star-lined/`, each holding one weapon. The files are game assets and cannot be distributed.
#[test]
fn matches_the_manual_edit() {
    let Some(root) = std::env::var_os("ER_WEAPON_DUMMY_FIXTURES") else {
        eprintln!("skipped: ER_WEAPON_DUMMY_FIXTURES is not set");
        return;
    };
    let read = |name: &str| {
        let dir = std::path::Path::new(&root).join(name);
        let entry = std::fs::read_dir(dir).unwrap().next().unwrap().unwrap();
        std::fs::read(entry.path()).unwrap()
    };
    let (data, _) = patch(&read("original"), None);
    assert!(data.unwrap() == read("modified"), "differs from the edit");

    let star_lined = read("star-lined");
    assert!(patch(&star_lined, None).0.is_none());
    // Take the vanilla dummy away (by renumbering it) and see where the rules would put it.
    let mut raw = dcx::decompress(&star_lined).unwrap();
    let entries = bnd4::entries(&raw).unwrap();
    let main = entries.iter().find(|entry| entry.id == 200).unwrap().offset;
    let index = {
        let flver = Flver::parse(&raw[main..]).unwrap();
        flver.dummies.iter().position(|d| d.id() == 800).unwrap()
    };
    let id = main + 0x80 + index * 0x40 + 0x1C;
    raw[id..id + 2].copy_from_slice(&999i16.to_le_bytes());
    let (data, _) = patch(&dcx::compress_stored(&raw).unwrap(), None);
    let main = file(&data.unwrap(), 200);
    let main = Flver::parse(&main).unwrap();
    let (ours, vanilla) = (main.dummy(800).unwrap(), main.dummy(999).unwrap());
    eprintln!(
        "ours {:?} vanilla {:?}",
        ours.position(),
        vanilla.position()
    );
    assert_eq!(ours.parent_node(), vanilla.parent_node());
    for (a, b) in ours.position().into_iter().zip(vanilla.position()) {
        assert!((a - b).abs() < 0.005);
    }
}

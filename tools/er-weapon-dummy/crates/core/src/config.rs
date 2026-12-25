//! `er-weapon-dummy.toml`.

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

use anyhow::{ensure, Context, Result};
use serde::{Deserialize, Serialize};

pub const FILE_NAME: &str = "er-weapon-dummy.toml";

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// Mod Engine 3 profile to work for. Relative to the configuration file.
    pub profile: Option<PathBuf>,
    /// Folder that holds `eldenring.exe`. The native plugin fills this in by itself.
    pub game_dir: Option<PathBuf>,
    pub rules: Rules,
    /// Keyed by the four-digit model number (`EquipModelId`).
    pub models: BTreeMap<String, ModelOverride>,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Rules {
    pub dummy_id: i16,
    /// Also patch the `_l` variants of each model.
    pub low_detail_models: bool,
    pub donor_id: i16,
    pub blade_ids: [i16; 2],
    /// Metres from the first blade dummy.
    pub blade_distance: f32,
    pub orientation: Orientation,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Orientation {
    /// Keep the facing of the dummy that was cloned.
    #[default]
    Donor,
    /// Use the facing of the Star-Lined Sword's own dummy 800.
    StarLined,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct ModelOverride {
    pub skip: bool,
    pub donor_id: Option<i16>,
    pub blade_distance: Option<f32>,
    /// Exact position in the space of the parent node, as shown by Smithbox.
    pub position: Option<[f32; 3]>,
    pub forward: Option<[f32; 3]>,
    pub upward: Option<[f32; 3]>,
}

impl Default for Rules {
    fn default() -> Self {
        Self {
            dummy_id: 800,
            low_detail_models: true,
            donor_id: 120,
            blade_ids: [300, 301],
            // Distance between dummies 300 and 800 on the Star-Lined Sword.
            blade_distance: 0.0815,
            orientation: Orientation::Donor,
        }
    }
}

impl Config {
    /// Loads a configuration file and resolves its paths against the folder it is in.
    pub fn load(path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("cannot read {}", path.display()))?;
        let mut config =
            Self::parse(&text).with_context(|| format!("invalid {}", path.display()))?;
        let base = path.parent().unwrap_or(Path::new(""));
        for path in [&mut config.profile, &mut config.game_dir] {
            *path = path.take().map(|path| base.join(path));
        }
        Ok(config)
    }

    pub fn parse(text: &str) -> Result<Self> {
        let config: Self = toml::from_str(text)?;
        let distances = config.models.values().filter_map(|m| m.blade_distance);
        for distance in distances.chain([config.rules.blade_distance]) {
            ensure!(
                distance.is_finite() && distance >= 0.0,
                "blade_distance must be zero or more"
            );
        }
        for number in config.models.keys() {
            ensure!(
                number.len() == 4 && number.bytes().all(|b| b.is_ascii_digit()),
                "[models.{number}]: use the four-digit model number, e.g. [models.0550]"
            );
        }
        Ok(config)
    }
}

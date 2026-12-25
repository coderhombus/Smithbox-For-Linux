//! Reads the parts of a Mod Engine 3 profile that decide which file overrides which.
//!
//! Based on me3's `mod-protocol/src/{lib,package,dependency}.rs` and `cli/src/db/profile.rs`.

use std::path::{Path, PathBuf};

use anyhow::{ensure, Context, Result};
use serde::Deserialize;

/// `id` of the package that receives the generated models.
pub const PACKAGE_ID: &str = "er-weapon-dummy";

#[derive(Debug)]
pub struct Profile {
    /// Folder of the generated package.
    pub output: PathBuf,
    /// All other enabled packages. Later ones win.
    pub packages: Vec<PathBuf>,
    pub warnings: Vec<String>,
}

#[derive(Deserialize)]
struct RawProfile {
    #[serde(default, alias = "package")]
    packages: Vec<RawPackage>,
}

#[derive(Deserialize)]
struct RawPackage {
    id: Option<String>,
    #[serde(alias = "source")]
    path: String,
    #[serde(default = "enabled")]
    enabled: bool,
    #[serde(default)]
    load_after: Vec<Dependent>,
    #[serde(default)]
    load_before: Vec<Dependent>,
}

#[derive(Deserialize)]
struct Dependent {
    id: String,
}

fn enabled() -> bool {
    true
}

impl RawPackage {
    fn id(&self) -> &str {
        self.id.as_deref().unwrap_or(&self.path)
    }

    fn resolve(&self, base: &Path) -> PathBuf {
        if cfg!(windows) {
            base.join(&self.path)
        } else {
            // Profiles are often written with Windows separators.
            base.join(self.path.replace('\\', "/"))
        }
    }
}

impl Profile {
    pub fn load(path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("cannot read {}", path.display()))?;
        // An empty parent ("profile.me3") joins fine and means the current directory.
        let base = path.parent().unwrap_or(Path::new(""));
        Self::parse(&text, base).with_context(|| format!("in profile {}", path.display()))
    }

    fn parse(text: &str, base: &Path) -> Result<Self> {
        let raw: RawProfile = toml::from_str(text)?;
        let mut warnings = vec![];
        let packages = sort(raw.packages)?;

        let ours: Vec<_> = packages.iter().filter(|p| p.id() == PACKAGE_ID).collect();
        ensure!(
            ours.len() == 1 && ours[0].enabled,
            "the profile needs exactly one enabled [[packages]] entry with id = \"{PACKAGE_ID}\""
        );
        let output = ours[0].resolve(base);

        let active: Vec<_> = packages.iter().filter(|p| p.enabled).collect();
        if active.last().is_some_and(|last| last.id() != PACKAGE_ID) {
            warnings.push(format!(
                "package \"{PACKAGE_ID}\" is not the last one; weapon models in later packages \
                 will replace the generated ones"
            ));
        }
        if active
            .iter()
            .any(|p| !p.load_after.is_empty() || !p.load_before.is_empty())
        {
            warnings.push(
                "the profile uses load_after/load_before; check in the me3 log that weapon models \
                 are loaded from the generated package"
                    .to_owned(),
            );
        }

        let mut others = vec![];
        for package in active.iter().filter(|p| p.id() != PACKAGE_ID) {
            let path = package.resolve(base);
            ensure!(
                path != output,
                "package \"{}\" uses the same folder as \"{PACKAGE_ID}\"",
                package.id()
            );
            if path.is_dir() {
                others.push(path);
            } else {
                warnings.push(format!("package folder {} not found", path.display()));
            }
        }
        Ok(Self {
            output,
            packages: others,
            warnings,
        })
    }
}

/// Stable topological sort: keeps the written order except where a dependency forbids it.
fn sort(mut pending: Vec<RawPackage>) -> Result<Vec<RawPackage>> {
    let mut sorted: Vec<RawPackage> = vec![];
    while !pending.is_empty() {
        let next = pending.iter().position(|package| {
            !pending.iter().any(|other| {
                other.id() != package.id()
                    && (package.load_after.iter().any(|d| d.id == other.id())
                        || other.load_before.iter().any(|d| d.id == package.id()))
            })
        });
        let next = next.context("packages depend on each other in a loop")?;
        sorted.push(pending.remove(next));
    }
    Ok(sorted)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(text: &str) -> Vec<String> {
        let raw: RawProfile = toml::from_str(text).unwrap();
        let sorted = sort(raw.packages).unwrap();
        sorted.iter().map(|p| p.id().to_owned()).collect()
    }

    #[test]
    fn keeps_order_and_honours_dependencies() {
        let text = r#"
            [[package]]
            id = "a"
            source = "a"
            load_after = [{ id = "c", optional = true }, { id = "missing", optional = true }]
            [[package]]
            path = "b"
            [[package]]
            id = "c"
            path = "c"
        "#;
        assert_eq!(ids(text), ["b", "c", "a"]);
    }

    #[test]
    fn requires_our_package() {
        assert!(Profile::parse("profileVersion = \"v1\"", Path::new("")).is_err());
    }

    #[test]
    fn warns_when_not_last() {
        let text = "[[packages]]\nid = \"er-weapon-dummy\"\npath = 'gen'\n\
                    [[packages]]\npath = 'nowhere'\n[[packages]]\npath = 'off'\nenabled = false";
        let profile = Profile::parse(text, Path::new("base")).unwrap();
        assert_eq!(profile.output, Path::new("base/gen"));
        assert_eq!(profile.warnings.len(), 2, "{:?}", profile.warnings);
    }
}

//! Reads the parts of a Mod Engine 3 profile that decide which file overrides which.
//!
//! Based on me3's `mod-protocol/src/{lib,package,dependency}.rs` and `cli/src/db/profile.rs`.

use std::path::{Path, PathBuf};

use anyhow::{bail, ensure, Context, Result};
use serde::Deserialize;

/// `id` of the package that receives the generated models.
pub const PACKAGE_ID: &str = "er-weapon-dummy";
/// The profile shipped as an example. People usually copy its entries into their own profile and may
/// leave it lying around, so any other suitable profile is preferred.
const EXAMPLE: &str = "er-weapon-dummy.me3";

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

    /// The entry for the generated package, also if its `id` was left out.
    fn is_ours(&self) -> bool {
        let mut path = self
            .path
            .rsplit(['/', '\\'])
            .filter(|part| !part.is_empty());
        self.id() == PACKAGE_ID
            || (self.id.is_none()
                && path
                    .next()
                    .is_some_and(|p| p.eq_ignore_ascii_case("generated"))
                && path
                    .next()
                    .is_some_and(|p| p.eq_ignore_ascii_case(PACKAGE_ID)))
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

        let ours: Vec<_> = packages.iter().filter(|p| p.is_ours()).collect();
        ensure!(
            ours.len() == 1 && ours[0].enabled,
            "the profile needs exactly one enabled [[packages]] entry with id = \"{PACKAGE_ID}\""
        );
        let output = ours[0].resolve(base);

        let active: Vec<_> = packages.iter().filter(|p| p.enabled).collect();
        if active.last().is_some_and(|last| !last.is_ours()) {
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
        for package in active.iter().filter(|p| !p.is_ours()) {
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

/// Finds the profile to work for.
///
/// `configured` is used if it is suitable. Otherwise, or if it is only the shipped example, profiles in
/// `folder` (where the configuration file is) and the two folders above it are considered.
pub fn locate(configured: Option<&Path>, folder: &Path) -> Result<PathBuf> {
    let is_example = |path: &Path| path.file_name().is_some_and(|name| name == EXAMPLE);
    let mut rejected = vec![];
    let mut usable = |path: &Path| match Profile::load(path) {
        Ok(_) => true,
        Err(error) => {
            rejected.push(format!("{error:#}"));
            false
        }
    };
    if let Some(path) = configured.filter(|path| !is_example(path)) {
        if usable(path) {
            return Ok(path.to_owned());
        }
    }

    let folder = std::path::absolute(folder)?;
    let mut found: Vec<PathBuf> = folder
        .ancestors()
        .take(3)
        .filter_map(|dir| std::fs::read_dir(dir).ok())
        .flatten()
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| {
            path.extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("me3"))
        })
        .filter(|path| usable(path))
        .collect();
    if found.iter().any(|path| !is_example(path)) {
        found.retain(|path| !is_example(path));
    }
    let list = |items: Vec<String>| items.join("\n- ");
    match found.as_slice() {
        [profile] => Ok(profile.clone()),
        [] => bail!(
            "no suitable me3 profile found. Set `profile` in er-weapon-dummy.toml to the profile you \
             start the game with.\nTried:\n- {}",
            list(rejected)
        ),
        several => bail!(
            "several me3 profiles use this mod. Set `profile` in er-weapon-dummy.toml to the one you \
             start the game with:\n- {}",
            list(several.iter().map(|p| p.display().to_string()).collect())
        ),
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

    const OURS: &str = "[[packages]]\npath = 'er-weapon-dummy\\generated'\n";

    #[test]
    fn recognises_our_package_without_an_id() {
        let profile = Profile::parse(OURS, Path::new("")).unwrap();
        assert!(profile.packages.is_empty() && profile.warnings.is_empty());
        let other = "[[packages]]\npath = 'other/generated'";
        assert!(Profile::parse(other, Path::new("")).is_err());
    }

    #[test]
    fn locates_the_profile() {
        let dir = tempfile::tempdir().unwrap();
        let dir = std::path::absolute(dir.path()).unwrap();
        let folder = dir.join("er-weapon-dummy");
        std::fs::create_dir(&folder).unwrap();
        let write = |name: &str, text: &str| std::fs::write(dir.join(name), text).unwrap();
        let example = folder.join("..").join(EXAMPLE);
        let find = |configured: Option<&Path>| locate(configured, &folder);

        write("unrelated.me3", "");
        let error = find(Some(&example)).unwrap_err().to_string();
        assert!(error.contains("unrelated.me3"), "{error}");
        write(EXAMPLE, OURS);
        assert_eq!(find(None).unwrap(), dir.join(EXAMPLE));
        // The user's own profile wins over the example, even if the example is configured.
        write("mine.me3", OURS);
        assert_eq!(find(Some(&example)).unwrap(), dir.join("mine.me3"));
        assert_eq!(
            find(Some(&dir.join("gone.me3"))).unwrap(),
            dir.join("mine.me3")
        );
        write("second.me3", OURS);
        assert!(find(None).is_err());
        let second = dir.join("second.me3");
        assert_eq!(find(Some(&second)).unwrap(), second);
    }
}

//! Keeps the generated Mod Engine 3 package up to date.

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

use anyhow::{ensure, Context, Result};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    archive::{self, GameArchives},
    config::{ModelOverride, Rules},
    log::Log,
    patch::{patch_partsbnd, ModelReport, WeaponFile},
    profile::Profile,
};

const MANIFEST: &str = "er-weapon-dummy.cache.json";

pub struct Options<'a> {
    pub profile: &'a Path,
    /// Without it only weapon models supplied by other packages are processed.
    pub game_dir: Option<&'a Path>,
    pub rules: &'a Rules,
    pub models: &'a BTreeMap<String, ModelOverride>,
    /// Ignore the cache.
    pub force: bool,
    /// Set when me3 has already scanned the package. It then expects every file it saw to stay, so
    /// files that are no longer needed turn into plain copies of their source.
    pub keep_files: bool,
}

#[derive(Debug, Default)]
pub struct Summary {
    pub total: usize,
    pub patched: usize,
    pub unchanged: usize,
    pub failed: usize,
    /// Files whose contents were (re)written in this run.
    pub written: usize,
    /// Files that did not exist before this run.
    pub created: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Stamp {
    path: PathBuf,
    len: u64,
    modified: u128,
}

impl Stamp {
    fn of(path: &Path) -> Result<Self> {
        let meta = fs::metadata(path).with_context(|| format!("cannot read {}", path.display()))?;
        let modified = meta.modified()?.duration_since(UNIX_EPOCH);
        Ok(Self {
            path: path.to_owned(),
            len: meta.len(),
            modified: modified.map_or(0, |d| d.as_nanos()),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
enum Source {
    Game,
    Package(Stamp),
    /// The last attempt failed. Never equal to a real source, so the file is tried again.
    Failed,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Record {
    source: Source,
    rule: Option<ModelOverride>,
    output: Option<Stamp>,
    /// The output is an unmodified copy of the source (see `Options::keep_files`).
    copy: bool,
    models: Vec<ModelReport>,
}

/// What the last run did. Only files listed here are ever overwritten or deleted.
#[derive(Default, Serialize, Deserialize)]
struct Manifest {
    version: String,
    rules: Rules,
    archives: Vec<Stamp>,
    game_weapons: BTreeSet<WeaponFile>,
    files: BTreeMap<WeaponFile, Record>,
}

pub fn run(options: &Options, log: &Log) -> Result<Summary> {
    let profile = Profile::load(options.profile)?;
    log.info(format!("profile: {}", options.profile.display()));
    for package in &profile.packages {
        log.info(format!("other package: {}", package.display()));
    }
    for warning in &profile.warnings {
        log.warn(warning);
    }
    let parts = profile.output.join("parts");
    fs::create_dir_all(&parts).with_context(|| format!("cannot create {}", parts.display()))?;
    let manifest_path = profile.output.join(MANIFEST);
    let old = load_manifest(&manifest_path, log);
    let version = env!("CARGO_PKG_VERSION");
    let same_setup = !options.force && old.version == version && old.rules == *options.rules;

    // The game archives are slow to open, so do that only when something in them is needed.
    let archives = match options.game_dir {
        Some(dir) => archive::header_paths(dir)
            .iter()
            .map(|path| Stamp::of(path))
            .collect::<Result<Vec<_>>>()?,
        None => vec![],
    };
    let same_archives = old.archives == archives;
    let mut game = None;
    let mut game_weapons = old.game_weapons.clone();
    if let (Some(dir), false) = (options.game_dir, same_archives && !game_weapons.is_empty()) {
        log.info(format!("indexing game archives in {}", dir.display()));
        let opened = GameArchives::open(dir)?;
        game_weapons = opened.weapons().cloned().collect();
        ensure!(!game_weapons.is_empty(), "no weapon models in the archives");
        game = Some(opened);
    } else if options.game_dir.is_none() {
        log.warn("no game folder given: only weapon models from other packages are processed");
        game_weapons.clear();
    }

    let mut sources: BTreeMap<_, _> = game_weapons
        .iter()
        .map(|file| (file.clone(), Source::Game))
        .collect();
    for package in &profile.packages {
        for (file, path) in weapon_files(package)? {
            sources.insert(file, Source::Package(Stamp::of(&path)?));
        }
    }

    let mut records = BTreeMap::new();
    let mut work = vec![];
    for (file, source) in &sources {
        let record = old.files.get(file).filter(|record| {
            same_setup
                && record.source == *source
                && (*source != Source::Game || same_archives)
                && record.rule.as_ref() == options.models.get(file.number())
                && record.output.as_ref().is_none_or(is_current)
                && (options.keep_files || !record.copy)
        });
        match record {
            Some(record) => {
                records.insert(file.clone(), record.clone());
            }
            None => work.push((file, source)),
        }
    }
    let mut summary = Summary {
        total: sources.len(),
        ..Summary::default()
    };
    if game.is_none() && work.iter().any(|(_, source)| **source == Source::Game) {
        let dir = options.game_dir.context("game folder is required")?;
        game = Some(GameArchives::open(dir)?);
    }

    if !work.is_empty() {
        log.info(format!("processing {} weapon model files", work.len()));
    }
    let results: Vec<_> = work
        .into_par_iter()
        .map(|(file, source)| {
            let job = Job {
                file,
                source,
                output: parts.join(file.file_name()),
                owned: old.files.get(file).is_some_and(|r| r.output.is_some()),
            };
            (file, job.output.exists(), job.run(options, game.as_ref()))
        })
        .collect();

    for (file, existed, result) in results {
        match result {
            Ok(record) => {
                log_models(file, &record.models, log);
                if record.output.is_some() {
                    summary.written += 1;
                    summary.created += usize::from(!existed);
                }
                records.insert(file.clone(), record);
            }
            Err(error) => {
                summary.failed += 1;
                log.error(format!("{}: {error:#}", file.file_name()));
                // Not cached, so it is tried again next time. An older output is still ours.
                if let Some(stale) = old.files.get(file) {
                    let mut stale = stale.clone();
                    stale.output = stale.output.filter(|output| output.path.exists());
                    stale.source = Source::Failed;
                    if stale.output.is_some() {
                        records.insert(file.clone(), stale);
                    }
                }
            }
        }
    }

    // Weapons that no longer exist in any source.
    for (file, record) in &old.files {
        if let (false, Some(output)) = (sources.contains_key(file), &record.output) {
            if options.keep_files {
                records.insert(file.clone(), record.clone());
            } else {
                remove(&output.path)?;
                log.info(format!("{}: removed, source is gone", file.file_name()));
            }
        }
    }

    for record in records.values() {
        let patched = record.output.is_some() && !record.copy;
        summary.patched += usize::from(patched);
    }
    summary.unchanged = summary
        .total
        .saturating_sub(summary.patched + summary.failed);

    let manifest = Manifest {
        version: version.to_owned(),
        rules: options.rules.clone(),
        archives,
        game_weapons,
        files: records,
    };
    write_atomic(&manifest_path, &serde_json::to_vec_pretty(&manifest)?)?;
    log.info(format!(
        "{} weapon model files: {} patched, {} left alone, {} failed ({} written now)",
        summary.total, summary.patched, summary.unchanged, summary.failed, summary.written
    ));
    Ok(summary)
}

struct Job<'a> {
    file: &'a WeaponFile,
    source: &'a Source,
    output: PathBuf,
    /// The output was written by an earlier run.
    owned: bool,
}

impl Job<'_> {
    fn run(&self, options: &Options, game: Option<&GameArchives>) -> Result<Record> {
        let exists = self.output.exists();
        ensure!(
            !exists || self.owned,
            "{} was not created by this tool; move it to another package",
            self.output.display()
        );
        let rule = options.models.get(self.file.number());
        let wanted = !rule.is_some_and(|rule| rule.skip)
            && (options.rules.low_detail_models || !self.file.is_low_detail());
        let mut record = Record {
            source: self.source.clone(),
            rule: rule.cloned(),
            output: None,
            copy: false,
            models: vec![],
        };
        if !wanted && !exists {
            return Ok(record);
        }

        let result = self.read(game).map(|input| {
            let patched = match wanted {
                true => Some(patch_partsbnd(&input, options.rules, rule)),
                false => None,
            };
            (input, patched.transpose())
        });
        let (input, patched) = match result {
            Ok(result) => result,
            Err(error) => {
                // Nothing to replace an outdated file with; better none than a wrong one.
                if exists && !options.keep_files {
                    remove(&self.output)?;
                }
                return Err(error);
            }
        };
        let data = match &patched {
            Ok(Some(patched)) => patched.data.as_deref(),
            _ => None,
        };
        if let Some(data) = data {
            write_atomic(&self.output, data)?;
        } else if exists && options.keep_files {
            write_atomic(&self.output, &input)?;
            record.copy = true;
        } else if exists {
            remove(&self.output)?;
        }
        if data.is_some() || record.copy {
            record.output = Some(Stamp::of(&self.output)?);
        }
        record.models = patched?.map_or_else(Vec::new, |patched| patched.models);
        Ok(record)
    }

    fn read(&self, game: Option<&GameArchives>) -> Result<Vec<u8>> {
        match self.source {
            Source::Game => game
                .context("the game archives are not open")?
                .read(self.file)
                .context("cannot read from the game archives"),
            Source::Package(stamp) => fs::read(&stamp.path)
                .with_context(|| format!("cannot read {}", stamp.path.display())),
            Source::Failed => unreachable!("only used in the manifest"),
        }
    }
}

fn log_models(file: &WeaponFile, models: &[ModelReport], log: &Log) {
    for model in models {
        log.info(format!(
            "{}: {} {}",
            file.file_name(),
            model.model,
            model.status
        ));
    }
}

fn load_manifest(path: &Path, log: &Log) -> Manifest {
    let Ok(text) = fs::read(path) else {
        return Manifest::default();
    };
    serde_json::from_slice(&text).unwrap_or_else(|error| {
        log.warn(format!("ignoring damaged {}: {error}", path.display()));
        Manifest::default()
    })
}

/// Weapon models in a package. Names are matched without regard to case, like me3 does.
pub fn weapon_files(package: &Path) -> Result<Vec<(WeaponFile, PathBuf)>> {
    let mut files = vec![];
    for dir in read_dir(package)? {
        if !dir
            .file_name()
            .is_some_and(|n| n.eq_ignore_ascii_case("parts"))
            || !dir.is_dir()
        {
            continue;
        }
        files.extend(read_dir(&dir)?.into_iter().filter_map(|path| {
            let file = WeaponFile::parse(path.file_name()?.to_str()?)?;
            Some((file, path))
        }));
    }
    Ok(files)
}

fn read_dir(dir: &Path) -> Result<Vec<PathBuf>> {
    let list = || fs::read_dir(dir)?.map(|entry| Ok(entry?.path())).collect();
    let paths: std::io::Result<_> = list();
    paths.with_context(|| format!("cannot list {}", dir.display()))
}

fn is_current(stamp: &Stamp) -> bool {
    Stamp::of(&stamp.path).is_ok_and(|now| now == *stamp)
}

fn write_atomic(path: &Path, data: &[u8]) -> Result<()> {
    let mut temp = path.as_os_str().to_owned();
    temp.push(".tmp");
    let write = || fs::write(&temp, data).and_then(|_| fs::rename(&temp, path));
    write().map_err(|error| {
        let _ = fs::remove_file(&temp);
        anyhow::Error::new(error).context(format!("cannot write {}", path.display()))
    })
}

fn remove(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            Err(e).with_context(|| format!("cannot delete {}", path.display()))
        }
        _ => Ok(()),
    }
}

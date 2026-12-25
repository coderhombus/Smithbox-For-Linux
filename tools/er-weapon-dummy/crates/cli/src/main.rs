use std::{
    path::{Path, PathBuf},
    process::{Command, ExitCode},
};

use anyhow::{bail, ensure, Context, Result};
use clap::{Args, Parser, Subcommand};
use er_weapon_dummy_core::{
    archive::GameArchives,
    bnd4,
    config::{self, Config},
    dcx,
    flver::{is_flver, Flver},
    generate::{self, Options, Summary},
    log::Log,
    patch::{patch_partsbnd, ModelStatus, WeaponFile},
    profile,
};

/// Adds a missing dummy polygon (800) to Elden Ring weapon models for use with Mod Engine 3.
#[derive(Parser)]
#[command(version)]
struct Cli {
    /// Configuration file [default: er-weapon-dummy.toml next to this program, if present]
    #[arg(long, global = true)]
    config: Option<PathBuf>,
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Create or refresh the generated package of a me3 profile
    Generate(GenerateArgs),
    /// Run `generate`, then start the game with `me3 launch`
    Launch {
        #[command(flatten)]
        generate: GenerateArgs,
        /// me3 executable
        #[arg(long, default_value = "me3")]
        me3: PathBuf,
        /// Extra arguments for `me3 launch`
        #[arg(last = true)]
        extra: Vec<String>,
    },
    /// Show every dummy in weapon model files, and what would be added. Changes nothing
    Inspect { files: Vec<PathBuf> },
    /// List all weapon models of the game as CSV, with what would be added. Changes nothing
    Survey {
        /// Folder with eldenring.exe
        #[arg(long)]
        game: Option<PathBuf>,
    },
    /// Patch a single wp_a_XXXX.partsbnd.dcx
    Patch { input: PathBuf, output: PathBuf },
}

#[derive(Args)]
struct GenerateArgs {
    /// Mod Engine 3 profile (.me3)
    #[arg(long)]
    profile: Option<PathBuf>,
    /// Folder with eldenring.exe
    #[arg(long)]
    game: Option<PathBuf>,
    /// Rebuild everything
    #[arg(long)]
    force: bool,
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<ExitCode> {
    let config_path = cli.config.clone().or_else(default_config);
    let config = match &config_path {
        Some(path) => Config::load(path)?,
        None => Config::default(),
    };
    let folder = config_path.as_deref().and_then(Path::parent);
    let folder = folder.unwrap_or(Path::new(""));
    match cli.command {
        Cmd::Generate(args) => {
            let summary = refresh(&config, folder, &args)?.1;
            Ok(ExitCode::from(u8::from(summary.failed > 0)))
        }
        Cmd::Launch {
            generate,
            me3,
            extra,
        } => {
            let (profile, _) = refresh(&config, folder, &generate)?;
            let status = Command::new(&me3)
                .args(["launch", "--profile"])
                .arg(&profile)
                .args(extra)
                .status()
                .with_context(|| format!("cannot start {}", me3.display()))?;
            Ok(ExitCode::from(u8::from(!status.success())))
        }
        Cmd::Inspect { files } => {
            ensure!(!files.is_empty(), "no files given");
            for file in files {
                inspect(&file, &config).with_context(|| file.display().to_string())?;
            }
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Survey { game } => survey(&config, game.as_deref()),
        Cmd::Patch { input, output } => {
            ensure!(input != output, "input and output must differ");
            let rule = config.models.get(weapon_file(&input)?.number());
            let patched = patch_partsbnd(&std::fs::read(&input)?, &config.rules, rule)?;
            for model in &patched.models {
                println!("{}: {}", model.model, model.status);
            }
            match patched.data {
                Some(data) => std::fs::write(&output, data)?,
                None => println!("nothing to do, {} not written", output.display()),
            }
            Ok(ExitCode::SUCCESS)
        }
    }
}

fn default_config() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let path = exe.parent()?.join(config::FILE_NAME);
    path.is_file().then_some(path)
}

fn refresh(config: &Config, folder: &Path, args: &GenerateArgs) -> Result<(PathBuf, Summary)> {
    let profile = match &args.profile {
        Some(profile) => profile.clone(),
        None => profile::locate(config.profile.as_deref(), folder)?,
    };
    let game_dir = args.game.as_deref().or(config.game_dir.as_deref());
    let options = Options {
        profile: &profile,
        game_dir,
        rules: &config.rules,
        models: &config.models,
        force: args.force,
        keep_files: false,
    };
    let summary = generate::run(&options, &Log::console())?;
    Ok((profile, summary))
}

fn weapon_file(path: &Path) -> Result<WeaponFile> {
    path.file_name()
        .and_then(|name| WeaponFile::parse(name.to_str()?))
        .with_context(|| format!("{} is not named wp_a_XXXX.partsbnd.dcx", path.display()))
}

fn inspect(path: &Path, config: &Config) -> Result<()> {
    let file = weapon_file(path)?;
    let input = std::fs::read(path)?;
    let bnd = dcx::decompress(&input)?;
    println!("{}", path.display());
    for entry in bnd4::entries(&bnd)? {
        let raw = &bnd[entry.offset..entry.offset + entry.len];
        if !is_flver(raw) {
            continue;
        }
        let flver = Flver::parse(raw)?;
        println!("  [{}] {}", entry.id, entry.file_name());
        for dummy in &flver.dummies {
            let node = |index: i16| match usize::try_from(index) {
                Ok(index) => flver.nodes.get(index).map_or("?", |node| &node.name),
                Err(_) => "-",
            };
            println!(
                "    {:5}  pos {:8.4?}  fwd {:8.4?}  up {:8.4?}  parent {}  attach {}",
                dummy.id(),
                dummy.position(),
                dummy.forward(),
                dummy.upward(),
                node(dummy.parent_node()),
                node(dummy.attach_node()),
            );
        }
    }
    let rule = config.models.get(file.number());
    for model in patch_partsbnd(&input, &config.rules, rule)?.models {
        println!("  => {}: {}", model.model, model.status);
    }
    Ok(())
}

fn survey(config: &Config, game: Option<&Path>) -> Result<ExitCode> {
    let Some(game) = game.or(config.game_dir.as_deref()) else {
        bail!("no game folder: use --game or set `game_dir` in the config");
    };
    let archives = GameArchives::open(game)?;
    let mut files: Vec<_> = archives.weapons().collect();
    files.sort();
    let mut failed = false;
    println!("file,model,status,method,x,y,z,parent_node");
    for file in files {
        let rule = config.models.get(file.number());
        let patched = archives
            .read(file)
            .and_then(|input| patch_partsbnd(&input, &config.rules, rule));
        let name = file.file_name();
        match patched {
            Ok(patched) => {
                for model in patched.models {
                    let rest = match model.status {
                        ModelStatus::AlreadyPresent => "present,,,,,".to_owned(),
                        ModelStatus::NoAnchor => "no-anchor,,,,,".to_owned(),
                        ModelStatus::Added {
                            method,
                            position: [x, y, z],
                            parent_node,
                        } => format!("add,{method},{x:.4},{y:.4},{z:.4},{parent_node}"),
                    };
                    println!("{name},{},{rest}", model.model);
                }
            }
            Err(error) => {
                failed = true;
                println!("{name},,error,,,,,");
                eprintln!("{name}: {error:#}");
            }
        }
    }
    Ok(ExitCode::from(u8::from(failed)))
}

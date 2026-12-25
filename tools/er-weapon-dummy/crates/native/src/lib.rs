//! Mod Engine 3 native. It installs no hooks and touches no game memory.
//!
//! me3 calls [`er_weapon_dummy_init`] on the game's main thread before the game's own code starts
//! (`load_early` + `initializer`). At that point me3 has already listed the files in the generated
//! package but has not opened any, so their contents can still be brought up to date. Files created
//! now are only seen by me3 at the next start.
//!
//! The work must not move into `DllMain`: it uses threads, which would deadlock under the loader lock.
#![cfg(windows)]

use std::{
    ffi::{c_void, OsString},
    os::windows::ffi::{OsStrExt, OsStringExt},
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};
use er_weapon_dummy_core::{
    config::{self, Config},
    generate::{self, Options},
    log::Log,
    profile,
};

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleExW(flags: u32, address: *const u16, module: *mut *mut c_void) -> i32;
    fn GetModuleFileNameW(module: *mut c_void, name: *mut u16, size: u32) -> u32;
}
#[link(name = "user32")]
extern "system" {
    fn MessageBoxW(window: *mut c_void, text: *const u16, title: *const u16, kind: u32) -> i32;
}

/// me3's `initializer` signature (`mod-host/src/host.rs`, `load_native`).
#[no_mangle]
pub extern "C" fn er_weapon_dummy_init() -> bool {
    // Unwinding out of an `extern "C"` function would abort the game.
    std::panic::catch_unwind(|| {
        let Some(folder) = own_folder() else {
            return false;
        };
        let log = Log::file(&folder.join("er-weapon-dummy.log"));
        match refresh(&folder, &log) {
            Ok(()) => true,
            Err(error) => {
                log.error(format!("{error:#}"));
                message(&format!(
                    "Weapon models could not be updated; the game starts without the changes.\n\n{error:#}"
                ));
                false
            }
        }
    })
    .unwrap_or(false)
}

fn refresh(folder: &Path, log: &Log) -> Result<()> {
    log.info(concat!("er-weapon-dummy ", env!("CARGO_PKG_VERSION")));
    let config = Config::load(&folder.join(config::FILE_NAME))?;
    let profile = profile::locate(config.profile.as_deref(), folder)?;
    let game_dir = match config.game_dir {
        Some(dir) => dir,
        None => {
            let exe = std::env::current_exe()?;
            exe.parent().context("no game folder")?.to_owned()
        }
    };
    let options = Options {
        profile: &profile,
        game_dir: Some(&game_dir),
        rules: &config.rules,
        models: &config.models,
        force: false,
        keep_files: true,
    };
    let summary = generate::run(&options, log)?;
    if summary.failed > 0 {
        message(&format!(
            "{} weapon model files could not be processed. See er-weapon-dummy.log.",
            summary.failed
        ));
    }
    if summary.created > 0 {
        let text = format!(
            "{} new weapon model files were generated.\n\n\
             Mod Engine 3 will load them the next time the game is started.",
            summary.created
        );
        log.warn(&text);
        message(&text);
    }
    Ok(())
}

fn own_folder() -> Option<PathBuf> {
    const FROM_ADDRESS: u32 = 0x4;
    const UNCHANGED_REFCOUNT: u32 = 0x2;
    let mut module = std::ptr::null_mut();
    let mut name = vec![0u16; 0x8000];
    // SAFETY: the address belongs to this module, and `name` is as large as stated.
    let len = unsafe {
        let address = er_weapon_dummy_init as *const u16;
        let flags = FROM_ADDRESS | UNCHANGED_REFCOUNT;
        if GetModuleHandleExW(flags, address, &mut module) == 0 {
            return None;
        }
        GetModuleFileNameW(module, name.as_mut_ptr(), name.len() as u32)
    };
    let path = PathBuf::from(OsString::from_wide(name.get(..len as usize)?));
    Some(path.parent()?.to_owned())
}

fn message(text: &str) {
    const ICON_INFORMATION: u32 = 0x40;
    let wide = |text: &str| -> Vec<u16> { OsString::from(text).encode_wide().chain([0]).collect() };
    let (text, title) = (wide(text), wide("er-weapon-dummy"));
    // SAFETY: both strings are NUL-terminated and outlive the call.
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            text.as_ptr(),
            title.as_ptr(),
            ICON_INFORMATION,
        );
    }
}

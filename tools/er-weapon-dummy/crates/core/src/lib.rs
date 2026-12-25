//! Adds a missing dummy polygon (800 by default) to Elden Ring weapon models.
//!
//! The pipeline is `dcx` -> `bnd4` -> `flver`; `placement` decides where the new dummy goes and
//! `generate` drives the whole thing for a Mod Engine 3 profile.

pub mod archive;
pub mod bnd4;
mod bytes;
pub mod config;
pub mod dcx;
pub mod flver;
pub mod generate;
mod keys;
pub mod log;
pub mod patch;
pub mod placement;
pub mod profile;

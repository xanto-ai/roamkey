//! Updating RoamKey on this computer and the ones it controls (feature 015).
//!
//! Interfaces are numbered U01-U12 in
//! `specs/015-group-auto-update/contracts/interfaces.md`.
//!
//! - [`feed`]: the signed information about new versions (U05)
//! - [`fetch`]: getting it and the installers (U06, U07)
//! - [`store`]: what is remembered between starts
//! - [`install`]: replacing the program and going back if that fails (U08, U09)
//! - `local`: this computer getting a version ready and installing it
//! - `group_run`: the steps of several computers, one after the other (U10)
//! - `updater`: all of it together, for the service

pub mod feed;
pub mod fetch;
pub(crate) mod group_run;
pub mod install;
pub mod keys;
pub(crate) mod local;
pub mod store;
pub(crate) mod updater;
pub mod version;

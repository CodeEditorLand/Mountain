//! # Mountain::RPC::CocoonService::GenericNotification
//!
//! ## What this is
//!
//! Generic-notification atom modules for `send_mountain_notification`; it
//! declares `Commands`, `Dispatcher`, `LanguageProviders` and `SkyEmit` and
//! holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own
//!   dispatch.
//! Schema index: this file declares its children and holds no definition of its
//! own.
pub mod Commands;

pub mod Dispatcher;

pub mod LanguageProviders;

pub mod SkyEmit;

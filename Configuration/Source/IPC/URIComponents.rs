//! # Mountain::IPC::URIComponents: VS Code marshalling helpers
//!
//! ## What this is
//!
//! Centralised builders for VS Code `URIComponents` payloads: the renderer's
//! reviver (`_transformIncomingURIs` in `uriIpc.ts`) only calls `URI.revive()`
//! on nested objects tagged with `$mid === 1`, so untagged bags break
//! `uri.with`/`fsPath`. It declares `MID_URI`, `StampMidURI`, `FromFilePath`,
//! `FromURL` and `Normalize`.
//!
//! ## What it refuses
//!
//! - Untagged URI payloads: every builder stamps `$mid: 1`.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod FromFilePath;

pub mod FromURL;

pub mod MID_URI;

pub mod Normalize;

pub mod StampMidURI;

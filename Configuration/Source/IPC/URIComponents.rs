//! # LibraryMountain::IPC::URIComponents: VS Code URI payload builders
//!
//! ## Contract
//!
//! - `MUST` declare `FromFilePath`, `FromURL`, `MID_URI`, `Normalize` and
//!   `StampMidURI` for marshalling URI values to Wind.
//! - `MUST` tag every URI payload with `$mid: 1` so the renderer's reviver
//!   (`_transformIncomingURIs` in `uriIpc.ts`) calls `URI.revive()` on it
//!   (mechanism: each builder ends in `StampMidURI`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the builders.
//!
//! Schema index: this file declares its children and holds no definition of
//! its own.

pub mod FromFilePath;

pub mod FromURL;

pub mod MID_URI;

pub mod Normalize;

pub mod StampMidURI;

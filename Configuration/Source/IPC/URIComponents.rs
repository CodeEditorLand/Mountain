//! # URIComponents - VS Code marshalling helpers
//!
//! Centralised builders for VS Code `URIComponents` payloads. The
//! renderer's reviver (`_transformIncomingURIs` in `uriIpc.ts`) walks
//! every response object and only calls `URI.revive()` on nested
//! objects tagged with `$mid === MarshalledID.URI (= 1)`. An untagged
//! `URIComponents` reaches callers as a plain bag - `uri.with is not a
//! function`, `uri.fsPath` undefined - and the sidebar / icon loader /
//! `joinPath` chain silently breaks.
//!
//! Layout (one export per file, file name = identity):
//! - `MID_URI::VALUE` - the magic marshalling constant.
//! - `StampMidURI::Fn` - tag a `Value::Object` with `$mid: 1`.
//! - `FromFilePath::Fn` - `file://`-scheme builder from an absolute path.
//! - `FromURL::Fn` - generic-scheme builder from a URL string.
//! - `Normalize::Fn` - accept string / object / missing and return a tagged URI
//!   bag.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod FromFilePath;

pub mod FromURL;

pub mod MID_URI;

pub mod Normalize;

pub mod StampMidURI;

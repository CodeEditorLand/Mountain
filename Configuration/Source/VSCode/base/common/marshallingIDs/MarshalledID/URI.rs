//! # LibraryMountain::VSCode::base::common::marshallingIDs::MarshalledID::URI:: `MarshalledID.URI` value
//! `MarshalledID.URI` value
//!
//! ## Contract
//!
//! - `Value::Const: u64 = 1`: the `MarshalledID.URI` constant from VS Code's
//!   `src/vs/base/common/marshallingIDs.ts`, written as `$mid` by `toJSON`.
//! - `MUST` stay `1` while the renderer's reviver (`_transformIncomingURIs` in
//!   `uriIpc.ts`) keys off this exact value (mechanism: wire contract).
//! - `Surface::Const`: `VSCode/base/common/marshallingIDs/MarshalledID/URI`.
//!
//! ## Limits
//!
//! - Does not track VS Code's enum; a renumbering upstream requires editing
//!   this constant.

/// Surface id constant.
#[path = "URI/Surface.rs"]
pub mod Surface;

/// The `$mid` tag value constant.
#[path = "URI/Value.rs"]
pub mod Value;

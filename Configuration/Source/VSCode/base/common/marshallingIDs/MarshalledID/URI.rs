//! # LibraryMountain::VSCode::base::common::marshallingIDs::MarshalledID::URI:
//! `MarshalledID.URI` value
//!
//! ## Contract
//!
//! - `Value: u64 = 1`: the `MarshalledID.URI` constant from VS Code's
//!   `src/vs/base/common/marshallingIDs.ts`, written as `$mid` by `toJSON`.
//! - `MUST` stay `1` while the renderer's reviver (`_transformIncomingURIs` in
//!   `uriIpc.ts`) keys off this exact value (mechanism: wire contract).
//! - `SURFACE`: `VSCode/base/common/marshallingIDs/MarshalledID/URI`.
//!
//! ## Limits
//!
//! - Does not track VS Code's enum; a renumbering upstream requires editing
//!   this constant.

/// Surface id of this module in the `VSCode/<module-path>/<Symbol>/<member>`
/// grammar.
pub const SURFACE:&str = "VSCode/base/common/marshallingIDs/MarshalledID/URI";

/// The `$mid` tag value the renderer revives as a URI.
pub const Value:u64 = 1;

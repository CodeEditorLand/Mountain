//! # LibraryMountain::IPC::URIComponents::MID_URI: `MarshalledID.URI` value
//!
//! ## Contract
//!
//! - `Value: u64 = 1`: the `MarshalledID.URI` constant from VS Code's
//!   `src/vs/base/common/marshallingIDs.ts`, written as `$mid` by
//!   `StampMidURI`.
//! - `MUST` stay `1` while the renderer's reviver (`_transformIncomingURIs` in
//!   `uriIpc.ts`) keys off this exact value (mechanism: wire contract).
//!
//! ## Limits
//!
//! - Does not track VS Code's enum; a renumbering upstream requires editing
//!   this constant.

/// The `$mid` tag value the renderer revives as a URI.
pub const Value:u64 = 1;

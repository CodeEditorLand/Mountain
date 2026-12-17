//! # Mountain::IPC::URIComponents::MID_URI: URI marshalling constant
//!
//! ## What this is
//!
//! `MarshalledID.URI` constant from VS Code's
//! `src/vs/base/common/marshallingIDs.ts`; the renderer's URI reviver
//! (`_transformIncomingURIs` in `uriIpc.ts`) keys off this exact value to
//! decide whether to call `URI.revive()`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: must move in lockstep if VS Code renumbers the enum
//!   (wire contract).

pub const VALUE:u64 = 1;

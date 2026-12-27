//! # LibraryMountain::Tables::TauriSecurity: generated Tauri capability facts compiled into the binary
//!
//! ## Contract
//!
//! - `CAPABILITY_IDENTIFIER`, `PERMISSIONS`, `ALLOWED_COMMANDS` and `CSP`:
//!   typed constants `include!`d from
//!   `Configuration/Generated/Tauri/Security.rs`.
//! - `MUST NOT` edit the included file by hand: `node
//!   Script/GenerateTauriSurface.mjs` regenerates it from `TauriSecurity.json`,
//!   `generate_handler!` registrations and `app.security.csp`; `node
//!   Script/VerifyTauriSurface.mjs` checks freshness.
//!
//! ## Limits
//!
//! - The table is derived from the tracked `tauri.conf.json` CSP; a build-time
//!   `--config` override that changes CSP is not reflected in this const.
//! - Nothing here dispatches: it is the compile-time view of the generated ACL
//!   and CSP facts for Mountain consumers.

include!("../../../Generated/Tauri/Security.rs");

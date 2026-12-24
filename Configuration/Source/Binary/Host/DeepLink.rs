//! # LibraryMountain::Binary::Host::DeepLink: argv file and URI deep-link handling
//!
//! ## Contract
//!
//! - Declares the deep-link children: `Parse` (argv split into CLI args and
//!   file/URI targets), `Route` (emit targets to Sky) and `Register` (opt-in
//!   runtime OS protocol registration).
//! - `MUST` recognise `land://`, `fiddee://`, `vscode://` and every other
//!   `scheme://` token, plus existing or path-shaped positional arguments, in
//!   `std::env::args()` / forwarded argv.
//! - `MUST NOT` re-export child items: callers use full paths.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own their surfaces.

/// Split argv into CLI arguments and file/URI targets; absolutise forwarded
/// arguments.
pub mod Parse;

/// Route parsed targets to the Sky workbench through existing `sky://` events.
pub mod Route;

/// Opt-in runtime OS protocol registration (`RegisterProtocol`).
pub mod Register;

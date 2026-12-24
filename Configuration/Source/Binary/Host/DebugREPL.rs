//! # LibraryMountain::Binary::Host::DebugREPL: in-process debug REPL
//!
//! ## Contract
//!
//! - `Watch::Fn(<Line>)`: appends one watcher line to the bounded in-memory
//!   ring (capacity `Capacity::Const` = 256, oldest dropped).
//! - `Install::Fn()`: when `DebugREPL` is `1`, `on`, `true` or `yes`, binds
//!   `127.0.0.1:<DebugREPLPort|5051>`, primes the boot clock, records a
//!   listening line and serves clients line-by-line.
//! - `MUST` answer only the declared forms `ping`, `state`, `where`, `log [n]`,
//!   `watch`, `source [model|app|both]` and `live <form>`; unknown forms return
//!   `refused: unknown form` (mechanism: `match`).
//! - Refuses a non-local bind (mechanism: `127.0.0.1` literal) and process
//!   mutation from forms (mechanism: read-only `match` arms).
//!
//! ## Limits
//!
//! - Compiled only with the `DebugREPL` Cargo feature and started only when the
//!   environment flag is on; no product build carries it.
//! - No authentication, persistence or concurrency limit beyond one thread per
//!   client; watcher lines are lost on process exit.
//! - `source` only echoes the selected source name; it does not inspect source
//!   files.
//!
//! Because: the WebKit debug server evaluates page JavaScript but cannot report
//! Mountain's own lifecycle state.
//!
//! ## Categories
//!
//! - `Config` groups the flag, port and boot clock: `Booted`, `Enabled` and
//!   `Port`.
//! - `Runtime` groups the watcher ring and REPL server: `Watch`, `Buffer`,
//!   `Capacity`, `Answer`, `Serve` and `Install`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`DebugREPL::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod Config;

pub mod Runtime;

pub use Config::*;

pub use Runtime::*;

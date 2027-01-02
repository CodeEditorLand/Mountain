//! # CLI: the parser tree and the dispatch
//!
//! ## Contract
//!
//! - Declares the parser (`Root`, `Verb`, `Run`, `Version`), the typed
//!   disabled-capability rows (`Capability`), the shared profile-root flags
//!   (`ProfileDirs`), and the process-level `LaunchOverrides` slot the boot path
//!   fills from parsed flags.
//! - `MUST` write out every command and long flag explicitly; the parser is the
//!   single definition of the command surface.
//! - `MUST NOT` re-export a child: a caller names the leaf (`CLI::Run::Fn`)
//!   (mechanism: `pub mod` declarations only).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Root` owns the clap parser,
//!   `Verb` owns the verb enum and `Run` owns the dispatcher.
//!
//! Schema index: `CLI` declares the parser tree and its dispatch.

pub mod Root;

pub mod Run;

pub mod LaunchOverrides;

pub mod Verb;

pub mod Version;

pub mod GotoTarget;

pub mod InspectBinding;

pub mod CommandInvocation;

pub mod FlagValue;

pub mod Capability;

pub mod ProfileDirs;

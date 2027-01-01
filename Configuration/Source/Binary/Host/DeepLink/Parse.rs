//! # LibraryMountain::Binary::Host::DeepLink::Parse: argv split and target parsing
//!
//! ## Contract
//!
//! - `Target::Enum`: either `Path(PathBuf)` (a file, directory or workspace
//!   file) or `URI(String)` (any `scheme://...` token, including `file://`).
//! - `Split::Fn(<Argv>) -> Outcome::ParseOutcomeRowType`: walks the full argv (`Argv[0]` is
//!   the program name). It keeps the program name, the `Open` verb, every flag
//!   and every flag's value tokens (per `CLI::FlagValue::Kind`: `--Folder`,
//!   `--user-data-dir`, `--Goto`, `--Diff`, `--Merge`, `--Command`,
//!   `--ExtensionTestsPath`, ...) in `CLIArgs` for clap, and extracts positional
//!   URI/path-shaped tokens into `Targets`. Tokens that
//!   are neither flags nor path-shaped stay in `CLIArgs` so clap still reports
//!   an unknown verb.
//! - `Forwarded::Fn(<Args>) -> Vec<Target::Enum>`: parses argv forwarded by a
//!   second instance (`Args` excludes the program name). Flags and `Open` are
//!   dropped; values of `--Folder` / `-F` / `--Workspace` are extracted as
//!   targets too, so `Mountain Open --Folder <dir>` forwarded to a running
//!   primary opens that folder; `--Goto`, `--Diff`, `--Merge` and `--Command`
//!   become their typed targets and every other flag's value tokens are
//!   consumed instead of being misread as paths.
//! - `Absolutize::Fn(<Args>) -> Vec<String>`: converts relative path arguments
//!   to absolute paths against the current working directory before forwarding,
//!   leaving URIs and flags untouched.
//! - `MUST` treat `file://` tokens as `URI` (the router decodes them); Windows
//!   drive paths (`C:\...`) are not URIs because the scheme check requires
//!   `://`.
//!
//! ## Limits
//!
//! - Relative paths are resolved against the process's current working
//!   directory at parse time (for `Split`) or at forward time (for
//!   `Absolutize`).
//! - Non-Unicode `OsString` arguments become lossy strings when forwarded.
//! - A bare word with no extension, separator or existing path (`foo`) is not a
//!   target; it stays with clap as an unknown argument.
//! - Does not validate that a path exists; the router reports emit failures.
//!
//! ## Categories
//!
//! - `Targets` groups target extraction and argv splitting: `Target`,
//!   `Outcome`, `Split`, `Forwarded` and `Classify`.
//! - `Paths` groups path predicates and absolutisation: `Absolutize`,
//!   `AbsolutizeValue`, `IsURI` and `LooksLikePath`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Parse::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod Targets;

pub mod Paths;

pub use Targets::*;

pub use Paths::*;

//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc: remaining localPty atoms
//!
//! ## Contract
//!
//! - `Get_Cwd(<RunTime>, <Arguments>) -> Result<Value, String>`: returns the
//!   process's live working directory via `lsof`, falling back to the recorded
//!   one, or `null` for an unknown id.
//! - `Get_Initial_Cwd(<RunTime>, <Arguments>) -> Result<Value, String>`:
//!   returns the terminal state's recorded working directory, or `null` for an
//!   unknown id.
//! - `Clear_Buffer(<Arguments>) -> Result<Value, String>`: drops the replay
//!   buffer for a positive id and returns `null`.
//! - `Send_Signal(<RunTime>, <Arguments>) -> Result<Value, String>`: sends
//!   `kill -s <Signal>` to the terminal's pid on Unix, or does nothing when the
//!   id or signal is missing.
//! - `Shutdown_All(<RunTime>) -> Result<Value, String>`: disposes every active
//!   terminal and returns `null`.
//! - `Acknowledge() -> Result<Value, String>`: returns `null` for detached-pty
//!   and WSL-only methods Mountain does not implement.
//! - `MUST NOT` guess a process for an unknown terminal id.
//! - Refuses an empty or missing signal by sending nothing (mechanism:
//!   `match`/early return).
//!
//! ## Limits
//!
//! - `Get_Initial_Cwd` reads `CurrentWorkingDirectory`, which `setCwd` can
//!   update; it is not guaranteed to remain the creation directory.
//! - `Get_Cwd` and `Send_Signal` are no-ops off Unix for the `lsof`/`kill`
//!   steps.
//! - `Shutdown_All` ignores per-terminal dispose errors.
//! - Never returns `Err`.

pub mod Id_From_Args;

pub mod Cwd_Of;

pub mod Get_Cwd;

pub mod Get_Initial_Cwd;

pub mod Clear_Buffer;

pub mod Send_Signal;

pub mod Shutdown_All;

pub mod Acknowledge;

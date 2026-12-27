//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Git::Shared::RunGit: run one git subprocess
//!
//! ## Contract
//!
//! - `Fn::Fn(OperationID: &str, Args: &[String], CWD: Option<&str>) ->
//!   Result<(i32, String, String), String>`: spawns `git` with `<Args>` in
//!   `<CWD>` (or the current directory), registers the PID, binds the current
//!   cancellation target to `State::Target::Enum::Git`, awaits output under the
//!   30 s `GitExecTimeout::Const`, clears the PID, and returns `(exit_code,
//!   stdout, stderr)`; the exit code is `-1` when the child is signalled.
//! - `MUST` kill the child on drop and clear its registry entry on completion,
//!   wait error or timeout.
//! - Refuses spawn and wait failures as error strings; on timeout takes the PID
//!   and returns `"git exec timed out after 30s: git <args>"` (mechanism:
//!   `Result`/`match`).
//!
//! ## Limits
//!
//! - `stdout` and `stderr` are decoded lossily (invalid UTF-8 is replaced) and
//!   buffered in memory with no size cap.
//! - The 30 s timeout is wall-clock for the whole invocation; `Args` is joined
//!   with spaces only for logs.
//! - On timeout the process is killed when the wait future is dropped; the
//!   handler does not wait for the kill to complete.
//! - With the opt-in `ReactorGitProcess` Cargo feature `Fn::Fn` delegates to
//!   `Git::Process::Execute`: the process actor owns the PID registry,
//!   generations, bounded concurrency/queue, cancellation and timeout, while
//!   the return shape and error strings stay the same. Without the feature the
//!   legacy direct-spawn branch below is unchanged.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod GitExecTimeout;

pub mod Fn;

//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Download: `download:download` wire handler
//!
//! ## Contract
//!
//! - `route(command, Arguments) -> Option<Result<Value, String>>`: handles
//!   `download:download(from, to)`, fetches `from` over HTTP(S) and writes the
//!   bytes to the path named by `to`, creating parent directories.
//! - `MUST` answer `null` on success.
//! - Refuses a missing source or destination, a non-http(s) source, a failed
//!   fetch and a failed write with an error string naming the step (mechanism:
//!   `Result`); refuses any other command with `None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not verify a checksum or write the destination atomically.
//! - Does not validate the destination URI beyond treating `file:` as a path.

pub mod Target_Path;

pub mod route;

//! # LibraryMountain::Relay: the generic `Passthrough` relay tile (Cocoon / ExtHost)
//!
//! ## Contract
//!
//! - `Target::Const`: `"cocoon-main"`, the Vine notification target that owns
//!   the extension host.
//! - `Evidence::Const`: the borrowed Mountain source rows (file, symbol, line).
//! - `Handle::Fn(Surface, Args) -> Option<Result<String, String>>`: when the
//!   generated row for `Surface` has `Provider == "Passthrough"`, returns
//!   `Some(Ok(relay instruction))`:
//!   `{"provider":"Cocoon","via":"Vine","target":"cocoon-main","surface":
//!   Surface,"args":<parsed Args>}`; `None` when no generated row matches or
//!   the row is not `Passthrough` (manual tiles, the RPC family, `Native`,
//!   `Relay` and `Discard` rows keep their own owner).
//! - `Relay::Fn(Surface, Args)`: the pure relay instruction.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//! - `MUST` read the provider from `Surface::Projection::Surfaces::Rows()`,
//!   never a hand list.
//!
//! ## Limits
//!
//! - Pure instruction only: it does not send the Vine notification; the caller
//!   owns the runtime and the IPC transport.
//! - `Handle::Fn` is compiled only with `Surface_Generated` (generated surface
//!   table); `Target::Const`, `Evidence::Const` and `Relay::Fn` are
//!   unconditional.
//!
//! ## Hierarchy
//!
//! - `Target`: the Vine notification target.
//! - `Evidence`: the borrowed evidence rows.
//! - `Relay`: the pure relay instruction.
//! - `Handle`: the passthrough lookup.

pub mod Evidence;

pub mod Handle;

pub mod Relay;

pub mod Target;

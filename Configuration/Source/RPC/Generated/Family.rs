//! # LibraryMountain::RPC::Generated::Family: the generic `ExtHostRPC/<Shape>/$method` tile
//!
//! ## Contract
//!
//! - `PREFIX::Const`: `"ExtHostRPC/"`, the surface family prefix.
//! - `Split::Fn(Surface) -> Option<(&str, &str)>`: splits
//!   `ExtHostRPC/<Shape>/$<method>` into `(<Shape>, "$<method>")`; `None` for
//!   any other surface shape.
//! - `Resolve::Fn(Shape, Method) -> String`: classifies the pair through
//!   `RPC::Dispatch::Resolve_Method::Fn` and renders the outcome as JSON
//!   (`surface` = `ExtHostRPC/<Shape>/<Method>`, `handlerSurface` = shape
//!   handler surface, `tile`, `match`, `provider`, `state`, `dispatch`,
//!   `dispatchSurface`, or `Gap`/`Discard` with their reason).
//! - `Resolve_Surface::Fn(Surface) -> String`: classifies a shape-level
//!   `ExtHostRPC/<Shape>` surface through `RPC::Dispatch::Resolve::Fn` and
//!   renders the same JSON shape (`method` empty).
//! - `Handle::Fn(Surface, Args) -> Result<String, String>`: validates `Args` as
//!   JSON, returns `Resolve::Fn(Shape, Method)` for a method surface,
//!   `Resolve_Surface::Fn(Surface)` for a shape surface, and refuses any other
//!   surface with `Not_RPC_Surface:`; non-JSON `Args` refuses with
//!   `Invalid_Args:`.
//! - `MUST` delegate classification to `RPC::Dispatch::Resolve_Method::Fn`; the
//!   generated tables stay the single owner of the outcome.
//!
//! ## Limits
//!
//! - Pure classification only: executes no handler and builds no payload.
//! - Only compiled with `Surface_Generated` (generated tables and
//!   `RPC::Dispatch`).

/// Surface family prefix.
pub mod PREFIX;

/// Borrowed Mountain source rows for this tile family.
pub mod EVIDENCE;

/// Splits `ExtHostRPC/<Shape>/$<method>` into `(<Shape>, "$<method>")`.
pub mod Split;

/// Classifies `(Shape, Method)` and renders the outcome as JSON.
pub mod Resolve;

/// Classifies a shape-level `ExtHostRPC/<Shape>` surface and renders JSON.
pub mod Resolve_Surface;

/// Handles any `ExtHostRPC/<Shape>` or `ExtHostRPC/<Shape>/$<method>` surface.
pub mod Handle;

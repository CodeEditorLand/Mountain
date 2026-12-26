//! # LibraryMountain::IPC::ReactorConformance: behavioural conformance suites and earned certificates
//!
//! ## Contract
//!
//! - `Filesystem::Fn()` procedurally iterates
//!   `ReactorCommands::Descriptor::All::Fn()` and, for every descriptor wire
//!   with a registered differential oracle, runs each case through both the
//!   existing native handler (`FileReadNative`, `FileStatNative`,
//!   `FileReaddirNative`, `FileExistsNative`, `FileRealpath`,
//!   `FileWriteNative`) and the ReactorCommands fast path
//!   (`ReactorCommands::Dispatch::Try::Fn`). A check passes only when the two
//!   outcomes agree exactly, or for writes when metadata shape/type/size and
//!   the written bytes agree. A descriptor wire without a registered oracle
//!   produces a `Gap` check, never a silent pass.
//! - The filesystem suite is behavioural (`OracleKind::Behavioural`) and covers
//!   family `"FileSystem"` with one surface per descriptor wire.
//! - `Routing::Fn()` is a structural suite (`OracleKind::Structural`) over
//!   family `"Routing"`: strict `Policy::Parity()` resolves every descriptor
//!   wire to `Native`/`reactor-commands:native`/`Exact`; removing a
//!   descriptor's capability yields a structured strict gap and a
//!   `Legacy`/`legacy:ipc`/`Unverified` fallback under `Policy::Compatible()`;
//!   every `ReactorParity::Cases::Fn()` surface resolves deterministically and
//!   never selects `DiscardAck` or `Unavailable` under `Compatible`; and every
//!   surface in `Catalog::summary().gaps` resolves to a structured gap.
//! - Structural checks prove routing and coverage invariants, not behavioural
//!   equivalence: they can block `Exact` for a surface but never grant it.
//!   `Report::fidelity_for` therefore returns `Exact` only for surfaces that
//!   also pass at least one behavioural suite (the six descriptor wires when
//!   `ReactorCommands` is compiled), and `Unverified` for generated surfaces
//!   covered only by the routing suite.
//! - `Report::Fn()` builds a fresh report from the filesystem and routing
//!   suites; `Report::Current()` caches that report once per process;
//!   `Report::Certificates::Fn()` and `Report::ExactSurfaces::Fn()` expose the
//!   aggregated certificates and the surfaces that earned `Exact`.
//! - Every filesystem case uses a fresh unique temporary directory created
//!   outside the current working directory and removed when the suite's
//!   `TempDir` guard drops. The shared multi-thread Tokio runtime is
//!   process-wide so the lazy `ReactorCommands` proactor stays alive across
//!   suites.
//!
//! ## Limits
//!
//! - The filesystem oracle compares the fast path against the current native
//!   handlers; it does not encode an independent specification, so a shared bug
//!   in both implementations would pass. Only the six descriptor-backed file
//!   wires are covered; overloaded `file:read`/`file:write` and runtime-context
//!   wires stay outside this slice.
//! - `file:writeFile` uses two separate files for the native and fast paths
//!   because both create and write the target; `ctime`/`mtime` are checked for
//!   presence and numeric type, while key shape, `type`, `size` and written
//!   bytes are compared exactly.
//! - Without feature `ReactorCommands` the filesystem suite reports a single
//!   `Unsupported` check for family `"FileSystem"` (no descriptor wires are
//!   compiled). Without feature `ReactorParity` the routing suite reports a
//!   single `Unsupported` structural check for family `"Routing"`. Neither case
//!   can certify `Exact`.
//! - Routing checks assert declared routing and coverage invariants; they are
//!   not evidence that any generated RPC or effect-claim surface behaves like
//!   its VS Code counterpart.
//! - Certificates are in-process values, not persisted attestations, and
//!   `Report::Current()` is a per-process snapshot of the first run.

pub mod Filesystem;

pub mod Report;

pub mod Routing;

pub mod Runtime;

#[cfg(test)]
mod Test;

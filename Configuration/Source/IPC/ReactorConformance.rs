//! # LibraryMountain::IPC::ReactorConformance: behavioural conformance suites and earned certificates
//!
//! ## Contract
//!
//! - `Filesystem::Fn()` procedurally iterates
//!   `CommandDescriptor::All::File::Fn()` and, for every descriptor wire with a
//!   registered oracle, runs each case through the ReactorCommands fast path
//!   (`CommandRuntime::Dispatch::Try::Fn::<Slice::File>`). For the six
//!   context-free wires (`file:exists`, `file:readFile`, `file:readdir`,
//!   `file:realpath`, `file:stat`, `file:writeFile`) the oracle is the existing
//!   native handler (`FileReadNative`, `FileStatNative`, `FileReaddirNative`,
//!   `FileExistsNative`, `FileRealpath`, `FileWriteNative`); a check passes
//!   only when the two outcomes agree exactly, or for writes when metadata
//!   shape/type/size and the written bytes agree. For the six detached write
//!   wires (`file:cloneFile`, `file:copy`, `file:delete`, `file:mkdir`,
//!   `file:move`, `file:rename`) the native handlers need an
//!   `ApplicationRunTime`, so the oracle is the documented native contract
//!   encoded in each case: `Some(Ok(null))` plus resulting filesystem state,
//!   exact argument-validation errors and OS-failure prefixes. A descriptor
//!   wire without a registered oracle produces a `Gap` check, never a silent
//!   pass.
//! - The filesystem suite is behavioural (`OracleKind::Behavioural`) and covers
//!   family `"FileSystem"` with one endpoint per descriptor wire.
//! - `State::Suites()` builds one behavioural suite per migrated state-reactor
//!   family (configuration, workspace, documents, working copy, output
//!   channels, diagnostics, markers, keybindings, navigation history, UI state,
//!   tasks, debug, terminals, decorations, extension registry, extension lock,
//!   lifecycle phase, test-provider state, tree views, webviews, scanned
//!   extensions and provider registration). Each suite exercises the real
//!   public reactor handle in process and records `Passed` only when the
//!   documented observable semantics hold; a panic inside a check becomes
//!   `Failed` with the panic message. A family whose reactor feature is not
//!   compiled emits one `Unsupported` check. State endpoints are named
//!   `"<Family>::<Operation>"`.
//! - `Providers::Fn()` builds one behavioural suite named
//!   `"Providers::CatalogAndProactor"` for family `"Providers"` when
//!   `ReactorProviders` is compiled. It checks the fact-derived provider
//!   catalog (38 kinds, 73 registration wires, 36 non-`ProviderType` protocols,
//!   49/49 mapped registration APIs and 7 structural gaps when
//!   `Surface_Generated` and `ReactorSchema` are compiled), the kind/protocol
//!   API mappings and routing plan coverage, and exercises fresh kind/protocol
//!   proactor runtimes with fake invokers on the shared conformance runtime:
//!   admission, structured gaps, overload, timeout, cancellation, retry and
//!   degradation, fallback policy, metrics, ledger and completion routing. The
//!   process-wide `Runtime::Shared()` is checked with monotonic counters.
//! - `RPC::Fn()` builds one behavioural suite named `"RPC::InboundSafety"` for
//!   family `"RPC"` when `ReactorRPC` is compiled. It checks pure inbound
//!   classification precedence, `Request::Finish`/`FinishResult`/`Failure`,
//!   notification outcome accounting and `Notification::StateChanging`, local
//!   `Observe::Registry` ledger and gap-ring semantics, and the shared
//!   process-wide registry with unique method names and monotonic bounds.
//!   Without their features, `Providers` and `RPC` each emit one `Unsupported`
//!   check.
//! - `DomainCommands::Fn()` builds one behavioural suite named
//!   `"DomainCommands::DescriptorsAndProactor"` for family `"DomainCommands"`
//!   when `ReactorDomainCommands` is compiled. Every check derives from the
//!   live `CommandDescriptor::All::File::Fn()` table: descriptor metadata,
//!   feature gate, `Fallback::Legacy`, contract, strict wire order and
//!   channel/lane consistency; `Plan::Available`/`Requirements`/`Current`
//!   coverage and cache stability; valid and malformed decode shapes;
//!   detached-row dispatch, acknowledgement and context parity; runtime-row
//!   detached fall-through and context gate; `Legacy` fall-through, structured
//!   `Unavailable`/`Degraded` errors and unknown-wire fall-through; and
//!   `Proactor` completion ordering, concurrent reply isolation and detached
//!   completion parity. Without `ReactorDomainCommands` it emits one
//!   `Unsupported` check.
//! - `Routing::Fn()` is a structural suite (`OracleKind::Structural`) over
//!   family `"Routing"`: strict `Policy::Parity()` resolves every descriptor
//!   wire to `Native`/`reactor-commands:native`/`Exact`; removing a
//!   descriptor's capability yields a structured strict gap and a
//!   `Legacy`/`legacy:ipc`/`Unverified` fallback under `Policy::Compatible()`;
//!   every `ReactorParity::Cases::Fn()` endpoint resolves deterministically and
//!   never selects `DiscardAck` or `Unavailable` under `Compatible`; and every
//!   endpoint in `Catalog::summary().gaps` resolves to a structured gap.
//! - Structural checks prove routing and coverage invariants, not behavioural
//!   equivalence: they can block `Exact` for an endpoint but never grant it.
//!   `Report::fidelity_for` therefore returns `Exact` only for endpoints that
//!   also pass at least one behavioural suite: every oracle-backed descriptor
//!   wire and every state-reactor endpoint whose suite passed, and `Unverified`
//!   for generated endpoints covered only by the routing suite or for state
//!   families whose feature is not compiled.
//! - `Report::Fn()` builds a fresh report from the filesystem, routing, state,
//!   providers and rpc suites; `Report::Current()` caches that report once per
//!   process; `Report::Certificates::Fn()` and `Report::ExactEndpoints::Fn()`
//!   expose the aggregated certificates and the endpoints that earned `Exact`.
//! - `Report::Export::Rows()` builds deterministic, sorted typed
//!   `Store::Derived::Kind::ReactorConformanceCertificate` rows of
//!   `Report::Current().certificates()`, the report-level summary row and the
//!   exact endpoints. `Write(Path)` publishes those rows to a chosen redb store
//!   path; `Write_Requested()` publishes them to the build-local
//!   `Target/Knowledge.redb` only when `LAND_CONFORMANCE_WRITE=1`. The export
//!   test publishes to a temporary store, asserts determinism, ordering and
//!   that only actual certificates are present, and compares the stored rows
//!   with the current report in the full `ReactorBackend` configuration.
//! - Every filesystem case uses a fresh unique temporary directory created
//!   outside the current working directory and removed when the suite's
//!   `TempDir` guard drops. The shared multi-thread Tokio runtime is
//!   process-wide so the lazy `ReactorCommands` proactor stays alive across
//!   suites.
//!
//! ## Limits
//!
//! - The six context-free filesystem cases compare the fast path against the
//!   current native handlers; they do not encode an independent specification,
//!   so a shared bug in both implementations would pass. The six detached
//!   write-wire cases encode the documented native contract because the native
//!   handlers require an `ApplicationRunTime` that cannot be constructed in
//!   this suite; runtime notifications and will-participants are out of scope.
//! - `file:writeFile` uses two separate files for the native and fast paths
//!   because both create and write the target; `ctime`/`mtime` are checked for
//!   presence and numeric type, while key shape, `type`, `size` and written
//!   bytes are compared exactly.
//! - State suites encode expected semantics because, under a reactor feature,
//!   the default non-reactor implementation is compiled out. Each check uses a
//!   fresh handle and unique keys/extension ids; no process-global state is
//!   shared between checks or suites.
//! - Without feature `ReactorCommands` the filesystem suite reports a single
//!   `Unsupported` check for family `"FileSystem"` (no descriptor wires are
//!   compiled). Without feature `ReactorParity` the routing suite reports a
//!   single `Unsupported` structural check for family `"Routing"`. Each state
//!   family without its reactor feature reports one `Unsupported` check.
//!   Unsupported checks can never certify `Exact`.
//! - Routing checks assert declared routing and coverage invariants; they are
//!   not evidence that any generated RPC or effect-claim surface behaves like
//!   its VS Code counterpart.
//! - `Providers` checks are behavioural checks of this crate's provider catalog
//!   and proactor with fake invokers only; they do not claim VS Code provider
//!   semantics beyond the asserted catalog mappings and proactor contracts and
//!   never open a sidecar or extension-host connection.
//! - `RPC` checks are pure classification/observation checks without a live
//!   Cocoon sidecar or gRPC connection; process-wide ledger/gap-ring totals are
//!   asserted only with monotonic bounds and per-call unique method names
//!   isolate per-method statistics from concurrent report runs.
//! - `DomainCommands` checks never construct an execution context carrying a
//!   runtime or Tauri handle and never call runtime-dependent handlers; only
//!   runtime-free (`Detached`) rows are dispatched for real. Row counts and
//!   wire lists are derived from `CommandDescriptor::All::File::Fn()` and are
//!   never pinned.
//! - `Report::Current()` is a per-process snapshot of the first run. The
//!   exported manifest persists that snapshot's evidence for the compiled
//!   feature set; it is not an independent oracle and does not upgrade any
//!   certificate. A manifest refreshed in one feature configuration does not
//!   match a report compiled with different features.

pub mod DomainCommands;

pub mod Filesystem;

pub mod Providers;

pub mod Report;

pub mod Routing;

pub mod RPC;

pub mod Runtime;

pub mod State;

pub mod VSCode;

#[cfg(test)]
mod Test;

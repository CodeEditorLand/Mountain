//! # LibraryMountain::IPC::ReactorCommands: typed file-command descriptors and completion proactor
//!
//! ## Contract
//!
//! - Opt-in slice behind the `ReactorCommands` feature: runtime descriptors for
//!   `file:exists`, `file:readFile`, `file:readdir`, `file:realpath`,
//!   `file:stat`, `file:writeFile`, `file:delete`, `file:rename`, `file:move`,
//!   `file:mkdir`, `file:copy` and `file:cloneFile`, a typed `Command`,
//!   descriptor-driven `Decode`, and a completion-driven `FileProactor`.
//! - Every descriptor row declares the stable capability id its native
//!   implementation requires and its fallback policy; `Plan::Current::Fn()`
//!   assembles the process-wide runtime plan from the descriptor rows and the
//!   set of registered implementations (`Plan::Available::Fn()`).
//! - `Dispatch::Try::Fn(wire, arguments) -> Option<Result<Value, String>>`
//!   dispatches under `Plan::Current::Fn()`; `Dispatch::TryWithPlan::Fn(wire,
//!   arguments, plan)` accepts a caller-assembled plan for tests. A wire whose
//!   capability resolves to `Route::Native` decodes and dispatches through
//!   `Runtime::Dispatch::Fn`; a missing capability follows its declared
//!   fallback: `Fallback::Legacy` returns `None` so the caller keeps the
//!   existing Echo dispatcher, `Fallback::Unavailable` returns a structured
//!   `Some(Err(..))` naming the wire and capability, and `Fallback::Degraded`
//!   is resolved by the plan but has no registered alternate handler in this
//!   slice (it returns a structured `Some(Err(..))`); an unsupported wire
//!   returns `None`; a decode/validation error returns `Some(Err(error))`
//!   without dispatching.
//! - `Dispatch::TryWithContext::Fn(wire, arguments, plan, context)` carries a
//!   typed `ExecutionContext::Struct`. With a runtime context, the existing
//!   `FileDeleteNative`, `FileRenameNative`, `FileMkdirNative` and
//!   `FileCloneNative` handlers execute so result shapes, error strings and
//!   Cocoon file-operation side effects stay identical to the default path; in
//!   detached mode the filesystem work runs directly with the same result and
//!   error strings.
//! - `MUST` execute the existing `FileExistsNative`, `FileReadNative`,
//!   `FileReaddirNative`, `FileRealpath`, `FileStatNative` and
//!   `FileWriteNative` handlers so result shapes and error strings stay
//!   identical to the default path.
//! - `MUST` decode positional argument 0 once through `PathExtraction::Fn::Fn`;
//!   path-only handlers receive a reconstructed one-element
//!   `Value::String(path)` argument.
//! - `MUST` decode `file:writeFile` positional argument 1 through
//!   `BufferBytes::Fn` and capture the optional `external` URI hint from the
//!   resource argument; `FileWriteNative` receives `[resource, byte-array]` so
//!   the written bytes, returned metadata and errors match the default path.
//! - `MUST` initialize the bounded proactor lazily on the current Tokio runtime
//!   on first dispatch and keep its mailbox bounded
//!   (`Runtime::Capacity::Const`, 256).
//! - When the separate `ReactorCodecs` feature is also enabled,
//!   `Decode::Fn::Fn` runs the derived `DescriptorCodec` in decode-compatible
//!   mode after a successful manual decode (`Decode::Validate::Fn`). Every
//!   dispatch entry reaches it through `Decode::Fn::Fn`. With `ReactorCodecs`
//!   off the hook is not compiled and decode/dispatch behavior is unchanged.
//!
//! ## Limits
//!
//! - Only these twelve file commands are covered; every other wire is
//!   `Ok(None)` from `Decode` and stays on the existing dispatcher.
//! - Overloaded `file:read` / `file:write` (numeric-fd versus whole-file) are
//!   not intercepted, so the fd path is untouched.
//! - The managed binary wires `file:readBinary` and `file:writeBinary` are not
//!   covered: their native handlers depend on `RunTime.Environment`'s
//!   `Reader`/`Writer` (workspace path security and provider-scheme bridging),
//!   so they stay on the default dispatcher.
//! - `file:renameFileAtomic` is not covered: it has no
//!   `Store::Foundation::Vocabulary::IPC` constant and carries overwrite
//!   semantics beyond the simple rename wire.
//! - `CancelPolicy::None`: none of these commands is registered with
//!   `IPC::Cancellation` on the opt-in fast path.
//! - `FileProactor::Event::Enum` has no observers yet; the runner's sink is a
//!   no-op and completions fulfil their oneshot replies.
//! - Codec validation is a post-decode consistency gate: manual decode keeps
//!   its acceptance rules, coercion and error strings, so no previously
//!   accepted argument is rejected.
//! - Compile-time Cargo features decide what code is compiled; runtime
//!   capability plans decide which compiled implementation is used and
//!   automatically choose the declared fallback when one is absent. They do not
//!   synthesize arbitrary missing code, and no degraded alternate handler is
//!   registered for `Fallback::Degraded` in this slice.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Command;

pub mod Decode;

pub mod Descriptor;

pub mod Dispatch;

pub mod ExecutionContext;

pub mod FileProactor;

#[cfg(feature = "ReactorCapabilities")]
pub mod Plan;

pub mod Runtime;

#[cfg(all(test, feature = "ReactorCommands"))]
mod Test;

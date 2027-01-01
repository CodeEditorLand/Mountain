//! # LibraryMountain::IPC::ReactorCodecs: codecs derived from canonical schema signatures
//!
//! ## Contract
//!
//! - `Codecs::From_Schema(&Schema)` derives one `MethodCodec` per descriptor
//!   whose `signature` is `Some`: every parameter keeps its declared name,
//!   optional/rest flags and parsed `Shape`; the return shape is
//!   `Shape::Parse(signature.returns)` and `return_kind` is copied from the
//!   signature. No per-method validator is hand-authored.
//! - For canonical descriptors synthesized from `ReactorCommands` or
//!   `ReactorDomainCommands` argument specs (mechanism `Descriptor`), each
//!   parameter shape is derived from the declared `ArgKind` of the matching
//!   `ArgSpec` through the shared `Shape_For_ArgKind` /
//!   `Shape_For_Domain_ArgKind` mapping; every other descriptor parses its
//!   parameter type text with `Reactor::Codec::Shape::Parse`.
//! - `Codecs::Build()` builds from `ReactorSchema::Canonical::Current()` when
//!   the `ReactorSchema` feature is compiled in and returns an empty set
//!   otherwise; `Codecs::Current()` is the process-wide lazy instance.
//! - `Codecs::find(id)` is a binary search over codecs sorted by id; `len`,
//!   `is_empty`, `iter` and `summary` expose deterministic counts.
//! - `MethodCodec::Validate_Args` (also reachable as `CallCodec`) validates
//!   positional arguments against the declared parameters: required and
//!   optional parameters, rest parameters consuming every remaining argument,
//!   and structured arity errors. Extra arguments beyond a fixed parameter list
//!   are an error; unknown named arguments are ignored.
//! - `MethodCodec::Validate_Named_Args` validates a JSON object keyed by
//!   parameter name (a rest parameter, when present, must be an array of
//!   element values).
//! - `MethodCodec::Validate_Result` validates a result value against the return
//!   shape at the root path.
//! - `DescriptorCodec::For(wire)` / `All()` derive argument codecs from every
//!   compiled command descriptor table: the twelve `ReactorCommands` file wires
//!   when `ReactorCommands` is enabled and all 161 `ReactorDomainCommands`
//!   wires when `ReactorDomainCommands` is enabled (`All()` merges both tables
//!   in ascending wire order, so 173 rows with both features). `path`/`string`
//!   -> `String`, `path` accepts a path string or URI-like object, `json` ->
//!   `Any`, `bool` -> `Boolean`, `number` -> `Number`, `content` -> every
//!   `BufferBytes` payload (`string | any[] | { buffer?: string | any[] }`).
//!   Descriptor arguments are located by their declared `ArgSource`
//!   (`Positional`, `Named` or `Field`) and validated with the same `Shape`
//!   rules. Descriptor results are `Any`: `result_layout` is human-readable
//!   metadata, not a machine schema.
//! - `DescriptorCodec::Validate_Args_For_Decode` (and `Validate_Args_With(...,
//!   Validation::Decode)`) is the decode-compatible validation mode: optional
//!   boolean arguments accept any value because the runtime decoder coerces
//!   non-booleans to `false`. `CommandRuntime::Decode::Fn::Fn::<Slice::File>` and
//!   `CommandRuntime::Decode::Fn::Fn::<Slice::Domain>` call it through their
//!   `Decode::Validate` adapters under the `ReactorCodecs` feature after manual
//!   decode succeeds; decode error strings stay authoritative and no accepted
//!   input is rejected.
//!
//! ## Limits
//!
//! - Opt-in behind `ReactorCodecs`; without that feature `ReactorCommands` and
//!   `ReactorDomainCommands` decode exactly as before and no validation runs.
//!   Under both features validation is a post-decode structural consistency
//!   gate: the manual decoder remains authoritative for acceptance, coercion
//!   and error text.
//! - Strict `Shape` validation is structural and only approximates the runtime
//!   decoders: `Path` objects need a string `fsPath`/`path`/`external` field
//!   but non-empty and `file://` rules are runtime-only, content arrays are not
//!   byte-range checked, and strict validation rejects an optional `bool`
//!   with a non-boolean value whereas `Validation::Decode` accepts it.
//! - Descriptor codecs validate declared arguments only; undeclared extra
//!   positional arguments are ignored, matching `Decode::Fn`.
//! - For synthesized command descriptors whose `ArgSpec` uses `Field` or
//!   `Named` sources (for example the optional `recursive` flag of
//!   `file:delete`, and many domain rows such as `terminal:show`'s
//!   `preserve_focus`), the canonical signature lists parameters in declaration
//!   order and does not encode the source position:
//!   `MethodCodec::Validate_Args` validates positionally in declaration order,
//!   while `DescriptorCodec::Validate_Args` follows `ArgSource`. Use
//!   `DescriptorCodec` for wire arguments.
//! - Synthesized command return layouts are informal: `file:readdir`'s `[[name:
//!   string, fileType: 1|2|64]]` parses with TypeScript tuple syntax as a
//!   one-element tuple whose element is a pair, not as an array of pairs, and
//!   domain `result_layout` text is prose such as `"null"`, `"boolean"` or
//!   `"string[] of matching URIs"` that the tolerant parser maps to a scalar
//!   shape or to `Unknown`. `DescriptorCodec` therefore keeps results as `Any`;
//!   canonical command method return validation is advisory for such layouts.
//! - Without `ReactorSchema` the canonical method set is empty; without both
//!   `ReactorCommands` and `ReactorDomainCommands` the descriptor codec set is
//!   empty (`For` returns `None`, `All` returns an empty vector). Only rows
//!   compiled under the matching feature are visible: `ReactorCommands` alone
//!   yields the twelve file wires, `ReactorDomainCommands` alone yields the 161
//!   domain wires, and both together yield 173. `ReactorCodecs`,
//!   `ReactorCommands` and `ReactorDomainCommands` are all enabled by
//!   `ReactorBackend`.
//! - Named/opaque shapes (`URI`, `TextDocument`, `Partial<T>`, `Thenable<T>`,
//!   functions, ...) accept any JSON value; the codecs validate structure, not
//!   TypeScript assignability, and never execute anything.
//! - Build-time codec table generation (wave 5 item P2-4) is deferred:
//!   `DescriptorCodec::For`/`All` derive from the static command descriptor
//!   table at runtime and `Codecs::Current()` builds the method set once per
//!   process behind `OnceLock`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "ReactorCodecs/ParamCodec.rs"]
mod ParamCodec_Impl;

pub use ParamCodec_Impl::ParamCodec;

#[path = "ReactorCodecs/MethodCodec.rs"]
mod MethodCodec_Impl;

pub use MethodCodec_Impl::{CallCodec, MethodCodec};

#[path = "ReactorCodecs/Codecs.rs"]
mod Codecs_Impl;

pub use Codecs_Impl::Codecs;

#[path = "ReactorCodecs/Summary.rs"]
mod Summary_Impl;

pub use Summary_Impl::Summary;

#[path = "ReactorCodecs/DescriptorArgument.rs"]
mod DescriptorArg_Impl;

pub use DescriptorArg_Impl::{DescriptorArgument, DescriptorArgumentSource};

#[cfg(any(feature = "ReactorCommands", feature = "ReactorDomainCommands"))]
#[path = "ReactorCodecs/ArgShape.rs"]
mod ArgShape_Impl;

#[cfg(feature = "ReactorCommands")]
pub use ArgShape_Impl::Shape_For_ArgKind;

#[cfg(feature = "ReactorDomainCommands")]
pub use ArgShape_Impl::Shape_For_Domain_ArgKind;

#[path = "ReactorCodecs/DescriptorCodec.rs"]
mod DescriptorCodec_Impl;

pub use DescriptorCodec_Impl::{DescriptorCodec, Validation};

#[cfg(test)]
mod Test;

//! # LibraryMountain::IPC::ReactorCodecs: codecs derived from canonical schema signatures
//!
//! ## Contract
//!
//! - `Codecs::From_Schema(&Schema)` derives one `MethodCodec` per descriptor
//!   whose `signature` is `Some`: every parameter keeps its declared name,
//!   optional/rest flags and parsed `Shape`; the return shape is
//!   `Shape::Parse(signature.returns)` and `return_kind` is copied from the
//!   signature. No per-method validator is hand-authored.
//! - For canonical descriptors synthesized from `ReactorCommands` argument
//!   specs (mechanism `Descriptor`), each parameter shape is derived from the
//!   declared `ArgKind` of the matching `ArgSpec`; every other descriptor
//!   parses its parameter type text with `Reactor::Codec::Shape::Parse`.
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
//! - `DescriptorCodec::For(wire)` / `All()` derive argument codecs from
//!   `ReactorCommands::Descriptor::All::Fn()`: `path`/`string` -> `String`,
//!   `json` -> `Any`, `bool` -> `Boolean`, `number` -> `Number`, `content` ->
//!   `string | number[] | { buffer: string | number[] }`. Descriptor arguments
//!   are located by their declared `ArgSource` (`Positional`, `Named` or
//!   `Field`) and validated with the same `Shape` rules. Descriptor results are
//!   `Any`: `result_layout` is human-readable metadata, not a machine schema.
//!
//! ## Limits
//!
//! - Opt-in behind `ReactorCodecs`; existing decoders remain the default path
//!   and nothing here hooks into production dispatch or decoding.
//! - `Shape` validation is structural and stricter than the existing per-kind
//!   decoders in places: `path` is modeled as `String` (Uri-like objects
//!   accepted by `PathExtraction` are not modeled), and an optional `bool`
//!   present with a non-boolean value is an error here whereas `DecodeArg`
//!   coerces it to `false`.
//! - Descriptor codecs validate declared arguments only; undeclared extra
//!   positional arguments are ignored, matching `Decode::Fn`.
//! - For synthesized command descriptors whose `ArgSpec` uses `Field` or
//!   `Named` sources (currently the optional `recursive` flag of
//!   `file:delete`), the canonical signature lists parameters in declaration
//!   order and does not encode the source position:
//!   `MethodCodec::Validate_Args` validates positionally in declaration order,
//!   while `DescriptorCodec::Validate_Args` follows `ArgSource`. Use
//!   `DescriptorCodec` for wire arguments.
//! - Synthesized command return layouts are informal: `file:readdir`'s `[[name:
//!   string, fileType: 1|2|64]]` parses with TypeScript tuple syntax as a
//!   one-element tuple whose element is a pair, not as an array of pairs.
//!   `DescriptorCodec` therefore keeps results as `Any`; canonical command
//!   method return validation is advisory for such layouts.
//! - Without `ReactorSchema` the canonical method set is empty; without
//!   `ReactorCommands` the descriptor codec set is empty. Both features are
//!   enabled by `ReactorBackend`.
//! - Named/opaque shapes (`Uri`, `TextDocument`, `Partial<T>`, `Thenable<T>`,
//!   functions, ...) accept any JSON value; the codecs validate structure, not
//!   TypeScript assignability, and never execute anything.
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

#[path = "ReactorCodecs/DescriptorArg.rs"]
mod DescriptorArg_Impl;

pub use DescriptorArg_Impl::{DescriptorArg, DescriptorArgSource};

#[cfg(feature = "ReactorCommands")]
#[path = "ReactorCodecs/ArgShape.rs"]
mod ArgShape_Impl;

#[cfg(feature = "ReactorCommands")]
pub use ArgShape_Impl::Shape_For_ArgKind;

#[path = "ReactorCodecs/DescriptorCodec.rs"]
mod DescriptorCodec_Impl;

pub use DescriptorCodec_Impl::DescriptorCodec;

#[cfg(test)]
mod Test;

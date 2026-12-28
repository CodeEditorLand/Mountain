//! # LibraryMountain::IPC::ReactorCommands::Descriptor::Expand: compile-time projection of authored rows
//!
//! ## Contract
//!
//! - `Row_Of` is a `const fn` that projects one authored `Row::Struct` into the
//!   typed `CommandDescriptor::Struct` the rest of the IPC plane reads. `wire`
//!   is derived from `channel.AsStr()`, `lane` from
//!   `Lane::From_Priority(channel.Priority())`, `result` is always
//!   `ResultKind::JSON`, `cancel` is always `CancelPolicy::None`,
//!   `feature_gate` is always `Some(FEATURE_GATE)` and `fallback` is always
//!   `Fallback::Legacy`; only the per-command policy (`args`, `result_layout`,
//!   `target`, `capability`) comes from the authored row.
//! - `All()` expands every row into a fixed-size array at compile time, so
//!   `All::DESCRIPTORS` stays a `static` slice with no runtime initialization
//!   or allocation.
//! - `Valid` is the const-evaluated invariant owner: strict ascending wire
//!   order (also ruling out duplicate wires), non-empty target/capability/
//!   result layout, argument-shape invariants (`Positional(i)` is the i-th
//!   argument, no required argument after an optional one, non-empty unique
//!   names) and the capability naming policy (dotted wire, with the three
//!   documented file verb shortenings).
//!
//! ## Limits
//!
//! - `Valid` proves table shape and metadata policy, not handler behavior or
//!   argument decoding; those remain with the handlers, decoders and tests.
//! - Capability ids are authored strings (a `'static` dotted wire cannot be
//!   built in const code without allocation); `Valid` rejects any drift from
//!   the naming policy at compile time.

use Reactor::Capability::{Capability, Fallback};

use crate::IPC::ReactorDescriptor::Validate;

use super::{
	ArgSource,
	ArgSpec,
	CancelPolicy,
	CommandDescriptor,
	Lane,
	ResultKind,
	Row,
	Rows,
};

/// Feature gate compiled into every descriptor row of this table.
pub const FEATURE_GATE:&str = "ReactorCommands";

/// Expand one authored row into the typed descriptor, deriving every field
/// that follows from the canonical channel table or this table's fixed policy.
pub const fn Row_Of(Source:&Row::Struct) -> CommandDescriptor::Struct {

	CommandDescriptor::Struct {
		wire:Source.channel.AsStr(),

		channel:Source.channel,

		args:Source.args,

		result:ResultKind::Enum::JSON,

		result_layout:Source.result_layout,

		lane:Lane::Enum::From_Priority(Source.channel.Priority()),

		cancel:CancelPolicy::Enum::None,

		target:Source.target,

		feature_gate:Some(FEATURE_GATE),

		capability:Capability::new(Source.capability),

		fallback:Fallback::Legacy,
	}
}

/// Number of authored rows in this table.
pub const ROW_COUNT:usize = Rows::ROWS.len();

/// Expand every authored row, in declaration order.
pub const fn All() -> [CommandDescriptor::Struct; ROW_COUNT] {

	let mut Out = [Row_Of(&Rows::ROWS[0]); ROW_COUNT];

	let mut Index = 1;

	while Index < ROW_COUNT {
		Out[Index] = Row_Of(&Rows::ROWS[Index]);

		Index += 1;
	}

	Out
}

/// Whether `Capability` follows the file capability naming policy for
/// `Channel`: exactly one canonical id per channel, the dotted wire with
/// `file:cloneFile` → `file.clone`, `file:readFile` → `file.read` and
/// `file:writeFile` → `file.write`.
pub const fn Capability_Valid(
	Channel:Common::IPC::Channel::Enum,

	Capability:&str,
) -> bool {

	match Channel {
		Common::IPC::Channel::Enum::FileCloneFile => {
			Validate::Bytes_Equal(Capability, "file.clone")
		},

		Common::IPC::Channel::Enum::FileReadFile => {
			Validate::Bytes_Equal(Capability, "file.read")
		},

		Common::IPC::Channel::Enum::FileWriteFile => {
			Validate::Bytes_Equal(Capability, "file.write")
		},

		_ => Validate::Dotted_Wire_Equals(Channel.AsStr(), Capability),
	}
}

/// Compile-time invariants of the authored source rows.
///
/// - `wire` is derived from `channel.AsStr()` and `lane` from
///   `channel.Priority()`, so a descriptor cannot name a different wire or
///   hard-code a lane that drifts from the Echo scheduler priority.
/// - Rows are in strict ascending wire order, so `Find::Fn`'s binary search is
///   sound (strict order also rules out duplicate wires).
/// - Every row names a non-empty target and result layout, declares the
///   capability its channel wire implies, and carries structurally valid
///   argument specs.
pub const fn Valid(Rows:&[Row::Struct]) -> bool {

	if Rows.len() == 0 {
		return false;
	}

	let mut Index = 0;

	while Index < Rows.len() {
		let Source = &Rows[Index];

		if !Validate::Non_Empty(Source.target)

			|| !Validate::Non_Empty(Source.capability)

			|| !Validate::Non_Empty(Source.result_layout)

		{
			return false;
		}

		if !Capability_Valid(Source.channel, Source.capability) {
			return false;
		}

		if !Validate::Args_Valid(Source.args) {
			return false;
		}

		if Index > 0
			&& !Validate::Bytes_Less(
				Rows[Index - 1].channel.AsStr(),

				Source.channel.AsStr(),
			) {
			return false;
		}

		Index += 1;
	}

	true
}

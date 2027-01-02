//! # LibraryMountain::IPC::CommandDescriptor::Expand: compile-time projection of projected rows
//!
//! ## Contract
//!
//! - `Row_Of` is a `const fn` that projects one projected
//!   `Row::CommandDescriptorRow` into the typed `CommandDescriptor::Struct` the
//!   IPC plane reads. `wire` is derived from `channel.AsStr()`, `lane` from
//!   `Lane::From_Priority(channel.Priority())`, `result` is always
//!   `ResultKind::JSON`, `cancel` is always `CancelPolicy::None` and `fallback`
//!   is always `Fallback::Legacy`; `feature_gate` is the slice gate, and the
//!   per-command policy (`args`, `result_layout`, `target`, `capability`,
//!   `context`, `contract`) comes from the projected row.
//! - `File_All` / `Domain_All` expand every row of the matching compiled slice
//!   into a fixed-size array at compile time, so `All::File::DESCRIPTORS` /
//!   `All::Domain::DESCRIPTORS` stay `static` slices with no runtime
//!   initialization or allocation.
//! - `Valid` is the const-evaluated invariant owner: strict ascending wire
//!   order (also ruling out duplicate wires), non-empty
//!   target/capability/result layout, argument-shape invariants
//!   (`Positional(i)` is the i-th argument, no required argument after an
//!   optional one, non-empty unique names) and the capability naming policy
//!   (file verb shortenings for the file slice, dotted wire for the domain
//!   slice).
//!
//! ## Limits
//!
//! - `Valid` proves table shape and metadata policy, not handler behavior or
//!   argument decoding; those remain with the handlers, decoders and tests.
//! - Capability ids are authored strings (a `'static` dotted wire cannot be
//!   built in const code without allocation); `Valid` rejects any drift from
//!   the naming policy at compile time.

use Reactor::Capability::Capability::Capability;
use Reactor::Capability::Fallback::Fallback;

use crate::IPC::ReactorDescriptor::Validate;
use super::{ArgSpec, CancelPolicy, CommandDescriptor, Lane, ResultKind, Row};

/// Expand one projected row into the typed descriptor, deriving every field that
/// follows from the canonical channel table, the slice gate or this owner's
/// fixed policy.
pub const fn Row_Of(
	Source: &Row::CommandDescriptorRow,

	Feature_Gate: &'static str,
) -> CommandDescriptor::CommandDescriptor {
	CommandDescriptor::CommandDescriptor {
		wire: Source.channel.AsStr(),

		channel: Source.channel,

		args: Source.args,

		result: ResultKind::ReactorDescriptorResultKind::JSON,

		result_layout: Source.result_layout,

		lane: Lane::ReactorDescriptorLaneEnum::From_Priority(
			Source.channel.Priority(),
		),

		cancel: CancelPolicy::ReactorDescriptorCancelPolicy::None,

		target: Source.target,

		feature_gate: Some(Feature_Gate),

		capability: Capability::new(Source.capability),

		fallback: Fallback::Legacy,

		context: Source.context,

		contract: Source.contract,
	}
}

/// Whether `Capability` follows the file capability naming policy for
/// `Channel`: exactly one canonical id per channel, the dotted wire with
/// `file:cloneFile` -> `file.clone`, `file:readFile` -> `file.read` and
/// `file:writeFile` -> `file.write`.
pub const fn Capability_Valid_File(
	Channel: Common::IPC::Channel::Enum,

	Capability: &str,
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

/// Whether `Capability` follows the domain capability naming policy for
/// `Channel`.
pub const fn Capability_Valid_Domain(
	Channel: Common::IPC::Channel::Enum,

	Capability: &str,
) -> bool {
	Validate::Capability_Valid(Channel, Capability)
}

/// Compile-time invariants of the projected source rows.
///
/// - `wire` is derived from `channel.AsStr()` and `lane` from
///   `channel.Priority()`, so a descriptor cannot name a different wire or
///   hard-code a lane that drifts from the Echo scheduler priority.
/// - Rows are in strict ascending wire order, so `Find::Fn`'s binary search is
///   sound (strict order also rules out duplicate wires).
/// - Every row names a non-empty target and result layout, declares the
///   capability its channel wire implies, and carries structurally valid
///   argument specs.
pub const fn Valid(
	Rows: &[Row::CommandDescriptorRow],

	File_Slice: bool,
) -> bool {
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

		if File_Slice {
			if !Capability_Valid_File(Source.channel, Source.capability) {
				return false;
			}
		} else {
			if !Capability_Valid_Domain(Source.channel, Source.capability) {
				return false;
			}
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

/// Number of authored file rows in the compiled file slice.
#[cfg(feature = "ReactorCommands")]
pub const FILE_ROW_COUNT: usize = super::FileRows::ROWS.len();

/// Expand every authored file row, in declaration order.
#[cfg(feature = "ReactorCommands")]
pub const fn File_All() -> [CommandDescriptor::CommandDescriptor; FILE_ROW_COUNT]
{
	let mut Out =
		[Row_Of(&super::FileRows::ROWS[0], super::All::File::FEATURE_GATE);
			FILE_ROW_COUNT];

	let mut Index = 1;

	while Index < FILE_ROW_COUNT {
		Out[Index] = Row_Of(
			&super::FileRows::ROWS[Index],
			super::All::File::FEATURE_GATE,
		);

		Index += 1;
	}

	Out
}

/// Number of authored domain rows in the compiled domain slice.
#[cfg(feature = "ReactorDomainCommands")]
pub const DOMAIN_ROW_COUNT: usize = super::DomainRows::ROWS.len();

/// Expand every authored domain row, in declaration order.
#[cfg(feature = "ReactorDomainCommands")]
pub const fn Domain_All()
-> [CommandDescriptor::CommandDescriptor; DOMAIN_ROW_COUNT] {
	let mut Out =
		[Row_Of(&super::DomainRows::ROWS[0], super::All::Domain::FEATURE_GATE);
			DOMAIN_ROW_COUNT];

	let mut Index = 1;

	while Index < DOMAIN_ROW_COUNT {
		Out[Index] = Row_Of(
			&super::DomainRows::ROWS[Index],
			super::All::Domain::FEATURE_GATE,
		);

		Index += 1;
	}

	Out
}
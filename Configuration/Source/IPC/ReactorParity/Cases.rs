//! # LibraryMountain::IPC::ReactorParity::Cases: procedural case stream from the generated tables
//!
//! ## Contract
//!
//! - `Fn()` emits one `Case` per compiled generated fact row, in table order:
//!   every `EffectClaims::All()` row, every `Generated::RPC::METHODS` row, every
//!   `DISPATCH` row, every `HANDLERS` row, every `GAPS` row (all gated behind
//!   `Surface_Generated`) and every `ReactorCommands` descriptor row (gated
//!   behind `ReactorCommands`).
//! - `Iter()` is the owned iterator form of the same stream.
//! - No endpoint name is written by hand here: the tables are the case source.
//!   These raw cases feed generative coverage tests only; the routing catalog
//!   itself is projected from `ReactorSchema::Canonical` and its provenance.
//!
//! ## Limits
//!
//! - Cases are raw rows and keep duplicates; use `Catalog::find` to inspect the
//!   merged entry for a case endpoint.
//! - The stream allocates one vector sized by the live table lengths.

use super::{Case::Case, Source::Source};

/// Build every generated case from the compiled fact tables.
pub fn Fn() -> Vec<Case> {

	let mut Cases = Vec::new();

	for &Row in crate::EffectClaims::All() {
		Cases.push(Case::new(
			crate::EffectClaims::Method_Of(Row).0,

			Source::EffectClaim,
		));
	}

	#[cfg(feature = "Surface_Generated")]
	{
		for Method in crate::Generated::RPC::METHODS {
			Cases.push(Case::new(Method.Surface, Source::RPCMethod));
		}

		for Dispatch in crate::Generated::RPC::DISPATCH {
			Cases.push(Case::new(Dispatch.Surface, Source::RPCDispatch));
		}

		for Handler in crate::Generated::RPC::HANDLERS {
			Cases.push(Case::new(Handler.Surface, Source::RPCHandler));
		}

		for Gap in crate::Generated::RPC::GAPS {
			Cases.push(Case::new(Gap.Surface, Source::RPCGap));
		}
	}

	#[cfg(feature = "ReactorCommands")]
	{
		for Descriptor in crate::IPC::CommandDescriptor::All::File::Fn() {
			Cases.push(Case::new(Descriptor.wire, Source::Descriptor));
		}
	}

	Cases
}

/// Owned iterator over every generated case.
pub fn Iter() -> std::vec::IntoIter<Case> { Fn().into_iter() }

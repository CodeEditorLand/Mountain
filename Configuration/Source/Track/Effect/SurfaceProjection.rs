//! # Track::Effect::SurfaceProjection: project the generated EffectClaims rows into SurfaceDescriptor rows
//!
//! ## Contract
//!
//! - `Fn() -> Vec<SurfaceDescriptor>`: one `Common::Surface::Descriptor::Struct`
//!   row per generated `EffectClaims::Rows` entry, with `Kind = Effect`,
//!   `Pattern = Effect`, canonical address `<SurfaceKind>:<domain>.<method>`,
//!   the effect domain as family/capability and the generated kind as the type
//!   signature. A `MainThread` row that has a generated `MainThreadOwnership`
//!   row is owned by `StockRenderer` with the `OwnerGate` guard; every other row
//!   is owned by `Mountain`.
//! - `Validate() -> Result<(), String>`: validates every projected row through
//!   `Common::Surface::Validate::Rows`.
//!
//! ## Limits
//!
//! - Reads the generated effect claim table only; the claim rows themselves are
//!   derived by Rest from the Mountain `CreateEffectForRequest` domains. The
//!   Surface framework descriptor projection is the one fold; deleting the
//!   legacy `EffectClaims` table shape is tracked on task-52.

/// Projects every generated effect claim row into one SurfaceDescriptor.
pub fn Fn() -> Vec<SurfaceDescriptor> {
	crate::EffectClaims::Rows
		.iter()
		.map(|(Domain, Method, Kind)| {
			let Domain = *Domain;

			let Method = *Method;

			let Kind = *Kind;

			let Ownership = if Domain == "MainThread" {
				crate::MainThreadOwnership::Row(Method)
			} else {
				None
			};

			let Stock = Ownership.is_some();

			let Owner = if Stock { "StockRenderer" } else { "Mountain" };

			SurfaceDescriptor {
				ID:Common::Surface::Validate::Key(
					SurfaceKind::Effect,
					Domain,
					Method,
				),

				Kind:SurfaceKind::Effect,

				Pattern:PatternKind::Effect,

				Shape:Domain.to_string(),

				Member:Method.to_string(),

				TypeSignature:format!("{} ({})", Method, Kind),

				Direction:String::from("ClientToHost"),

				Request:Method.to_string(),

				Response:String::from("Value"),

				Event:String::new(),

				Stream:String::new(),

				Handle:String::new(),

				Key:Method.to_string(),

				Codec:String::from("Hosted::Boundary"),

				Owner:Owner.to_string(),

				ReplyPolicy:String::from("Reply"),

				EffectPolicy:format!("EffectClaims::{Domain}"),

				Guard:if Stock {
					String::from("OwnerGate")
				} else {
					String::from("None")
				},

				SessionScope:String::from("Window"),

				Capability:Domain.to_string(),

				Tier:String::from("All"),

				Provenance:String::from("Mountain::EffectClaims/1"),

				Certificate:String::from("None"),

				Tests:String::from("Rest::Test::EffectClaims"),

				Family:Domain.to_string(),

				Source:String::from(
					"Element/Mountain/Configuration/Generated/Rest/EffectClaims.rs",
				),

				State:Lifecycle::Enum::Implemented,

				Implementation:if Stock {
					Implementation::Enum::Stock
				} else {
					Implementation::Enum::Native
				},

				Verification:Verification::Enum::Static,

				Weight:1,
			}
		})
		.collect()
}

/// Validates every projected effect descriptor row.
pub fn Validate() -> Result<(), String> {
	Common::Surface::Validate::Rows(&Fn())
}

#[cfg(test)]
#[path = "SurfaceProjection/Test.rs"]
mod Test;

use Common::Surface::{
	Descriptor::Struct as SurfaceDescriptor,
	Kind::Enum as SurfaceKind,
	Pattern::Enum as PatternKind,
	State::{Implementation, Lifecycle, Verification},
};

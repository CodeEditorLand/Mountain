//! # LibraryMountain::Surface::Projection: canonical Row<SurfaceKind> views projected from the generated SurfaceDescriptor rows
//!
//! ## Contract
//!
//! - Every view is a canonical `Row<SurfaceKind>`
//!   (`Common::Notice::SurfaceDescriptor`) projection over the generated
//!   `Generated_Transport_SurfaceDescriptor` rows; no local projection row
//!   struct/tuple, no parallel table and no string leak exists.
//! - `All_Rows()` materializes the generated canonical rows once per process
//!   and every view borrows `'static` canonical rows from that one set
//!   (`&'static [&'static SurfaceDescriptor]` or `impl Iterator<Item = &'static
//!   SurfaceDescriptor>`).
//! - `MainThreadOwnership::{Rows, Row, Owner_Of, Raw_Relay, Mountain_Forward,
//!   Side_Effect}`: ownership queries over kind `MainThreadProtocol` rows;
//!   `Row(Method)` resolves the alias keys (`Shape.Member`, `Member`, bare
//!   `$method`, wire name) and omits a key whose rows disagree on the ownership
//!   contract.
//! - `EffectClaims::{All, Domain_Of, Method_Of, Claimed_Exact, Matches,
//!   Claimed, Domain}`: claim queries over kind `Effect` rows (shape = domain,
//!   member = `<method>:<kind>`, default kind `Exact`); `All` is ordered by
//!   `(domain, method, kind)` and deduplicated by that triple.
//! - `Surfaces::{Rows, Override_Rows, Native, Surface_Name}`: surface-row views
//!   over family `Surface` (sorted by `Body.Member`) and family `SurfaceNative`
//!   (sorted by surface then `Body.Event`).
//! - `Contract::{Surface, Registry}`: the tile contract and the registry facade
//!   over the canonical surface rows.
//! - `Capability::{Matches, Rows, Instances, Validate, Graph, Measurement}`:
//!   capability-scoped views over the same canonical rows.
//! - `MUST` project only from the generated SurfaceDescriptor rows; deleting
//!   the superseded `Generated/Rest/MainThreadOwnership.rs` and legacy
//!   `EffectClaims` tables must not change any lookup result.
//!
//! ## Limits
//!
//! - The generated projection exposes owned `Vec<SurfaceDescriptor>` (`Rows()`,
//!   `By_Kind`, `By_Family`); this module materializes them once into the
//!   canonical row set and borrows from it. When the Maintain emitter exposes
//!   borrowed/static rows the materialization delegates without changing these
//!   view signatures.
//! - Alias collisions are omitted exactly like the superseded ownership
//!   emitter.

use std::{collections::BTreeSet, sync::LazyLock};

use Common::{Notice::SurfaceDescriptor, Surface::Kind};

/// Every generated canonical `Row<SurfaceKind>` row, materialized once per
/// process.
pub fn All_Rows() -> &'static [SurfaceDescriptor] {
	static ROWS: LazyLock<Vec<SurfaceDescriptor>> =
		LazyLock::new(crate::Generated_Transport_SurfaceDescriptor::Rows);

	ROWS.as_slice()
}

/// Every canonical row of one surface kind, in generated order.
pub fn Rows_Of_Kind(
	Kind: Kind::Enum,
) -> impl Iterator<Item = &'static SurfaceDescriptor> {
	All_Rows().iter().filter(move |Row| Row.Body.Kind == Kind)
}

/// Every canonical row of one measurement family, in generated order.
pub fn Rows_Of_Family(
	Family: &'static str,
) -> impl Iterator<Item = &'static SurfaceDescriptor> {
	All_Rows().iter().filter(move |Row| Row.Body.Family == Family)
}

/// MainThread ownership projected from the canonical SurfaceDescriptor rows.
pub mod MainThreadOwnership {
	use super::*;

	/// Every canonical `MainThreadProtocol` row, in generated order.
	pub fn Rows() -> impl Iterator<Item = &'static SurfaceDescriptor> {
		Rows_Of_Kind(Kind::Enum::MainThreadProtocol)
	}

	/// Look up the canonical ownership row by wire method (`Shape.Member`,
	/// `$method`, bare method or wire name); a key claimed by rows with
	/// different ownership contracts is ambiguous and yields `None`.
	pub fn Row(Method: &str) -> Option<&'static SurfaceDescriptor> {
		let mut Matched: Option<&'static SurfaceDescriptor> = None;

		for Each in Rows() {
			if !Keys_Of(Each).iter().any(|Key| Key == Method) {
				continue;
			}

			match Matched {
				None => Matched = Some(Each),

				Some(Existing)
					if Contract_Of(Existing) == Contract_Of(Each) => {},

				Some(_) => return None,
			}
		}

		Matched
	}

	/// Owner label of one canonical ownership row.
	pub fn Owner_Of(Row: &SurfaceDescriptor) -> &str { Row.Body.Owner.as_str() }

	/// Whether the canonical row is owned by the stock renderer (`RawRelay`).
	pub fn Raw_Relay(Row: &SurfaceDescriptor) -> bool {
		Row.Body.Owner == "StockRenderer"
	}

	/// Whether Mountain forwards the canonical row (`!RawRelay`).
	pub fn Mountain_Forward(Row: &SurfaceDescriptor) -> bool { !Raw_Relay(Row) }

	/// Side-effect policy label of one canonical ownership row (empty for
	/// `None`/absent).
	pub fn Side_Effect(Row: &SurfaceDescriptor) -> &str {
		match Row.Body.EffectPolicy.as_str() {
			"None" | "" => "",

			Other => Other,
		}
	}

	fn Keys_Of(Row: &SurfaceDescriptor) -> Vec<String> {
		let Shape = Row.Body.Shape.as_str();

		let Member = Row.Body.Member.as_str();

		let Wire = Wire_Of(Row);

		let mut Keys: Vec<String> = Vec::with_capacity(4);

		Keys.push(format!("{Shape}.{Member}"));

		Keys.push(Member.to_string());

		Keys.push(Member.strip_prefix('$').unwrap_or(Member).to_string());

		if !Wire.is_empty() {
			Keys.push(Wire);
		}

		Keys
	}

	fn Contract_Of(Row: &SurfaceDescriptor) -> (&str, bool, bool, &str) {
		(Owner_Of(Row), Raw_Relay(Row), Mountain_Forward(Row), Side_Effect(Row))
	}

	fn Wire_Of(Row: &SurfaceDescriptor) -> String {
		let Prefix = format!("{}.{}(", Row.Body.Shape, Row.Body.Member);

		if let Some(Rest) = Row.Body.TypeSignature.strip_prefix(&Prefix) {
			if let Some((Wire, _)) = Rest.split_once(')') {
				if !Wire.is_empty() && !Wire.contains(' ') {
					return Wire.to_string();
				}
			}
		}

		String::new()
	}
}

/// Effect claims projected from the canonical SurfaceDescriptor rows.
pub mod EffectClaims {
	use super::*;

	static ROWS: LazyLock<Vec<&'static SurfaceDescriptor>> =
		LazyLock::new(Build_Rows);

	/// Every projected claim row ordered by `(domain, method, kind)` and
	/// deduplicated by that triple.
	pub fn All() -> &'static [&'static SurfaceDescriptor] { ROWS.as_slice() }

	/// Claim domain (`Body.Shape`) of one canonical effect row.
	pub fn Domain_Of<'a>(Row: &'a SurfaceDescriptor) -> &'a str {
		Row.Body.Shape.as_str()
	}

	/// `(method, kind)` of one canonical effect row; a member without `:`
	/// claims kind `Exact`.
	pub fn Method_Of<'a>(Row: &'a SurfaceDescriptor) -> (&'a str, &'a str) {
		match Row.Body.Member.rsplit_once(':') {
			Some((Method, ClaimKind)) => (Method, ClaimKind),

			None => (Row.Body.Member.as_str(), "Exact"),
		}
	}

	/// Whether `Domain` claims `MethodName` as an exact claim.
	pub fn Claimed_Exact(Domain: &str, MethodName: &str) -> bool {
		All().iter().any(|&Row| {
			let (Method, Kind) = Method_Of(Row);

			Domain_Of(Row) == Domain && Kind == "Exact" && Method == MethodName
		})
	}

	/// Whether `Domain` claims `MethodName` under any claim kind.
	pub fn Matches(Domain: &str, MethodName: &str) -> bool {
		All().iter().any(|&Row| {
			let (Method, Kind) = Method_Of(Row);

			Domain_Of(Row) == Domain && Accepts(Kind, Method, MethodName)
		})
	}

	/// Whether any domain claims `MethodName` under any claim kind.
	pub fn Claimed(MethodName: &str) -> bool {
		All().iter().any(|&Row| {
			let (Method, Kind) = Method_Of(Row);

			Accepts(Kind, Method, MethodName)
		})
	}

	/// The first domain whose exact, prefix or suffix claim accepts
	/// `MethodName`.
	pub fn Domain(MethodName: &str) -> Option<&'static str> {
		All().iter().find_map(|&Row| {
			let (Method, Kind) = Method_Of(Row);

			match Kind {
				"Exact" if Method == MethodName => Some(Domain_Of(Row)),

				"Prefix" if MethodName.starts_with(Method) => {
					Some(Domain_Of(Row))
				},

				"Suffix" if MethodName.ends_with(Method) => {
					Some(Domain_Of(Row))
				},

				_ => None,
			}
		})
	}

	fn Accepts(Kind: &str, Method: &str, MethodName: &str) -> bool {
		match Kind {
			"Exact" => Method == MethodName,

			"Prefix" => MethodName.starts_with(Method),

			"Suffix" => MethodName.ends_with(Method),

			"Gate" => true,

			_ => false,
		}
	}

	fn Build_Rows() -> Vec<&'static SurfaceDescriptor> {
		let mut Out: Vec<&'static SurfaceDescriptor> =
			Rows_Of_Kind(Kind::Enum::Effect).collect();

		Out.sort_by(|Left, Right| Claim_Key(Left).cmp(&Claim_Key(Right)));

		Out.dedup_by(|Left, Right| Claim_Key(&*Left) == Claim_Key(&*Right));

		Out
	}

	fn Claim_Key(
		Row: &&'static SurfaceDescriptor,
	) -> (&'static str, &'static str, &'static str) {
		let (Method, Kind) = Method_Of(*Row);

		(Domain_Of(*Row), Method, Kind)
	}
}

/// Surface rows projected from the canonical SurfaceDescriptor rows.
pub mod Surfaces {
	use super::*;

	static ROWS: LazyLock<Vec<&'static SurfaceDescriptor>> =
		LazyLock::new(|| Build_Rows(false));

	static OVERRIDE_ROWS: LazyLock<Vec<&'static SurfaceDescriptor>> =
		LazyLock::new(|| Build_Rows(true));

	static NATIVE_ROWS: LazyLock<Vec<&'static SurfaceDescriptor>> =
		LazyLock::new(Build_Native);

	/// Every projected surface row sorted by `Body.Member`.
	pub fn Rows() -> &'static [&'static SurfaceDescriptor] { ROWS.as_slice() }

	/// Every projected override surface row (`Body.RowState == "Override"`)
	/// sorted by `Body.Member`.
	pub fn Override_Rows() -> &'static [&'static SurfaceDescriptor] {
		OVERRIDE_ROWS.as_slice()
	}

	/// Every projected Native handler row sorted by surface (`Body.Member`
	/// before `#`) then `Body.Event`.
	pub fn Native() -> &'static [&'static SurfaceDescriptor] {
		NATIVE_ROWS.as_slice()
	}

	/// The surface name of one Native handler row: `Body.Member` before `#`.
	pub fn Surface_Name<'a>(Row: &'a SurfaceDescriptor) -> &'a str {
		Row.Body.Member.split('#').next().unwrap_or("")
	}

	fn Build_Rows(Override_Only: bool) -> Vec<&'static SurfaceDescriptor> {
		let mut Out: Vec<&'static SurfaceDescriptor> =
			Rows_Of_Family("Surface")
				.filter(|Row| !Override_Only || Row.Body.RowState == "Override")
				.collect();

		Out.sort_by(|Left, Right| Left.Body.Member.cmp(&Right.Body.Member));

		Out
	}

	fn Build_Native() -> Vec<&'static SurfaceDescriptor> {
		let mut Out: Vec<&'static SurfaceDescriptor> =
			Rows_Of_Family("SurfaceNative").collect();

		Out.sort_by(|Left, Right| {
			Surface_Name(Left)
				.cmp(Surface_Name(Right))
				.then_with(|| Left.Body.Event.cmp(&Right.Body.Event))
		});

		Out
	}
}

/// Surface contract and registry projected from the canonical SurfaceDescriptor
/// rows.
pub mod Contract {
	use super::*;

	/// Generic surface contract implemented by every generated tile and
	/// authored override.
	#[allow(non_snake_case)]
	pub trait Surface {
		/// Tile id.
		const TILE: &'static str;

		/// Matched VS Code surface.
		const SURFACE: &'static str;

		/// Handle a call against this surface.
		fn Handle(&self, Args: &str) -> Result<String, String>;
	}

	/// Registry backed by the projected canonical surface rows.
	pub struct Registry;

	#[allow(non_snake_case)]
	impl Registry {
		/// Canonical surface rows projected from the SurfaceDescriptor rows.
		pub fn Table() -> &'static [&'static SurfaceDescriptor] {
			super::Surfaces::Rows()
		}

		/// Find the canonical row for `Surface`.
		pub fn Find(Surface: &str) -> Option<&'static SurfaceDescriptor> {
			Self::Table().iter().copied().find(|Row| Row.Body.Member == Surface)
		}

		/// Replay a `Native` call through the canonical handler rows keyed by
		/// `(Surface, Args)`.
		pub fn Native(Surface: &str, Args: &str) -> Result<String, String> {
			let mut Matches =
				super::Surfaces::Native().iter().copied().filter(|Row| {
					super::Surfaces::Surface_Name(Row) == Surface
						&& Row.Body.Event == Args
				});

			let Some(First) = Matches.next() else {
				return Err("Native_Miss".to_string());
			};

			if Matches.next().is_some() {
				return Err("Native_Ambiguous".to_string());
			}

			Ok(First.Body.Response.clone())
		}

		/// Dispatch to the provider recorded for `Surface`.
		pub fn Handle(Surface: &str, Args: &str) -> Result<String, String> {
			let Some(Row) = Self::Find(Surface) else {
				return Err(format!("Unknown_Surface:{}", Surface));
			};

			match (Row.Body.Provider.as_str(), Row.Body.RowState.as_str()) {
				("Native", _) => Self::Native(Surface, Args),

				("Relay", _) => Err(format!("Relay:{}", Surface)),

				("Discard", _) => Ok(String::new()),

				(..) => Err(format!("Passthrough:{}", Surface)),
			}
		}
	}
}

/// Capability-scoped queries projected from the canonical SurfaceDescriptor
/// rows.
pub mod Capability {
	use super::*;

	/// Whether one canonical descriptor row belongs to `Capability`.
	///
	/// Attribution is derived from the descriptor's own `Capability` column,
	/// the single IPC route-tier owner (`Common::IPC::Channel::Route::Tier`)
	/// for wire members and handler wires, or the canonical capability name in
	/// a `Surface` family member; no hand-maintained per-capability row list
	/// exists.
	pub fn Matches(Capability: &str, Row: &SurfaceDescriptor) -> bool {
		if Row.Body.Capability == Capability
			|| Row.Body.Capability == format!("Tier{Capability}")
		{
			return true;
		}

		if Row.Body.Family.starts_with("Surface")
			&& Row.Body.Member.contains(Capability)
		{
			return true;
		}

		Capability_Of_Wire(&Row.Body.Member)
			.or_else(|| Capability_Of_Wire(&Row.Body.Shape))
			.map(|Each| Each == Capability)
			.unwrap_or(false)
	}

	fn Capability_Of_Wire(Wire: &str) -> Option<&'static str> {
		let Prefix = Wire
			.split(|Each: char| Each == ':' || Each == '.')
			.next()
			.unwrap_or("");

		let Exact = Common::IPC::Channel::Route::Tier
			.iter()
			.find(|(Name, _)| *Name == Prefix)
			.map(|(_, Capability)| *Capability);

		if Exact.is_some() {
			return Exact;
		}

		Common::IPC::Channel::Route::Tier
			.iter()
			.filter(|(Name, _)| !Name.is_empty() && Wire.starts_with(*Name))
			.max_by_key(|(Name, _)| Name.len())
			.map(|(_, Capability)| *Capability)
	}

	/// Every canonical descriptor row for `Capability`, in generated order.
	pub fn Rows(Capability: &str) -> Vec<SurfaceDescriptor> {
		All_Rows()
			.iter()
			.filter(|Row| Matches(Capability, Row))
			.cloned()
			.collect()
	}

	/// The capability rows as canonical typed `Row<SurfaceKind>` instances.
	pub fn Instances(Capability: &str) -> Vec<SurfaceDescriptor> {
		Rows(Capability)
	}

	/// Validate every capability instance through the one Surface validator.
	pub fn Validate(Capability: &str) -> Result<usize, String> {
		let List = Rows(Capability);

		if List.is_empty() {
			return Err(format!(
				"capability `{Capability}`: no SurfaceDescriptor rows"
			));
		}

		for Row in &List {
			Common::Surface::Validate::Notice_Row(Row)?;
		}

		Ok(List.len())
	}

	/// The canonical `ContainerGraph` for one capability: resolved container
	/// references for the rows and their owner targets, plus the `Owns` link
	/// rows.
	pub fn Graph(Capability: &str) -> Common::Notice::ContainerGraph {
		let List = Rows(Capability);

		let mut Containers: Vec<Common::Notice::ContainerRef> = List
			.iter()
			.map(|Row| {
				Common::Notice::ContainerRef::Resolved(
					Row.NoticeID.clone(),
					String::from("SurfaceDescriptor"),
				)
			})
			.collect();

		let mut Owners: BTreeSet<String> = BTreeSet::new();

		for Row in &List {
			if !Row.Body.Owner.is_empty() {
				Owners.insert(format!("Owner/{}", Row.Body.Owner));
			}
		}

		for Owner in Owners {
			Containers.push(Common::Notice::ContainerRef::Resolved(
				Owner,
				String::from("Owner"),
			));
		}

		let Links: Vec<Common::Notice::LinkRow> = List
			.iter()
			.filter(|Row| !Row.Body.Owner.is_empty())
			.map(|Row| {
				Common::Notice::Link::<Common::Notice::Owns>::New(
					Row.NoticeID.clone(),
					format!("Owner/{}", Row.Body.Owner),
					Row.Body.Owner.clone(),
				)
				.Body
			})
			.collect();

		Common::Notice::ContainerGraph { Containers, Links }
	}

	/// Measurement over the capability rows.
	pub fn Measurement(
		Capability: &str,
	) -> Common::Surface::Measurement::Struct {
		let Bodies: Vec<Common::Surface::Descriptor::Struct> =
			Rows(Capability).into_iter().map(|Row| Row.Body).collect();

		Common::Surface::Measurement::Struct::Count(&Bodies)
	}
}

//! # LibraryMountain::Surface::Projection: legacy row-family queries projected from the canonical SurfaceDescriptor rows
//!
//! ## Contract
//!
//! - `MainThreadOwnership::{Rows, Row}`: ownership queries projected from the
//!   canonical `SurfaceDescriptor` rows of kind `MainThreadProtocol`
//!   (`crate::Generated_Transport_SurfaceDescriptor::By_Kind(Kind::Enum::MainThreadProtocol)`),
//!   keyed by `Shape.Member`, `$method`, bare method and wire name; a key that
//!   maps to two different ownership contracts is omitted so ambiguous bare
//!   names never silently choose a shape. No ownership table is stored.
//! - `EffectClaims::{Rows, All, Claims, Kinds, Matches, Claimed, Domain}`: claim
//!   queries projected from the canonical `SurfaceDescriptor` rows of kind
//!   `Effect` (shape = domain, member = `<method>:<kind>`). No claim table is
//!   stored.
//! - `MUST` project only from the generated SurfaceDescriptor rows; deleting the
//!   superseded `Generated/Rest/MainThreadOwnership.rs` and
//!   `Generated/Rest/EffectClaims.rs` tables must not change any lookup result.
//!
//! ## Limits
//!
//! - In-memory projection cached once per process (`LazyLock`); the rows are
//!   generated at compile time, so the cache never goes stale at runtime.
//! - Alias collisions are omitted exactly like the superseded ownership emitter.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Deref;
use std::sync::LazyLock;

use Common::Surface::{Descriptor, Kind};

/// One projected ownership row: `(key, owner, raw_relay, mountain_forward, side_effect)`.
type OwnershipRow = (&'static str, &'static str, bool, bool, &'static str);

/// One projected claim row: `(domain, method, kind)`.
type ClaimRow = (&'static str, &'static str, &'static str);

/// MainThread ownership projected from the canonical SurfaceDescriptor rows.
pub mod MainThreadOwnership {
	use super::*;

	static ROWS: LazyLock<Vec<OwnershipRow>> = LazyLock::new(Build_Rows);

	/// Every projected ownership row sorted by key.
	pub fn Rows() -> &'static [OwnershipRow] { ROWS.as_slice() }

	/// Look up the projected ownership contract by wire method (`Shape.Method`,
	/// `$method`, bare method or wire name).
	pub fn Row(Method:&str) -> Option<(&'static str, bool, bool, &'static str)> {
		ROWS
			.binary_search_by(|Each| Each.0.cmp(Method))
			.ok()
			.map(|Index| {
				let Each = ROWS[Index];
				(Each.1, Each.2, Each.3, Each.4)
			})
	}

	fn Build_Rows() -> Vec<OwnershipRow> {
		let mut Aliases:BTreeMap<String, (String, bool, bool, String)> = BTreeMap::new();

		let mut Ambiguous:BTreeSet<String> = BTreeSet::new();

		for Each in
			crate::Generated_Transport_SurfaceDescriptor::By_Kind(Kind::Enum::MainThreadProtocol)
		{
			let RawRelay = Each.Owner == "StockRenderer";

			let MountainForward = !RawRelay;

			let SideEffect = match Each.EffectPolicy.as_str() {
				"None" | "" => String::new(),

				Other => Other.to_string(),
			};

			let Value = (Each.Owner.clone(), RawRelay, MountainForward, SideEffect);

			let Shape = Each.Shape.clone();

			let Member = Each.Member.clone();

			let Wire = Wire_Of(&Each);

			let Mut_Keys = vec![
				format!("{Shape}.{Member}"),
				Member.clone(),
				Member.strip_prefix('$').unwrap_or(&Member).to_string(),
				Wire,
			];

			for Key in Mut_Keys {
				Insert_Alias(&mut Aliases, &mut Ambiguous, Key, &Value);
			}
		}

		for Key in &Ambiguous {
			Aliases.remove(Key);
		}

		let mut Out:Vec<OwnershipRow> = Aliases
			.into_iter()
			.map(|(Key, (Owner, RawRelay, MountainForward, SideEffect))| {
				let Key_Static:&'static str = Box::leak(Key.into_boxed_str());

				let Owner_Static:&'static str = Box::leak(Owner.into_boxed_str());

				let SideEffect_Static:&'static str = Box::leak(SideEffect.into_boxed_str());

				(Key_Static, Owner_Static, RawRelay, MountainForward, SideEffect_Static)
			})
			.collect();

		Out.sort_by(|Left, Right| Left.0.cmp(Right.0));

		Out
	}

	fn Wire_Of(Row:&Descriptor::Struct) -> String {
		let Prefix = format!("{}.{}(", Row.Shape, Row.Member);

		if let Some(Rest) = Row.TypeSignature.strip_prefix(&Prefix) {
			if let Some((Wire, _)) = Rest.split_once(')') {
				if !Wire.is_empty() && !Wire.contains(' ') {
					return Wire.to_string();
				}
			}
		}

		String::new()
	}

	fn Insert_Alias(
		Aliases:&mut BTreeMap<String, (String, bool, bool, String)>,

		Ambiguous:&mut BTreeSet<String>,

		Key:String,

		Value:&(String, bool, bool, String),
	) {
		if Key.is_empty() || Ambiguous.contains(&Key) {
			return;
		}

		match Aliases.get(&Key) {
			None => {
				Aliases.insert(Key, Value.clone());
			},

			Some(Existing) if Existing == Value => {},

			Some(_) => {
				Aliases.remove(&Key);

				Ambiguous.insert(Key);
			},
		}
	}
}

/// Effect claims projected from the canonical SurfaceDescriptor rows.
pub mod EffectClaims {
	use super::*;

	static ROWS: LazyLock<Vec<ClaimRow>> = LazyLock::new(Build_Rows);

	static CLAIMS: LazyLock<BTreeMap<&'static str, &'static [&'static str]>> =
		LazyLock::new(Build_Claims);

	static KINDS: LazyLock<BTreeMap<&'static str, &'static [(&'static str, &'static str)]>> =
		LazyLock::new(Build_Kinds);

	/// Every projected claim row sorted by `(domain, method, kind)`.
	pub fn All() -> &'static [ClaimRow] { ROWS.as_slice() }

	/// The projected claim rows as a value that dereferences to the slice and
	/// iterates by value, preserving the superseded `Rows` table call sites.
	#[derive(Clone, Copy, Debug, Default)]
	pub struct Rows_Ref;

	impl Deref for Rows_Ref {
		type Target = [ClaimRow];

		fn deref(&self) -> &[ClaimRow] { All() }
	}

	impl IntoIterator for Rows_Ref {
		type Item = &'static ClaimRow;

		type IntoIter = std::slice::Iter<'static, ClaimRow>;

		fn into_iter(self) -> Self::IntoIter { All().iter() }
	}

	/// Every projected claim row sorted by `(domain, method, kind)`.
	pub const Rows: Rows_Ref = Rows_Ref;

	/// The exact methods `Domain` claims.
	pub fn Claims(Domain:&str) -> &'static [&'static str] {
		CLAIMS.get(Domain).copied().unwrap_or(&[])
	}

	/// The `(method, kind)` claims `Domain` makes.
	pub fn Kinds(Domain:&str) -> &'static [(&'static str, &'static str)] {
		KINDS.get(Domain).copied().unwrap_or(&[])
	}

	/// Whether `Domain` claims `MethodName` under its claim kind.
	pub fn Matches(Domain:&str, MethodName:&str) -> bool {
		Kinds(Domain)
			.iter()
			.any(|(Method, Kind)| match *Kind {
				"Exact" => *Method == MethodName,

				"Prefix" => MethodName.starts_with(Method),

				"Suffix" => MethodName.ends_with(Method),

				"Gate" => true,

				_ => false,
			})
	}

	/// Whether any domain claims `MethodName`.
	pub fn Claimed(MethodName:&str) -> bool {
		All().iter().any(|(_, Method, Kind)| match *Kind {
			"Exact" => *Method == MethodName,

			"Prefix" => MethodName.starts_with(Method),

			"Suffix" => MethodName.ends_with(Method),

			"Gate" => true,

			_ => false,
		})
	}

	/// The first domain whose claim accepts `MethodName`.
	pub fn Domain(MethodName:&str) -> Option<&'static str> {
		All().iter().find_map(|(Domain, Method, Kind)| match *Kind {
			"Exact" if *Method == MethodName => Some(*Domain),

			"Prefix" if MethodName.starts_with(Method) => Some(*Domain),

			"Suffix" if MethodName.ends_with(Method) => Some(*Domain),

			_ => None,
		})
	}

	fn Build_Rows() -> Vec<ClaimRow> {
		let mut Out:Vec<ClaimRow> = Vec::new();

		for Each in crate::Generated_Transport_SurfaceDescriptor::By_Kind(Kind::Enum::Effect) {
			let Domain:&'static str = Box::leak(Each.Shape.clone().into_boxed_str());

			let (Method, ClaimKind) = match Each.Member.rsplit_once(':') {
				Some((Method, ClaimKind)) => (Method.to_string(), ClaimKind.to_string()),

				None => (Each.Member.clone(), "Exact".to_string()),
			};

			let Method:&'static str = Box::leak(Method.into_boxed_str());

			let ClaimKind:&'static str = Box::leak(ClaimKind.into_boxed_str());

			Out.push((Domain, Method, ClaimKind));
		}

		Out.sort();

		Out.dedup();

		Out
	}

	fn Build_Claims() -> BTreeMap<&'static str, &'static [&'static str]> {
		let mut Grouped:BTreeMap<&'static str, Vec<&'static str>> = BTreeMap::new();

		for (Domain, Method, Kind) in All() {
			if *Kind == "Exact" {
				Grouped.entry(*Domain).or_default().push(*Method);
			}
		}

		Grouped
			.into_iter()
			.map(|(Domain, Methods)| (Domain, Box::leak(Methods.into_boxed_slice())))
			.collect()
	}

	fn Build_Kinds() -> BTreeMap<&'static str, &'static [(&'static str, &'static str)]> {
		let mut Grouped:BTreeMap<&'static str, Vec<(&'static str, &'static str)>> =
			BTreeMap::new();

		for (Domain, Method, Kind) in All() {
			Grouped.entry(*Domain).or_default().push((*Method, *Kind));
		}

		Grouped
			.into_iter()
			.map(|(Domain, Kinds)| (Domain, Box::leak(Kinds.into_boxed_slice())))
			.collect()
	}
}

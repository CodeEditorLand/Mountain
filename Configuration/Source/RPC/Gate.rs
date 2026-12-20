//! # Mountain::RPC::Gate: generated RPC route gate
//!
//! ## Contract
//!
//! - `Summary`: route-gate report with `Dispatch_Total`, `Dispatch_Resolved`,
//!   `Dispatch_Unresolved`, `Gap_Total`, `Gap_Expected`, `Gap_Missing`,
//!   `Passthrough_Total`, `Passthrough_Classified`, `Passthrough_Unclassified`
//!   and `Silent`.
//! - `Lookup`: resolution port over a generated table set; the production
//!   `Generated_Lookup` resolves dispatch rows through `Find_Dispatch`,
//!   `Dispatch_Method`, `Dispatch::Resolve` and `Dispatch::Resolve_Method`, and
//!   gap rows through `Find_Gap`, `Gap_Shape`, `Gap_Known` and the same
//!   adapter.
//! - `Evaluate(Input, Lookup) -> Summary`: counts every dispatch row that
//!   resolves, checks the three explicit gap shapes
//!   (`MainThreadInteractiveShape`, `MainThreadMeteredConnectionShape`,
//!   `MainThreadThemingShape`), counts every `Provider: "Passthrough"` row
//!   against the Water route partition, and records the silent-null scan.
//! - `Report(MountainRoot, WaterDir) -> Result<Summary, String>`: builds the
//!   input from the compiled `Generated::RPC` and `Generated::Index::Surfaces`
//!   tables, reads the Water route partition (`<WaterDir>/Coverage.json`
//!   `route`: `observed` union `policySkipped` union `unobservable` union
//!   `control`) as the single classification owner, scans every `*.rs` under
//!   `Configuration/Source` with `Store::Discard::Scan_Source`, and evaluates
//!   the gate.
//! - `Check(MountainRoot, WaterDir) -> Result<String, String>`: hard gate;
//!   returns the exact counts on success and refuses with the same counts when
//!   any dispatch row is unresolved, any gap shape is missing, any
//!   `Passthrough` row is unclassified, or `Silent != 0`.
//! - `MUST NOT` hand-parse generated Rust tables: rows come from the compiled
//!   generated modules, the classification comes from the Water route
//!   partition, and silent nulls come from `Store::Discard::Scan_Source`.
//!
//! ## Limits
//!
//! - Classification is per surface name and reads the Water route partition;
//!   Mountain keeps no local classification ledger.
//! - `Silent` covers `Configuration/Source` only, not `Configuration/Generated`
//!   (Water-owned) or `Configuration/Build.rs`.
//! - Only compiled with `Water_Generated`; the module is absent otherwise.

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use crate::{
	Generated::{
		Index::Surfaces::{Row as Surface_Row, SURFACES},
		RPC::{
			DISPATCH,
			DISPATCH_COUNT,
			Dispatch as Dispatch_Row,
			Dispatch_Method,
			Find_Dispatch,
			Find_Gap,
			GAP_COUNT,
			GAPS,
			Gap,
			Gap_Known,
			Gap_Shape,
		},
	},
	RPC::Dispatch as Adapter,
};

/// Expected dispatch row count from the generated RPC table.
pub const EXPECTED_DISPATCH:usize = 565;

/// Expected explicit gap shapes as `(surface, shape)` pairs.
pub const EXPECTED_GAPS:[(&str, &str); 3] = [
	("ExtHostRPC/MainThreadInteractiveShape", "MainThreadInteractiveShape"),

	(
		"ExtHostRPC/MainThreadMeteredConnectionShape",

		"MainThreadMeteredConnectionShape",
	),

	("ExtHostRPC/MainThreadThemingShape", "MainThreadThemingShape"),
];

/// Route-gate report counts and failing rows.
#[derive(Clone, Debug, Default)]
pub struct Summary {

	/// Number of generated dispatch rows inspected.
	pub Dispatch_Total:usize,

	/// Number of dispatch rows that resolved through every lookup path.
	pub Dispatch_Resolved:usize,

	/// Dispatch rows that failed resolution (`Shape/Method`).
	pub Dispatch_Unresolved:Vec<String>,

	/// Number of generated gap rows inspected.
	pub Gap_Total:usize,

	/// Number of expected explicit gap shapes.
	pub Gap_Expected:usize,

	/// Expected gap shapes with no explicit gap row.
	pub Gap_Missing:Vec<String>,

	/// Number of `Provider: "Passthrough"` rows in `Generated/Surfaces.rs`.
	pub Passthrough_Total:usize,

	/// Number of `Passthrough` rows classified in the ledger.
	pub Passthrough_Classified:usize,

	/// `Passthrough` rows missing a ledger classification.
	pub Passthrough_Unclassified:Vec<String>,

	/// Raw `Ok(Value::Null)` / `Ok(json!(null))` count in `DispatchMatch.rs`.
	pub Silent:usize,
}

impl Summary {

	/// Whether every route-gate condition holds.
	pub fn Passed(&self) -> bool {
		self.Dispatch_Total > 0
			&& self.Dispatch_Total == self.Dispatch_Resolved
			&& self.Dispatch_Unresolved.is_empty()

			&& self.Gap_Total == self.Gap_Expected
			&& self.Gap_Missing.is_empty()

			&& self.Passthrough_Unclassified.is_empty()

			&& self.Silent == 0
	}

	/// Deterministic one-line detail with every count.
	pub fn Detail(&self) -> String {
		format!(
			"dispatch {}/{} resolved (unresolved {}); gaps {}/{} explicit \
			 (missing {}); passthrough {}/{} classified (unclassified {}); \
			 silent {}",
			self.Dispatch_Resolved,

			self.Dispatch_Total,

			self.Dispatch_Unresolved.len(),

			self.Gap_Total,

			self.Gap_Expected,

			self.Gap_Missing.len(),

			self.Passthrough_Classified,

			self.Passthrough_Total,

			self.Passthrough_Unclassified.len(),

			self.Silent,
		)
	}
}

/// Resolution port used by `Evaluate` so tests can prove failure modes.
pub trait Lookup {

	/// Whether `Row` resolves through every generated dispatch lookup path.
	fn Resolves_Dispatch(&self, Row:&Dispatch_Row) -> bool;

	/// Whether `Row` resolves as an explicit gap through every gap lookup path.
	fn Resolves_Gap(&self, Row:&Gap) -> bool;
}

/// Input tables for `Evaluate`.
pub struct Input<'a> {

	/// Generated dispatch rows.
	pub Dispatch:&'a [Dispatch_Row],

	/// Expected dispatch row count.
	pub Dispatch_Expected:usize,

	/// Generated gap rows.
	pub Gaps:&'a [Gap],

	/// Generated surface rows.
	pub Surfaces:&'a [Surface_Row],

	/// Explicitly classified surface names.
	pub Classified:&'a BBTreeSet<String>,

	/// Silent-null scan count.
	pub Silent:usize,
}

/// Production lookup backed by the compiled generated tables and adapter.
struct Generated_Lookup;

impl Lookup for Generated_Lookup {

	fn Resolves_Dispatch(&self, Row:&Dispatch_Row) -> bool {
		let By_Surface = Find_Dispatch(Row.Surface).is_some_and(|Found| {
			Found.Surface == Row.Surface
				&& Found.Shape == Row.Shape
				&& Found.Method == Row.Method
		});

		if !By_Surface {
			return false;
		}

		let By_Pair =
			Dispatch_Method(Row.Shape, Row.Method).is_some_and(|Found| {
				Found.Surface == Row.Surface
					&& Found.Shape == Row.Shape
					&& Found.Method == Row.Method
			});

		if !By_Pair {
			return false;
		}

		let Resolved = matches!(
			Adapter::Resolve(Row.Surface),

			Adapter::Outcome::Handler { Dispatch: Some(Found), .. }
				if Found.Surface == Row.Surface
					&& Found.Shape == Row.Shape
					&& Found.Method == Row.Method
		);

		let Resolved_Method = matches!(
			Adapter::Resolve_Method(Row.Shape, Row.Method),

			Adapter::Outcome::Handler { Dispatch: Some(Found), .. }
				if Found.Surface == Row.Surface
					&& Found.Shape == Row.Shape
					&& Found.Method == Row.Method
		);

		Resolved && Resolved_Method
	}

	fn Resolves_Gap(&self, Row:&Gap) -> bool {
		let By_Surface = Find_Gap(Row.Surface).is_some_and(|Found| {
			Found.Surface == Row.Surface
				&& Found.Shape == Row.Shape
				&& Found.Reason == Row.Reason
		});

		let By_Shape = Gap_Shape(Row.Shape).is_some_and(|Found| {
			Found.Surface == Row.Surface
				&& Found.Shape == Row.Shape
				&& Found.Reason == Row.Reason
		});

		if !By_Surface || !By_Shape || !Gap_Known(Row.Surface) {
			return false;
		}

		let Resolved = matches!(
			Adapter::Resolve(Row.Surface),

			Adapter::Outcome::Gap(Found)
				if Found.Surface == Row.Surface
					&& Found.Shape == Row.Shape
					&& Found.Reason == Row.Reason
		);

		let Resolved_Method = matches!(
			Adapter::Resolve_Method(Row.Shape, "$missing"),

			Adapter::Outcome::Gap(Found)
				if Found.Surface == Row.Surface
					&& Found.Shape == Row.Shape
					&& Found.Reason == Row.Reason
		);

		Resolved && Resolved_Method
	}
}

/// Evaluates the route gate over `Input` using `Lookup`.
pub fn Evaluate<L:Lookup>(Input:&Input, Lookup:&L) -> Summary {

	let mut Summary =
		Summary { Gap_Expected:EXPECTED_GAPS.len(), ..Default::default() };

	for Row in Input.Dispatch {
		Summary.Dispatch_Total += 1;

		if Lookup.Resolves_Dispatch(Row) {
			Summary.Dispatch_Resolved += 1;
		} else {
			Summary
				.Dispatch_Unresolved
				.push(format!("{}/{}", Row.Shape, Row.Method));
		}
	}

	if Input.Dispatch_Expected != Summary.Dispatch_Total {
		Summary.Dispatch_Unresolved.push(format!(
			"count {} != {}",

			Summary.Dispatch_Total, Input.Dispatch_Expected
		));
	}

	Summary.Gap_Total = Input.Gaps.len();

	for (Surface, Shape) in EXPECTED_GAPS {
		let Found = Input.Gaps.iter().find(|Row| {
			Row.Surface == Surface
				&& Row.Shape == Shape
				&& !Row.Reason.is_empty()
		});

		match Found {
			Some(Row) if Lookup.Resolves_Gap(Row) => {},

			_ => Summary.Gap_Missing.push(Surface.to_string()),
		}
	}

	for Row in Input.Surfaces {
		if Row.Provider != "Passthrough" {
			continue;
		}

		Summary.Passthrough_Total += 1;

		if Input.Classified.contains(Row.Surface) {
			Summary.Passthrough_Classified += 1;
		} else {
			Summary.Passthrough_Unclassified.push(Row.Surface.to_string());
		}
	}

	Summary.Silent = Input.Silent;

	Summary
}

/// Reads the Water route partition (`<WaterDir>/Coverage.json` `route`).
///
/// A `Passthrough` row is classified only when the route partition classifies
/// it (`observed`, `policySkipped`, `unobservable` or `control`); the route
/// partition is the single owner of that decision and Mountain keeps no local
/// ledger.
pub(crate) fn Route_Classified(
	WaterDir:&Path,
) -> Result<BBTreeSet<String>, String> {

	let Path = WaterDir.join("Coverage.json");

	let Text = std::fs::read_to_string(&Path).map_err(|Error| {
		format!("mountain_route: {}: {Error}", Path.display())
	})?;

	let Value:Value = serde_json::from_str(&Text).map_err(|Error| {
		format!("mountain_route: {}: {Error}", Path.display())
	})?;

	let Route =
		Value.get("route").and_then(Value::as_object).ok_or_else(|| {
			format!(
				"mountain_route: {}: missing route partition",

				Path.display()
			)
		})?;

	let mut Classified = BBTreeSet::new();

	for Key in ["observed", "policySkipped", "unobservable", "control"] {
		let Items =
			Route.get(Key).and_then(Value::as_array).ok_or_else(|| {
				format!(
					"mountain_route: {}: route.{} missing",

					Path.display(),

					Key
				)
			})?;

		for Item in Items {
			if let Some(Name) = Item.as_str() {
				if !Name.is_empty() {
					Classified.insert(Name.to_string());
				}
			}
		}
	}

	Ok(Classified)
}

/// Recursively collects every `*.rs` file under `Dir` into `Out`.
fn Rust_Files(Dir:&Path, Out:&mut Vec<std::path::PathBuf>) {

	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		if Path.is_dir() {
			Rust_Files(&Path, Out);
		} else if Path.extension().and_then(|Ext| Ext.to_str()) == Some("rs") {
			Out.push(Path);
		}
	}
}

/// Sums the silent-null scan over every `*.rs` under `Source`.
pub(crate) fn Scan_Tree(Source:&Path) -> Result<Store::Discard::Scan, String> {

	let mut Files = Vec::new();

	Rust_Files(Source, &mut Files);

	Files.sort();

	let mut Total = Store::Discard::Scan::default();

	for Path in Files.iter() {
		let Text = std::fs::read_to_string(Path).map_err(|Error| {
			format!("mountain_route: {}: {Error}", Path.display())
		})?;

		let Scan = Store::Discard::Scan_Source(&Text).map_err(|Error| {
			format!("mountain_route: {}: {Error}", Path.display())
		})?;

		Total.Silent += Scan.Silent;

		Total.Typed += Scan.Typed;
	}

	Ok(Total)
}

/// Builds the route-gate summary from the compiled generated artifacts.
///
/// # Errors
///
/// Returns an error when the Water route partition is missing or malformed, a
/// source file under `Configuration/Source` is unreadable, or `Scan_Source`
/// refuses it.
pub fn Report(MountainRoot:&Path, WaterDir:&Path) -> Result<Summary, String> {

	let Configuration = MountainRoot.join("Configuration");

	if DISPATCH_COUNT != DISPATCH.len() {
		return Err(format!(
			"mountain_route: DISPATCH_COUNT {} != rows {}",

			DISPATCH_COUNT,

			DISPATCH.len()
		));
	}

	if GAP_COUNT != GAPS.len() {
		return Err(format!(
			"mountain_route: GAP_COUNT {} != rows {}",

			GAP_COUNT,

			GAPS.len()
		));
	}

	let Classified = Route_Classified(WaterDir)?;

	let Scan = Scan_Tree(&Configuration.join("Source"))?;

	let Input = Input {
		Dispatch:DISPATCH,

		Dispatch_Expected:EXPECTED_DISPATCH,

		Gaps:GAPS,

		Surfaces:SURFACES,

		Classified:&Classified,

		Silent:Scan.Silent,
	};

	Ok(Evaluate(&Input, &Generated_Lookup))
}

/// Hard route gate: returns the exact counts when green, refuses otherwise.
///
/// # Errors
///
/// Returns the `Report` error or the refusal detail with every count.
pub fn Check(MountainRoot:&Path, WaterDir:&Path) -> Result<String, String> {

	let Summary = Report(MountainRoot, WaterDir)?;

	if Summary.Passed() {
		Ok(Summary.Detail())
	} else {
		Err(format!("mountain_route refused: {}", Summary.Detail()))
	}
}

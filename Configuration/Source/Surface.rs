//! # Surface: the derived tables, each a store and a walker
//!
//! ## Contract
//!
//! - `Table_Module!(<Name>)`: declares `pub mod <Name>` and includes
//!   `Generated/Rest/<Name>.rs` with `non_upper_case_globals` allowed.
//! - `Table!`: expands a table's rows into `TABLE`, `DIGEST`, `COUNT`, `ALL`,
//!   `Walk` and the lookup selected by `Lookup`.
//! - `Table_Lookup!`: emits `Known`, `Find`, `For` or nothing for `None`.
//! - `MUST` take every table row from the generated store, never a handwritten
//!   list.
//! - Refuses a missing generated file at compile time (mechanism: `include!`).
//!
//! ## Limits
//!
//! - Does not derive rows or verify a digest; the build script writes
//!   `Generated/Rest/<Name>.rs`, and the settlement loop folds the expanded
//!   text back (`Fold_Registry`) until the set settles.

/// # Forward pass: the table walker
///
/// A `Generated/Rest/<Name>.rs` file is a store (`Rows`) plus this walker:
/// `Table!` expands the rows into `TABLE`, `DIGEST`, `COUNT`, `ALL`, `Walk` and
/// the lookup selected by `Lookup` (`Known` / `Find` / `For` / `None`).
macro_rules! Table {

	(
		Table = $Table:ident,

		Tuple = $Tuple:ty,

		Digest = $Digest:literal,

		Lookup = $Lookup:ident,

		Rows = [ $( ( $($Cell:expr),+ ) ),* $(,)? ] $(,)?
	) => {
		pub const TABLE:&str = stringify!($Table);

		pub const DIGEST:&str = $Digest;

		pub const COUNT:usize = ALL.len();

		pub const ALL:&[$Tuple] = &[ $( ( $($Cell),+ ) ),* ];

		/// Visit every row of the store.
		pub fn Walk(Mut:&mut impl FnMut(&'static $Tuple)) {
			for Each in ALL {
				Mut(Each);
			}
		}

		Table_Lookup!($Lookup);
	};
}

/// The lookup a table's walker exposes, selected by the `Lookup` field.
macro_rules! Table_Lookup {
	(Known) => {
		/// Returns `true` when any row's first field equals `Key`.
		pub fn Known(Key:&str) -> bool {
			ALL.iter().any(|(Each, ..)| *Each == Key)
		}
	};

	(Find) => {
		/// Returns the first row whose first field equals `Service`.
		pub fn Find(
			Service:&str,
		) -> Option<&'static (&'static str, usize, usize, usize, usize)> {
			ALL.iter().find(|Each| Each.0 == Service)
		}
	};

	(For) => {
		/// Yields every row whose first field equals `Command`.
		pub fn For(
			Command:&str,
		) -> impl Iterator<
			Item = &'static (
				&'static str,
				&'static str,
				&'static str,
				&'static str,
			),
		> {
			ALL.iter().filter(move |Each| Each.0 == Command)
		}
	};

	(None) => {};
}

/// Declare one table module: `Generated/Rest/<Name>.rs` included under a
/// `#![allow(non_upper_case_globals)]` module of the same name.
macro_rules! Table_Module {
	($Name:ident) => {
		pub mod $Name {
			#![allow(non_upper_case_globals)]

			include!(concat!("../Generated/Rest/", stringify!($Name), ".rs"));
		}
	};
}

// Only `Freezes` is compiled through this macro (read by `InitializationData`);
// the other ledger tables (`Consumers`, `Schemas`, `Events`, `Mined`, ...) are
// generated into `Generated/Rest/` for the store and the gates and are not
// compiled here. Other `Generated/Rest/` tables that ARE compiled are included
// directly by their owners: `AgentDirectories`, `Constants`, `TauriConfig`,
// `Lifecycle`, `EffectClaims` in `Library.rs`; `Commands`/`Routes` in
// `Command/Registry.rs`; `EditorModel` in `Editor.rs`; `TrackModel` in
// `Track/Projection.rs`; `Environment` in `LandFixTier.rs`; `Terminals` in
// `Binary/Shutdown/Exit.rs`.
Table_Module!(Freezes);

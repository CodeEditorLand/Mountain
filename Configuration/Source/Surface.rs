//! # Surface: the derived tables, each a store and a walker
//!
//! ## Contract
//!
//! - `Table_Module!(<Name>)`: declares `pub mod <Name>` and includes
//!   `Generated/<Name>.rs` with `non_upper_case_globals` allowed.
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
//!   `Generated/<Name>.rs`, and the settlement loop folds the expanded text
//!   back (`Fold_Registry`) until the set settles.

/// # Forward pass: the table walker
///
/// A `Generated/<Name>.rs` file is a store (`Rows`) plus this walker: `Table!`
/// expands the rows into `TABLE`, `DIGEST`, `COUNT`, `ALL`, `Walk` and the
/// lookup selected by `Lookup` (`Known` / `Find` / `For` / `None`).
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

/// Declare one table module: `Generated/<Name>.rs` included under a
/// `#![allow(non_upper_case_globals)]` module of the same name.
macro_rules! Table_Module {

	($Name:ident) => {
		pub mod $Name {
			#![allow(non_upper_case_globals)]

			include!(concat!("Generated/", stringify!($Name), ".rs"));
		}
	};
}

Table_Module!(Services);

Table_Module!(Boundaries);

Table_Module!(Channels);

Table_Module!(Proxies);

Table_Module!(ExtensionPoints);

Table_Module!(StateFamilies);

Table_Module!(Menus);

Table_Module!(Settlement);

Table_Module!(Hosts);

Table_Module!(HostEntries);

Table_Module!(Capabilities);

Table_Module!(Events);

Table_Module!(Conditions);

Table_Module!(Extensions);

Table_Module!(Keybindings);

Table_Module!(Mined);

Table_Module!(Requirement);

Table_Module!(Hooks);

Table_Module!(Consumers);

Table_Module!(Schemas);

Table_Module!(Compositions);

Table_Module!(Selections);

Table_Module!(Rails);

Table_Module!(Subscriptions);

Table_Module!(Connections);

Table_Module!(Freezes);

Table_Module!(Locks);

Table_Module!(Views);

Table_Module!(Concepts);

Table_Module!(Columns);

Table_Module!(Filters);

Table_Module!(Listeners);

Table_Module!(Indexes);

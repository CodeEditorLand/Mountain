//! # Surface: the derived tables, each a store and a walker
//!
//! ## What this is
//!
//! One module per derived table (`Services`, `Boundaries`, `Channels`,
//! `Proxies`, `ExtensionPoints`, `StateFamilies`, `Menus`, `Settlement`,
//! `Hosts`, `HostEntries`, `Capabilities`, `Events`, `Conditions`,
//! `Extensions`, `Keybindings`, `Mined`, `Requirements`, `Hooks`,
//! `Consumers`, `Schemas`, `Compositions`, `Selections`, `Rails`,
//! `Subscriptions`), each included from `Generated/<Name>.rs`.
//!
//! Each `Generated/<Name>.rs` is a **store and a walker**: an unexpanded
//! `Table!` invocation holding the rows (the store) plus the walker that
//! expands them into `TABLE`, `DIGEST`, `COUNT`, `ALL`, `Walk` and the
//! table's lookup. The fully expanded form is written by the build script into
//! `Target` (`OUT_DIR/Expanded/<Name>.rs`), and the build script folds the
//! expanded text back (`Store::Emit::Fold_Registry`) until the set settles.
//!
//! ## Why it exists
//!
//! The derived surface lives in `Knowledge.redb`; the binary cannot read the
//! store at runtime. The build script derives the rows from the store, writes
//! them as templates beside the sources that include them, and the compiler's
//! macro expansion walks each template into the final constants — so the
//! `Generated` file is both the data and the code that turns it into items.
//!
//! ## What it refuses
//!
//! - A handwritten list: every row comes from the store; an absent store emits
//!   an empty store.
//! - A row whose `Digest` does not match the folded rows: the settlement loop
//!   fails with the file and the mismatch.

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
		pub fn Known(Key:&str) -> bool {
			ALL.iter().any(|(Each, ..)| *Each == Key)
		}
	};

	(Find) => {
		pub fn Find(
			Service:&str,
		) -> Option<&'static (&'static str, usize, usize, usize, usize)> {
			ALL.iter().find(|Each| Each.0 == Service)
		}
	};

	(For) => {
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

Table_Module!(Requirements);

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

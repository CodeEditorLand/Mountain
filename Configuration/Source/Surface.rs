//! # Surface: the derived tables, each a store and a walker
//!
//! ## What this is
//!
//! `Services`, `Boundaries`, `Channels`, `Proxies`, `ExtensionPoints`,
//! `StateFamilies`, `Menus` and `Settlement`: the generated tables of the
//! `Store::Service` rows (825 services: id, symbol, module, side,
//! dependents), the `Store::Boundary` rows (per service: schemas, channels,
//! proxies, holes), the `Store::Channel` rows (78 IPC channels: id, service,
//! module, side), the `Store::Proxy` rows (170 proxies: id, interface,
//! module, side), the `Store::ExtensionPoint` rows (53 extension points: id,
//! owner, module), the `Store::StateFamily` rows (350 state families: name,
//! module, members), the `Store::Menu` rows (593 menus: command, group, when,
//! module) and the settlement receipt (per file: rows, digest).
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

pub mod Services {

	#![allow(non_upper_case_globals)]

	include!("Generated/Services.rs");
}

pub mod Boundaries {

	#![allow(non_upper_case_globals)]

	include!("Generated/Boundaries.rs");
}

pub mod Channels {

	#![allow(non_upper_case_globals)]

	include!("Generated/Channels.rs");
}

pub mod Proxies {

	#![allow(non_upper_case_globals)]

	include!("Generated/Proxies.rs");
}

pub mod ExtensionPoints {

	#![allow(non_upper_case_globals)]

	include!("Generated/ExtensionPoints.rs");
}

pub mod StateFamilies {

	#![allow(non_upper_case_globals)]

	include!("Generated/StateFamilies.rs");
}

pub mod Menus {

	#![allow(non_upper_case_globals)]

	include!("Generated/Menus.rs");
}

pub mod Settlement {

	#![allow(non_upper_case_globals)]

	include!("Generated/Settlement.rs");
}

pub mod Hosts {

	#![allow(non_upper_case_globals)]

	include!("Generated/Hosts.rs");
}

pub mod HostEntries {

	#![allow(non_upper_case_globals)]

	include!("Generated/HostEntries.rs");
}

pub mod Capabilities {

	#![allow(non_upper_case_globals)]

	include!("Generated/Capabilities.rs");
}

pub mod Events {

	#![allow(non_upper_case_globals)]

	include!("Generated/Events.rs");
}

pub mod Conditions {

	#![allow(non_upper_case_globals)]

	include!("Generated/Conditions.rs");
}

pub mod Extensions {

	#![allow(non_upper_case_globals)]

	include!("Generated/Extensions.rs");
}

pub mod Keybindings {

	#![allow(non_upper_case_globals)]

	include!("Generated/Keybindings.rs");
}

pub mod Mined {

	#![allow(non_upper_case_globals)]

	include!("Generated/Mined.rs");
}

pub mod Requirements {
	#![allow(non_upper_case_globals)]

	include!("Generated/Requirements.rs");
}

pub mod Hooks {
	#![allow(non_upper_case_globals)]

	include!("Generated/Hooks.rs");
}

pub mod Consumers {
	#![allow(non_upper_case_globals)]

	include!("Generated/Consumers.rs");
}

pub mod Schemas {
	#![allow(non_upper_case_globals)]

	include!("Generated/Schemas.rs");
}

pub mod Compositions {
	#![allow(non_upper_case_globals)]

	include!("Generated/Compositions.rs");
}

pub mod Selections {
	#![allow(non_upper_case_globals)]

	include!("Generated/Selections.rs");
}

pub mod Rails {
	#![allow(non_upper_case_globals)]

	include!("Generated/Rails.rs");
}

pub mod Subscriptions {
	#![allow(non_upper_case_globals)]

	include!("Generated/Subscriptions.rs");
}

//! # LibraryMountain::Surface::Table_Module: table module macro

/// Declare one table module: `Generated/Rest/<Name>.rs` included under a
/// `#![allow(non_upper_case_globals)]` module of the same name.
macro_rules! Table_Module {
	($Name:ident) => {
		pub mod $Name {
			#![allow(non_upper_case_globals)]

			include!(concat!("../../Generated/Rest/", stringify!($Name), ".rs"));
		}
	};
}

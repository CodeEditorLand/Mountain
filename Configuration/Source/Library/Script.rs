//! # LibraryMountain::Script: compiled-script include macro

/// Include one compiled script from `OUT_DIR/<Path>.js`.
macro_rules! Script {

	($Path:literal) => {
		include_str!(concat!(env!("OUT_DIR"), "/", $Path, ".js"))
	};
}

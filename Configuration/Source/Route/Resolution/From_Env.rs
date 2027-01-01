//! # LibraryMountain::Route::Resolution::From_Env: environment route resolution

/// Resolves the route from the process environment.
///
/// # Errors
///
/// Returns the `From_Pairs` refusal naming the offending field.
pub fn Fn() -> Result<RouteRecordRow, String> {
	let mut Owned: BBTreeMap<&str, String> = BBTreeMap::new();

	for Key in Common::Domain::Route::Environment::ALL.iter().copied() {
		if let Some(Value) = Hosted::Environment::Read::String(Key) {
			if !Value.is_empty() {
				Owned.insert(Key, Value);
			}
		}
	}

	let Pairs: Vec<(&str, &str)> =
		Owned.iter().map(|(Key, Value)| (*Key, Value.as_str())).collect();

	super::From_Pairs::Fn(&Pairs)
}

use bbtree::unsync::BBTreeMap;

use crate::Route::Record::RouteRecordRow;

//! # Protocol::Delegation::Stat::Read::SubjectLookup: the function name that is the subject of one realisation.

/// The function name that is the subject of one realisation.
pub(crate) fn Fn(
	Table: &'static [(&'static str, &'static str)],

	Name: &str,
) -> Option<&'static str> {
	for (Each, Function) in Table {
		match *Each == Name {
			true => return Some(*Function),

			false => {},
		}
	}

	None
}

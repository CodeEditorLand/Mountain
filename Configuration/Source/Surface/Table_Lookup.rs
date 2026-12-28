//! # LibraryMountain::Surface::Table_Lookup: table lookup macro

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

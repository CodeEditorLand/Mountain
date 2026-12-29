//! # LibraryMountain::Surface::Table: the table walker macro

/// # Forward pass: the table walker
///
/// A `Generated/Rest/<Name>.rs` file is a store (packed columns plus
/// `Build_All`) plus this walker: `Table!` expands `Rows` into `TABLE`,
/// `DIGEST`, `COUNT`, `ALL`, `Walk` and the lookup selected by `Lookup`
/// (`Known` / `Find` / `For` / `None`). `Rows` is either the literal row list
/// or a `Build_All()` expression over the packed string pool and columns.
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

	(
		Table = $Table:ident,

		Tuple = $Tuple:ty,

		Digest = $Digest:literal,

		Lookup = $Lookup:ident,

		Rows = $Rows:expr $(,)?
	) => {
		pub const TABLE:&str = stringify!($Table);

		pub const DIGEST:&str = $Digest;

		pub const ALL:&[$Tuple] = &$Rows;

		pub const COUNT:usize = ALL.len();

		/// Visit every row of the store.
		pub fn Walk(Mut:&mut impl FnMut(&'static $Tuple)) {
			for Each in ALL {
				Mut(Each);
			}
		}

		Table_Lookup!($Lookup);
	};
}

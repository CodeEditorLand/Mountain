//! # LibraryMountain::Boundary::Summary::Passed: boundary pass predicate

#[cfg(feature = "Surface_Generated")]
impl super::BoundarySummaryRow {

	/// Whether every product-plane boundary condition holds.
	pub fn Passed(&self) -> bool {
		Common::Boundary::Report::Passed_Base::Fn(
			&self.Forbidden_Refs,

			&self.Research_Files,

			&self.Research_Deps,

			&self.Local_Ledgers,

			&self.Facades,

			self.Silent,

			self.Plane_Declared,
		) && self.Generated_Rows > 0
			&& self.Generated_Candidate_Rows == 0
	}
}

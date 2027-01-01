//! # LibraryMountain::Boundary::Summary::Detail: boundary detail line

#[cfg(feature = "Surface_Generated")]
impl super::BoundarySummaryRow {

	/// Deterministic one-line detail with every count.
	pub fn Detail(&self) -> String {
		format!(
			"{}; generated rows {} candidate {}; silent {}; plane {}",

			Common::Boundary::Report::Detail_Prefix::Fn(
				self.Files_Scanned,

				self.Forbidden_Refs.len(),

				self.Research_Files.len(),

				self.Research_Deps.len(),

				self.Local_Ledgers.len(),

				self.Facades.len(),
			),

			self.Generated_Rows,

			self.Generated_Candidate_Rows,

			self.Silent,

			self.Plane_Declared,
		)
	}
}

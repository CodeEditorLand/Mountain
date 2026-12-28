//! # LibraryMountain::Boundary::Summary::Detail: boundary detail line

#[cfg(feature = "Water_Generated")]
impl super::Struct {

	/// Deterministic one-line detail with every count.
	pub fn Detail(&self) -> String {
		format!(
			"{}; generated rows {} candidate {}; productTiles {} classified {} \
			 unpromoted {} corroborated {} promoted {} uncorroborated {}; \
			 unclassified {}; silent {}; plane {}",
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

			self.Switch_ProductTiles,

			self.Switch_Classified,

			self.Unpromoted_Generated_Rows,

			self.Switch_Corroborated,

			self.Switch_Promoted,

			self.Uncorroborated_ProductTiles.len(),

			self.Unclassified.len(),

			self.Silent,

			self.Plane_Declared,
		)
	}
}

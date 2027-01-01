//! # MountainComposition::Model::Emit::Track_Model_Render: Render the generated `TrackModel.rs` text for one lowered model: the

/// Render the generated `TrackModel.rs` text for one lowered model: the
/// documented `TrackModel.md` header followed by the lowered model and a final
/// newline.
pub(crate) fn Fn(
	Model:&Lower::Track::Pipeline::Emit::Struct::PipelineEmit,
) -> String {

	let Header = Store::Build::Emit::Header_Asset::Fn(TrackModel_Header_Text);

	let mut Out = Hosted::Text::Builder::TextBuilderRow::New();

	Out.Text(&Header).Text(&Model.Text).Line("");

	Out.Finish()
}

use crate::Model::Header::TrackModel_Header_Text::Const as TrackModel_Header_Text;

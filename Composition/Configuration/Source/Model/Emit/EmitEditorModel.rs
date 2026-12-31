//! # MountainComposition::Model::Emit::EmitEditorModel: Reads the `Editor` plan from `Knowledge.redb`, lowers it and writes

// ===========================================================================
// Editor model: the `Editor` plan is a record in `Knowledge.redb` (no JSON
// file). This script validates it and emits the macro invocation into
// `Generated/Rest/`, so `Source/Editor/Model.rs` is ordinary generated Rust and
// the consumer never reads the plan by itself.
//
// The schema check happens here rather than in the macro so a stale plan
// fails with the file name and the version it declared, which is the
// message a reader needs. The macro re-checks the version because it must
// also be safe when a caller feeds it a literal directly.
// ===========================================================================
/// Reads the `Editor` plan from `Knowledge.redb`, lowers it and writes
/// `Generated/Rest/EditorModel.rs`.
///
/// # Errors
///
/// Returns an error when `Lower::Lowering::Entry::Plan::Fn` rejects the plan or
/// the output cannot be written; an absent legacy store or `Editor` plan reuses
/// the committed module with a note.
pub(crate) fn Fn(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	let Dir = Generated();

	let Outputs = Cache::Editor_Outputs();

	// With the legacy store disabled the stage only reuses the existing
	// module; it must never hit or repair a record left by a legacy-enabled
	// run, so the cache is bypassed entirely on this non-emitting path.
	if !::Generator::Fact::Legacy::Fn() {
		Directives.Watch_Existing(&Knowledge.to_string_lossy());

		println!(
			"cargo:warning=store legacy disabled; reusing existing \
			 EditorModel.rs"
		);

		return Ok(());
	}

	Cache::Run_Flagged(
		Cache::EDITOR_STAGE,
		Knowledge,
		&Dir,
		&Outputs,
		Cache::Editor_Inputs,
		Directives,
		|Directives| {
			Directives.Watch_Existing(&Knowledge.to_string_lossy());

			let Plans = match Store::Build::Plan::Read(Knowledge) {
				Ok(Plans) => Plans,

				Err(Error) => {
					println!(
						"cargo:warning=Store plan `Editor` unavailable from \
						 Knowledge.redb ({Error}); reusing existing \
						 EditorModel.rs"
					);

					return Ok((0, false));
				},
			};

			let Some(Plan) = Plans.iter().find(|Each| Each.ID == "Editor")
			else {
				println!(
					"cargo:warning=Store plan `Editor` was absent from \
					 Knowledge.redb; reusing existing EditorModel.rs"
				);

				return Ok((0, false));
			};

			// The schema check and the expansion are one call, because both are
			// decisions about the plan rather than about building. They live in
			// the consumer library where a test exercises them; this script
			// knows only where the plan is and where the output goes.
			let Model = Lower::Lowering::Entry::Plan::Fn(&Plan.Text)
				.map_err(|Each| Each.to_string())?;

			let Header =
				Store::Build::Emit::Header_Asset::Fn(EditorModel_Header_Text);

			let mut Rendered = Hosted::Text::Builder::TextBuilderRow::New();

			Rendered.Text(&Header).Text(&Model).Line("");

			Out("EditorModel.rs", &Rendered.Finish())
				.map_err(|Each| Each.to_string())?;

			Ok((0, true))
		},
	)
	.map(|_| ())
	.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })
}

use std::path::{Path, PathBuf};

use Compositional::Build::Build::BuildBuild as Build;

use self::Fn as EmitEditorModel;
use crate::{
	Model::{
		Cache,
		Emit::{
			EmitTrackModel::Fn as EmitTrackModel,
			Track_Model_Render::Fn as Track_Model_Render,
			Track_Model_Text::Fn as Track_Model_Text,
		},
		Header::{
			EditorModel_Header_Text::Const as EditorModel_Header_Text,
			TrackModel_Header_Text::Const as TrackModel_Header_Text,
		},
		Verify::{
			VerifyChannelMirror::Fn as VerifyChannelMirror,
			VerifyClaims::Fn as VerifyClaims,
			VerifyProtocolAuthority::Fn as VerifyProtocolAuthority,
		},
	},
	Pipeline::{
		Emit_Route_Features::Fn as Emit_Route_Features,
		Generated::Fn as Generated,
		Out::Fn as Out,
		Prepare_Frontend::Fn as Prepare_Frontend,
		Require_Fact::Fn as Require_Fact,
		Run::Fn as Run,
		SourceGeneratedRoot::Const as SourceGeneratedRoot,
	},
};

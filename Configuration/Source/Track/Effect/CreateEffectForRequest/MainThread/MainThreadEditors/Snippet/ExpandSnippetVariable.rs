//! # CreateEffectForRequest::MainThread::Families::MainThreadEditors::Snippet::ExpandSnippetVariable: snippet variable expansion

/// Expands a snippet variable by name, or `None` when the variable is not
/// known or its context is unavailable.
pub fn Fn(
	Name: &str,

	Context: &SnippetContext::MainThreadEditorsSnippetContext,
) -> Option<String> {
	let Now = chrono::Local::now();

	Some(match Name {
		"TM_FILENAME" => Context.FileName(),

		"TM_FILENAME_BASE" => Context.FileBaseName(),

		"TM_DIRECTORY" => Context.Directory(),

		"TM_FILEPATH" | "RELATIVE_FILEPATH" => Context.Path(),

		"WORKSPACE_NAME" => Context.WorkspaceName(),

		"CURRENT_YEAR" => Now.format("%Y").to_string(),

		"CURRENT_YEAR_SHORT" => Now.format("%y").to_string(),

		"CURRENT_MONTH" => Now.format("%m").to_string(),

		"CURRENT_MONTH_NAME" => Now.format("%B").to_string(),

		"CURRENT_MONTH_NAME_SHORT" => Now.format("%b").to_string(),

		"CURRENT_DATE" => Now.format("%d").to_string(),

		"CURRENT_DAY_NAME" => Now.format("%A").to_string(),

		"CURRENT_DAY_NAME_SHORT" => Now.format("%a").to_string(),

		"CURRENT_HOUR" => Now.format("%H").to_string(),

		"CURRENT_MINUTE" => Now.format("%M").to_string(),

		"CURRENT_SECOND" => Now.format("%S").to_string(),

		"CURRENT_SECONDS_UNIX" => Now.timestamp().to_string(),

		"RANDOM" => format!("{:06}", rand::random::<u32>() % 1_000_000),

		"RANDOM_HEX" => format!("{:06x}", rand::random::<u32>() & 0xFF_FFFF),

		"UUID" => Hosted::Identity::UUID::Mint(),

		_ => return None,
	})
}

use super::super::SnippetContext;

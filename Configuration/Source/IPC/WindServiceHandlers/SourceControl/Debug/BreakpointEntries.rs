//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Debug::BreakpointEntries::Fn: BreakpointEntries

/// Parses a VS Code breakpoint list into Mountain's `BreakpointEntry`
/// records.
pub(crate) fn Fn(
	RawBreakpoints:&[Value],
) -> Vec<crate::ApplicationState::State::FeatureState::Runtime::Debug::BreakpointEntry::DebugBreakpointEntryRowType>{

	RawBreakpoints
		.iter()
		.filter_map(|Raw| {
			let ID = M!(Raw
				|> Key("id")
				|> Texted
				|> Map(str::to_string)
				|> Or_Else(|| M!(Raw
					|> Key("ID")
					|> Texted
					|> Map(str::to_string))))?;

			let Kind =
				M!(Alias_Text(Raw, "type", "kind", "source")).to_string();

			let URI = M!(Raw
				|> Key("uri")
				|> Texted
				|> Or_Else(|| M!(Raw
					|> Key("source")
					|> Child("uri")
					|> Texted))
				|> Default)
			.to_string();

			let Line = M!(Raw
				|> Key("lineNumber")
				|> Numbered
				|> Or_Else(|| M!(Raw
					|> Key("line")
					|> Numbered))
				|> Default);

			Some(
				crate::ApplicationState::State::FeatureState::Runtime::Debug::BreakpointEntry::DebugBreakpointEntryRowType {
					column:M!(Raw |> Key("column") |> Numbered),
					enabled:M!(Raw |> Key("enabled") |> Flagged |> Or(true)),
					id:ID,
					kind:Kind,
					line:Line,
					raw:Raw.clone(),
					uri:URI,
				},
			)
		})
		.collect()
}

use serde_json::Value;

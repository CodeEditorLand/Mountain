//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Runtime::Inspect: per-scope inspection

/// Resolves one configuration key across every layer and returns the vanilla
/// `InspectResult` shape, or `None` when the key is absent from every scope.
///
/// `EffectiveValue` precedence is language-scoped memory > workspaceFolder >
/// workspace > user > default, then base memory > workspaceFolder > workspace
/// > user > default.
pub(crate) fn Fn(
	Layers:&super::Layers::Layers,

	Key:&str,

	Language:Option<&str>,
) -> Option<InspectResult::DTOInspectResult> {

	let Layers = Layers.Normalized();

	let mut result_dto = InspectResult::DTOInspectResult::default();

	result_dto.DefaultValue =
		super::Lookup::Dotted(&Layers.Default, Key).cloned();

	result_dto.UserValue = super::Lookup::Dotted(&Layers.User, Key).cloned();

	result_dto.WorkSpaceValue =
		super::Lookup::Dotted(&Layers.Workspace, Key).cloned();

	result_dto.WorkSpaceFolderValue =
		super::Lookup::Dotted(&Layers.WorkspaceFolder, Key).cloned();

	result_dto.MemoryValue =
		super::Lookup::Dotted(&Layers.Memory, Key).cloned();

	if let Some(identifier) =
		Language.filter(|Identifier| !Identifier.is_empty())

	{
		result_dto.DefaultLanguageValue =
			super::super::Loading::LanguageValueFor(
				&Layers.Default,

				identifier,

				Key,
			);

		result_dto.UserLanguageValue = super::super::Loading::LanguageValueFor(
			&Layers.User,

			identifier,

			Key,
		);

		result_dto.WorkSpaceLanguageValue =
			super::super::Loading::LanguageValueFor(
				&Layers.Workspace,

				identifier,

				Key,
			);

		result_dto.WorkSpaceFolderLanguageValue =
			super::super::Loading::LanguageValueFor(
				&Layers.WorkspaceFolder,

				identifier,

				Key,
			);

		result_dto.MemoryLanguageValue =
			super::super::Loading::LanguageValueFor(
				&Layers.Memory,

				identifier,

				Key,
			);
	}

	let mut language_identifiers:Vec<String> = Vec::new();

	for layer in [
		&Layers.Default,

		&Layers.User,

		&Layers.Workspace,

		&Layers.WorkspaceFolder,

		&Layers.Memory,
	] {
		for identifier in
			super::super::Loading::LanguageIdentifiersFor(layer, Key)

		{
			if !language_identifiers.contains(&identifier) {
				language_identifiers.push(identifier);
			}
		}
	}

	if !language_identifiers.is_empty() {
		result_dto.LanguageIdentifiers = Some(language_identifiers);
	}

	result_dto.EffectiveValue = result_dto
		.MemoryLanguageValue
		.clone()
		.or_else(|| result_dto.WorkSpaceFolderLanguageValue.clone())
		.or_else(|| result_dto.WorkSpaceLanguageValue.clone())
		.or_else(|| result_dto.UserLanguageValue.clone())
		.or_else(|| result_dto.DefaultLanguageValue.clone())
		.or_else(|| result_dto.MemoryValue.clone())
		.or_else(|| result_dto.WorkSpaceFolderValue.clone())
		.or_else(|| result_dto.WorkSpaceValue.clone())
		.or_else(|| result_dto.UserValue.clone())
		.or_else(|| result_dto.DefaultValue.clone());

	if result_dto.EffectiveValue.is_some() { Some(result_dto) } else { None }
}

use Common::Configuration::DTO::InspectResult;

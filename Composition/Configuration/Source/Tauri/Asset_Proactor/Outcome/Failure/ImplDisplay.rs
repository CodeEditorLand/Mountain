//! # MountainComposition::Tauri::Asset_Proactor::Outcome::Failure::ImplDisplay: display the failure message

impl std::fmt::Display for super::Struct {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter.write_str(&self.Message)
	}
}

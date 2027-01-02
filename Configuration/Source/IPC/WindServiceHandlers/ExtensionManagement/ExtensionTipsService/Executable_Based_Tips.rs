//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionTipsService::Executable_Based_Tips: executable-based extension tips

/// `getImportantExecutableBasedTips` / `getOtherExecutableBasedTips` / the
/// per-executable variant: probes the product's `exeBasedExtensionTips`.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement) fn Fn(
	Important: bool,

	Executable: Option<&str>,
) -> Result<Value, String> {
	let Tips = crate::ExtensionManagement::ProductDocument::Fn()
		.and_then(|Product| Product.get("exeBasedExtensionTips").cloned())
		.unwrap_or(Value::Null);

	let (Important_Rows, Other_Rows) = Rows_With(&Tips, Executable_Present);

	let mut Selected = match Important {
		true => Important_Rows,

		false => Other_Rows,
	};

	if let Some(Wanted) = Executable {
		Selected.retain(|Each| {
			Each.get("exeName")
				.and_then(Value::as_str)
				.is_some_and(|Name| Name.eq_ignore_ascii_case(Wanted))
		});
	}

	Ok(Value::Array(Selected))
}

/// The important (high then medium) and other rows one tips object produces
/// when `Present(<exeName>, <windowsPath>)` reports the executable exists.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement) fn Rows_With(
	Tips: &Value,

	Exists: fn(&str, Option<&str>) -> bool,
) -> (Vec<Value>, Vec<Value>) {
	let Some(Entries) = Tips.as_object() else {
		return (Vec::new(), Vec::new());
	};

	let mut High: Vec<Value> = Vec::new();

	let mut Medium: Vec<Value> = Vec::new();

	let mut Other: Vec<Value> = Vec::new();

	for (Exe_Name, Tip) in Entries {
		let Some(Recommendations) =
			Tip.get("recommendations").and_then(Value::as_object)
		else {
			continue;
		};

		if Recommendations.is_empty() {
			continue;
		}

		let Windows_Path = Tip
			.get("windowsPath")
			.and_then(Value::as_str)
			.map(str::trim)
			.filter(|Each| !Each.is_empty());

		if !Exists(Exe_Name, Windows_Path) {
			continue;
		}

		let Exe_Friendly_Name = Tip
			.get("friendlyName")
			.and_then(Value::as_str)
			.filter(|Each| !Each.is_empty())
			.unwrap_or(Exe_Name);

		let Tip_Important =
			Tip.get("important").and_then(Value::as_bool).unwrap_or(false);

		for (Extension_ID, Recommendation) in Recommendations {
			let Row = json!({
				"exeFriendlyName": Exe_Friendly_Name,
				"exeName": Exe_Name,
				"extensionId": Extension_ID,
				"extensionName": Recommendation.get("name").and_then(Value::as_str).unwrap_or(""),
				"isExtensionPack": Recommendation.get("isExtensionPack").and_then(Value::as_bool).unwrap_or(false),
				"whenNotInstalled": Recommendation.get("whenNotInstalled").cloned().unwrap_or(Value::Null),
				"windowsPath": Windows_Path,
			});

			let Recommendation_Important = Recommendation
				.get("important")
				.and_then(Value::as_bool)
				.unwrap_or(false);

			match (Recommendation_Important, Tip_Important) {
				(true, true) => High.push(Row),

				(true, false) => Medium.push(Row),

				(false, _) => Other.push(Row),
			}
		}
	}

	High.extend(Medium);

	(High, Other)
}

/// Whether the executable exists on this host: the product's expanded Windows
/// path on Windows, else the `/usr/local/bin`, `/usr/bin` and `$HOME` probes.
fn Executable_Present(Exe_Name: &str, Windows_Path: Option<&str>) -> bool {
	let Platform = Hosted::ExtensionCompatibility::TargetPlatform::Current_Target_Platform::Fn();

	if Platform.starts_with("win32-") {
		let Some(Template) = Windows_Path else {
			return false;
		};

		let Some(Expanded) = Expand_Windows_Path(Template) else {
			return false;
		};

		return std::path::Path::new(&Expanded).exists();
	}

	if std::path::Path::new(&format!("/usr/local/bin/{Exe_Name}")).exists()
		|| std::path::Path::new(&format!("/usr/bin/{Exe_Name}")).exists()
	{
		return true;
	}

	Hosted::Environment::Read::String("HOME")
		.filter(|Home| !Home.is_empty())
		.is_some_and(|Home| {
			std::path::Path::new(&format!("{Home}/{Exe_Name}")).exists()
		})
}

/// Expands the `%VARIABLE%` placeholders a product `windowsPath` may carry.
/// `None` when a named variable is absent from the environment.
fn Expand_Windows_Path(Template: &str) -> Option<String> {
	let mut Path = Template.to_string();

	for (Token, Variable) in [
		("%USERPROFILE%", "USERPROFILE"),
		("%ProgramFiles(x86)%", "ProgramFiles(x86)"),
		("%ProgramFiles%", "ProgramFiles"),
		("%APPDATA%", "APPDATA"),
		("%WINDIR%", "WINDIR"),
	] {
		if Path.contains(Token) {
			let Value = Hosted::Environment::Read::String(Variable)?;

			Path = Path.replace(Token, &Value);
		}
	}

	Some(Path)
}

use serde_json::Value;

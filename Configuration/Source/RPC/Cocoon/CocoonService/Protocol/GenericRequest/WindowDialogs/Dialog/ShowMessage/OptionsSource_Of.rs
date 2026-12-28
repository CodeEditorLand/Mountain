//! # WindowDialogs::Dialog::ShowMessage::OptionsSource_Of: message options locator

/// Finds the ext-host `MainThreadMessageOptions` object in `<Params>`.
pub(super) fn Fn(Params:&Value) -> Option<&Value> {

	match Params {
		Value::Object(Map) => {
			Map.get("options").filter(|Each| Each.is_object()).or_else(|| {
				Params
					.get("modal")
					.or_else(|| Params.get("detail"))
					.and(Some(Params))
			})
		},

		Value::Array(Items) => {
			Items.iter().find(|Each| {
				Each.is_object()

					&& (Each.get("modal").is_some()
						|| Each.get("detail").is_some()
						|| Each.get("source").is_some()
						|| Each.get("useCustom").is_some()
						|| Each.get("notificationId").is_some())
			})
		},

		_ => None,
	}
}

use serde_json::Value;

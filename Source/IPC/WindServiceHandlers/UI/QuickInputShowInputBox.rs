//! Wire method: `quickInput:showInputBox`.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	use CommonLibrary::UserInterface::{
		DTO::InputBox,
		UserInterfaceProvider::UserInterfaceProvider,
	};

	let ResolvedOptions = Arguments.first();

	let Options = InputBox::Struct {
		Prompt:ResolvedOptions
			.and_then(|V| V.get("prompt"))
			.and_then(|P| P.as_str())
			.map(|S| S.to_string()),

		PlaceHolder:ResolvedOptions
			.and_then(|V| V.get("placeholder"))
			.and_then(|P| P.as_str())
			.map(|S| S.to_string()),

		IsPassword:Some(
			ResolvedOptions
				.and_then(|V| V.get("password"))
				.and_then(|B| B.as_bool())
				.unwrap_or(false),
		),

		Value:ResolvedOptions
			.and_then(|V| V.get("value"))
			.and_then(|V| V.as_str())
			.map(|S| S.to_string()),

		Title:ResolvedOptions
			.and_then(|V| V.get("title"))
			.and_then(|T| T.as_str())
			.map(|S| S.to_string()),

		IgnoreFocusOut:None,
	};

	let Result =
		RunTime.Environment.ShowInputBox(Some(Options)).await.map_err(
			|Error| format!("quickInput:showInputBox failed: {}", Error),
		)?;

	Ok(Result.map(|S| json!(S)).unwrap_or(Value::Null))
}

//! # Mountain::IPC::WindServiceHandlers::UI::QuickInputShowInputBox
//!
//! ## What this is
//!
//! Wire method `quickInput:showInputBox`: builds an `InputBox::Struct` from
//! `{prompt, placeholder, password, value, title}` and shows it via
//! `UserInterface::Provider::Trait::ShowInputBox`, returning the string or
//! `null`.
//!
//! ## What it refuses
//!
//! - Provider failures: `"quickInput:showInputBox failed: …"`.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	use CommonLibrary::UserInterface::{DTO::InputBox, Provider::Trait as _};

	let Options = InputBox::Struct {
		Prompt:M!(
			Arguments
				|> First
				|> Child("prompt")
				|> Texted
				|> Map(|S| S.to_string())
		),

		PlaceHolder:M!(
			Arguments
				|> First
				|> Child("placeholder")
				|> Texted
				|> Map(|S| S.to_string())
		),

		IsPassword:Some(M!(
			Arguments
				|> First
				|> Child("password")
				|> Flagged
				|> Default
		)),

		Value:M!(
			Arguments
				|> First
				|> Child("value")
				|> Texted
				|> Map(|S| S.to_string())
		),

		Title:M!(
			Arguments
				|> First
				|> Child("title")
				|> Texted
				|> Map(|S| S.to_string())
		),

		IgnoreFocusOut:None,
	};

	let Result =
		RunTime.Environment.ShowInputBox(Some(Options)).await.map_err(
			|Error| format!("quickInput:showInputBox failed: {}", Error),
		)?;

	Ok(Result.map(|S| json!(S)).unwrap_or(Value::Null))
}

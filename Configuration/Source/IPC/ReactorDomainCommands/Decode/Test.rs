//! # LibraryMountain::IPC::ReactorDomainCommands::Decode::Test: manual decode path in both feature configurations
//!
//! ## Contract
//!
//! - Compiled whenever `ReactorDomainCommands` tests are built, with or without
//!   `ReactorCodecs`. The assertions cover the manual typed decode path only,
//!   so they prove the feature-off behavior is unchanged and stay green when
//!   `ReactorCodecs` adds post-decode validation on top.
//!
//! ## Limits
//!
//! - Codec-specific structured errors are covered by `Decode::Validate::Test`
//!   under `ReactorCodecs`.

use serde_json::json;

use crate::IPC::ReactorDomainCommands::{Command, Decode};

#[test]
fn Manual_Decode_Behavior_Is_Unchanged_With_Or_Without_Codecs() {
	use Store::Foundation::Vocabulary::IPC as Wire;

	assert_eq!(
		Decode::Fn::Fn(Wire::Environment_Get, &[json!("PATH")]),
		Ok(Some(Command::Enum::EnvironmentGet { key:"PATH".to_string() }))
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Environment_Get, &[]),
		Err("Missing environment key".to_string())
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Environment_Get, &[json!(42)]),
		Err("Argument environment key must be a string".to_string())
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Environment_Get, &[json!(null)]),
		Err("Argument environment key must be a string".to_string())
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Environment_Get, &[json!("PATH"), json!("extra")]),
		Ok(Some(Command::Enum::EnvironmentGet { key:"PATH".to_string() }))
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Terminal_Show, &[json!(5), json!("coerced")]),
		Ok(Some(Command::Enum::TerminalShow {
			terminal_id:5,
			preserve_focus:false,
		}))
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Terminal_Dispose, &[]),
		Err("terminal:dispose requires terminal_id as first argument"
			.to_string())
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Working_Copy_Set_Dirty, &[]),
		Err("workingCopy:setDirty requires uri".to_string())
	);

	// `Remaining::Decode` rows keep their handler error strings and verbatim
	// argument vectors in both feature configurations.
	assert_eq!(
		Decode::Fn::Fn(
			Wire::Commands_Execute,
			&[json!("workbench.action.files.save"), json!("arg"), json!(7)]
		),
		Ok(Some(Command::Enum::CommandsExecute {
			command_id:"workbench.action.files.save".to_string(),
			arguments:vec![json!("arg"), json!(7)],
		}))
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Commands_Execute, &[]),
		Err("commands:execute requires string command_id as first argument"
			.to_string())
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Keybinding_Add, &[json!("cmd")]),
		Err("keybinding:add requires keybinding".to_string())
	);

	assert_eq!(
		Decode::Fn::Fn("configuration:notACommand", &[json!(42)]),
		Ok::<Option<Command::Enum>, String>(None)
	);

	assert_eq!(
		Decode::Fn::Fn("", &[]),
		Ok::<Option<Command::Enum>, String>(None)
	);
}

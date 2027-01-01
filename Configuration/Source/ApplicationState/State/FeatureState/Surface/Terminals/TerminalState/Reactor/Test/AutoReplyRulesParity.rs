//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Reactor::Test::AutoReplyRulesParity: AutoReplyRulesParity

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = TerminalState::default();

		let Rule = |Match:&str, Answer:&str, Custom:bool| {
			AutoReplyRule {
				Match:Match.to_string(),
				Answer:Answer.to_string(),
				UseCustomAnswer:Custom,
			}
		};

		State.InstallAutoReply(Rule("Password:", "default-pw", false)).await;

		assert_eq!(
			State.ReadAutoReplies(|Rules| {
				Rules.iter().map(|Rule| Rule.Answer.clone()).collect::<Vec<_>>()
			}),

			vec!["default-pw".to_string()]
		);

		// A custom rule replaces a default rule with the same match.
		State.InstallAutoReply(Rule("Password:", "secret", true)).await;

		assert_eq!(
			State.ReadAutoReplies(|Rules| {
				Rules
					.iter()
					.map(|Rule| (Rule.Answer.clone(), Rule.UseCustomAnswer))
					.collect::<Vec<_>>()
			}),

			vec![("secret".to_string(), true)]
		);

		// A default rule never replaces an existing custom rule.
		State.InstallAutoReply(Rule("Password:", "overwrite", false)).await;

		assert_eq!(
			State.ReadAutoReplies(|Rules| {
				Rules
					.iter()
					.map(|Rule| (Rule.Answer.clone(), Rule.UseCustomAnswer))
					.collect::<Vec<_>>()
			}),

			vec![("secret".to_string(), true)]
		);

		// A custom rule replaces a default rule of the same match; different
		// matches append in install order.
		State.InstallAutoReply(Rule("Confirm:", "yes", false)).await;

		State.InstallAutoReply(Rule("Confirm:", "always", true)).await;

		State.InstallAutoReply(Rule("Other:", "done", false)).await;

		assert_eq!(
			State.ReadAutoReplies(|Rules| {
				Rules.iter().map(|Rule| Rule.Match.clone()).collect::<Vec<_>>()
			}),

			vec![
				"Password:".to_string(),

				"Confirm:".to_string(),

				"Other:".to_string()
			]
		);

		assert_eq!(
			State.ReadAutoReplies(|Rules| {
				Rules.iter().map(|Rule| Rule.Answer.clone()).collect::<Vec<_>>()
			}),

			vec![
				"secret".to_string(),

				"always".to_string(),

				"done".to_string()
			]
		);

		// A custom rule with the same match as a default replaces it in place,
		// keeping the original position.
		State.InstallAutoReply(Rule("Other:", "custom-done", true)).await;

		assert_eq!(
			State.ReadAutoReplies(|Rules| {
				Rules.iter().map(|Rule| Rule.Answer.clone()).collect::<Vec<_>>()
			}),

			vec![
				"secret".to_string(),

				"always".to_string(),

				"custom-done".to_string()
			]
		);

		State.ClearAutoReplies().await;

		assert_eq!(State.ReadAutoReplies(|Rules| Rules.len()), 0);

		// Rules are session-wide and survive terminal registry changes.
		State.InstallAutoReply(Rule("Password:", "again", false)).await;

		State.Clear().await;

		assert_eq!(State.ReadAutoReplies(|Rules| Rules.len()), 1);
	});
}

use crate::ApplicationState::State::FeatureState::Surface::Terminals::{
	AutoReplyRule::TerminalsAutoReplyRule as AutoReplyRule,
	TerminalState::TerminalsTerminalState as TerminalState,
};

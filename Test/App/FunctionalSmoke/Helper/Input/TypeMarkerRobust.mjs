/**
 * # Mountain/Test/App/FunctionalSmoke/Helper/Input/TypeMarkerRobust.mjs: Types a marker through CDP text input with a Monaco type fallback.
 *
 * @module Test/App/FunctionalSmoke/Helper/Input/TypeMarkerRobust
 */

import attemptCdpText from "./AttemptCdpText.mjs";
import attemptMonacoType from "./AttemptMonacoType.mjs";
import focusEditorForTyping from "./FocusEditorForTyping.mjs";

export default async (marker) => {
	const focus = await focusEditorForTyping();
	const cdpAttempt = await attemptCdpText(marker);
	if (cdpAttempt.ok)
		return {
			cdpAttempt,
			fallback: null,
			focus,
			ok: true,
			path: "cdp-keyboard",
		};
	// Fallback exercises Monaco's own type handler so undo/save coverage is not masked by a broken
	// browser input pipeline (EditContext). The real keyboard path is asserted separately by editor.keyboard-input.
	const fallback = await attemptMonacoType(marker);
	return {
		cdpAttempt,
		fallback,
		focus,
		ok: fallback.ok,
		path: fallback.ok ? "monaco-type-fallback" : "none",
	};
};

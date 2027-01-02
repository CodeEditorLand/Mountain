/**
 * # Mountain/Test/App/FunctionalSmoke/Helper/Input/AttemptCdpText.mjs: Attempts text insertion through CDP Input.insertText and polls the model.
 *
 * @module Test/App/FunctionalSmoke/Helper/Input/AttemptCdpText
 */

import cdp from "../../Connection/CdpState.mjs";
import pfEditorInputInfo from "../../Page/Editor/EditorInputInfo.mjs";
import editorState from "../Editor/EditorState.mjs";
import normText from "../Text/NormText.mjs";
import poll from "../Timing/Poll.mjs";

export default async (marker) => {
	await cdp.evalFn(() => {
		window.__landSmokeInputEvents = [];
		const rec = (type) => (e) => {
			if (window.__landSmokeInputEvents.length < 80)
				window.__landSmokeInputEvents.push({
					data: e.data || null,
					defaultPrevented: !!e.defaultPrevented,
					inputType: e.inputType || null,
					key: e.key || null,
					target: String(
						e.target && (e.target.className || e.target.tagName),
					),
					type,
				});
		};
		for (const t of [
			"keydown",
			"keypress",
			"beforeinput",
			"input",
			"textInput",
			"keyup",
		])
			window.addEventListener(t, rec(t), true);
		const el = document.activeElement;
		if (el && el.editContext) {
			for (const t of [
				"textupdate",
				"textformatupdate",
				"compositionstart",
				"compositionend",
			]) {
				try {
					el.editContext.addEventListener(t, (e) => {
						if (window.__landSmokeInputEvents.length < 80)
							window.__landSmokeInputEvents.push({
								selectionEnd: e.selectionEnd,
								selectionStart: e.selectionStart,
								text: e.text || null,
								type: "editcontext:" + t,
							});
					});
				} catch (err) {
					/* ignore */
				}
			}
		}
		return {
			activeClass: el ? String(el.className || "") : null,
			editContext: !!(el && el.editContext),
		};
	});
	const before = await cdp.evalFn(pfEditorInputInfo);
	let sendErr = null;
	try {
		await cdp.send("Input.insertText", { text: marker });
	} catch (e) {
		sendErr = String(e.message || e);
	}
	const polled = await poll(
		async () => {
			const st = await editorState();
			const events = await cdp.evalFn(() => {
				return (window.__landSmokeInputEvents || []).slice(-30);
			});
			const info = await cdp.evalFn(pfEditorInputInfo);
			return {
				dirty: info.dirty,
				events,
				hasMarker: normText(st.text).includes(marker),
				info,
				textTail: normText(st.text).slice(-90),
				version: info.version,
			};
		},
		(v) => v.hasMarker,
		1800,
		150,
	);
	return {
		after: polled.value
			? {
					dirty: polled.value.dirty,
					hasMarker: polled.value.hasMarker,
					info: polled.value.info,
					textTail: polled.value.textTail,
					version: polled.value.version,
				}
			: null,
		before,
		events: (polled.value?.events || []).slice(-12),
		method: "cdp.Input.insertText",
		ok: polled.ok,
		sendErr,
		waitedMs: polled.waitedMs,
	};
};

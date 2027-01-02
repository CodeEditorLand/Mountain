/**
 * # Mountain/Test/App/FunctionalSmoke/Helper/Input/AttemptMonacoType.mjs: Attempts the Monaco type-handler fallback and polls the model.
 *
 * @module Test/App/FunctionalSmoke/Helper/Input/AttemptMonacoType
 */

import cdp from "../../Connection/CdpState.mjs";
import repl from "../../Connection/ReplInstance.mjs";
import pfEditorInputInfo from "../../Page/Editor/EditorInputInfo.mjs";
import editorState from "../Editor/EditorState.mjs";
import normText from "../Text/NormText.mjs";
import poll from "../Timing/Poll.mjs";

export default async (marker) => {
	const before = await cdp.evalFn(pfEditorInputInfo);
	const trigger = await repl.evalFn((text) => {
		const c =
			globalThis.__CEL_SERVICES__.EditorService.activeTextEditorControl;
		if (!c) return { ok: false, reason: "no active text editor control" };
		try {
			c.focus();
			const m = c.getModel();
			c.setPosition({
				column: m.getLineMaxColumn(m.getLineCount()),
				lineNumber: m.getLineCount(),
			});
			c.trigger("keyboard", "type", { text });
			return {
				chars: m.getValueLength(),
				ok: true,
				version: m.getVersionId(),
			};
		} catch (e) {
			return { error: String(e.message || e), ok: false };
		}
	}, marker);
	const polled = await poll(
		async () => {
			const st = await editorState();
			const info = await cdp.evalFn(pfEditorInputInfo);
			return {
				dirty: info.dirty,
				hasMarker: normText(st.text).includes(marker),
				info,
				version: info.version,
			};
		},
		(v) => v.hasMarker,
		2500,
		150,
	);
	return {
		after: polled.value
			? {
					dirty: polled.value.dirty,
					hasMarker: polled.value.hasMarker,
					info: polled.value.info,
					version: polled.value.version,
				}
			: null,
		before,
		method: "monaco.trigger('keyboard','type')",
		ok: !!trigger.ok && polled.ok,
		trigger,
		waitedMs: polled.waitedMs,
	};
};

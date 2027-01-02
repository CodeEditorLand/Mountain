/**
 * # Mountain/Test/App/FunctionalSmoke/Helper/Terminal/TerminalBuffer.mjs: Reads one terminal instance's xterm buffer state.
 *
 * @module Test/App/FunctionalSmoke/Helper/Terminal/TerminalBuffer
 */

import repl from "../../Connection/ReplInstance.mjs";

export default (instanceID) => {
	return repl.evalFn((id) => {
		const t = globalThis.__CEL_SERVICES__.Terminal;
		const inst =
			(t.instances || []).find((i) => i.instanceId === id) ||
			t.activeInstance;
		if (!inst) return { none: true };
		let buf = null;
		try {
			const b =
				inst.xterm && inst.xterm.buffer
					? inst.xterm.buffer.active
					: null;
			if (b) {
				const lines = [];
				for (let k = 0; k < b.length; k++) {
					const s = b.getLine(k)?.translateToString(true) || "";
					if (s.trim()) lines.push(s);
				}
				buf = {
					cursorX: b.cursorX,
					cursorY: b.cursorY,
					length: b.length,
					lines: lines.slice(-15),
					nonBlank: lines.length,
				};
			}
		} catch (e) {
			buf = { error: String(e) };
		}
		return {
			buffer: buf,
			exitCode: inst.exitCode ?? null,
			id: inst.instanceId,
			pid: inst.processId ?? null,
			title: inst.title,
		};
	}, instanceID);
};

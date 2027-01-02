/**
 * # Mountain/Test/App/FunctionalSmoke/Helper/Timing/Poll.mjs: Polls an async read until a predicate passes or the timeout expires.
 *
 * @module Test/App/FunctionalSmoke/Helper/Timing/Poll
 */

import sleep from "./Sleep.mjs";

export default async (fn, ok, timeoutMs = 5000, intervalMs = 200) => {
	const start = Date.now();
	let last, err;
	while (true) {
		try {
			last = await fn();
			err = null;
			if (ok(last))
				return { ok: true, value: last, waitedMs: Date.now() - start };
		} catch (e) {
			err = e;
		}
		if (Date.now() - start >= timeoutMs)
			return {
				error: err ? String(err.message || err) : undefined,
				ok: false,
				value: last,
				waitedMs: Date.now() - start,
			};
		await sleep(intervalMs);
	}
};

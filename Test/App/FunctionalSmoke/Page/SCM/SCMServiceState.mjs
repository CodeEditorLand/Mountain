/**
 * # Mountain/Test/App/FunctionalSmoke/Page/SCM/SCMServiceState.mjs: Reads SCM service repositories, providers, handles and context keys.
 *
 * @module Test/App/FunctionalSmoke/Page/SCM/SCMServiceState
 */

export default () => {
	const services = globalThis.__CEL_SERVICES__ || {};
	const scm = services.SCM || services.SCMService || null;
	const contextKeys = services.ContextKey || null;
	const readContextKey = (key) => {
		try {
			if (
				contextKeys &&
				typeof contextKeys.getContextKeyValue === "function"
			)
				return contextKeys.getContextKeyValue(key);
		} catch {}
		try {
			const handle = contextKeys?.getContextKey?.(key);
			if (handle && typeof handle.get === "function") return handle.get();
		} catch {}
		return null;
	};
	const repositories = [];
	let repositoryReadError = null;
	try {
		const raw = scm?.repositories;
		if (raw && typeof raw[Symbol.iterator] === "function")
			for (const r of raw) repositories.push(r);
		else if (raw) for (const r of Array.from(raw)) repositories.push(r);
	} catch (e) {
		repositoryReadError = String(e?.message ?? e);
	}
	const providerIDs = repositories.map(
		(r) => r?.provider?.id ?? r?.id ?? null,
	);
	const rootURIs = repositories.map((r) =>
		String(r?.provider?.rootUri ?? r?.rootUri ?? ""),
	);
	const handles = repositories.map(
		(r) =>
			r?.provider?.handle ??
			r?.provider?._handle ??
			r?.provider?.providerHandle ??
			r?.handle ??
			null,
	);
	let providerCount = null;
	try {
		const pc = scm?.providerCount;
		providerCount =
			pc && typeof pc.get === "function"
				? pc.get()
				: typeof pc === "number"
					? pc
					: null;
	} catch {}
	const handleKeys = [];
	for (const [name, value] of Object.entries(scm || {})) {
		if (/^scm\d+$/i.test(name) && value) handleKeys.push(name);
	}
	for (const key of Object.keys(services)) {
		if (/^scm\d+$/i.test(key)) handleKeys.push(key);
	}
	try {
		const map = scm?._providers ?? scm?.providers ?? scm?.providerMap;
		if (map instanceof Map)
			for (const k of map.keys()) handleKeys.push(String(k));
		else if (map && typeof map === "object")
			for (const k of Object.keys(map)) handleKeys.push(k);
	} catch {}
	return {
		contextProviderCount: readContextKey("scm.providerCount") ?? null,
		gitState: readContextKey("git.state") ?? null,
		handleKeys: [...new Set(handleKeys)],
		handles,
		providerCount,
		providerIDs,
		repositoryCount: repositories.length,
		repositoryReadError,
		rootUris: rootURIs,
		servicePresent: !!scm,
		viewServicePresent: !!(services.SCMView || services.SCMViewService),
	};
};

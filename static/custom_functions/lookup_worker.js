import init, { init_model, similarity_lookup } from '../wasm/pkg/excel_embed.js';

await init();
await init_model();

self.onmessage = async ({ data }) => {
	const { id, lookup_value, lookup_array } = data;
	const wasmId = typeof id === 'bigint' ? id : BigInt(id);

	const results = await similarity_lookup(wasmId, lookup_value, lookup_array);
	// results is an array - dispatch each one back
	for (const r of results) {
		self.postMessage({ id: Number(r.id), result: r.result });
	}
};

import init, { init_model, similarity_lookup } from '../wasm/pkg/excel_embed.js';

await init();
await init_model();

self.onmessage = async ({ data }) => {
	const { id, lookup_value, lookup_array } = data;
	const wasmId = typeof id === 'bigint' ? id : BigInt(id);

	// Excel passes ranges as 2D arrays — flatten to a 1D string array
	const flatArray = lookup_array
		.flat()
		.map(String)
		.filter((v) => v !== '');

	const result = await similarity_lookup(wasmId, lookup_value, flatArray);
	self.postMessage({ id: Number(result.id), result: result.result });
};

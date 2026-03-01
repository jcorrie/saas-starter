import init, {
	init_model,
	// similarity_one_to_one,
	similarity_one_to_one_queue
} from '../wasm/pkg/excel_embed.js';

await init();
await init_model();

self.onmessage = async ({ data }) => {
	const { id, text1, text2 } = data;
	const wasmId = typeof id === 'bigint' ? id : BigInt(id);
	console.log('Going off');
	const output = await similarity_one_to_one_queue(wasmId, text1, text2);

	console.log(output);
	self.postMessage({ id, result: output.result });
};

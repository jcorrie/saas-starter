import init, { init_model, similarity_one_to_one } from '../wasm/pkg/excel_embed.js';

await init();
await init_model();

self.onmessage = async ({ data }) => {
	const { id, text1, text2 } = data;
	const score = await similarity_one_to_one(text1, text2);
	self.postMessage({ id, score });
};

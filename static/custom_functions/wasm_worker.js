import init, { similarity_one_to_one } from '../wasm/pkg/excel_embed.js';

await init();

self.onmessage = ({ data }) => {
  const { id, text1, text2 } = data;
  const score = similarity_one_to_one(text1, text2);
  self.postMessage({ id, score });
};
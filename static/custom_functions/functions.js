/* global Excel */

import init, { greet, regex_extract } from '../wasm/pkg/excel_embed.js';

function getGlobal() {
	return typeof self !== 'undefined'
		? self
		: typeof window !== 'undefined'
			? window
			: typeof global !== 'undefined'
				? global
				: undefined;
}

async function initializeWasm() {
	await init();
	console.log(greet('wasm'));
}

// Initialize the WebAssembly module
initializeWasm().catch(console.error);

// Copyright (c) Microsoft Corporation.
// Licensed under the MIT License.

/**
 * Adds two numbers.
 * @customfunction
 * @param first First number
 * @param second Second number
 * @returns The sum of the two numbers.
 */

function add(first, second) {
	return first + second;
}

/**
 * Say hello.
 * @customfunction
 * @param name Name
 * @returns Greeting
 */

function hello(name) {
	return `Hello ${name}`;
}

/**
 * Returns data for a given category.
 * @customfunction
 * @param category The category to filter the data with
 * @returns {string[][]} A dynamic array with multiple results.
 */
function getData(category) {
	//Check that we are connected to service
	const g = getGlobal();

	if (g.state.isConnected) {
		if (category === 'Communications') {
			return [['1/1/2017', 'The Phone Company', 'Communications', '$120']];
		} else if (category === 'Transportation') {
			return [['1/2/2017', 'Northwind Electric Cars', 'Transportation', '$142']];
		} else if (category === 'Groceries') {
			return [
				['1/5/2017', 'Best For You Organics Company', 'Groceries', '$27'],
				['1/15/2017', 'Best For You Organics Company', 'Groceries', '$97']
			];
		} else {
			return [
				['1/1/2017', 'The Phone Company', 'Communications', '$120'],
				['1/2/2017', 'Northwind Electric Cars', 'Transportation', '$142'],
				['1/5/2017', 'Best For You Organics Company', 'Groceries', '$27'],
				['1/10/2017', 'Coho Vineyard', 'Restaurant', '$33'],
				['1/11/2017', 'Bellows College', 'Education', '$350'],
				['1/15/2017', 'Trey Research', 'Other', '$135'],
				['1/15/2017', 'Best For You Organics Company', 'Groceries', '$97']
			];
		}
	} else {
		// @ts-ignore
		throw new CustomFunctions.Error(CustomFunctions.ErrorCode.notAvailable);
	}
}

/**
 * Extracts matching strings useing regex.
 * @customfunction
 * @param pattern The regex pattern to extract the string.
 * @param text The text to apply the regex pattern to.
 * @returns {string} A dynamic array with multiple results.
 */
async function regexExtract(pattern, text) {
	//Check that we are connected to service
	const g = getGlobal();

	const rawPattern = String.raw`${pattern}`;
	const extracted = regex_extract(rawPattern, text);

	return String(extracted);
}

const worker = new Worker(new URL('./wasm_worker.js', import.meta.url), { type: 'module' });
const lookup_worker = new Worker(new URL('./lookup_worker.js', import.meta.url), {
	type: 'module'
});
const pending = new Map();
const cache = new Map();
let idCounter = 0;

/** Canonical cache key — order-independent if similarity is symmetric */
function cacheKey(text1, text2) {
	return text1 < text2 ? `${text1}|||${text2}` : `${text2}|||${text1}`;
}

worker.onmessage = ({ data }) => {
	const resolve = pending.get(data.id);
	if (!resolve) {
		console.error(`No pending resolve for id=${data.id}. Known ids:`, [...pending.keys()]);
		return;
	}
	resolve(data.result);
	pending.delete(data.id);
};

/**
 * Returns a similarity score between two strings of text.
 * @customfunction
 * @param text1 First string for comparison
 * @param text2 Second string for comparison
 * @returns {number} A similarity score between the two strings.
 */
async function similarityOneToOne(text1, text2) {
	const key = cacheKey(text1, text2);
	if (cache.has(key)) {
		console.log('cache hit');
		return cache.get(key);
	}

	console.log('making call to wasm');
	const result = await new Promise((resolve) => {
		const id = idCounter++;
		pending.set(id, resolve);
		worker.postMessage({ id, text1, text2 });
	});
	console.log(result);
	cache.set(key, result);
	return result;
}

lookup_worker.onmessage = ({ data }) => {
	const resolve = pending.get(data.id);
	if (!resolve) {
		console.error(`No pending resolve for id=${data.id}. Known ids:`, [...pending.keys()]);
		return;
	}
	resolve(data.result);
	pending.delete(data.id);
};

async function similarityLookup(lookup_value, lookup_array) {
	console.log('making call to wasm');
	const result = await new Promise((resolve) => {
		const id = idCounter++;
		pending.set(id, resolve);
		lookup_worker.postMessage({ id, lookup_value, lookup_array });
	});

	return result;
}

CustomFunctions.associate('ADD', add);
CustomFunctions.associate('HELLO', hello);
CustomFunctions.associate('GETDATA', getData);
CustomFunctions.associate('REGEXEXTRACT', regexExtract);
CustomFunctions.associate('SIMILARITY_ONE_TO_ONE', similarityOneToOne);
CustomFunctions.associate('SIMILARITY_LOOKUP', similarityLookup);

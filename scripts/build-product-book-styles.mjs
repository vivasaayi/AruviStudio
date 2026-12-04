// Snapshot the desktop style oracle as parameterized backend templates.
import { buildSync } from 'esbuild';
import { readFileSync, writeFileSync } from 'node:fs';
const result = buildSync({
  stdin: { contents: 'export { renderBookExportStyles } from "./src/features/products/lib/bookExportStyles"; export { BOOK_EXPORT_TRIM_PRESETS } from "./src/features/products/lib/bookExportOptions";', resolveDir: process.cwd(), sourcefile: 'book-style-entry.ts', loader: 'ts' },
  bundle: true, platform: 'node', format: 'cjs', write: false,
});
const module = { exports: {} };
new Function('module', 'exports', result.outputFiles[0].text)(module, module.exports);
const keys = ['pageWidth', 'pageHeight', 'contentWidth', 'marginTop', 'marginRight', 'marginBottom', 'marginLeft'];
const trimPreset = Object.fromEntries(keys.map((key, i) => [key, `__ARUVI_TRIM_${i}__`]));
const templates = {};
for (const renderMode of ['web', 'print', 'epub']) {
  const css = module.exports.renderBookExportStyles({ trimPreset, renderMode });
  const pieces = [], slots = [];
  let last = 0;
  for (const match of css.matchAll(/__ARUVI_TRIM_([0-6])__/g)) {
    pieces.push(css.slice(last, match.index));
    slots.push(Number(match[1]));
    last = match.index + match[0].length;
  }
  pieces.push(css.slice(last));
  if (slots.length !== keys.length || new Set(slots).size !== keys.length) throw Error(`Unexpected trim slots in ${renderMode} stylesheet`);
  templates[renderMode] = { pieces, slots };
}
for (const [path, data] of [
  ['src-tauri/resources/product_book_styles.json', templates],
  ['src-tauri/resources/product_book_trims.json', module.exports.BOOK_EXPORT_TRIM_PRESETS],
]) {
  const output = JSON.stringify(data) + '\n';
  if (process.argv.includes('--check')) {
    if (readFileSync(path, 'utf8') !== output) throw Error(`${path} is stale; run scripts/build-product-book-renderer`);
  } else writeFileSync(path, output);
}

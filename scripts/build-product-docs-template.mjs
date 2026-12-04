// Keep the backend's static Docs shell synchronized with the desktop oracle.
import { createHash } from 'node:crypto';
import { readFileSync, writeFileSync } from 'node:fs';
import ts from 'typescript';
const sourcePath = 'src/features/products/lib/productOverview.ts';
const outputPath = 'src-tauri/resources/product_docs_template.json';
const source = readFileSync(sourcePath, 'utf8');
const parsed = ts.createSourceFile(sourcePath, source, ts.ScriptTarget.Latest, true, ts.ScriptKind.TS);
const fn = parsed.statements.find((n) => ts.isFunctionDeclaration(n) && n.name?.text === 'buildProductOverviewHtml');
const template = fn?.body?.statements.find((n) => ts.isReturnStatement(n))?.expression;
if (!template || !ts.isTemplateExpression(template)) throw Error('Docs desktop template was not found');
const hash = createHash('sha256').update(JSON.stringify(template.templateSpans.map((span) => span.expression.getText(parsed)))).digest('hex');
// Each expression is implemented by an indexed Rust slot. Review the Rust
// implementation and oracle cases before accepting an expression change.
if (hash !== '70da80cb617494f2e399ab1f495fe1e91d4d08a1ce426adf6a6e3b1574f7d618') throw Error('Docs template expressions changed; update and validate the Rust slots');
const output = JSON.stringify([template.head.text, ...template.templateSpans.map((span) => span.literal.text)]) + '\n';
if (process.argv.includes('--check')) {
  if (readFileSync(outputPath, 'utf8') !== output) throw Error('Docs template is stale; run scripts/build-product-book-renderer');
} else writeFileSync(outputPath, output);

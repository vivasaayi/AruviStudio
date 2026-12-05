// Exercise standalone stdio MCP using an explicitly supplied official TypeScript SDK.
import { mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import assert from 'node:assert/strict';

if (!process.argv[2] || !process.env.ARUVI_MCP_SDK_DIR) {
  throw Error('Usage: ARUVI_MCP_SDK_DIR=/path/to/@modelcontextprotocol/sdk node scripts/test-mcp-stdio-sdk.mjs /path/to/aruvi-studio-mcp');
}
const sdk = resolve(process.env.ARUVI_MCP_SDK_DIR, 'dist/esm/client');
const { Client } = await import(pathToFileURL(join(sdk, 'index.js')).href);
const { StdioClientTransport } = await import(pathToFileURL(join(sdk, 'stdio.js')).href);
const root = await mkdtemp(join(tmpdir(), 'aruvi-stdio-sdk-'));
const environment = Object.fromEntries(['PATH', 'HOME', 'TMPDIR', 'LANG'].filter(key => process.env[key]).map(key => [key, process.env[key]]));
Object.assign(environment, {ARUVI_APP_DATA_DIR:root, ARUVI_DB_PATH:join(root,'db.sqlite')});
let client;
async function connect() {
  client = new Client({name:'aruvi-stdio-sdk-fixture',version:'1.0.0'});
  await client.connect(new StdioClientTransport({command:resolve(process.argv[2]),env:environment,stderr:'pipe'}));
}
async function call(action, args) {
  const result = await client.callTool({name:'aruvi_catalog',arguments:{action,arguments:args}});
  assert(!result.isError, `MCP ${action} failed`);
  return result.structuredContent.result;
}
try {
  await connect();
  assert((await client.listTools()).tools.some(tool => tool.name === 'aruvi_catalog'));
  const product = await call('create_product', {name:'Stdio SDK fixture'});
  const area = await call('create_product_area', {product_id:product.id,name:'Implementation'});
  async function work(action, args) {
    const result = await client.callTool({name:'aruvi_work_items',arguments:{action,arguments:args}});
    assert(!result.isError, `MCP ${action} failed`);
    return result.structuredContent.result;
  }
  const story = await work('create_story', {product_id:product.id,product_area_id:area.id,title:'SDK story'});
  const task = await work('create_task', {product_id:product.id,parent_work_item_id:story.id,title:'SDK task'});
  const editedTask = await work('update_work_item', {id:task.id,description:'Updated through MCP'});
  assert.equal(editedTask.description, 'Updated through MCP');
  const updated = await call('update_product', {id:product.id,name:'Updated stdio SDK fixture'});
  assert.equal(updated.name, 'Updated stdio SDK fixture');
  await call('archive_product', {id:product.id});
  await client.close(); client = null;
  await connect();
  const restored = await call('get_product', {id:product.id});
  assert.equal(restored.name, 'Updated stdio SDK fixture');
  assert.equal(restored.status, 'archived');
  assert((await call('list_product_areas', {product_id:product.id})).some(item => item.id === area.id));
  const restoredTask = await work('get_work_item', {id:task.id});
  assert.equal(restoredTask.parent_work_item_id, story.id);
  assert.equal(restoredTask.product_id, product.id);
  assert.equal(restoredTask.product_area_id, area.id);
  assert.equal(restoredTask.description, 'Updated through MCP');
  console.log('Official MCP SDK verified stdio product, area and work-item lifecycle and persistence after restart.');
} finally {
  if (client) await client.close().catch(() => {});
  await rm(root, {recursive:true,force:true});
}

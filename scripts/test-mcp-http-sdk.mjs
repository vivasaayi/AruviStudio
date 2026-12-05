// Exercise HTTP MCP with an explicitly supplied official TypeScript SDK.
import { mkdtemp, rm } from 'node:fs/promises';
import { spawn } from 'node:child_process';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { createServer } from 'node:net';
import assert from 'node:assert/strict';

if (!process.argv[2] || !process.env.ARUVI_MCP_SDK_DIR) {
  throw Error('Usage: ARUVI_MCP_SDK_DIR=/path/to/@modelcontextprotocol/sdk node scripts/test-mcp-http-sdk.mjs /path/to/aruvi-studio-server');
}
const sdk = resolve(process.env.ARUVI_MCP_SDK_DIR, 'dist/esm/client');
const { Client } = await import(pathToFileURL(join(sdk, 'index.js')).href);
const { StreamableHTTPClientTransport } = await import(pathToFileURL(join(sdk, 'streamableHttp.js')).href);
const root = await mkdtemp(join(tmpdir(), 'aruvi-http-sdk-'));
const port = await new Promise((done, reject) => {
  const listener = createServer(); listener.once('error', reject);
  listener.listen(0, '127.0.0.1', () => { const selected = listener.address().port; listener.close(() => done(selected)); });
});
const base = `http://127.0.0.1:${port}`, token = 'isolated-sdk-fixture-token';
const environment = Object.fromEntries(Object.entries(process.env).filter(([key]) => !key.startsWith('ARUVI_')));
Object.assign(environment, { ARUVI_APP_DATA_DIR:root, ARUVI_DB_PATH:join(root,'db.sqlite'), ARUVI_WEBHOOK_HOST:'127.0.0.1', ARUVI_WEBHOOK_PORT:String(port), ARUVI_MCP_API_TOKEN:token });
let server, client;
async function start() {
  server = spawn(resolve(process.argv[2]), [], { stdio:'ignore', env:environment });
  for (let i=0;;i++) {
    if (server.exitCode !== null || server.signalCode !== null || i === 120) throw Error('Fixture server did not start');
    try { if ((await fetch(base + '/health')).ok) break; } catch {}
    await new Promise(done => setTimeout(done, 100));
  }
}
async function stop() {
  if (server && server.exitCode === null && server.signalCode === null) {
    server.kill(); await new Promise(done => server.once('exit', done));
  }
}
function makeClient() {
  return new Client({name:'aruvi-http-sdk-fixture',version:'1.0.0'});
}
async function connect() {
  client = makeClient();
  await client.connect(new StreamableHTTPClientTransport(new URL(base + '/api/mcp'), {requestInit:{headers:{Authorization:`Bearer ${token}`}}}));
}
try {
  await start();
  const unauthorized = await fetch(base + '/api/mcp', { method:'POST', headers:{'Content-Type':'application/json'}, body:JSON.stringify({jsonrpc:'2.0',id:1,method:'ping'}) });
  assert.equal(unauthorized.status, 401);
  await connect();
  assert((await client.listTools()).tools.some(tool => tool.name === 'aruvi_catalog'));
  async function call(action, args) {
    const result = await client.callTool({name:'aruvi_catalog',arguments:{action,arguments:args}});
    assert(!result.isError, `MCP ${action} failed`);
    return result.structuredContent.result;
  }
  const product = await call('create_product', {name:'HTTP SDK fixture'});
  assert((await call('list_products', {})).some(item => item.id === product.id));
  const area = await call('create_product_area', {product_id:product.id,name:'Implementation'});
  assert.equal(area.product_id, product.id);
  async function work(action, args) {
    const result = await client.callTool({name:'aruvi_work_items',arguments:{action,arguments:args}});
    assert(!result.isError, `MCP ${action} failed`);
    return result.structuredContent.result;
  }
  const story = await work('create_story', {product_id:product.id,product_area_id:area.id,title:'SDK story'});
  const task = await work('create_task', {product_id:product.id,parent_work_item_id:story.id,title:'SDK task'});
  const editedTask = await work('update_work_item', {id:task.id,description:'Updated through MCP'});
  assert.equal(editedTask.description, 'Updated through MCP');
  const updated = await call('update_product', {id:product.id,name:'Updated HTTP SDK fixture'});
  assert.equal(updated.name, 'Updated HTTP SDK fixture');
  await call('archive_product', {id:product.id});
  await client.close(); client = null;
  await stop();
  await start();
  await connect();
  const restored = await call('get_product', {id:product.id});
  assert.equal(restored.name, 'Updated HTTP SDK fixture');
  assert.equal(restored.status, 'archived');
  assert((await call('list_product_areas', {product_id:product.id})).some(item => item.id === area.id));
  const restoredTask = await work('get_work_item', {id:task.id});
  assert.equal(restoredTask.parent_work_item_id, story.id);
  assert.equal(restoredTask.product_id, product.id);
  assert.equal(restoredTask.product_area_id, area.id);
  assert.equal(restoredTask.description, 'Updated through MCP');
  console.log('Official MCP SDK verified HTTP authorization and product, area and work-item lifecycle and persistence after restart.');
} finally {
  if (client) await client.close().catch(() => {});
  await stop();
  await rm(root, {recursive:true,force:true});
}

// Run selected remote browser tests against a disposable native Studio server.
import { access, mkdir, mkdtemp, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { execFileSync, spawn } from 'node:child_process';
import net from 'node:net';

if (process.argv.length <= 2) throw Error('Pass Playwright arguments, for example: -g "browser places work in hierarchy"');
const root = await mkdtemp(join(tmpdir(), 'aruvi-native-remote-'));
let server;
try {
  const port = await new Promise(done => { const socket = net.createServer(); socket.listen(0, '127.0.0.1', () => { const value = socket.address().port; socket.close(() => done(value)); }); });
  const token = 'native-remote-fixture', base = `http://127.0.0.1:${port}`;
  const env = { ...process.env, ARUVI_APP_DATA_DIR:root, ARUVI_DB_PATH:join(root, 'db.sqlite'), ARUVI_WEBHOOK_HOST:'127.0.0.1', ARUVI_WEBHOOK_PORT:String(port), ARUVI_MOBILE_API_TOKEN:token, ARUVI_MCP_API_TOKEN:token, ARUVI_REMOTE_URL:base, ARUVI_CHROME_PATH:process.env.ARUVI_CHROME_PATH || '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome' };
  // Inspection scenarios need real repositories and a writable parent. Keep
  // them in the disposable fixture unless a caller explicitly supplies paths.
  if (env.ARUVI_TEST_INSPECT === '1') {
    const parent = join(root, 'repositories');
    await mkdir(parent, { recursive: true });
    for (const [variable, name] of [['ARUVI_TEST_WORKSPACE_CHOICE_A', 'choice-a'], ['ARUVI_TEST_WORKSPACE_CHOICE_B', 'choice-b']]) {
      if (!env[variable]) {
        const path = join(parent, name);
        await mkdir(path);
        execFileSync('git', ['init', '-q', path]);
        env[variable] = path;
      }
    }
    if (!env.ARUVI_TEST_CODE_EDITOR_PATH) {
      const path = join(parent, 'editor');
      await mkdir(path);
      execFileSync('git', ['init', '-q', path]);
      await Promise.all(Object.entries({ 'first.js': 'const first = 1;\n', 'second.js': 'const second = 2;\n', 'mixed.js': 'one\r\ntwo\n', 'windows.js': 'one\r\ntwo\r\n' }).map(([name, content]) => writeFile(join(path, name), content)));
      env.ARUVI_TEST_CODE_EDITOR_PATH = path;
    }
    // The hierarchy fixture is intentionally opt-in: other repository tests
    // require a populated checkout with staged changes and binary files.
    if (env.ARUVI_TEST_HIERARCHY_REPOSITORY === '1' && !env.ARUVI_TEST_REPOSITORY_PATH) {
      const path = join(parent, 'hierarchy');
      await mkdir(path);
      execFileSync('git', ['init', '-q', path]);
      env.ARUVI_TEST_REPOSITORY_PATH = path;
    }
    env.ARUVI_TEST_WORKSPACE_PARENT ||= parent;
  }
  // Match the packaged image's optional editor when its local assets exist.
  if (!env.ARUVI_MONACO_ASSETS_DIR) {
    const assets = resolve('node_modules/monaco-editor/min/vs');
    try { await access(join(assets, 'loader.js')); env.ARUVI_MONACO_ASSETS_DIR = assets; } catch {}
  }
  server = spawn(resolve('src-tauri/target/debug/aruvi-studio-server'), [], { stdio:'ignore', env });
  for (let i = 0;; i++) { if (server.exitCode !== null || i === 120) throw Error('Native fixture did not start'); try { if ((await fetch(base + '/health')).ok) break; } catch {} await new Promise(done => setTimeout(done, 250)); }
  const browser = spawn(resolve('node_modules/.bin/playwright'), ['test', '-c', 'playwright.remote.config.js', 'remote.spec.js', ...process.argv.slice(2), '--workers=1'], { stdio:'inherit', env });
  const result = await new Promise((done, reject) => { browser.once('error', reject); browser.once('exit', (code, signal) => done({ code, signal })); });
  if (result.code !== 0) throw Error(`Native remote browser test failed: ${result.code ?? result.signal}`);
} finally {
  if (server && server.exitCode === null && server.signalCode === null) { server.kill(); await new Promise(done => server.once('exit', done)); }
  await rm(root, { recursive:true, force:true });
}

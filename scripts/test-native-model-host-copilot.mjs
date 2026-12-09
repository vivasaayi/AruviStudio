// Launched by test-native-model-host with its disposable Studio server.
import assert from 'node:assert/strict';
import { chromium } from '@playwright/test';
const { ARUVI_FIXTURE_URL: url, ARUVI_FIXTURE_TOKEN: token, ARUVI_FIXTURE_PROVIDER: provider, ARUVI_FIXTURE_MODEL: model } = process.env;
if (!url || !token || !provider || !model) throw new Error('Missing native fixture settings');
const browser = await chromium.launch({executablePath:process.env.ARUVI_CHROME_PATH || '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',headless:true});
try {
  const page = await browser.newPage();
  await page.goto(url+'/remote');
  await page.locator('#tokenInput').fill(token); await page.locator('#providerInput').fill(provider); await page.locator('#modelInput').fill(model); await page.locator('#saveButton').click();
  await page.getByRole('button',{name:'Workspaces',exact:true}).click();
  await page.locator('#repositoryCopilotQuestion').fill('In one sentence, explain what a Rust ownership rule does.');
  await page.locator('#repositoryCopilotButton').click();
  await page.locator('#status').getByText('Copilot reply ready',{exact:true}).waitFor({timeout:120000});
  const transcript = await page.locator('#repositoryCopilotResult').textContent();
  assert(transcript.includes('Copilot: ') && transcript.split('Copilot: ').at(-1).trim().length > 0);
  console.log('Native browser general Copilot received a real Model Host reply without an open file.');
  if (process.env.ARUVI_FIXTURE_REPOSITORY) {
    const repository = process.env.ARUVI_FIXTURE_REPOSITORY;
    await page.locator('#repositoryList .tool-card').filter({hasText:'Unsaved fixture'}).getByRole('button',{name:'Browse workspace'}).click();
    await page.locator('#repositoryTree').getByRole('button',{name:'fixture.js',exact:true}).click();
    await page.locator('#repositoryFileContent').fill('function unsavedMarker(x) { return x * 7; }\n');
    await page.locator('#repositoryCopilotQuestion').fill('Return a patch that changes the multiplier from 7 to 9. Preserve the function name in the provided excerpt.');
    const response = page.waitForResponse((entry) => entry.url().endsWith('/api/mobile/repository-file/copilot') && entry.request().method() === 'POST', {timeout:120000});
    await page.locator('#repositoryCopilotQuestion').press('ControlOrMeta+Shift+Enter');
    const reply = await response; assert(reply.ok(), `Browser patch request failed: ${reply.status()}`);
    let content = (await reply.json()).content.trim();
    if (content.startsWith('```')) content = content.split('\n').slice(1,-1).join('\n');
    const proposal = JSON.parse(content);
    assert.equal(proposal.type, 'patch_proposal');
    assert(proposal.patches.some((entry) => entry.path === 'fixture.js' && entry.patch.includes('unsavedMarker')));
    await page.locator('#repositoryCopilotPatchButton:not([disabled])').waitFor({timeout:120000});
    assert.equal(await page.locator('#repositoryFileContent').inputValue(), 'function unsavedMarker(x) { return x * 7; }\n');
    const saved = await page.request.post(url+'/api/mobile/repository-inspect', {headers:{Authorization:`Bearer ${token}`},data:{action:'read_repository_file',repository_id:repository,relative_path:'fixture.js'}});
    assert(saved.ok()); assert.equal((await saved.json()).content, 'function savedMarker(x) { return x * 7; }\n');
    console.log('Native browser received a real Model Host patch using an unsaved buffer without changing the saved file.');
  }
} finally { await browser.close(); }

// Line-oriented fixture bridge; credentials and results stay on private pipes.
import { createInterface } from 'node:readline';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

const sdk = resolve(process.argv[2], 'dist/esm/client');
const { Client } = await import(pathToFileURL(join(sdk, 'index.js')).href);
const { StreamableHTTPClientTransport } = await import(pathToFileURL(join(sdk, 'streamableHttp.js')).href);
const { StdioClientTransport } = await import(pathToFileURL(join(sdk, 'stdio.js')).href);
const client = new Client({name: 'aruvi-real-workflow-fixture', version: '1.0.0'});
try {
  for await (const line of createInterface({input: process.stdin})) {
    try {
      const request = JSON.parse(line);
      if (request.connect) {
        const transport = request.binary
          ? new StdioClientTransport({command: resolve(request.binary), env: process.env, stderr: 'ignore'})
          : new StreamableHTTPClientTransport(new URL(request.url), {
              requestInit: {headers: {Authorization: `Bearer ${request.token}`}},
            });
        await client.connect(transport);
        process.stdout.write('{"ok":true}\n');
      } else {
        const result = await client.callTool({name: request.tool, arguments: {
          action: request.action, arguments: request.arguments,
        }}, undefined, {timeout: 300000});
        if (result.isError) {
          process.stdout.write('{"ok":false,"kind":"tool_error"}\n');
          continue;
        }
        if (!result.structuredContent || !('result' in result.structuredContent)) {
          process.stdout.write('{"ok":false,"kind":"invalid_result"}\n');
          continue;
        }
        process.stdout.write(JSON.stringify({ok: true, value: result.structuredContent.result}) + '\n');
      }
    } catch {
      process.stdout.write('{"ok":false,"kind":"transport_or_client_error"}\n');
    }
  }
} finally {
  await client.close().catch(() => {});
}

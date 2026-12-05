#!/usr/bin/env python3
"""Exercise the standalone MCP binary with an isolated persistent database."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

if len(sys.argv) != 2:
    raise SystemExit("Usage: test-headless-mcp-stdio.py /path/to/aruvi-studio-mcp")
binary = str(Path(sys.argv[1]).resolve(strict=True))


def request(identifier, method, params=None):
    return {"jsonrpc": "2.0", "id": identifier, "method": method, "params": params or {}}


def invoke(environment, messages, *, line_framing):
    payload = bytearray()
    for message in messages:
        body = json.dumps(message, separators=(",", ":")).encode()
        if line_framing:
            payload.extend(body + b"\n")
        else:
            payload.extend(f"Content-Length: {len(body)}\r\n\r\n".encode() + body)
    completed = subprocess.run([binary], input=payload, capture_output=True, env=environment, timeout=60, check=True)
    if line_framing:
        messages = [json.loads(line) for line in completed.stdout.splitlines()]
        if any("error" in message or message.get("result", {}).get("isError") for message in messages):
            raise RuntimeError("MCP fixture request failed")
        return {message["id"]: message["result"] for message in messages}
    data, responses = completed.stdout, {}
    while data:
        headers, sep, remainder = data.partition(b"\r\n\r\n")
        if not sep:
            raise RuntimeError("Incomplete MCP response headers")
        lengths = [line.split(b":", 1)[1].strip() for line in headers.split(b"\r\n") if line.lower().startswith(b"content-length:")]
        if len(lengths) != 1:
            raise RuntimeError("Invalid MCP response length")
        length = int(lengths[0])
        if len(remainder) < length:
            raise RuntimeError("Incomplete MCP response body")
        message = json.loads(remainder[:length])
        data = remainder[length:]
        if "error" in message or message.get("result", {}).get("isError"):
            raise RuntimeError("MCP fixture request failed")
        responses[message["id"]] = message["result"]
    return responses


with tempfile.TemporaryDirectory(prefix="aruvi-stdio-mcp-") as directory:
    root = Path(directory)
    environment = {key: value for key, value in os.environ.items() if not key.startswith("ARUVI_")}
    environment.update(ARUVI_APP_DATA_DIR=str(root), ARUVI_DB_PATH=str(root / "studio.db"))
    created = invoke(environment, [
        request(1, "initialize", {"protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": {"name": "fixture", "version": "1"}}),
        {"jsonrpc": "2.0", "method": "notifications/initialized"},
        request(2, "tools/list"),
        request(3, "tools/call", {"name": "aruvi_catalog", "arguments": {"action": "create_product", "arguments": {"name": "stdio fixture"}}}),
    ], line_framing=True)
    assert {1, 2, 3} == set(created)
    assert any(tool["name"] == "aruvi_catalog" for tool in created[2]["tools"])
    product = created[3]["structuredContent"]["result"]
    assert product["name"] == "stdio fixture"
    for line_framing in (True, False):
        listed = invoke(environment, [request(4, "tools/call", {"name": "aruvi_catalog", "arguments": {"action": "list_products", "arguments": {}}})], line_framing=line_framing)
        assert any(item["id"] == product["id"] for item in listed[4]["structuredContent"]["result"])
    print("Standalone MCP initialized, listed tools, created a product and retained it across restart with standard and legacy framing.")

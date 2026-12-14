"""Asks Godot's GDScript language server for the errors and warnings of each script.

Start the server first, then give the project folder and the scripts, relative to it:

    godot --headless --editor --path godot --lsp-port 6018 &
    python3 godot/tools/checks/lsp_check.py godot world/hero_look.gd world/silhouette.gd
"""
import json
import pathlib
import socket
import sys
import time

root = pathlib.Path(sys.argv[1]).resolve()
files = sys.argv[2:]
sock = socket.create_connection(("127.0.0.1", 6018), timeout=30)
buffer = b""


def send(message):
    body = json.dumps(message).encode()
    sock.sendall(b"Content-Length: %d\r\n\r\n" % len(body) + body)


def receive():
    global buffer
    while b"\r\n\r\n" not in buffer:
        buffer += sock.recv(65536)
    header, buffer = buffer.split(b"\r\n\r\n", 1)
    length = int([h for h in header.split(b"\r\n") if h.lower().startswith(b"content-length")][0]
                 .split(b":")[1])
    while len(buffer) < length:
        buffer += sock.recv(65536)
    body, buffer = buffer[:length], buffer[length:]
    return json.loads(body)


send({"jsonrpc": "2.0", "id": 1, "method": "initialize",
      "params": {"processId": None, "rootUri": root.as_uri(), "capabilities": {}}})
while True:
    message = receive()
    if message.get("id") == 1:
        break
send({"jsonrpc": "2.0", "method": "initialized", "params": {}})

results = {}
for name in files:
    path = root / name
    send({"jsonrpc": "2.0", "method": "textDocument/didOpen", "params": {"textDocument": {
        "uri": path.as_uri(), "languageId": "gdscript", "version": 1, "text": path.read_text()}}})
    deadline = time.time() + 15
    while time.time() < deadline:
        message = receive()
        if message.get("method") == "textDocument/publishDiagnostics" and \
                message["params"]["uri"] == path.as_uri():
            results[name] = message["params"]["diagnostics"]
            break

bad = 0
for name in files:
    diagnostics = results.get(name)
    if diagnostics is None:
        bad += 1
        print(f"{name} -> NO ANSWER")
    elif not diagnostics:
        print(f"{name} -> no diagnostics")
    else:
        bad += 1
        for d in diagnostics:
            line = d["range"]["start"]["line"] + 1
            print(f"{name}:{line} -> {d.get('severity')} {d['message']}")

sys.exit(1 if bad else 0)

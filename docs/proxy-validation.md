# Proxy Validation Acceptance Tests

These tests verify that `not-another-openapi-proxy` correctly validates `mcparr`
mock server responses against the `OpenAPI` specification. The proxy is
started between a `curl` client and the running mock server, and each response
is checked against the spec.

## Setup: Install not-another-openapi-proxy

The proxy binary is built from source and added to the `PATH`.

```shell,script(name="install-proxy",expected_exit_code=0)
cargo install --git https://codeberg.org/PurpleBooth/not-another-openapi-proxy.git --root target/proxy-install not-another-openapi-proxy
```

## Setup: Create a minimal test spec

This spec covers only the endpoints exercised by these acceptance tests.

```text,file(path="proxy-test-spec.json")
{
    "openapi": "3.0.3",
    "info": { "title": "Proxy Test API", "version": "1.0.0" },
    "paths": {
        "/api/v3/system/status": {
            "get": {
                "operationId": "getSystemStatus",
                "responses": {
                    "200": {
                        "description": "System status",
                        "content": {
                            "application/json": {
                                "schema": {
                                    "type": "object",
                                    "required": ["appName", "version"],
                                    "properties": {
                                        "appName": { "type": "string" },
                                        "version": { "type": "string" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
```

## Setup: Create a mock stub server

The stub server returns responses for the `Servarr` system-status endpoint.

```text,file(path="proxy-mock.py")
import http.server, json, sys, threading

mode = sys.argv[1] if len(sys.argv) > 1 else "valid"
port = int(sys.argv[2]) if len(sys.argv) > 2 else 19201

class Handler(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        if self.path == "/api/v3/system/status":
            if mode == "drifted":
                body = json.dumps({"version": "4.0.0.0"}).encode()
            else:
                body = json.dumps({
                    "appName": "Sonarr",
                    "version": "4.0.0.0",
                    "appData": "/config",
                    "isWindows": False
                }).encode()
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)
        else:
            self.send_response(404)
            self.end_headers()
    def log_message(self, *args):
        pass

server = http.server.HTTPServer(("127.0.0.1", port), Handler)
threading.Thread(target=server.serve_forever, daemon=True).start()

import time
time.sleep(999)
```

## Success path: valid response passes through the proxy

When the mock server returns a valid response that matches the spec, the
proxy forwards it unchanged.

```shell,background(name="mock-proxy-valid",ready_when="port:19201",timeout_secs=15)
python3 proxy-mock.py valid 19201
```

```shell,background(name="proxy-valid",ready_when="port:19200",timeout_secs=15)
export PATH="$PATH:$(pwd)/target/proxy-install/bin"
not-another-openapi-proxy proxy --spec proxy-test-spec.json --upstream http://127.0.0.1:19201 --listen 127.0.0.1:19200
```

```shell,script(name="valid-response-through-proxy",expected_exit_code=0)
curl -s -w '\nHTTP %{http_code}\n' http://127.0.0.1:19200/api/v3/system/status
```

```text,verify(script_name="valid-response-through-proxy")
{"appName": "Sonarr", "version": "4.0.0.0", "appData": "/config", "isWindows": false}
HTTP 200
```

## Error path: response body does not match the schema

When the mock server returns a response body missing a required field, the
proxy intercepts it and returns a `502` with a validation error.

```shell,background(name="mock-proxy-drifted",ready_when="port:19203",timeout_secs=15)
python3 proxy-mock.py drifted 19203
```

```shell,background(name="proxy-drifted",ready_when="port:19202",timeout_secs=15)
export PATH="$PATH:$(pwd)/target/proxy-install/bin"
not-another-openapi-proxy proxy --spec proxy-test-spec.json --upstream http://127.0.0.1:19203 --listen 127.0.0.1:19202
```

```shell,script(name="drifted-response-through-proxy",expected_exit_code=0)
curl -s -w '\nHTTP %{http_code}\n' http://127.0.0.1:19202/api/v3/system/status
```

```text,verify(script_name="drifted-response-through-proxy")
{"error":"response body does not match the schema: \"appName\" is a required property"}
HTTP 502
```

## Cleanup

```shell,script(name="proxy-cleanup",expected_exit_code=0)
rm -f proxy-mock.py proxy-test-spec.json
```

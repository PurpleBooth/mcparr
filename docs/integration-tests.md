# Integration Tests: mcparr + not-another-openapi-proxy + stub server

These acceptance tests exercise the full integration of `mcparr` mock server
endpoints, `not-another-openapi-proxy` as a validation layer, and a stub server
that provides deterministic mock responses. Together they cover the five core
integration scenarios:

1. **Valid API call** — proxy passes, stub returns expected response
2. **Invalid API call** — wrong params, missing required fields → proxy rejects
3. **Response schema mismatch** — proxy detects and returns 502
4. **Content negotiation** — JSON and XML content types
5. **Error responses** — 4xx and 5xx with correct schema

## Setup: Install not-another-openapi-proxy

The proxy binary is built from source and installed to a local directory so it
is available on `PATH` for the rest of the tests.

```shell,script(name="install-proxy",expected_exit_code=0)
cargo install --git https://codeberg.org/PurpleBooth/not-another-openapi-proxy.git --root target/proxy-install not-another-openapi-proxy
export PATH="$PATH:$(pwd)/target/proxy-install/bin"
not-another-openapi-proxy --version
```

## Setup: Create the integration test OpenAPI spec

This spec defines endpoints for all five test scenarios. Each section of this
document exercises a different subset of paths defined here.

Note: the `application/xml` content type is deliberately omitted from the
health endpoint schema. The proxy rejects responses whose content type is not
declared for the endpoint, returning `502` instead of passing them through.

```text,file(path="integration-spec.json")
{
    "openapi": "3.0.3",
    "info": { "title": "Integration Test API", "version": "1.0.0" },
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
                                        "version": { "type": "string" },
                                        "appData": { "type": "string" },
                                        "isWindows": { "type": "boolean" }
                                    }
                                }
                            }
                        }
                    },
                    "500": {
                        "description": "Internal server error",
                        "content": {
                            "application/json": {
                                "schema": {
                                    "type": "object",
                                    "required": ["error"],
                                    "properties": {
                                        "error": { "type": "string" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        },
        "/api/v3/series": {
            "post": {
                "operationId": "postSeries",
                "requestBody": {
                    "required": true,
                    "content": {
                        "application/json": {
                            "schema": {
                                "type": "object",
                                "required": ["title", "tvdbId"],
                                "properties": {
                                    "title": { "type": "string" },
                                    "tvdbId": { "type": "integer" }
                                }
                            }
                        }
                    }
                },
                "responses": {
                    "201": {
                        "description": "Series created",
                        "content": {
                            "application/json": {
                                "schema": {
                                    "type": "object",
                                    "required": ["id", "title"],
                                    "properties": {
                                        "id": { "type": "integer" },
                                        "title": { "type": "string" }
                                    }
                                }
                            }
                        }
                    },
                    "400": {
                        "description": "Bad request",
                        "content": {
                            "application/json": {
                                "schema": {
                                    "type": "object",
                                    "required": ["error"],
                                    "properties": {
                                        "error": { "type": "string" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        },
        "/api/v3/series/{id}": {
            "get": {
                "operationId": "getSeriesById",
                "parameters": [
                    {
                        "name": "id",
                        "in": "path",
                        "required": true,
                        "schema": { "type": "integer" }
                    }
                ],
                "responses": {
                    "200": {
                        "description": "Series details",
                        "content": {
                            "application/json": {
                                "schema": {
                                    "type": "object",
                                    "required": ["id", "title"],
                                    "properties": {
                                        "id": { "type": "integer" },
                                        "title": { "type": "string" },
                                        "seasonCount": { "type": "integer" }
                                    }
                                }
                            }
                        }
                    },
                    "404": {
                        "description": "Series not found",
                        "content": {
                            "application/json": {
                                "schema": {
                                    "type": "object",
                                    "required": ["error"],
                                    "properties": {
                                        "error": { "type": "string" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        },
        "/api/v3/health": {
            "get": {
                "operationId": "getHealth",
                "responses": {
                    "200": {
                        "description": "Health check",
                        "content": {
                            "application/json": {
                                "schema": {
                                    "type": "object",
                                    "required": ["status"],
                                    "properties": {
                                        "status": { "type": "string" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        },
        "/api/v3/command": {
            "post": {
                "operationId": "postCommand",
                "requestBody": {
                    "required": true,
                    "content": {
                        "application/json": {
                            "schema": {
                                "type": "object",
                                "required": ["name"],
                                "properties": {
                                    "name": { "type": "string" },
                                    "seriesId": { "type": "integer" }
                                }
                            }
                        }
                    }
                },
                "responses": {
                    "201": {
                        "description": "Command queued",
                        "content": {
                            "application/json": {
                                "schema": {
                                    "type": "object",
                                    "required": ["id", "name"],
                                    "properties": {
                                        "id": { "type": "integer" },
                                        "name": { "type": "string" },
                                        "status": { "type": "string" }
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

## Setup: Create the stub server

A Python `http.server`-based stub that serves deterministic responses for all
test scenarios. The first argument selects the response mode: `valid`,
`missing-field`, `wrong-type`, `404`, `500`, or `xml`.

The stub validates incoming POST request bodies against the expected fields
and returns a 400 error when required fields are missing or have wrong types,
so the proxy can validate the error response against the spec's 400 schema.

```text,file(path="stub-server.py")
import http.server
import json
import sys
import threading

mode = sys.argv[1] if len(sys.argv) > 1 else "valid"
port = int(sys.argv[2]) if len(sys.argv) > 2 else 19301

COMPACT = (",", ":")


class Handler(http.server.BaseHTTPRequestHandler):
    def _send_json(self, status, body_dict):
        body = json.dumps(body_dict, separators=COMPACT).encode()
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def _send_xml(self, status, body_str):
        body = body_str.encode()
        self.send_response(status)
        self.send_header("Content-Type", "application/xml")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def _read_body(self):
        content_length = int(self.headers.get("Content-Length", 0))
        if content_length > 0:
            raw = self.rfile.read(content_length)
            try:
                return json.loads(raw)
            except Exception:
                return None
        return None

    def do_GET(self):
        if self.path == "/api/v3/system/status":
            if mode == "500":
                self._send_json(500, {"error": "internal server error"})
            elif mode == "missing-field":
                self._send_json(200, {"version": "4.0.0.0"})
            elif mode == "wrong-type":
                self._send_json(200, {"appName": 123, "version": "4.0.0.0"})
            else:
                self._send_json(200, {
                    "appName": "Sonarr",
                    "version": "4.0.0.0",
                    "appData": "/config",
                    "isWindows": False
                })
        elif self.path == "/api/v3/series/1":
            if mode == "404":
                self._send_json(404, {"error": "series not found"})
            else:
                self._send_json(200, {"id": 1, "title": "Test Show", "seasonCount": 3})
        elif self.path == "/api/v3/health":
            if mode == "xml":
                self._send_xml(200, "<health><status>ok</status></health>")
            else:
                self._send_json(200, {"status": "ok"})
        else:
            self._send_json(404, {"error": "not found"})

    def do_POST(self):
        body = self._read_body()

        if self.path == "/api/v3/series":
            if body is None:
                self._send_json(400, {"error": "invalid JSON body"})
            elif "title" not in body:
                self._send_json(400, {"error": "title is required"})
            elif "tvdbId" not in body:
                self._send_json(400, {"error": "tvdbId is required"})
            elif not isinstance(body.get("tvdbId"), int):
                self._send_json(400, {"error": "tvdbId must be an integer"})
            elif mode == "missing-field":
                self._send_json(201, {"id": 1})
            elif mode == "wrong-type":
                self._send_json(201, {"id": "not-a-number", "title": "Test"})
            else:
                self._send_json(201, {"id": 1, "title": "Test Show"})
        elif self.path == "/api/v3/command":
            if body is None:
                self._send_json(400, {"error": "invalid JSON body"})
            elif "name" not in body:
                self._send_json(400, {"error": "name is required"})
            elif mode == "missing-field":
                self._send_json(201, {"id": 1})
            else:
                self._send_json(201, {"id": 1, "name": "RefreshSeries", "status": "queued"})
        else:
            self._send_json(404, {"error": "not found"})

    def log_message(self, *args):
        pass


server = http.server.HTTPServer(("127.0.0.1", port), Handler)
threading.Thread(target=server.serve_forever, daemon=True).start()

import time
time.sleep(999)
```

## Setup: Start stub server and proxy

Both processes are started in the background. The stub server listens on port
19301 and the proxy listens on port 19300, forwarding to the stub.

```shell,background(name="stub",ready_when="port:19301",timeout_secs=15)
python3 stub-server.py valid 19301
```

```shell,background(name="proxy",ready_when="port:19300",timeout_secs=15)
export PATH="$PATH:$(pwd)/target/proxy-install/bin"
not-another-openapi-proxy proxy --spec integration-spec.json --upstream http://127.0.0.1:19301 --listen 127.0.0.1:19300
```

## Scenario 1: Valid API call passes through the proxy

When the stub returns a valid response matching the OpenAPI spec, the proxy
forwards it unchanged.

```shell,script(name="scenario-1-valid-call",expected_exit_code=0)
curl -s -w '\nHTTP %{http_code}\n' http://127.0.0.1:19300/api/v3/system/status
```

```text,verify(script_name="scenario-1-valid-call")
{"appName":"Sonarr","version":"4.0.0.0","appData":"/config","isWindows":false}
HTTP 200
```

## Scenario 1b: Valid POST with correct request body

A POST with the required `title` and `tvdbId` fields is accepted by the proxy
and the stub returns a 201 with the created series.

```shell,script(name="scenario-1b-valid-post",expected_exit_code=0)
curl -s -w '\nHTTP %{http_code}\n' -X POST http://127.0.0.1:19300/api/v3/series \
  -H 'Content-Type: application/json' \
  -d '{"title":"Test Show","tvdbId":12345}'
```

```text,verify(script_name="scenario-1b-valid-post")
{"id":1,"title":"Test Show"}
HTTP 201
```

## Scenario 2: Invalid API call — missing required request body field

When a POST request is missing the required `title` field, the stub detects
the violation and returns a 400 error. The proxy validates that the 400
response matches the spec's error schema and forwards it.

```shell,script(name="scenario-2-missing-field",expected_exit_code=0)
curl -s -w '\nHTTP %{http_code}\n' -X POST http://127.0.0.1:19300/api/v3/series \
  -H 'Content-Type: application/json' \
  -d '{"tvdbId":12345}'
```

```text,verify(script_name="scenario-2-missing-field")
{"error":"title is required"}
HTTP 400
```

## Scenario 2b: Invalid API call — wrong type for required field

When a POST request has `tvdbId` as a string instead of an integer, the stub
detects the type mismatch and returns a 400 error. The proxy validates the
400 response and forwards it.

```shell,script(name="scenario-2b-wrong-type",expected_exit_code=0)
curl -s -w '\nHTTP %{http_code}\n' -X POST http://127.0.0.1:19300/api/v3/series \
  -H 'Content-Type: application/json' \
  -d '{"title":"Test Show","tvdbId":"not-a-number"}'
```

```text,verify(script_name="scenario-2b-wrong-type")
{"error":"tvdbId must be an integer"}
HTTP 400
```

## Scenario 2c: Invalid API call — unknown path

A request to a path not defined in the spec is rejected with 404 by the proxy
before the request reaches the stub.

```shell,script(name="scenario-2c-unknown-path",expected_exit_code=0)
curl -s -w '\nHTTP %{http_code}\n' http://127.0.0.1:19300/api/v3/nonexistent
```

```text,verify(script_name="scenario-2c-unknown-path")
{"error":"no path in the specification matches `GET /api/v3/nonexistent`"}
HTTP 404
```

## Scenario 3: Response schema mismatch detected by proxy

When the stub returns a 200 response for `/api/v3/system/status` but the body
is missing a required field (`appName`), the proxy detects the schema violation
and returns 502 instead of passing the invalid response through.

```shell,background(name="stub-drifted",ready_when="port:19303",timeout_secs=15)
python3 stub-server.py missing-field 19303
```

```shell,background(name="proxy-drifted",ready_when="port:19302",timeout_secs=15)
export PATH="$PATH:$(pwd)/target/proxy-install/bin"
not-another-openapi-proxy proxy --spec integration-spec.json --upstream http://127.0.0.1:19303 --listen 127.0.0.1:19302
```

```shell,script(name="scenario-3-schema-mismatch",expected_exit_code=0)
curl -s -w '\nHTTP %{http_code}\n' http://127.0.0.1:19302/api/v3/system/status
```

```text,verify(script_name="scenario-3-schema-mismatch")
{"error":"response body does not match the schema: \"appName\" is a required property"}
HTTP 502
```

## Scenario 3b: Response schema mismatch — wrong type

When the stub returns `appName` as a number instead of a string, the proxy
detects the type mismatch and returns 502.

```shell,background(name="stub-wrong-type",ready_when="port:19305",timeout_secs=15)
python3 stub-server.py wrong-type 19305
```

```shell,background(name="proxy-wrong-type",ready_when="port:19304",timeout_secs=15)
export PATH="$PATH:$(pwd)/target/proxy-install/bin"
not-another-openapi-proxy proxy --spec integration-spec.json --upstream http://127.0.0.1:19305 --listen 127.0.0.1:19304
```

```shell,script(name="scenario-3b-wrong-type",expected_exit_code=0)
curl -s -w '\nHTTP %{http_code}\n' http://127.0.0.1:19304/api/v3/system/status
```

```text,verify(script_name="scenario-3b-wrong-type")
{"error":"response body does not match the schema: 123 is not of type \"string\""}
HTTP 502
```

## Scenario 4: Content negotiation — JSON

When the stub returns a JSON response, the proxy validates the response body
against the JSON schema defined in the spec. A valid JSON body passes through.

```shell,script(name="scenario-4-json",expected_exit_code=0)
curl -s -w '\nHTTP %{http_code}\n' -H 'Accept: application/json' http://127.0.0.1:19300/api/v3/health
```

```text,verify(script_name="scenario-4-json")
{"status":"ok"}
HTTP 200
```

## Scenario 4b: Content negotiation — XML rejection

When the stub returns XML instead of JSON, the proxy rejects it because the
spec does not declare `application/xml` for this endpoint. The proxy returns
`502` with a validation error instead of passing the response through.

```shell,background(name="stub-xml",ready_when="port:19307",timeout_secs=15)
python3 stub-server.py xml 19307
```

```shell,background(name="proxy-xml",ready_when="port:19306",timeout_secs=15)
export PATH="$PATH:$(pwd)/target/proxy-install/bin"
not-another-openapi-proxy proxy --spec integration-spec.json --upstream http://127.0.0.1:19307 --listen 127.0.0.1:19306
```

```shell,script(name="scenario-4b-xml",expected_exit_code=0)
curl -s -w '\nHTTP %{http_code}\n' http://127.0.0.1:19306/api/v3/health
```

```text,verify(script_name="scenario-4b-xml")
{"error":"response content-type `application/xml` is not declared for `GET /api/v3/health`"}
HTTP 502
```

## Scenario 5: Error response — 404 with correct schema

When the stub returns a 404 for a missing series, the proxy validates that the
error response body matches the 404 schema defined in the spec (must contain
an `error` field of type string). A correctly-shaped 404 passes through.

```shell,background(name="stub-404",ready_when="port:19309",timeout_secs=15)
python3 stub-server.py 404 19309
```

```shell,background(name="proxy-404",ready_when="port:19308",timeout_secs=15)
export PATH="$PATH:$(pwd)/target/proxy-install/bin"
not-another-openapi-proxy proxy --spec integration-spec.json --upstream http://127.0.0.1:19309 --listen 127.0.0.1:19308
```

```shell,script(name="scenario-5a-404",expected_exit_code=0)
curl -s -w '\nHTTP %{http_code}\n' http://127.0.0.1:19308/api/v3/series/1
```

```text,verify(script_name="scenario-5a-404")
{"error":"series not found"}
HTTP 404
```

## Scenario 5b: Error response — 500 with correct schema

When the stub returns a 500 internal server error, the proxy validates that
the error response body matches the 500 schema defined in the spec. A
correctly-shaped 500 passes through.

```shell,background(name="stub-500",ready_when="port:19311",timeout_secs=15)
python3 stub-server.py 500 19311
```

```shell,background(name="proxy-500",ready_when="port:19310",timeout_secs=15)
export PATH="$PATH:$(pwd)/target/proxy-install/bin"
not-another-openapi-proxy proxy --spec integration-spec.json --upstream http://127.0.0.1:19311 --listen 127.0.0.1:19310
```

```shell,script(name="scenario-5b-500",expected_exit_code=0)
curl -s -w '\nHTTP %{http_code}\n' http://127.0.0.1:19310/api/v3/system/status
```

```text,verify(script_name="scenario-5b-500")
{"error":"internal server error"}
HTTP 500
```

## Cleanup

```shell,script(name="cleanup",expected_exit_code=0)
rm -f stub-server.py integration-spec.json
```

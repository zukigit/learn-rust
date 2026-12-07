# 32 - JSON-RPC

A simple protocol for sending requests and responses as JSON.

## Key ideas

[JSON-RPC 2.0](https://www.jsonrpc.org/specification) has three kinds of message:

| Kind | Has `id`? | Example |
|------|-----------|---------|
| **Request** | yes | `{"jsonrpc":"2.0","id":1,"method":"add","params":{"a":1,"b":2}}` |
| **Response** | yes (same id) | `{"jsonrpc":"2.0","id":1,"result":{"sum":3.0}}` |
| **Notification** | no | `{"jsonrpc":"2.0","method":"notifications/initialized"}` |

- A response has **either** `result` **or** `error`, never both.
- The response `id` must equal the request `id`, so the client can match them.
- Never reply to a notification.
- Standard error codes: `-32700` parse error, `-32600` invalid request,
  `-32601` method not found, `-32602` invalid params, `-32603` internal error.

## Rust techniques used

- `Option<Value>` for `id`: missing -> `None` -> notification.
- `let id = request.id?;` inside a function returning `Option` - return `None`
  (no reply) for notifications.
- `#[serde(default)]` for missing `params`.
- `.map_err(...)` to convert one error type into another before `?`.
- `impl Into<String>` so callers can pass `&str` or `String`.

## Run it

```bash
cargo run --bin 32_json_rpc
```

Then paste lines like these (one per line):

```json
{"jsonrpc":"2.0","id":1,"method":"ping"}
{"jsonrpc":"2.0","id":2,"method":"add","params":{"a":2,"b":3}}
{"jsonrpc":"2.0","id":3,"method":"add","params":{"a":"x"}}
{"jsonrpc":"2.0","id":4,"method":"nope"}
{"jsonrpc":"2.0","method":"echo","params":"no reply for me"}
not json
```

Or all at once:

```bash
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"ping"}' \
  '{"jsonrpc":"2.0","id":2,"method":"add","params":{"a":2,"b":3}}' \
  | cargo run -q --bin 32_json_rpc 2>/dev/null
```

## Try it yourself

- Add a `"multiply"` method.
- Send a request with a string id (`"id": "abc"`) and check the response id.

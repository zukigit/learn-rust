// JSON-RPC 2.0 is a tiny protocol: send a JSON "request", get a JSON "response".
// Spec: https://www.jsonrpc.org/specification
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::io::{self, BufRead, Write};

// A request from the client.
//   {"jsonrpc": "2.0", "id": 1, "method": "add", "params": {"a": 1, "b": 2}}
// If `id` is missing it is a NOTIFICATION: the server must NOT reply.
#[derive(Debug, Deserialize)]
struct Request {
    #[allow(dead_code)] // we read it but never use it
    jsonrpc: String,
    id: Option<Value>, // can be a number or a string, so keep it as Value
    method: String,
    #[serde(default)] // params are optional -> Value::Null
    params: Value,
}

// A response has EITHER `result` OR `error`, never both.
#[derive(Debug, Serialize)]
struct Response {
    jsonrpc: &'static str,
    id: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<RpcError>,
}

#[derive(Debug, Serialize)]
struct RpcError {
    code: i64,
    message: String,
}

// Standard error codes from the spec.
const PARSE_ERROR: i64 = -32700;
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;

impl Response {
    fn ok(id: Value, result: Value) -> Self {
        Response { jsonrpc: "2.0", id, result: Some(result), error: None }
    }
    fn err(id: Value, code: i64, message: impl Into<String>) -> Self {
        let error = RpcError { code, message: message.into() };
        Response { jsonrpc: "2.0", id, result: None, error: Some(error) }
    }
}

#[derive(Deserialize)]
struct AddParams {
    a: f64,
    b: f64,
}

// Run one method. Ok = result, Err = (code, message).
fn dispatch(method: &str, params: Value) -> Result<Value, (i64, String)> {
    match method {
        "ping" => Ok(json!({})),
        "echo" => Ok(params),
        "add" => {
            let p: AddParams = serde_json::from_value(params)
                .map_err(|e| (INVALID_PARAMS, e.to_string()))?;
            Ok(json!({ "sum": p.a + p.b }))
        }
        other => Err((METHOD_NOT_FOUND, format!("method '{}' not found", other))),
    }
}

// Turn one line of text into an optional response.
fn handle_line(line: &str) -> Option<Response> {
    let request: Request = match serde_json::from_str(line) {
        Ok(r) => r,
        Err(e) => return Some(Response::err(Value::Null, PARSE_ERROR, e.to_string())),
    };
    eprintln!("[log] method={} id={:?}", request.method, request.id);

    let result = dispatch(&request.method, request.params);

    // Notifications get no reply, even on error.
    let id = request.id?;
    Some(match result {
        Ok(value) => Response::ok(id, value),
        Err((code, message)) => Response::err(id, code, message),
    })
}

fn main() -> io::Result<()> {
    let mut stdout = io::stdout();
    eprintln!("[log] json-rpc server ready, send one JSON request per line");

    for line in io::stdin().lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        if let Some(response) = handle_line(&line) {
            // One response per line. `to_string` never adds newlines.
            let text = serde_json::to_string(&response).expect("response is valid JSON");
            writeln!(stdout, "{}", text)?;
            stdout.flush()?;
        }
    }
    Ok(())
}

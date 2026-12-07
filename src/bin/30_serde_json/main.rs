// serde = SERialize / DEserialize. serde_json = the JSON format for serde.
// They are external crates, added in Cargo.toml under [dependencies].
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

// `derive` generates the conversion code for us.
#[derive(Debug, Serialize, Deserialize)]
// Rust uses snake_case, JSON APIs often use camelCase. serde renames for us.
#[serde(rename_all = "camelCase")]
struct ToolInfo {
    name: String,
    description: String,
    input_schema: Value, // any JSON value: object, array, number, ...
    // Optional field: `None` is left out of the JSON entirely.
    #[serde(skip_serializing_if = "Option::is_none")]
    title: Option<String>,
}

// An enum with a "tag" field. JSON looks like:
//   {"type": "text", "text": "hi"}
//   {"type": "image", "data": "...", "mimeType": "image/png"}
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum Content {
    Text {
        text: String,
    },
    Image {
        data: String,
        #[serde(rename = "mimeType")]
        mime_type: String,
    },
}

#[derive(Debug, Deserialize)]
struct AddArgs {
    a: f64,
    b: f64,
    // Missing in the JSON? Use the type's default (false).
    #[serde(default)]
    round: bool,
}

fn main() -> Result<(), serde_json::Error> {
    // ---------- Rust -> JSON ----------
    let tool = ToolInfo {
        name: "add".to_string(),
        description: "Add two numbers".to_string(),
        // `json!` builds a Value with JSON-like syntax.
        input_schema: json!({
            "type": "object",
            "properties": { "a": { "type": "number" }, "b": { "type": "number" } },
            "required": ["a", "b"]
        }),
        title: None,
    };
    println!("compact: {}", serde_json::to_string(&tool)?);
    println!("pretty:\n{}", serde_json::to_string_pretty(&tool)?);

    let contents = vec![
        Content::Text { text: "5".to_string() },
        Content::Image { data: "iVBOR...".to_string(), mime_type: "image/png".to_string() },
    ];
    println!("contents: {}", serde_json::to_string(&contents)?);

    // ---------- JSON -> Rust (typed) ----------
    let args: AddArgs = serde_json::from_str(r#"{"a": 2.5, "b": 4}"#)?;
    let sum = if args.round { (args.a + args.b).round() } else { args.a + args.b };
    println!("args = {:?}, sum = {}", args, sum);

    // Bad JSON gives a helpful error instead of crashing.
    match serde_json::from_str::<AddArgs>(r#"{"a": "two"}"#) {
        Ok(a) => println!("parsed {:?}", a),
        Err(e) => println!("error: {}", e),
    }

    // ---------- JSON -> Value (untyped) ----------
    // Use `Value` when you don't know the shape ahead of time.
    let msg: Value = serde_json::from_str(
        r#"{"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "add"}}"#,
    )?;
    println!("method = {}", msg["method"]); // prints "tools/call" (with quotes)
    println!("method as &str = {:?}", msg["method"].as_str()); // Some("tools/call")
    println!("tool name = {:?}", msg["params"]["name"].as_str());
    println!("missing = {}", msg["nope"]); // missing keys give `null`, not a panic

    // Value -> typed struct.
    let back: AddArgs = serde_json::from_value(json!({"a": 1, "b": 2, "round": true}))?;
    println!("from_value = {:?}", back);

    Ok(())
}

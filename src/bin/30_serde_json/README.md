# 30 - Serde and JSON

How to turn Rust types into JSON and back. Your first lesson using
**external crates**.

## Adding crates

Crates are listed in `Cargo.toml`:

```toml
[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

Or add them from the terminal: `cargo add serde --features derive` and
`cargo add serde_json`. Docs for any crate: `https://docs.rs/<crate-name>`.

## Key ideas

- `#[derive(Serialize, Deserialize)]` generates the conversion code.
- `serde_json::to_string(&value)` -> JSON text. `to_string_pretty` for humans.
- `serde_json::from_str::<T>(text)` -> a typed Rust value (or an error).
- `serde_json::Value` = any JSON. Index it with `v["key"]`, read with
  `.as_str()`, `.as_i64()`, ... Missing keys give `null`, not a panic.
- `json!({ ... })` builds a `Value` with JSON syntax.
- Useful attributes:

| Attribute | Effect |
|-----------|--------|
| `#[serde(rename_all = "camelCase")]` | `input_schema` <-> `inputSchema` |
| `#[serde(rename = "mimeType")]` | rename one field |
| `#[serde(default)]` | missing field -> default value |
| `#[serde(skip_serializing_if = "Option::is_none")]` | omit `None` fields |
| `#[serde(tag = "type")]` | enum as `{"type": "text", ...}` |

## Run it

```bash
cargo run --bin 30_serde_json
```

## Try it yourself

- Add an optional `title: Some("Adder".into())` and see it appear in the output.
- Add a `Resource { uri: String }` variant to `Content`.
- Parse `{"a": 1}` into `AddArgs` and read the error.

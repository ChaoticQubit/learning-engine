use gateway_model::{Field, Shape};
use serde_json::{Map, Value, json};

/// The JSON schema of a shape, as strict as a provider can be asked to be.
pub(crate) fn schema(shape: &Shape) -> Value {
    match shape {
        Shape::Text => json!({"type": "string"}),
        Shape::Whole => json!({"type": "integer"}),
        Shape::OneOf(words) => json!({"type": "string", "enum": words.as_slice()}),
        Shape::List(items) => json!({"type": "array", "items": schema(items.shape())}),
        Shape::Object(fields) => object(fields.as_slice()),
    }
}

fn object(fields: &[Field]) -> Value {
    let noted = |field: &Field| {
        let mut entry = schema(&field.shape);
        entry["description"] = json!(field.note);
        (field.name.clone(), entry)
    };
    let properties: Map<String, Value> = fields.iter().map(noted).collect();
    let required: Vec<&str> = fields.iter().map(|field| field.name.as_str()).collect();
    json!({
        "type": "object",
        "properties": properties,
        "required": required,
        "additionalProperties": false,
    })
}

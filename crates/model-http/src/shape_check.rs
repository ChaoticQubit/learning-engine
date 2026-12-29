use gateway_model::{Field, Shape};
use serde_json::Value;

/// Whether the reply has every field, word and type the shape asks for, and
/// nothing more. A provider may promise this and still not keep it.
pub(crate) fn fits(value: &Value, shape: &Shape) -> bool {
    match shape {
        Shape::Text => value.is_string(),
        Shape::Whole => value.is_i64() || value.is_u64(),
        Shape::OneOf(words) => value
            .as_str()
            .is_some_and(|said| words.as_slice().iter().any(|word| word == said)),
        Shape::List(items) => value
            .as_array()
            .is_some_and(|list| list.iter().all(|entry| fits(entry, items.shape()))),
        Shape::Object(fields) => object_fits(value, fields.as_slice()),
    }
}

fn object_fits(value: &Value, fields: &[Field]) -> bool {
    let Some(entries) = value.as_object() else {
        return false;
    };
    let present = |field: &Field| {
        let entry = entries.get(&field.name);
        entry.is_some_and(|entry| fits(entry, &field.shape))
    };
    entries.len() == fields.len() && fields.iter().all(present)
}

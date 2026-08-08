use crate::util::json_escape;
use std::fmt::{Display, Write};

pub(crate) struct JsonObject {
    output: String,
    has_fields: bool,
}

impl JsonObject {
    pub(crate) fn new() -> Self {
        Self {
            output: "{".to_string(),
            has_fields: false,
        }
    }

    pub(crate) fn value(&mut self, key: &str, value: impl Display) -> &mut Self {
        self.write_key(key);
        let _ = write!(self.output, "{value}");
        self
    }

    pub(crate) fn string(&mut self, key: &str, value: &str) -> &mut Self {
        self.write_key(key);
        self.output.push('"');
        self.output.push_str(&json_escape(value));
        self.output.push('"');
        self
    }

    pub(crate) fn raw(&mut self, key: &str, value: &str) -> &mut Self {
        self.write_key(key);
        self.output.push_str(value);
        self
    }

    pub(crate) fn finish(mut self) -> String {
        self.output.push('}');
        self.output
    }

    fn write_key(&mut self, key: &str) {
        if self.has_fields {
            self.output.push(',');
        }
        self.has_fields = true;
        self.output.push('"');
        self.output.push_str(&json_escape(key));
        self.output.push_str("\":");
    }
}

#[cfg(test)]
mod tests {
    use super::JsonObject;

    #[test]
    fn object_preserves_field_order_and_json_escaping() {
        let mut nested = JsonObject::new();
        nested.value("ok", true);

        let mut object = JsonObject::new();
        object
            .value("schema_version", 1)
            .string("text", "line\n\"quoted\"")
            .raw("nested", &nested.finish());

        assert_eq!(
            object.finish(),
            "{\"schema_version\":1,\"text\":\"line\\n\\\"quoted\\\"\",\"nested\":{\"ok\":true}}"
        );
    }
}

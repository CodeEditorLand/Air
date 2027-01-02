//! # LibraryAir::Configuration::Schema::GenerateSchema: generate the Draft-07 JSON Schema for `AirConfiguration` from the typed schema rows

/// Generate the Draft-07 JSON Schema for `AirConfiguration` from the typed
/// schema rows.
///
/// Renders the typed root fields, section rows, bounds, enums, patterns and
/// formats of `Configuration::Schema::Row::Const` into the JSON object; the
/// required root names are the row owner's `Required` list.
pub fn Fn() -> JSONValue {
	let Schema = crate::Configuration::Schema::Row::Const;

	let mut Properties = Map::new();

	for Field in Schema.Fields {
		Properties.insert(Field.Name.to_string(), Render_Field(Field));
	}

	for Section in Schema.Sections {
		let mut Section_Fields = Map::new();

		for Field in Section.Fields {
			Section_Fields.insert(Field.Name.to_string(), Render_Field(Field));
		}

		let mut Object = Map::new();

		Object.insert("type".to_string(), json!("object"));

		if !Section.Description.is_empty() {
			Object
				.insert("description".to_string(), json!(Section.Description));
		}

		Object.insert(
			"properties".to_string(),
			JSONValue::Object(Section_Fields),
		);

		Properties.insert(Section.Name.to_string(), JSONValue::Object(Object));
	}

	let mut Out = Map::new();

	Out.insert("$schema".to_string(), json!(Schema.Schema));

	Out.insert("description".to_string(), json!(Schema.Description));

	Out.insert("properties".to_string(), JSONValue::Object(Properties));

	Out.insert("required".to_string(), json!(Schema.Required));

	Out.insert("title".to_string(), json!(Schema.Title));

	Out.insert("type".to_string(), json!("object"));

	JSONValue::Object(Out)
}

/// Render one typed property row as its JSON Schema object.
fn Render_Field(Field: &Field) -> JSONValue {
	let mut Out = Map::new();

	match Field.Kind {
		FieldType::Enum::String => {
			Out.insert("type".to_string(), json!("string"));
		},

		FieldType::Enum::Boolean => {
			Out.insert("type".to_string(), json!("boolean"));
		},

		FieldType::Enum::Integer => {
			Out.insert("type".to_string(), json!("integer"));

			if let Some(Minimum) = Field.Minimum {
				Out.insert("minimum".to_string(), json!(Minimum));
			}

			if let Some(Maximum) = Field.Maximum {
				Out.insert("maximum".to_string(), json!(Maximum));
			}
		},

		FieldType::Enum::StringOrNull => {
			Out.insert("type".to_string(), json!(["string", "null"]));
		},

		FieldType::Enum::StringArray => {
			Out.insert("type".to_string(), json!("array"));

			Out.insert("items".to_string(), json!({"type": "string"}));
		},
	}

	if !Field.Values.is_empty() {
		Out.insert("enum".to_string(), json!(Field.Values));
	}

	if !Field.Pattern.is_empty() {
		Out.insert("pattern".to_string(), json!(Field.Pattern));
	}

	if !Field.Format.is_empty() {
		Out.insert("format".to_string(), json!(Field.Format));
	}

	if !Field.Description.is_empty() {
		Out.insert("description".to_string(), json!(Field.Description));
	}

	JSONValue::Object(Out)
}

use serde_json::{Map, Value as JSONValue, json};

use crate::Configuration::Schema::Row::{Field, FieldType};

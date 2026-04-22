//! Bridges the `validator` crate into our localized [`AppError`] shape.

use serde_json::{Map, Value};
use validator::{ValidationErrors, ValidationErrorsKind};

use crate::error::{AppError, FieldError};

/// Convert a [`ValidationErrors`] into an `AppError::Validation` with
/// structured, localizable field-level information.
///
/// The returned error has no locale attached — handlers should attach one
/// via [`AppError::with_locale`] before returning.
pub fn from_validation_errors(errors: ValidationErrors) -> AppError {
    let mut fields = Vec::new();
    flatten_field_errors("", &errors, &mut fields);
    AppError::validation(fields)
}

fn flatten_field_errors(prefix: &str, errors: &ValidationErrors, out: &mut Vec<FieldError>) {
    for (field, kind) in errors.errors() {
        let name = if prefix.is_empty() {
            (*field).to_string()
        } else {
            format!("{prefix}.{field}")
        };

        match kind {
            ValidationErrorsKind::Field(errs) => {
                for e in errs {
                    let fluent_key = map_validator_code(&e.code);
                    let mut params: Map<String, Value> = Map::new();
                    params.insert("field".into(), Value::String(name.clone()));
                    for (k, v) in &e.params {
                        if k == "value" {
                            continue; // never leak the offending input back
                        }
                        params.insert(k.to_string(), v.clone());
                    }
                    out.push(FieldError {
                        field: name.clone(),
                        code: fluent_key.into(),
                        message: None,
                        params,
                    });
                }
            }
            ValidationErrorsKind::Struct(inner) => {
                flatten_field_errors(&name, inner, out);
            }
            ValidationErrorsKind::List(list) => {
                for (idx, inner) in list {
                    let indexed = format!("{name}[{idx}]");
                    flatten_field_errors(&indexed, inner, out);
                }
            }
        }
    }
}

fn map_validator_code(code: &str) -> &'static str {
    match code {
        "email" => "validation-email-invalid",
        "length" => "validation-length-min",
        "required" => "validation-required",
        _ => "validation-required",
    }
}

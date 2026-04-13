use std::collections::HashMap;

use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json;
use validator::Validate;

/// Trait alias for types that can be used with forms
pub trait FormData:
    Validate + Clone + Default + Serialize + for<'de> Deserialize<'de> + 'static
{
}

/// Blanket implementation for all types that satisfy the bounds
impl<T> FormData for T where
    T: Validate + Clone + Default + Serialize + for<'de> Deserialize<'de> + 'static
{
}

/// Type alias for form field value setter function
pub type SetValueFn = Box<dyn Fn(&str, String) + Send + Sync>;

pub struct Form<T> {
    pub values: RwSignal<HashMap<String, String>>,
    pub errors: RwSignal<HashMap<String, Option<String>>>,
    _phantom: std::marker::PhantomData<T>,
}

impl<T> Clone for Form<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Form<T> {}

impl<T> Default for Form<T> {
    fn default() -> Self {
        Self {
            values: RwSignal::new(Default::default()),
            errors: RwSignal::new(Default::default()),
            _phantom: std::marker::PhantomData,
        }
    }
}

impl<T> Form<T>
where
    T: FormData,
{
    pub fn value(&self, field: &str) -> String {
        self.values.get().get(field).cloned().unwrap_or_default()
    }

    pub fn error(&self, field: &str) -> Option<String> {
        self.errors.get().get(field).and_then(Clone::clone)
    }

    pub fn set_value(&self, field: &str, value: String) {
        let field = field.to_string();

        self.values.update(|values| {
            values.insert(field.clone(), value.clone());
        });

        let error = (!value.is_empty())
            .then(|| self.validate_field(&field))
            .flatten();

        self.errors.update(|errors| {
            errors.insert(field, error);
        });
    }

    fn validate_field(&self, field: &str) -> Option<String> {
        let data = self.map_to_struct(&self.values.get())?;

        data.validate()
            .err()?
            .field_errors()
            .get(field)?
            .first()?
            .message
            .as_ref()
            .map(|m| m.to_string())
    }

    fn map_to_struct(&self, values: &HashMap<String, String>) -> Option<T> {
        let default_value = serde_json::to_value(T::default()).ok()?;
        let mut default_map: HashMap<String, serde_json::Value> =
            serde_json::from_value(default_value).ok()?;

        for (key, value) in values {
            // Skip empty values - keep the default value from the struct
            if value.is_empty() {
                continue;
            }

            // Try to parse as number first, fall back to string
            let json_value = if let Ok(num) = value.parse::<i64>() {
                serde_json::Value::Number(num.into())
            } else if let Ok(num) = value.parse::<f64>() {
                serde_json::Number::from_f64(num)
                    .map(serde_json::Value::Number)
                    .unwrap_or_else(|| serde_json::Value::String(value.clone()))
            } else {
                serde_json::Value::String(value.clone())
            };
            default_map.insert(key.clone(), json_value);
        }

        serde_json::from_value(serde_json::to_value(default_map).ok()?).ok()
    }

    pub fn is_valid(&self) -> bool {
        self.errors.get().values().all(Option::is_none)
    }

    pub fn can_submit(&self) -> bool {
        let Some(data) = self.map_to_struct(&self.values.get()) else {
            return false;
        };
        data.validate().is_ok()
    }

    pub fn reset(&self) {
        self.values.set(Default::default());
        self.errors.set(Default::default());
    }

    pub fn get_data(&self) -> Option<T> {
        self.map_to_struct(&self.values.get())
    }

    pub fn validate_and_get(&self) -> Result<T, String> {
        let data = self
            .map_to_struct(&self.values.get())
            .ok_or_else(|| "Please fill in all required fields.".to_string())?;

        data.validate().map_err(|errors| {
            errors
                .field_errors()
                .values()
                .filter_map(|errs| errs.first())
                .filter_map(|err| err.message.as_ref())
                .map(|msg| msg.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        })?;

        Ok(data)
    }
}

pub fn use_form<T>() -> Form<T>
where
    T: FormData,
{
    Form::default()
}

#[derive(Clone, Copy)]
pub struct FormContext {
    pub values: RwSignal<HashMap<String, String>>,
    pub errors: RwSignal<HashMap<String, Option<String>>>,
    pub set_value: StoredValue<SetValueFn>,
}

#[derive(Clone)]
pub struct FieldContext {
    pub name: String,
}

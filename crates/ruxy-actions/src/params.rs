//! Parameter und ihr Schema. Die Validierung ist feldgenau (FR-ENG-002).

use std::collections::BTreeMap;

use ruxy_core::RuxyError;

/// Art eines Parameterfelds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParamKind {
    /// Freier Text.
    Text,
    /// Wahrheitswert, als `"true"` oder `"false"` übergeben.
    Bool,
}

/// Beschreibung eines Parameterfelds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParamField {
    /// Feldname.
    pub name: &'static str,
    /// Art des Werts.
    pub kind: ParamKind,
    /// Muss angegeben werden.
    pub required: bool,
    /// Standardwert, falls nicht angegeben.
    pub default: Option<&'static str>,
}

/// Schema einer Aktion. Die Felder sind statisch, damit Registry und UI sie ohne Heap lesen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParamSchema(pub &'static [ParamField]);

impl ParamSchema {
    /// Prüft Parameter gegen das Schema.
    ///
    /// # Errors
    /// `E_PARAM` mit Feldname bei unbekanntem Schlüssel, fehlendem Pflichtfeld oder
    /// ungültigem Bool-Wert.
    pub fn validate(&self, params: &Params) -> Result<(), RuxyError> {
        for key in params.0.keys() {
            if !self.0.iter().any(|f| f.name == key) {
                return Err(RuxyError::param(key.clone(), "unbekannter Parameter"));
            }
        }
        for field in self.0 {
            match params.0.get(field.name) {
                None if field.required => {
                    return Err(RuxyError::param(field.name, "Pflichtparameter fehlt"));
                }
                Some(value)
                    if field.kind == ParamKind::Bool && value != "true" && value != "false" =>
                {
                    return Err(RuxyError::param(field.name, "erwartet true oder false"));
                }
                _ => {}
            }
        }
        Ok(())
    }
}

/// Belegte Parameter eines Aufrufs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Params(BTreeMap<String, String>);

impl Params {
    /// Leere Parameter.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Setzt einen Wert und gibt die Parameter zurück (Verkettung).
    #[must_use]
    pub fn with(mut self, key: &str, value: &str) -> Self {
        self.0.insert(key.to_owned(), value.to_owned());
        self
    }

    /// Wert eines Textfelds oder der Standardwert.
    #[must_use]
    pub fn text<'a>(&'a self, name: &str, default: &'a str) -> &'a str {
        self.0.get(name).map_or(default, String::as_str)
    }

    /// Wert eines Pflichtfelds.
    ///
    /// # Errors
    /// `E_PARAM` mit Feldname, wenn der Wert fehlt.
    pub fn require(&self, name: &str) -> Result<&str, RuxyError> {
        self.0
            .get(name)
            .map(String::as_str)
            .ok_or_else(|| RuxyError::param(name, "Pflichtparameter fehlt"))
    }

    /// Wahrheitswert eines Felds oder der Standardwert.
    ///
    /// # Errors
    /// `E_PARAM`, wenn der Wert weder `true` noch `false` ist.
    pub fn flag(&self, name: &str, default: bool) -> Result<bool, RuxyError> {
        match self.0.get(name).map(String::as_str) {
            None => Ok(default),
            Some("true") => Ok(true),
            Some("false") => Ok(false),
            Some(_) => Err(RuxyError::param(name, "erwartet true oder false")),
        }
    }
}

#[cfg(test)]
mod tests {
    use ruxy_core::ErrorCode;

    use super::*;

    const SCHEMA: ParamSchema = ParamSchema(&[
        ParamField {
            name: "a",
            kind: ParamKind::Text,
            required: true,
            default: None,
        },
        ParamField {
            name: "flag",
            kind: ParamKind::Bool,
            required: false,
            default: Some("false"),
        },
    ]);

    #[test]
    fn missing_required_field_names_the_field() {
        let err = SCHEMA.validate(&Params::new()).err();
        assert_eq!(err.as_ref().map(|e| e.code), Some(ErrorCode::Param));
        assert_eq!(err.and_then(|e| e.field).as_deref(), Some("a"));
    }

    #[test]
    fn unknown_key_is_rejected() {
        let p = Params::new().with("a", "x").with("zzz", "1");
        assert!(SCHEMA.validate(&p).is_err());
    }

    #[test]
    fn bool_field_accepts_only_true_or_false() {
        assert!(
            SCHEMA
                .validate(&Params::new().with("a", "x").with("flag", "ja"))
                .is_err()
        );
        assert!(
            SCHEMA
                .validate(&Params::new().with("a", "x").with("flag", "true"))
                .is_ok()
        );
    }

    #[test]
    fn flag_falls_back_to_default() {
        assert_eq!(Params::new().flag("flag", true).ok(), Some(true));
    }
}

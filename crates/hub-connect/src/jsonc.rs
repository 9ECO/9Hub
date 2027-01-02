//! JSON with comments and trailing commas (Zed's `settings.json`), edited in
//! place: everything outside the keys we touch stays byte for byte.

use crate::doc::{shape_err, ConfigDoc, Snapshot};
use crate::{ConnectError, Result};
use jsonc_parser::ast::{Object, Value};
use jsonc_parser::common::Ranged;
use jsonc_parser::cst::{CstInputValue, CstObject, CstObjectProp, CstRootNode};
use jsonc_parser::{parse_to_ast, CollectOptions, ParseOptions};

/// What Zed's own parser accepts: comments and trailing commas, nothing else.
const OPTIONS: ParseOptions = ParseOptions {
    allow_comments: true,
    allow_trailing_commas: true,
    allow_loose_object_property_names: false,
    allow_missing_commas: false,
    allow_single_quoted_strings: false,
    allow_hexadecimal_numbers: false,
    allow_unary_plus_numbers: false,
    allow_bare_decimal_point_numbers: false,
    allow_non_finite_numbers: false,
    allow_extended_string_escapes: false,
};

/// Only object keys are addressable (no array selectors).
pub struct JsoncDoc {
    text: String,
}

enum Found {
    Missing,
    Object { empty: bool },
    Str(String),
    Other,
}

impl JsoncDoc {
    pub fn parse(text: &str, file: &str) -> Result<Self> {
        let err = |message: String| ConnectError::Parse {
            path: file.to_string(),
            message,
        };
        if text.trim().is_empty() {
            return Ok(Self {
                text: "{}\n".to_string(),
            });
        }
        let root = CstRootNode::parse(text, &OPTIONS).map_err(|e| err(e.to_string()))?;
        if root.object_value().is_none() {
            return Err(err("top-level value must be a JSON object".into()));
        }
        Ok(Self {
            text: text.to_string(),
        })
    }

    /// Run `f` on the value at `path`, with its byte range in the text.
    fn with<T>(&self, path: &[String], f: impl FnOnce(&Value, (usize, usize)) -> T) -> Option<T> {
        let ast = parse_to_ast(&self.text, &CollectOptions::default(), &OPTIONS).ok()?;
        let root = ast.value?;
        let mut cur = &root;
        for key in path {
            let Value::Object(o) = cur else { return None };
            cur = last_prop(o, key)?;
        }
        let range = (cur.start(), cur.end());
        Some(f(cur, range))
    }

    fn find(&self, path: &[String]) -> Found {
        self.with(path, |v, _| match v {
            Value::Object(o) => Found::Object {
                empty: o.properties.is_empty(),
            },
            Value::StringLit(s) => Found::Str(s.value.to_string()),
            _ => Found::Other,
        })
        .unwrap_or(Found::Missing)
    }

    /// The object at `parent` in a fresh syntax tree.
    fn cst_object(&self, parent: &[String]) -> Option<(CstRootNode, CstObject)> {
        let root = CstRootNode::parse(&self.text, &OPTIONS).ok()?;
        let mut cur = root.object_value()?;
        for key in parent {
            cur = cst_prop(&cur, key)?.object_value()?;
        }
        Some((root, cur))
    }

    fn put(&mut self, path: &[String], raw: &str, value: CstInputValue) -> Result<()> {
        if let Some((start, end)) = self.with(path, |_, r| r) {
            self.text.replace_range(start..end, raw);
            return Ok(());
        }
        let (last, parent) = path
            .split_last()
            .ok_or_else(|| shape_err("<jsonc>", path))?;
        let (root, obj) = self
            .cst_object(parent)
            .ok_or_else(|| shape_err("<jsonc>", parent))?;
        obj.append(last, value);
        self.text = root.to_string();
        Ok(())
    }

    /// Indentation of the line `path` starts on, for multi-line values.
    fn indent_of(&self, path: &[String]) -> String {
        let at = self.with(path, |_, (start, _)| start).unwrap_or(0);
        let line = self.text[..at].rfind('\n').map_or(0, |i| i + 1);
        self.text[line..]
            .chars()
            .take_while(|c| *c == ' ' || *c == '\t')
            .collect()
    }
}

/// The last definition of a repeated key wins, as in Zed.
fn last_prop<'a, 'b>(o: &'b Object<'a>, key: &str) -> Option<&'b Value<'a>> {
    o.properties
        .iter()
        .rev()
        .find(|p| p.name.as_str() == key)
        .map(|p| &p.value)
}

fn cst_prop(o: &CstObject, key: &str) -> Option<CstObjectProp> {
    o.properties()
        .into_iter()
        .rev()
        .find(|p| p.decoded_name().as_deref() == Some(key))
}

fn to_input(v: &serde_json::Value) -> CstInputValue {
    match v {
        serde_json::Value::Null => CstInputValue::Null,
        serde_json::Value::Bool(b) => CstInputValue::Bool(*b),
        serde_json::Value::Number(n) => CstInputValue::Number(n.to_string()),
        serde_json::Value::String(s) => CstInputValue::String(s.clone()),
        serde_json::Value::Array(a) => CstInputValue::Array(a.iter().map(to_input).collect()),
        serde_json::Value::Object(o) => {
            CstInputValue::Object(o.iter().map(|(k, v)| (k.clone(), to_input(v))).collect())
        }
    }
}

impl ConfigDoc for JsoncDoc {
    fn exists(&self, path: &[String]) -> bool {
        !matches!(self.find(path), Found::Missing)
    }
    fn is_container(&self, path: &[String]) -> bool {
        matches!(self.find(path), Found::Object { .. })
    }
    fn container_is_empty(&self, path: &[String]) -> bool {
        // A comment inside is the user's: keep the object.
        matches!(self.find(path), Found::Object { empty: true })
            && self
                .with(path, |_, (start, end)| {
                    self.text[start..end]
                        .trim_matches(['{', '}'])
                        .trim()
                        .is_empty()
                })
                .unwrap_or(false)
            && (!path.is_empty() || self.text.trim_start().starts_with('{'))
            && (!path.is_empty() || self.text.trim_end().ends_with('}'))
    }
    fn snapshot(&self, path: &[String]) -> Option<Snapshot> {
        self.with(path, |_, (start, end)| Snapshot {
            text: self.text[start..end].to_string(),
            is_table: false,
        })
    }
    fn create_container(&mut self, path: &[String]) -> Result<()> {
        self.put(path, "{}", CstInputValue::Object(Vec::new()))
    }
    fn set(&mut self, path: &[String], value: &serde_json::Value) -> Result<()> {
        let eol = if self.text.contains("\r\n") {
            "\r\n"
        } else {
            "\n"
        };
        let raw = format!("{value:#}").replace('\n', &format!("{eol}{}", self.indent_of(path)));
        // Already there (maybe reformatted by the tool): leave it alone.
        let same = self
            .snapshot(path)
            .and_then(|s| CstRootNode::parse(&s.text, &OPTIONS).ok())
            .and_then(|root| root.to_serde_value())
            .is_some_and(|v| &v == value);
        if same {
            return Ok(());
        }
        self.put(path, &raw, to_input(value))
    }
    fn restore(&mut self, path: &[String], snap: &Snapshot) -> Result<()> {
        if !self.exists(path) {
            self.create_container(path)?;
        }
        self.put(path, &snap.text, CstInputValue::Null)
    }
    fn remove(&mut self, path: &[String]) {
        let Some((last, parent)) = path.split_last() else {
            return;
        };
        if let Some((root, obj)) = self.cst_object(parent) {
            if let Some(p) = cst_prop(&obj, last) {
                p.remove();
                self.text = root.to_string();
            }
        }
    }
    fn get_str(&self, path: &[String]) -> Option<String> {
        match self.find(path) {
            Found::Str(s) => Some(s),
            _ => None,
        }
    }
    fn render(&self) -> String {
        self.text.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::{apply, kp, revert, Setting, State};
    use pretty_assertions::assert_eq;
    use serde_json::json;

    fn settings() -> Vec<Setting> {
        vec![
            Setting {
                path: kp(&["lm", "compat", "9Hub"]),
                value: json!({"url": "u", "models": [{"name": "m"}]}),
            },
            Setting {
                path: kp(&["agent", "default_model"]),
                value: json!({"provider": "9Hub", "model": "m"}),
            },
        ]
    }

    /// Connect then disconnect gives back the exact same text.
    #[test]
    fn apply_and_revert_is_lossless() {
        for original in [
            "{}\n",
            "// Zed settings\n//\n// more\n{\n  \"theme\": \"One Dark\",\n}\n",
            "{\n  \"theme\": \"One Dark\" // mine\n}\n",
            "{\n  \"theme\": \"One Dark\", // mine\n  /* x */\n}",
            "{\n\t\"lm\": {\n\t\t\"openai\": { \"v\": [1, 2,] }, // keep\n\t},\n\t\"z\": 1\n}\n",
            "{\n  \"agent\": {\n    // favourite\n    \"default_model\": { \"provider\": \"x\", /* y */ \"model\": \"z\" },\n    \"k\": true\n  }\n}\n",
            "{\r\n  \"a\": 1,\r\n  \"agent\": {\r\n    \"default_model\": {\r\n      \"provider\": \"x\"\r\n    }\r\n  }\r\n}\r\n",
        ] {
            let mut d = JsoncDoc::parse(original, "t").unwrap();
            let mut st = State::default();
            apply(&mut d, "t", &settings(), &mut st).unwrap();
            let on = d.render();
            let check = JsoncDoc::parse(&on, "t").expect(&on);
            assert_eq!(
                check.get_str(&kp(&["lm", "compat", "9Hub", "url"])).as_deref(),
                Some("u"),
                "{on}"
            );
            assert_eq!(
                check.get_str(&kp(&["agent", "default_model", "provider"])).as_deref(),
                Some("9Hub"),
                "{on}"
            );
            for comment in ["// mine", "// keep", "// favourite", "// Zed settings"] {
                assert_eq!(on.contains(comment), original.contains(comment), "{on}");
            }
            let mut again = JsoncDoc::parse(&on, "t").unwrap();
            apply(&mut again, "t", &settings(), &mut st).unwrap();
            assert_eq!(again.render(), on);
            revert(&mut d, &st).unwrap();
            assert_eq!(d.render(), original);
        }
    }

    /// A one-line file is spread over lines; its content comes back.
    #[test]
    fn one_line_file_keeps_its_content() {
        let mut d = JsoncDoc::parse("{\"a\":1}", "t").unwrap();
        let mut st = State::default();
        apply(&mut d, "t", &settings(), &mut st).unwrap();
        revert(&mut d, &st).unwrap();
        assert_eq!(d.render(), "{\n  \"a\":1\n}");
    }

    #[test]
    fn rejects_what_zed_rejects() {
        for bad in [
            "{ a: 1 }",
            "{'a': 1}",
            "{\"a\": 1 \"b\": 2}",
            "[1]",
            "{",
            "1",
            "// only",
        ] {
            assert!(JsoncDoc::parse(bad, "t").is_err(), "{bad}");
        }
    }

    #[test]
    fn last_duplicate_key_wins() {
        let mut d = JsoncDoc::parse("{\"a\": \"1\", \"a\": \"2\"}", "t").unwrap();
        assert_eq!(d.get_str(&kp(&["a"])).as_deref(), Some("2"));
        d.set(&kp(&["a"]), &json!("3")).unwrap();
        assert_eq!(d.render(), "{\"a\": \"1\", \"a\": \"3\"}");
    }
}

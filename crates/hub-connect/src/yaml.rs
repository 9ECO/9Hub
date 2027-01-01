//! Top-level keys of a YAML mapping (Goose `config.yaml`, Aider
//! `.aider.conf.yml`), edited line by line: a real parser finds where each
//! key's lines are, every other line stays byte for byte.

use crate::doc::{shape_err, ConfigDoc, Snapshot};
use crate::{ConnectError, Result};
use std::ops::Range;
use yaml_rust2::parser::{Event, MarkedEventReceiver, Parser};
use yaml_rust2::scanner::Marker;
use yaml_rust2::YamlLoader;

#[derive(Debug)]
struct Entry {
    key: String,
    /// The value, when it is a scalar.
    scalar: Option<String>,
    /// Lines holding the key and its value.
    lines: Range<usize>,
}

/// Only one-segment paths exist.
#[derive(Debug)]
pub struct YamlDoc {
    /// Lines with their own line ending.
    lines: Vec<String>,
    entries: Vec<Entry>,
}

/// Collects the root mapping's keys and the line each one starts on.
#[derive(Default)]
struct RootKeys {
    depth: usize,
    documents: usize,
    root_is_mapping: bool,
    /// The root value, when it is a scalar (an empty file is a null scalar).
    root_scalar: Option<String>,
    expect_value: bool,
    odd_key: bool,
    keys: Vec<(String, usize, Option<String>)>,
}

impl MarkedEventReceiver for RootKeys {
    fn on_event(&mut self, ev: Event, mark: Marker) {
        let node_start = matches!(
            ev,
            Event::Scalar(..)
                | Event::Alias(_)
                | Event::SequenceStart(..)
                | Event::MappingStart(..)
        );
        if node_start && self.depth == 1 && self.root_is_mapping {
            let text = match &ev {
                Event::Scalar(s, ..) => Some(s.clone()),
                _ => None,
            };
            if self.expect_value {
                if let Some(k) = self.keys.last_mut() {
                    k.2 = text;
                }
            } else if let Some(k) = text {
                self.keys.push((k, mark.line(), None));
            } else {
                self.odd_key = true;
            }
            self.expect_value = !self.expect_value;
        }
        match ev {
            Event::DocumentStart => self.documents += 1,
            Event::Scalar(s, ..) if self.depth == 0 => self.root_scalar = Some(s),
            Event::MappingStart(..) => {
                if self.depth == 0 {
                    self.root_is_mapping = true;
                }
                self.depth += 1;
            }
            Event::SequenceStart(..) => self.depth += 1,
            Event::MappingEnd | Event::SequenceEnd => self.depth -= 1,
            _ => {}
        }
    }
}

/// Does `line` start, in column 0, with `key` and a colon?
fn starts_with_key(line: &str, key: &str) -> bool {
    [key.to_string(), format!("\"{key}\""), format!("'{key}'")]
        .iter()
        .filter_map(|k| line.strip_prefix(k.as_str()))
        .any(|rest| rest.trim_start().starts_with(':'))
}

fn is_filler(line: &str) -> bool {
    let t = line.trim();
    t.is_empty() || t.starts_with('#')
}

/// `...` in column 0 ends the document; nothing may be added after it.
fn is_document_end(line: &str) -> bool {
    line.trim_end() == "..."
}

impl YamlDoc {
    pub fn parse(text: &str, file: &str) -> Result<Self> {
        let err = |message: String| ConnectError::Parse {
            path: file.to_string(),
            message,
        };
        // The loader also rejects duplicate keys and unknown anchors.
        YamlLoader::load_from_str(text).map_err(|e| err(e.to_string()))?;
        let mut root = RootKeys::default();
        Parser::new_from_str(text)
            .load(&mut root, true)
            .map_err(|e| err(e.to_string()))?;
        let lines: Vec<String> = text.split_inclusive('\n').map(str::to_string).collect();
        let no_content = lines
            .iter()
            .all(|l| is_filler(l) || is_document_end(l) || l.trim_end() == "---");
        if root.documents > 1 {
            return Err(err("expected a single YAML document".into()));
        }
        if !root.root_is_mapping && !no_content {
            return Err(err("top level must be `key: value` pairs".into()));
        }
        // One key per line from column 0, so that whole lines can be edited.
        let editable = !root.odd_key
            && root.keys.iter().all(|(k, line, _)| {
                line.checked_sub(1)
                    .and_then(|i| lines.get(i))
                    .is_some_and(|l| starts_with_key(l, k))
            })
            && root.keys.windows(2).all(|w| w[0].1 < w[1].1);
        if !editable {
            return Err(err(
                "top-level keys must be plain, unindented, and on their own lines".into(),
            ));
        }
        let mut entries = Vec::with_capacity(root.keys.len());
        for (i, (key, line, scalar)) in root.keys.iter().enumerate() {
            let start = line - 1;
            let mut end = root.keys.get(i + 1).map_or(lines.len(), |next| next.1 - 1);
            // Blank lines and comments before the next key belong to it.
            while end > start + 1
                && (is_filler(&lines[end - 1]) || is_document_end(&lines[end - 1]))
            {
                end -= 1;
            }
            entries.push(Entry {
                key: key.clone(),
                scalar: scalar.clone(),
                lines: start..end,
            });
        }
        Ok(Self { lines, entries })
    }

    fn find(&self, path: &[String]) -> Option<&Entry> {
        let [key] = path else { return None };
        self.entries.iter().find(|e| &e.key == key)
    }

    fn eol(&self) -> &'static str {
        if self.lines.iter().any(|l| l.ends_with("\r\n")) {
            "\r\n"
        } else {
            "\n"
        }
    }

    /// Replace (or append) the lines of `path`, then re-parse: a result that
    /// is not valid YAML with the same other keys is refused.
    fn put(&mut self, path: &[String], text: &str) -> Result<()> {
        let eol = self.eol();
        let mut lines = self.lines.clone();
        let (at, text) = match self.find(path) {
            Some(e) => {
                // Keep a missing newline at the end of the file missing.
                let open = !lines[e.lines.end - 1].ends_with('\n');
                let body = text.trim_end_matches(['\r', '\n']);
                let text = if open && e.lines.end == lines.len() {
                    body.to_string()
                } else {
                    format!("{body}{eol}")
                };
                (e.lines.clone(), text)
            }
            None => {
                let end = lines
                    .iter()
                    .position(|l| is_document_end(l))
                    .unwrap_or(lines.len());
                if end > 0 && !lines[end - 1].ends_with('\n') {
                    lines[end - 1].push_str(eol);
                }
                let body = text.trim_end_matches(['\r', '\n']);
                (end..end, format!("{body}{eol}"))
            }
        };
        lines.splice(at, text.split_inclusive('\n').map(str::to_string));
        *self = Self::parse(&lines.concat(), "<yaml>")?;
        Ok(())
    }
}

impl ConfigDoc for YamlDoc {
    fn exists(&self, path: &[String]) -> bool {
        path.is_empty() || self.find(path).is_some()
    }
    fn is_container(&self, path: &[String]) -> bool {
        path.is_empty()
    }
    fn container_is_empty(&self, path: &[String]) -> bool {
        path.is_empty() && self.lines.iter().all(|l| l.trim().is_empty())
    }
    fn snapshot(&self, path: &[String]) -> Option<Snapshot> {
        self.find(path).map(|e| Snapshot {
            text: self.lines[e.lines.clone()].concat(),
            is_table: false,
        })
    }
    fn create_container(&mut self, path: &[String]) -> Result<()> {
        Err(shape_err("<yaml>", path))
    }
    fn set(&mut self, path: &[String], value: &serde_json::Value) -> Result<()> {
        let [key] = path else {
            return Err(shape_err("<yaml>", path));
        };
        // A JSON scalar is a YAML scalar; strings stay quoted so that no
        // value is read as a number, a boolean or a comment.
        let want = match value {
            serde_json::Value::String(s) => s.clone(),
            serde_json::Value::Bool(b) => b.to_string(),
            _ => return Err(shape_err("<yaml>", path)),
        };
        // Already there (maybe restyled by the tool): leave it alone.
        if self.find(path).and_then(|e| e.scalar.as_ref()) == Some(&want) {
            return Ok(());
        }
        self.put(path, &format!("{key}: {value}"))
    }
    fn restore(&mut self, path: &[String], snap: &Snapshot) -> Result<()> {
        self.put(path, &snap.text)
    }
    fn remove(&mut self, path: &[String]) {
        let Some(range) = self.find(path).map(|e| e.lines.clone()) else {
            return;
        };
        let mut lines = self.lines.clone();
        lines.drain(range);
        if let Ok(d) = Self::parse(&lines.concat(), "<yaml>") {
            *self = d;
        }
    }
    fn get_str(&self, path: &[String]) -> Option<String> {
        self.find(path).and_then(|e| e.scalar.clone())
    }
    fn render(&self) -> String {
        self.lines.concat()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::{apply, kp, revert, Setting, State};
    use pretty_assertions::assert_eq;
    use serde_json::json;

    fn settings() -> Vec<Setting> {
        [("model", json!("openai/hub/x")), ("warn", json!(false))]
            .into_iter()
            .map(|(k, value)| Setting {
                path: kp(&[k]),
                value,
            })
            .collect()
    }

    #[test]
    fn apply_and_revert_is_lossless() {
        for original in [
            "",
            "# only a comment\n",
            "---\n# c\nmodel: gpt-4o # fav\n\n# next\nread:\n- a\n- b\n",
            "read: [a,\n  b]\nmodel: >-\n  folded\n  # not a comment\n\n# tail\n",
            "'model': 'x'\n\"warn\" : yes\nextensions:\n  dev:\n    enabled: true\n",
            "a: 1\r\nmodel: y\r\nb: |\r\n  text\r\n",
            "a: 1\n...\n",
            "ключ: значение\nmodel: é\n",
        ] {
            let mut d = YamlDoc::parse(original, "t").unwrap();
            let mut st = State::default();
            apply(&mut d, "t", &settings(), &mut st).unwrap();
            let on = d.render();
            let root = &YamlLoader::load_from_str(&on).unwrap()[0];
            assert_eq!(root["model"].as_str(), Some("openai/hub/x"), "{on}");
            assert_eq!(root["warn"].as_bool(), Some(false), "{on}");
            let mut again = YamlDoc::parse(&on, "t").unwrap();
            apply(&mut again, "t", &settings(), &mut st).unwrap();
            assert_eq!(again.render(), on);
            revert(&mut d, &st).unwrap();
            assert_eq!(d.render(), original);
        }
    }

    #[test]
    fn refuses_what_it_cannot_edit_safely() {
        for bad in [
            "{a: 1, b: 2}\n",
            "  a: 1\n  b: 2\n",
            "--- {a: 1}\n",
            "a: 1\n---\nb: 2\n",
            "- a\n- b\n",
            "just text\n",
            "a: 1\na: 2\n",
            "a: [1\n",
            "? [x, y]\n: 1\n",
        ] {
            let r = YamlDoc::parse(bad, "t");
            assert!(matches!(r, Err(ConnectError::Parse { .. })), "{bad}: {r:?}");
        }
    }

    /// Replacing an anchor that another key uses would break the file.
    #[test]
    fn edit_that_breaks_the_file_is_refused() {
        let text = "model: &m gpt\nweak: *m\n";
        let mut d = YamlDoc::parse(text, "t").unwrap();
        assert!(d.set(&kp(&["model"]), &json!("x")).is_err());
        assert_eq!(d.render(), text);
    }
}

//! What a command prints on stdout: its lines, or with `--json` one JSON object of the same
//! values, for scripts. Notes for a person go to stderr either way.
use anyhow::Result;
use serde::Serialize;
use serde_json::{Map, Value};

pub(crate) struct Output {
    json: Option<Map<String, Value>>,
}

impl Output {
    pub(crate) fn new(json: bool) -> Self {
        Self {
            json: json.then(Map::new),
        }
    }

    /// Print `line`, or with `--json` set `key` to `value`.
    pub(crate) fn put(
        &mut self,
        key: &str,
        value: impl Serialize,
        line: impl FnOnce() -> String,
    ) -> Result<()> {
        match &mut self.json {
            Some(object) => {
                object.insert(key.to_owned(), serde_json::to_value(value)?);
            }
            None => println!("{}", line()),
        }
        Ok(())
    }

    /// With `--json`, the object, for a caller that sends it elsewhere.
    #[cfg_attr(not(feature = "serve"), allow(dead_code))]
    pub(crate) fn into_object(self) -> Option<Map<String, Value>> {
        self.json
    }

    /// With `--json`, print the object.
    pub(crate) fn finish(self) -> Result<()> {
        if let Some(object) = self.json {
            println!("{}", serde_json::to_string_pretty(&Value::Object(object))?);
        }
        Ok(())
    }
}

pub(crate) const fn yes(value: bool) -> &'static str {
    if value { "yes" } else { "no" }
}

/// A file a command wrote: its path and size.
#[derive(Serialize)]
pub(crate) struct Written<'a> {
    pub file: &'a std::path::Path,
    pub bytes: usize,
}

use std::collections::{BTreeMap, BTreeSet};

use codedeck_site::{ErrorCode, SiteError, SiteResult};

/// One option accepted by a command.
#[derive(Clone, Copy)]
pub struct Spec {
    pub name: &'static str,
    pub value: bool,
    pub repeat: bool,
}

pub const fn flag(name: &'static str) -> Spec {
    Spec {
        name,
        value: false,
        repeat: false,
    }
}

pub const fn opt(name: &'static str) -> Spec {
    Spec {
        name,
        value: true,
        repeat: false,
    }
}

pub const fn multi(name: &'static str) -> Spec {
    Spec {
        name,
        value: true,
        repeat: true,
    }
}

/// Usage error rendered as `ErrorCode::Usage`.
pub fn usage(message: impl Into<String>) -> SiteError {
    SiteError::new(ErrorCode::Usage, message)
}

/// Parsed `--flag` / `--name value` / `--name=value` options.
pub struct Options {
    values: BTreeMap<&'static str, Vec<String>>,
    flags: BTreeSet<&'static str>,
}

impl Options {
    pub fn parse(raw: &[String], specs: &[Spec]) -> SiteResult<Self> {
        let lookup: BTreeMap<&'static str, Spec> =
            specs.iter().map(|spec| (spec.name, *spec)).collect();
        let mut values: BTreeMap<&'static str, Vec<String>> = BTreeMap::new();
        let mut flags = BTreeSet::new();
        let mut index = 0usize;
        while index < raw.len() {
            let token = &raw[index];
            let Some(body) = token.strip_prefix("--") else {
                return Err(usage(format!("unexpected argument {token:?}")));
            };
            let (name, inline) = match body.split_once('=') {
                Some((name, value)) => (format!("--{name}"), Some(value.to_owned())),
                None => (format!("--{body}"), None),
            };
            let Some(spec) = lookup.get(name.as_str()) else {
                return Err(usage(format!("unknown option {name}")));
            };
            if spec.value {
                let value = match inline {
                    Some(value) => value,
                    None => {
                        index += 1;
                        raw.get(index)
                            .cloned()
                            .ok_or_else(|| usage(format!("option {name} needs a value")))?
                    }
                };
                if spec.repeat {
                    values.entry(spec.name).or_default().push(value);
                } else {
                    values.insert(spec.name, vec![value]);
                }
            } else {
                if inline.is_some() {
                    return Err(usage(format!("option {name} takes no value")));
                }
                flags.insert(spec.name);
            }
            index += 1;
        }
        Ok(Self { values, flags })
    }

    pub fn has(&self, name: &str) -> bool {
        self.flags.contains(name)
    }

    pub fn value(&self, name: &str) -> Option<&str> {
        self.values
            .get(name)
            .and_then(|items| items.last())
            .map(String::as_str)
    }

    pub fn values(&self, name: &str) -> Vec<String> {
        self.values.get(name).cloned().unwrap_or_default()
    }

    pub fn required(&self, name: &str) -> SiteResult<&str> {
        self.value(name)
            .ok_or_else(|| usage(format!("missing required option {name}")))
    }

    pub fn usize_opt(&self, name: &str) -> SiteResult<Option<usize>> {
        self.value(name)
            .map(|raw| parse_usize(raw, name))
            .transpose()
    }

    pub fn usize_req(&self, name: &str) -> SiteResult<usize> {
        parse_usize(self.required(name)?, name)
    }

    pub fn i32_req(&self, name: &str) -> SiteResult<i32> {
        let raw = self.required(name)?;
        raw.parse::<i32>()
            .map_err(|_| usage(format!("option {name} expects an integer (got {raw:?})")))
    }

    pub fn u64_opt(&self, name: &str) -> SiteResult<Option<u64>> {
        self.value(name)
            .map(|raw| {
                raw.parse::<u64>().map_err(|_| {
                    usage(format!(
                        "option {name} expects a non-negative integer (got {raw:?})"
                    ))
                })
            })
            .transpose()
    }
}

fn parse_usize(raw: &str, name: &str) -> SiteResult<usize> {
    raw.parse::<usize>().map_err(|_| {
        usage(format!(
            "option {name} expects a non-negative integer (got {raw:?})"
        ))
    })
}

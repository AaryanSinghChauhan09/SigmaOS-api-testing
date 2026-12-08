#![forbid(unsafe_code)]
//! SigmaOS-api-testing: API testing model.
//!
//! Real implementation: tests, assertions, validation.
//! Replaces the 31-line stub.

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Test {
    pub id: String,
    pub name: String,
    pub endpoint: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assertion {
    pub id: String,
    pub test_id: String,
    pub expected: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApiTestingError {
    EmptyTestName,
    DuplicateTest(String),
    /// Underlying I/O failure (message form to keep the error Eq).
    Io(String),
    /// Malformed store line (1-based).
    CorruptLine(usize),
}

impl fmt::Display for ApiTestingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyTestName => write!(f, "test name must not be empty"),
            Self::DuplicateTest(id) => write!(f, "duplicate test {:?}", id),
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::CorruptLine(n) => write!(f, "corrupt store line {n}"),
        }
    }
}

impl std::error::Error for ApiTestingError {}

pub struct ApiTesting {
    pub name: String,
    tests: BTreeMap<String, Test>,
    assertions: BTreeMap<String, Assertion>,
}

impl ApiTesting {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            tests: BTreeMap::new(),
            assertions: BTreeMap::new(),
        }
    }

    pub fn add_test(&mut self, t: Test) -> Result<(), ApiTestingError> {
        if t.name.trim().is_empty() {
            return Err(ApiTestingError::EmptyTestName);
        }
        let id = t.id.clone();
        if self.tests.contains_key(&id) {
            return Err(ApiTestingError::DuplicateTest(id.clone()));
        }
        self.tests.insert(id, t);
        Ok(())
    }

    pub fn test_count(&self) -> usize {
        self.tests.len()
    }

    pub fn get_test(&self, id: &str) -> Option<&Test> {
        self.tests.get(id)
    }

    pub fn add_assertion(&mut self, a: Assertion) {
        self.assertions.insert(a.id.clone(), a);
    }

    pub fn get_assertion(&self, id: &str) -> Option<&Assertion> {
        self.assertions.get(id)
    }
    /// Iterate all test entries in id-sorted order.
    pub fn test_items(&self) -> impl Iterator<Item = &Test> {
        self.tests.values()
    }
    /// Iterate all assertion entries in id-sorted order.
    pub fn assertion_items(&self) -> impl Iterator<Item = &Assertion> {
        self.assertions.values()
    }
    /// Persist all entities to `path` as tab-separated text.
    pub fn save_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        let flat = |s: &str| s.replace(['\t', '\n', '\r'], " ");
        let mut out = String::new();
        for e in self.tests.values() {
            out.push_str(&format!(
                "T0\t{}\n",
                [flat(&e.id), flat(&e.name), flat(&e.endpoint)].join("\t")
            ));
        }
        for e in self.assertions.values() {
            out.push_str(&format!(
                "T1\t{}\n",
                [flat(&e.id), flat(&e.test_id), flat(&e.expected)].join("\t")
            ));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, out)
    }

    /// Load entities previously written by `save_to`.
    /// Missing files yield an empty manager; malformed lines are rejected.
    pub fn load_from(path: &std::path::Path) -> Result<Self, ApiTestingError> {
        let mut m = Self::new("default");
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(m),
            Err(e) => return Err(ApiTestingError::Io(e.to_string())),
        };
        for (lineno, line) in text.lines().enumerate() {
            let bad = || ApiTestingError::CorruptLine(lineno + 1);
            let fields: Vec<&str> = line.split('\t').collect();
            match fields.as_slice() {
                ["T0", rest @ ..] if rest.len() == 3 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_test(Test {
                        id: v[0].to_string(),
                        name: v[1].to_string(),
                        endpoint: v[2].to_string(),
                    })
                    .map_err(|_| bad())?;
                }
                ["T1", rest @ ..] if rest.len() == 3 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_assertion(Assertion {
                        id: v[0].to_string(),
                        test_id: v[1].to_string(),
                        expected: v[2].to_string(),
                    });
                }
                _ => return Err(bad()),
            }
        }
        Ok(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_aaa() {
        let a = ApiTesting::new("ApiTesting");
        assert_eq!(a.name, "ApiTesting");
        assert_eq!(a.test_count(), 0);
    }

    #[test]
    fn test_add_aaa() {
        let mut a = ApiTesting::new("ApiTesting");
        let test = Test {
            id: "t1".into(),
            name: "get-users".into(),
            endpoint: "/api/users".into(),
        };
        a.add_test(test).unwrap();
        assert_eq!(a.test_count(), 1);
    }

    #[test]
    fn test_empty_rejected_aaa() {
        let mut a = ApiTesting::new("ApiTesting");
        let test = Test {
            id: "x".into(),
            name: "".into(),
            endpoint: "x".into(),
        };
        assert!(a.add_test(test).is_err());
    }

    #[test]
    fn test_duplicate_rejected_aaa() {
        let mut a = ApiTesting::new("ApiTesting");
        let test = Test {
            id: "x".into(),
            name: "X".into(),
            endpoint: "x".into(),
        };
        a.add_test(test).unwrap();
        let test2 = Test {
            id: "x".into(),
            name: "X".into(),
            endpoint: "x".into(),
        };
        assert!(a.add_test(test2).is_err());
    }
}

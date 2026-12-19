#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnownGame {
    name: String,
    executable: String,
}

impl KnownGame {
    pub fn new(name: impl Into<String>, executable: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            executable: executable.into(),
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn executable(&self) -> &str {
        &self.executable
    }
}

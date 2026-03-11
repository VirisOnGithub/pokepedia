use std::fmt::Display;

pub struct Logger {
    pub name: String,
}

impl Logger {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
        }
    }

    pub fn log<A>(&self, message: A)
    where
        A: Display,
    {
        println!("[{}] {}", self.name, message);
    }
}

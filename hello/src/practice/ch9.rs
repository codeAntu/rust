// fn read_file(path: &str) -> Result<String, std::io::Error> {
//     std::fs::read_to_string(path)
// }

// pub fn run() {
//     let path = "hello/src/practice/ch9.rs";

//     // match read_file(path) {
//     //     Ok(content) => println!("File content:\n{}", content),
//     //     Err(e) => eprintln!("Error reading file: {}", e),
//     // }

// }

// fn read_file(path: &str) -> Result<String, std::io::Error> {
//     let content = std::fs::read_to_string(path)?;
//     Ok(content)
// }

// pub fn run() -> Result<(), std::io::Error> {
//     let path = "hello/src/practice/ch9.rs";

//     let content = read_file(path)?;
//     println!("File content:\n{}", content);

//     Ok(())
// }

// E9.3 Define a custom error enum ConfigError { Missing(String), Invalid(String) }
// Write fn parse_port(s: Option<&str>) -> Result<u16, ConfigError> that returns the correct variant for each failure.

enum ConfigError {
    Missing(String),
    Invalid(String),
}

fn parse_port(s: Option<&str>) -> Result<u16, ConfigError> {
    match s {
        None => Err(ConfigError::Missing("Port not specified".into())),
        Some(port_str) => {
            let port = port_str
                .parse::<u16>()
                .map_err(|_| ConfigError::Invalid("Invalid port number".into()))?;
            Ok(port)
        }
    }
}

use std::fmt;

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::Missing(msg) => write!(f, "Configuration missing: {msg}"),
            ConfigError::Invalid(msg) => write!(f, "Configuration invalid: {msg}"),
        }
    }
}

impl fmt::Debug for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::Missing(msg) => write!(f, "Missing: {msg}"),
            ConfigError::Invalid(msg) => write!(f, "Invalid: {msg}"),
        }
    }
}

pub fn run() {
    let err = ConfigError::Invalid("80800 is out of range".to_string());

    // Debug format ({:?}):
    println!("{:?}", err); // Output: Invalid("80800 is out of range")

    // Display format ({}):
    println!("{}", err); // Output: Configuration invalid: 80800 is out of range
}

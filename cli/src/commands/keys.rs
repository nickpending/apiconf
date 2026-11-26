use std::io::{IsTerminal, Read};

use crate::config::{Config, Key};
use crate::error::ApiconfError;

/// Where `add` reads the key value from.
pub enum KeySource {
    Prompt,
    Stdin,
}

pub fn add(
    provider: &str,
    name: Option<&str>,
    force: bool,
    source: KeySource,
) -> Result<(), ApiconfError> {
    let key_name = name.unwrap_or(provider);
    let mut config = Config::load()?;

    // Check if key already exists
    if config.keys.contains_key(key_name) && !force {
        return Err(ApiconfError::KeyExists(key_name.to_string()));
    }

    let value = match source {
        KeySource::Prompt => {
            rpassword::prompt_password(format!("Enter API key for {}: ", provider))
                .map_err(ApiconfError::KeyInput)?
        }
        KeySource::Stdin => {
            let stdin = std::io::stdin();
            let is_terminal = stdin.is_terminal();
            read_piped(stdin.lock(), is_terminal)?
        }
    };
    validate(&value)?;

    // Save the key
    config.keys.insert(
        key_name.to_string(),
        Key {
            provider: provider.to_string(),
            value,
            env_var: None,
        },
    );
    config.save()?;

    println!("Key '{}' added successfully.", key_name);
    Ok(())
}

/// Reads a key piped on stdin, dropping the one line terminator that ends it, as the prompt
/// does. A terminal is refused unread: its echo would show the key.
pub fn read_piped(mut reader: impl Read, is_terminal: bool) -> Result<String, ApiconfError> {
    if is_terminal {
        return Err(ApiconfError::StdinIsTerminal);
    }
    let mut value = String::new();
    reader
        .read_to_string(&mut value)
        .map_err(ApiconfError::KeyInput)?;
    if value.ends_with('\n') {
        value.pop();
        if value.ends_with('\r') {
            value.pop();
        }
    }
    Ok(value)
}

fn validate(value: &str) -> Result<(), ApiconfError> {
    if value.is_empty() {
        return Err(ApiconfError::EmptyKey);
    }
    if value.contains(['\0', '\r', '\n']) {
        return Err(ApiconfError::InvalidKey);
    }
    Ok(())
}

pub fn list() -> Result<(), ApiconfError> {
    let config = Config::load()?;

    if config.keys.is_empty() {
        println!("No keys configured.");
        return Ok(());
    }

    for (name, key) in &config.keys {
        println!("{} ({})", name, key.provider);
    }

    Ok(())
}

pub fn remove(name: &str) -> Result<(), ApiconfError> {
    let mut config = Config::load()?;

    if !config.keys.contains_key(name) {
        let available = config.keys.keys().cloned().collect::<Vec<_>>().join(", ");
        let available = if available.is_empty() {
            "none".to_string()
        } else {
            available
        };
        return Err(ApiconfError::KeyNotFound(name.to_string(), available));
    }

    config.keys.remove(name);
    config.save()?;

    println!("Key '{}' removed successfully.", name);
    Ok(())
}

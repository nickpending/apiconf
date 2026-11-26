use std::io::Read;

use apiconf::commands::keys::read_piped;
use apiconf::error::ApiconfError;

/// A terminal holding a typed key; reading it at all is the failure.
struct Terminal;

impl Read for Terminal {
    fn read(&mut self, _buf: &mut [u8]) -> std::io::Result<usize> {
        panic!("read_piped read from a terminal (sk-tty)");
    }
}

#[test]
fn c6_a_terminal_is_refused_before_anything_is_read() {
    let err = read_piped(Terminal, true).unwrap_err();
    assert!(matches!(err, ApiconfError::StdinIsTerminal), "got {err:?}");
    let message = err.to_string();
    assert!(message.contains("without --stdin"), "message: {message}");
    assert!(!message.contains("sk-tty"));
}

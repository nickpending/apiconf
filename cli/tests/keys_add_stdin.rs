use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_HOME: AtomicUsize = AtomicUsize::new(0);

struct Home(PathBuf);

impl Home {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!(
            "apiconf-stdin-{}-{}",
            std::process::id(),
            NEXT_HOME.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Home(dir)
    }

    fn config(&self) -> PathBuf {
        self.0.join(".config").join("apiconf").join("config.toml")
    }

    fn write_config(&self, body: &str) {
        let path = self.config();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, body).unwrap();
    }

    fn stored(&self, name: &str) -> Option<(String, String)> {
        let text = std::fs::read_to_string(self.config()).ok()?;
        let doc: toml::Value = toml::from_str(&text).unwrap();
        let key = doc.get("keys")?.get(name)?;
        Some((
            key.get("provider")?.as_str()?.to_string(),
            key.get("value")?.as_str()?.to_string(),
        ))
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

struct Run {
    code: i32,
    stdout: String,
    stderr: String,
}

fn add(home: &Path, args: &[&str], input: &[u8]) -> Run {
    let mut child = Command::new(env!("CARGO_BIN_EXE_apiconf"))
        .arg("keys")
        .arg("add")
        .args(args)
        .env("HOME", home)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    {
        let mut stdin = child.stdin.take().unwrap();
        // The child may exit before reading (clap refusal, existing key); a broken pipe is fine.
        let _ = stdin.write_all(input);
    }
    let out = child.wait_with_output().unwrap();
    Run {
        code: out.status.code().unwrap(),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

#[test]
fn c1_stores_a_piped_key_without_printing_it() {
    let home = Home::new();
    let run = add(
        &home.0,
        &["anthropic", "--name", "ember-shipyard", "--stdin"],
        b"sk-test-123\n",
    );
    assert_eq!(run.code, 0, "stderr: {}", run.stderr);
    assert_eq!(
        home.stored("ember-shipyard"),
        Some(("anthropic".to_string(), "sk-test-123".to_string()))
    );
    assert_eq!(run.stdout, "Key 'ember-shipyard' added successfully.\n");
    assert!(!run.stdout.contains("sk-test-123"));
    assert!(!run.stderr.contains("sk-test-123"));
}

#[test]
fn c2_drops_exactly_one_trailing_line_terminator() {
    let home = Home::new();
    let crlf = add(
        &home.0,
        &["openai", "--name", "crlf", "--stdin"],
        b"k-crlf\r\n",
    );
    assert_eq!(crlf.code, 0, "stderr: {}", crlf.stderr);
    let bare = add(&home.0, &["openai", "--name", "bare", "--stdin"], b"k-bare");
    assert_eq!(bare.code, 0, "stderr: {}", bare.stderr);
    let spaced = add(
        &home.0,
        &["openai", "--name", "spaced", "--stdin"],
        b"k-sp \n",
    );
    assert_eq!(spaced.code, 0, "stderr: {}", spaced.stderr);
    assert_eq!(home.stored("crlf").unwrap().1, "k-crlf");
    assert_eq!(home.stored("bare").unwrap().1, "k-bare");
    assert_eq!(home.stored("spaced").unwrap().1, "k-sp ");
}

#[test]
fn c3_refuses_empty_nul_and_line_breaks_writing_nothing() {
    for input in [&b""[..], b"\n"] {
        let home = Home::new();
        let run = add(&home.0, &["openai", "--stdin"], input);
        assert_eq!(run.code, 1, "input {input:?}, stderr: {}", run.stderr);
        assert_eq!(run.stderr, "Error: API key cannot be empty\n");
        assert!(!home.config().exists());
    }
    for (input, secret) in [
        (&b"a\0b"[..], "a\0b"),
        (b"ab\ncd\n", "ab\ncd"),
        (b"ef\n\n", "ef\n"),
        (b"gh\r", "gh\r"),
    ] {
        let home = Home::new();
        let run = add(&home.0, &["openai", "--stdin"], input);
        assert_eq!(run.code, 1, "input {input:?}, stderr: {}", run.stderr);
        assert_eq!(
            run.stderr,
            "Error: API key contains invalid characters (NUL bytes or line breaks)\n"
        );
        assert!(!run.stderr.contains(secret));
        assert!(!home.config().exists());
    }
}

#[test]
fn c4_existing_key_needs_force() {
    let home = Home::new();
    home.write_config("[keys.openai]\nprovider = \"openai\"\nvalue = \"old-value\"\n");
    let refused = add(&home.0, &["openai", "--stdin"], b"new-value\n");
    assert_eq!(refused.code, 1);
    assert_eq!(
        refused.stderr,
        "Error: Key 'openai' already exists. Use --force to overwrite.\n"
    );
    assert_eq!(home.stored("openai").unwrap().1, "old-value");

    let forced = add(&home.0, &["openai", "--stdin", "--force"], b"new-value\n");
    assert_eq!(forced.code, 0, "stderr: {}", forced.stderr);
    assert_eq!(home.stored("openai").unwrap().1, "new-value");
}

#[cfg(unix)]
#[test]
fn c5_config_is_owner_only_and_written_atomically() {
    use std::os::unix::fs::PermissionsExt;
    let home = Home::new();
    let run = add(&home.0, &["anthropic", "--stdin"], b"sk-mode\n");
    assert_eq!(run.code, 0, "stderr: {}", run.stderr);
    let mode = std::fs::metadata(home.config())
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o600);
    assert!(!home.config().with_extension("toml.tmp").exists());
}

#[test]
fn c7_unreadable_input_is_a_key_read_error() {
    let home = Home::new();
    let run = add(&home.0, &["anthropic", "--stdin"], &[0xff, 0xfe]);
    assert_eq!(run.code, 2, "stderr: {}", run.stderr);
    assert!(
        run.stderr.starts_with("Error: Failed to read API key:"),
        "stderr: {}",
        run.stderr
    );
    assert!(!home.config().exists());
}

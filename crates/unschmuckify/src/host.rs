//! What a checker needs from its surroundings: files, standard input, environment, output.
//! The native binary reads the real file system; the wasm build reads files the caller passed in, then the
//! host's file system through imported functions.

pub enum Entry {
    File(String),
    Dir(String),
}

pub trait Host {
    /// The file's text, decoded as Python's open(..., errors="replace") does; Err is the strerror text.
    fn read(&mut self, path: &str) -> Result<String, String>;
    fn stdin(&mut self) -> String;
    fn env(&self, key: &str) -> Option<String>;
    fn exists(&self, path: &str) -> bool;
    fn is_dir(&self, path: &str) -> bool;
    /// Directory entries (name, kind), any order.
    fn list_dir(&self, path: &str) -> Vec<Entry>;
    fn cwd(&self) -> String;
}

/// Standard output, collected.
#[derive(Default)]
pub struct Out {
    pub buf: String,
}

impl Out {
    pub fn line(&mut self, s: &str) {
        self.buf.push_str(s);
        self.buf.push('\n');
    }
}

/// `strerror` text for an io error, as Python prints `e.strerror`.
pub fn strerror(e: &std::io::Error) -> String {
    use std::io::ErrorKind::*;
    match e.kind() {
        NotFound => "No such file or directory".into(),
        PermissionDenied => "Permission denied".into(),
        IsADirectory => "Is a directory".into(),
        _ => {
            let s = e.to_string();
            match s.find(" (os error") {
                Some(i) => s[..i].to_string(),
                None => s,
            }
        }
    }
}

/// `os.environ.get(key, default).strip().lower() == "off"`
pub fn is_off(h: &dyn Host, default: &str) -> bool {
    let v = h.env("UNSCHMUCKIFY").unwrap_or_else(|| default.to_string());
    crate::pystr::strip(&v).to_lowercase() == "off"
}

/// The real file system. `stdin` and `env`, when set, replace the process's own (for tests).
#[cfg(not(target_arch = "wasm32"))]
#[derive(Default)]
pub struct FsHost {
    pub stdin: Option<String>,
    pub env: Option<std::collections::HashMap<String, String>>,
}

#[cfg(not(target_arch = "wasm32"))]
impl Host for FsHost {
    fn read(&mut self, path: &str) -> Result<String, String> {
        std::fs::read(path).map(|b| crate::pystr::decode(&b)).map_err(|e| strerror(&e))
    }
    fn stdin(&mut self) -> String {
        if let Some(s) = &self.stdin {
            return crate::pystr::universal_newlines(s);
        }
        let mut b = Vec::new();
        let _ = std::io::Read::read_to_end(&mut std::io::stdin(), &mut b);
        crate::pystr::decode(&b)
    }
    fn env(&self, key: &str) -> Option<String> {
        match &self.env {
            Some(m) => m.get(key).cloned(),
            None => std::env::var(key).ok(),
        }
    }
    fn exists(&self, path: &str) -> bool {
        std::path::Path::new(path).exists()
    }
    fn is_dir(&self, path: &str) -> bool {
        std::path::Path::new(path).is_dir()
    }
    fn list_dir(&self, path: &str) -> Vec<Entry> {
        let Ok(rd) = std::fs::read_dir(path) else { return vec![] };
        let mut out = vec![];
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            let link = e.file_type().map(|t| t.is_symlink()).unwrap_or(false);
            let dir = e.path().is_dir();
            if link && dir {
                continue; // os.walk lists a linked directory but does not enter it
            }
            out.push(if dir { Entry::Dir(name) } else { Entry::File(name) });
        }
        out
    }
    fn cwd(&self) -> String {
        std::env::current_dir().map(|p| p.to_string_lossy().into_owned()).unwrap_or_else(|_| ".".into())
    }
}

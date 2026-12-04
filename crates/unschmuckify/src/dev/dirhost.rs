//! A host whose relative paths and working directory are one folder, so a checker prints paths as a person
//! running it from that folder would see them.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use unschmuckify::host::{Entry, FsHost, Host};

pub struct DirHost {
    pub dir: PathBuf,
    inner: FsHost,
}

impl DirHost {
    pub fn new(dir: &Path) -> DirHost {
        DirHost { dir: dir.to_path_buf(), inner: FsHost { stdin: Some(String::new()), env: Some(HashMap::new()) } }
    }
    fn p(&self, path: &str) -> String {
        if path.starts_with('/') {
            path.to_string()
        } else {
            self.dir.join(path).to_string_lossy().into_owned()
        }
    }
}

impl Host for DirHost {
    fn read(&mut self, path: &str) -> Result<String, String> {
        let p = self.p(path);
        self.inner.read(&p)
    }
    fn stdin(&mut self) -> String {
        String::new()
    }
    fn env(&self, key: &str) -> Option<String> {
        self.inner.env(key)
    }
    fn exists(&self, path: &str) -> bool {
        self.inner.exists(&self.p(path))
    }
    fn is_dir(&self, path: &str) -> bool {
        self.inner.is_dir(&self.p(path))
    }
    fn list_dir(&self, path: &str) -> Vec<Entry> {
        self.inner.list_dir(&self.p(path))
    }
    fn cwd(&self) -> String {
        self.dir.to_string_lossy().into_owned()
    }
}

/// Run a checker on `args` from folder `dir`: (stdout, exit status).
pub fn run_in(dir: &Path, checker: &str, args: &[&str]) -> (String, i32) {
    let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    unschmuckify::run(checker, &args, &mut DirHost::new(dir))
}

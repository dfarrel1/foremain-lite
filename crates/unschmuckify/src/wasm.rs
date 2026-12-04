//! The wasm32-unknown-unknown entry point. No wasm-bindgen: a host (wasm/run.mjs in Node, or a page) loads
//! the module with WebAssembly.instantiate, provides the `env` imports below, and calls
//! `us_run(request) -> response`, both JSON:
//!   request  {"checker": "check-doc", "args": ["FILE"], "files": {"FILE": "text"}, "env": {...},
//!             "stdin": "...", "cwd": "/dir"}            (files, env, stdin and cwd are optional)
//!   response {"stdout": "...", "exit": 0}
//! A path found in "files" is read from there; any other path goes to the host imports. Buffers cross the
//! boundary as (ptr << 32 | len) in an i64; the host allocates with `us_alloc` and frees with `us_free`.

use crate::host::{Entry, Host};
use crate::pystr;
use serde_json::{json, Map, Value};

#[link(wasm_import_module = "env")]
extern "C" {
    /// File bytes, or -1 not found, -2 a directory, -3 permission denied, -4 another error.
    fn host_read(p: *const u8, l: usize) -> i64;
    /// 0 missing, 1 file, 2 directory.
    fn host_stat(p: *const u8, l: usize) -> i32;
    /// Entries as lines "d<TAB>name" or "f<TAB>name".
    fn host_list(p: *const u8, l: usize) -> i64;
    fn host_cwd() -> i64;
    fn host_stdin() -> i64;
    /// The variable's value, or -1 when unset.
    fn host_env(p: *const u8, l: usize) -> i64;
}

#[no_mangle]
pub extern "C" fn us_alloc(len: usize) -> *mut u8 {
    let b: Box<[u8]> = vec![0u8; len].into_boxed_slice();
    Box::into_raw(b) as *mut u8
}

/// # Safety
/// `p` and `len` must come from `us_alloc` or a buffer returned by `us_run`.
#[no_mangle]
pub unsafe extern "C" fn us_free(p: *mut u8, len: usize) {
    drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(p, len)));
}

fn take(v: i64) -> Option<Vec<u8>> {
    if v < 0 {
        return None;
    }
    let p = (v >> 32) as usize as *mut u8;
    let l = (v & 0xffff_ffff) as usize;
    // SAFETY: the host filled a buffer it got from us_alloc(l).
    let b = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(p, l)) };
    Some(b.into_vec())
}

fn give(bytes: Vec<u8>) -> i64 {
    let l = bytes.len();
    let p = Box::into_raw(bytes.into_boxed_slice()) as *mut u8 as usize;
    ((p as i64) << 32) | l as i64
}

struct WasmHost {
    files: Map<String, Value>,
    env: Option<Map<String, Value>>,
    stdin: Option<String>,
    cwd: Option<String>,
}

impl Host for WasmHost {
    fn read(&mut self, path: &str) -> Result<String, String> {
        if let Some(t) = self.files.get(path).and_then(|v| v.as_str()) {
            return Ok(pystr::universal_newlines(t));
        }
        // SAFETY: plain FFI call with a valid slice.
        let r = unsafe { host_read(path.as_ptr(), path.len()) };
        match r {
            -1 => Err("No such file or directory".into()),
            -2 => Err("Is a directory".into()),
            -3 => Err("Permission denied".into()),
            r if r < 0 => Err("Input/output error".into()),
            r => Ok(pystr::decode(&take(r).unwrap_or_default())),
        }
    }
    fn stdin(&mut self) -> String {
        if let Some(s) = &self.stdin {
            return pystr::universal_newlines(s);
        }
        // SAFETY: plain FFI call.
        pystr::decode(&take(unsafe { host_stdin() }).unwrap_or_default())
    }
    fn env(&self, key: &str) -> Option<String> {
        if let Some(m) = &self.env {
            return m.get(key).and_then(|v| v.as_str()).map(|s| s.to_string());
        }
        // SAFETY: plain FFI call with a valid slice.
        take(unsafe { host_env(key.as_ptr(), key.len()) }).map(|b| String::from_utf8_lossy(&b).into_owned())
    }
    fn exists(&self, path: &str) -> bool {
        self.files.contains_key(path) || self.is_dir(path) || {
            // SAFETY: plain FFI call with a valid slice.
            unsafe { host_stat(path.as_ptr(), path.len()) != 0 }
        }
    }
    fn is_dir(&self, path: &str) -> bool {
        let prefix = format!("{}/", path.trim_end_matches('/'));
        self.files.keys().any(|k| k.starts_with(&prefix)) || {
            // SAFETY: plain FFI call with a valid slice.
            unsafe { host_stat(path.as_ptr(), path.len()) == 2 }
        }
    }
    fn list_dir(&self, path: &str) -> Vec<Entry> {
        let prefix = format!("{}/", path.trim_end_matches('/'));
        let mut out: Vec<Entry> = vec![];
        let mut seen = std::collections::HashSet::new();
        for k in self.files.keys() {
            if let Some(rest) = k.strip_prefix(&prefix) {
                let (name, dir) = match rest.find('/') {
                    Some(i) => (&rest[..i], true),
                    None => (rest, false),
                };
                if seen.insert(name.to_string()) {
                    out.push(if dir { Entry::Dir(name.into()) } else { Entry::File(name.into()) });
                }
            }
        }
        if !out.is_empty() {
            return out;
        }
        // SAFETY: plain FFI call with a valid slice.
        let raw = take(unsafe { host_list(path.as_ptr(), path.len()) }).unwrap_or_default();
        String::from_utf8_lossy(&raw)
            .lines()
            .filter_map(|l| {
                let (k, n) = l.split_once('\t')?;
                Some(if k == "d" { Entry::Dir(n.into()) } else { Entry::File(n.into()) })
            })
            .collect()
    }
    fn cwd(&self) -> String {
        if let Some(c) = &self.cwd {
            return c.clone();
        }
        // SAFETY: plain FFI call.
        take(unsafe { host_cwd() }).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_else(|| "/".into())
    }
}

/// # Safety
/// `p`/`len` must be a buffer from `us_alloc` holding the request JSON; it is freed here.
#[no_mangle]
pub unsafe extern "C" fn us_run(p: *mut u8, len: usize) -> i64 {
    let req = Box::from_raw(std::ptr::slice_from_raw_parts_mut(p, len)).into_vec();
    let v: Value = serde_json::from_slice(&req).unwrap_or(Value::Null);
    let checker = v["checker"].as_str().unwrap_or("").to_string();
    let args: Vec<String> = v["args"]
        .as_array()
        .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect())
        .unwrap_or_default();
    let mut host = WasmHost {
        files: v["files"].as_object().cloned().unwrap_or_default(),
        env: v["env"].as_object().cloned(),
        stdin: v["stdin"].as_str().map(String::from),
        cwd: v["cwd"].as_str().map(String::from),
    };
    let (stdout, exit) = crate::run(&checker, &args, &mut host);
    give(json!({"stdout": stdout, "exit": exit}).to_string().into_bytes())
}

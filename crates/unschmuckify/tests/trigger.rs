//! The trigger test asks a model which skill each task in skills/unschmuckify/tests/tasks.tsv loads. It needs
//! the `claude` CLI and costs tokens, so it is ignored by default:
//!   cargo test -p unschmuckify --features dev --test trigger -- --ignored
#[test]
#[ignore = "calls the claude CLI"]
fn each_subskill_fires_on_its_own_tasks() {
    let st = std::process::Command::new(env!("CARGO"))
        .args([
            "run",
            "-p",
            "unschmuckify",
            "--release",
            "--features",
            "dev",
            "--bin",
            "unschmuckify-dev",
            "--",
            "trigger-test",
        ])
        .status()
        .expect("cargo");
    assert!(st.success(), "trigger-test reported misses; see skills/unschmuckify/tests/trigger-results.txt");
}

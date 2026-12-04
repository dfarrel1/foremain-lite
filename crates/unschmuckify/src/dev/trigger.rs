//! Trigger test for the unschmuckify skills: does each subskill fire on its own domain's tasks and not others'?
//!
//! A model gets only the seven skills' names and descriptions (from each SKILL.md) and the tasks in
//! skills/unschmuckify/tests/tasks.tsv, and says which skills each task should load, as Claude Code decides
//! from descriptions alone. Pass: for every task the expected subskill is chosen and no other subskill is,
//! except those listed after "+"; the router may be chosen alongside any. A task marked "none" loads no
//! unschmuckify skill. Needs the `claude` CLI. Writes the last run's choices to tests/trigger-results.txt.

use crate::root;
use std::collections::{BTreeSet, HashMap};
use std::process::Command;

const NAMES: [&str; 7] = [
    "unschmuckify",
    "unschmuckify-writing",
    "unschmuckify-documents",
    "unschmuckify-ui",
    "unschmuckify-code",
    "unschmuckify-systems",
    "unschmuckify-generated",
];

fn description(name: &str) -> String {
    let text = std::fs::read_to_string(root().join("skills").join(name).join("SKILL.md")).unwrap();
    let line = text.lines().find_map(|l| l.strip_prefix("description:")).unwrap_or("").trim().to_string();
    if line.starts_with('"') && line.ends_with('"') && line.len() >= 2 {
        line[1..line.len() - 1].replace("\\\"", "\"")
    } else {
        line
    }
}

fn tasks() -> Vec<(String, String)> {
    let text = std::fs::read_to_string(root().join("skills/unschmuckify/tests/tasks.tsv")).unwrap();
    text.lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .filter_map(|l| l.split_once('\t').map(|(a, b)| (a.to_string(), b.to_string())))
        .collect()
}

fn ask(model: &str, ts: &[(String, String)], retry: u32) -> Result<HashMap<usize, Vec<String>>, String> {
    let skills: Vec<String> = NAMES.iter().map(|n| format!("- {n}: {}", description(n))).collect();
    let listing: Vec<String> = ts.iter().enumerate().map(|(i, (_, t))| format!("{}. {t}", i + 1)).collect();
    let prompt = format!(
        "You are Claude Code deciding which skills to load. A skill is loaded only when its description says it \
         applies to the task. Other skills also exist for running tests, searching and editing; those are not \
         listed, so a task may load none of these.\n\nSkills:\n{}\n\nTasks:\n{}\n\nFor each task, list the names of \
         every listed skill you would load. Reply with JSON only: {{\"1\": [\"name\", ...], \"2\": [], ...}}",
        skills.join("\n"),
        listing.join("\n")
    );
    let o =
        Command::new("claude").args(["-p", "--model", model, &prompt]).output().map_err(|e| format!("claude: {e}"))?;
    let out = String::from_utf8_lossy(&o.stdout).into_owned();
    let (Some(a), Some(b)) = (out.find('{'), out.rfind('}')) else {
        return Err(format!("no JSON in model output:\n{out}"));
    };
    let v: serde_json::Value = serde_json::from_str(&out[a..=b]).map_err(|e| format!("{e}: {out}"))?;
    let mut got = HashMap::new();
    if let Some(m) = v.as_object() {
        for (k, x) in m {
            if let Ok(i) = k.parse::<usize>() {
                got.insert(
                    i,
                    x.as_array()
                        .map(|a| a.iter().filter_map(|s| s.as_str().map(String::from)).collect())
                        .unwrap_or_default(),
                );
            }
        }
    }
    let missing: Vec<usize> = (1..=ts.len()).filter(|i| !got.contains_key(i)).collect();
    if !missing.is_empty() {
        if retry > 0 {
            return ask(model, ts, retry - 1);
        }
        return Err(format!("the model's answer left out tasks {missing:?}"));
    }
    Ok(got)
}

pub fn main(args: &[&str]) -> i32 {
    let opt = |k: &str, d: &str| {
        args.iter().position(|a| *a == k).and_then(|i| args.get(i + 1)).map(|s| s.to_string()).unwrap_or(d.into())
    };
    let model = opt("--model", "sonnet");
    let runs: usize = opt("--runs", "1").parse().unwrap_or(1);
    let ts = tasks();
    let (mut misses, mut lines) = (vec![], vec![]);
    for run in 0..runs {
        let got = match ask(&model, &ts, 2) {
            Ok(g) => g,
            Err(e) => {
                println!("trigger-test: {e}");
                return 1;
            }
        };
        for (i, (exp, task)) in ts.iter().enumerate() {
            let chosen: BTreeSet<String> = got.get(&(i + 1)).cloned().unwrap_or_default().into_iter().collect();
            let subs: BTreeSet<&String> = chosen.iter().filter(|c| *c != "unschmuckify").collect();
            let mut parts = exp.split('+');
            let need = parts.next().unwrap_or("");
            let allowed: BTreeSet<&str> = parts.chain(std::iter::once(need)).collect();
            let ok = if need == "none" {
                chosen.is_empty()
            } else {
                subs.iter().any(|s| *s == need) && subs.iter().all(|s| allowed.contains(s.as_str()))
            };
            let line = format!(
                "{} run{} expected={exp:24} chose={:?}  {task}",
                if ok { "ok  " } else { "MISS" },
                run + 1,
                chosen
            );
            if !ok {
                misses.push(line.clone());
            }
            lines.push(line);
        }
    }
    let path = root().join("skills/unschmuckify/tests/trigger-results.txt");
    std::fs::write(path, format!("model={model} runs={runs} tasks={}\n{}\n", ts.len(), lines.join("\n"))).unwrap();
    for m in &misses {
        println!("{m}");
    }
    let total = ts.len() * runs;
    println!("trigger-test: {}/{total} as expected (model {model})", total - misses.len());
    i32::from(!misses.is_empty())
}

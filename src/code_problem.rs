//! LeetCode-style coding problems, built Polygon-style and judged on device.
//!
//! The model authors the STATEMENT, a reference solution, a test GENERATOR,
//! and a few sample cases — never the hidden test suite. The engine then
//! compiles the reference and generator locally, derives the full suite by
//! running the generator over seeds (low seeds are edge cases by contract),
//! computes expected outputs with the reference, and accepts the problem
//! only when the reference reproduces the model's samples exactly. Judging
//! compiles the learner's code against a hidden harness and token-compares
//! stdout per test.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Mutex;
use std::time::Duration;

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::anthropic::{AnthropicClient, MessageSpec};
use crate::model::{JobLedger, SourceDocument};

const HIDDEN_TESTS: usize = 20;
const RUN_TIMEOUT: Duration = Duration::from_secs(2);
const GEN_TIMEOUT: Duration = Duration::from_secs(5);
const COMPILE_TIMEOUT: Duration = Duration::from_secs(45);
const MAX_TEST_BYTES: usize = 512 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeSample {
    pub input: String,
    pub output: String,
    #[serde(default)]
    pub explanation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeProblem {
    pub id: String,
    pub title: String,
    /// easy | medium | hard
    pub difficulty: String,
    pub statement_md: String,
    pub constraints: Vec<String>,
    pub starter_code: String,
    pub samples: Vec<CodeSample>,
    pub note_paths: Vec<String>,
    pub test_count: usize,
}

#[derive(Debug, Deserialize)]
struct Authored {
    title: String,
    difficulty: String,
    statement_md: String,
    constraints: Vec<String>,
    starter_code: String,
    solution_class: String,
    harness_main: String,
    generator_cpp: String,
    samples: Vec<CodeSample>,
}

fn problems_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("code-problems")
}

fn problem_dir(data_dir: &Path, id: &str) -> PathBuf {
    problems_dir(data_dir).join(id)
}

/// Author + verify + persist one problem from the selected notes. The
/// composition is deliberately cross-note: coding problems are where
/// unrelated topics are ALLOWED to meet.
pub async fn build(
    client: &AnthropicClient,
    model: &str,
    sources: &[SourceDocument],
    data_dir: &Path,
    ledger: &Mutex<JobLedger>,
) -> Result<CodeProblem> {
    // Domain gate: coding problems only make sense for coding notes. Not a
    // folder-name check — the classifier decides.
    let coding = sources
        .iter()
        .filter(|s| s.domain == "computer-science")
        .count();
    if coding * 2 < sources.len().max(1) {
        bail!(
            "Coding practice needs programming notes. The selected notes classify as other subjects; pick algorithm, data structure, or programming material."
        );
    }

    let schema = authored_schema();
    let mut feedback = String::new();
    for attempt in 0..3 {
        let task = authoring_task(sources, &feedback);
        let mut content = Vec::new();
        for source in sources {
            content.push(crate::pipeline::source_block(source, attempt + 1)?);
        }
        content.push(json!({"type": "text", "text": task}));
        let authored: Value = client
            .call_json(
                MessageSpec {
                    model,
                    system: crate::pipeline::FACTORY_SYSTEM,
                    content,
                    schema: schema.clone(),
                    max_tokens: 20_000,
                    phase: &format!("code-author:a{attempt}"),
                    source_hash: sources.first().map(|s| s.sha256.as_str()),
                    effort: Some("high"),
                },
                ledger,
            )
            .await?;
        let authored: Authored = serde_json::from_value(authored)
            .context("authored problem did not match the schema")?;
        match materialize(&authored, sources, data_dir).await {
            Ok(problem) => return Ok(problem),
            Err(error) => {
                eprintln!("  code problem attempt {attempt} failed: {error:#}");
                feedback = format!(
                    "\nYOUR PREVIOUS ATTEMPT FAILED LOCAL VERIFICATION: {error:#}. Fix the cause and return the complete corrected problem."
                );
            }
        }
    }
    bail!("could not produce a verified coding problem from these notes after 3 attempts")
}

fn authoring_task(sources: &[SourceDocument], feedback: &str) -> String {
    let names: Vec<&str> = sources.iter().map(|s| s.name.as_str()).collect();
    format!(
        r#"CODING PROBLEM AUTHORING ROLE. The registered source notes precede this instruction. Compose ONE original LeetCode-style problem in C++.

COMPOSITION: when two or more notes are provided, the problem must genuinely weave techniques from AT LEAST TWO of them into one task (e.g. a bit-manipulation trick inside a greedy schedule). Notes available: {names:?}. Never copy an existing well-known problem; transform the ideas into a fresh scenario.

CONTRACT (all fields required):
- statement_md: the problem statement in Markdown, LeetCode register: scenario, precise task, then examples restated as `Input:` / `Output:` / `Explanation:` lines. All I/O is via stdin/stdout; the statement must specify the exact input format (first line, second line, ...) and output format.
- constraints: bullet strings with explicit bounds (sizes, value ranges). Bounds must make the intended solution necessary: brute force must be too slow at the top of the range when the notes teach an optimized approach.
- starter_code: a complete C++17 skeleton the learner edits — includes, a `class Solution {{ public: ... }};` with ONE method to implement (body `// your code here`), and NO main function. Choose a natural signature for the task.
- harness_main: ONLY a `main()` function (plus any needed includes guarded to not duplicate the starter's) that reads stdin in the stated format, constructs the arguments, calls the Solution method, and prints the answer in the stated output format. It will be concatenated AFTER the learner's code and must compile against the starter signature.
- solution_class: the full correct `class Solution` implementation (same signature) using the intended efficient approach.
- generator_cpp: a COMPLETE standalone C++17 program: takes one integer seed as argv[1], prints exactly one test input in the stated format. Seeds 1-5 are edge cases (minimum sizes, maximum bounds, ties, degenerate structure); seeds above 5 are randomized within the constraints (seed the RNG with the given seed for determinism). Sizes at high seeds must reach the constraint maxima.
- samples: 2 or 3 sample cases with exact input, exact expected output, and a one-line explanation. These appear to the learner; the hidden suite is generated, not written by you.
- title, difficulty (easy|medium|hard).

Print formats must be exact: no trailing prompts, no labels, newline-terminated. The reference solution will be RUN on your samples; any mismatch rejects the problem.{feedback}"#
    )
}

fn authored_schema() -> Value {
    json!({
        "type": "object", "additionalProperties": false,
        "properties": {
            "title": {"type": "string"},
            "difficulty": {"type": "string", "enum": ["easy", "medium", "hard"]},
            "statement_md": {"type": "string"},
            "constraints": {"type": "array", "items": {"type": "string"}},
            "starter_code": {"type": "string"},
            "solution_class": {"type": "string"},
            "harness_main": {"type": "string"},
            "generator_cpp": {"type": "string"},
            "samples": {"type": "array", "items": {
                "type": "object", "additionalProperties": false,
                "properties": {
                    "input": {"type": "string"}, "output": {"type": "string"},
                    "explanation": {"type": "string"}
                },
                "required": ["input", "output", "explanation"]
            }}
        },
        "required": ["title", "difficulty", "statement_md", "constraints", "starter_code", "solution_class", "harness_main", "generator_cpp", "samples"]
    })
}

/// Compile, generate, verify, persist. Any failure is returned as feedback
/// for the next authoring attempt.
async fn materialize(
    authored: &Authored,
    sources: &[SourceDocument],
    data_dir: &Path,
) -> Result<CodeProblem> {
    if authored.samples.is_empty() {
        bail!("no samples provided");
    }
    let id = Uuid::new_v4().to_string();
    let dir = problem_dir(data_dir, &id);
    let work = dir.join("work");
    std::fs::create_dir_all(&work)?;

    let reference_src = format!("{}\n\n{}", authored.solution_class, authored.harness_main);
    let reference = compile(&work, "reference", &reference_src)
        .await
        .context("the reference solution plus harness failed to compile")?;
    let generator = compile(&work, "generator", &authored.generator_cpp)
        .await
        .context("the generator failed to compile")?;

    // The model's samples are its only testable claims: the reference must
    // reproduce them exactly, or the problem is rejected.
    for (index, sample) in authored.samples.iter().enumerate() {
        let out = run(&reference, &[], &sample.input, RUN_TIMEOUT)
            .await
            .with_context(|| format!("reference crashed or timed out on sample {}", index + 1))?;
        if !tokens_match(&out, &sample.output) {
            bail!(
                "reference output disagrees with sample {}: expected {:?}, got {:?}",
                index + 1,
                sample.output.trim(),
                out.trim()
            );
        }
    }

    // Hidden suite: generator seeds -> inputs; reference -> expected outputs.
    let tests_dir = dir.join("tests");
    std::fs::create_dir_all(&tests_dir)?;
    for seed in 1..=HIDDEN_TESTS {
        let input = run(&generator, &[seed.to_string()], "", GEN_TIMEOUT)
            .await
            .with_context(|| format!("generator failed on seed {seed}"))?;
        if input.trim().is_empty() {
            bail!("generator produced an empty test for seed {seed}");
        }
        if input.len() > MAX_TEST_BYTES {
            bail!("generator produced an oversized test for seed {seed}");
        }
        let expected = run(&reference, &[], &input, RUN_TIMEOUT)
            .await
            .with_context(|| format!("reference crashed or timed out on generated test {seed} — the intended solution may not meet its own constraints"))?;
        std::fs::write(tests_dir.join(format!("{seed}.in")), &input)?;
        std::fs::write(tests_dir.join(format!("{seed}.out")), &expected)?;
    }

    let problem = CodeProblem {
        id: id.clone(),
        title: authored.title.clone(),
        difficulty: authored.difficulty.clone(),
        statement_md: authored.statement_md.clone(),
        constraints: authored.constraints.clone(),
        starter_code: authored.starter_code.clone(),
        samples: authored.samples.clone(),
        note_paths: sources.iter().flat_map(|s| s.note_paths.clone()).collect(),
        test_count: HIDDEN_TESTS,
    };
    std::fs::write(dir.join("harness.cpp"), &authored.harness_main)?;
    std::fs::write(dir.join("solution.cpp"), &reference_src)?;
    std::fs::write(dir.join("problem.json"), serde_json::to_vec_pretty(&problem)?)?;
    let _ = std::fs::remove_dir_all(&work);
    Ok(problem)
}

pub fn load(data_dir: &Path, id: &str) -> Result<CodeProblem> {
    let bytes = std::fs::read(problem_dir(data_dir, id).join("problem.json"))
        .context("unknown coding problem id")?;
    Ok(serde_json::from_slice(&bytes)?)
}

/// Judge a submission. mode: "samples" (Run) or "full" (Submit).
pub async fn judge(data_dir: &Path, id: &str, user_code: &str, mode: &str) -> Result<Value> {
    let problem = load(data_dir, id)?;
    let dir = problem_dir(data_dir, id);
    let harness = std::fs::read_to_string(dir.join("harness.cpp"))?;
    let work = dir.join("judge");
    std::fs::create_dir_all(&work)?;
    let full_src = format!("{user_code}\n\n{harness}");
    let binary = match compile(&work, "submission", &full_src).await {
        Ok(binary) => binary,
        Err(error) => {
            let _ = std::fs::remove_dir_all(&work);
            return Ok(json!({
                "verdict": "CE",
                "compile_error": trim_to(&error.to_string(), 4000),
                "results": []
            }));
        }
    };

    let cases: Vec<(String, String, String)> = if mode == "full" {
        (1..=problem.test_count)
            .filter_map(|index| {
                let input =
                    std::fs::read_to_string(dir.join("tests").join(format!("{index}.in"))).ok()?;
                let expected =
                    std::fs::read_to_string(dir.join("tests").join(format!("{index}.out"))).ok()?;
                Some((format!("Test {index}"), input, expected))
            })
            .collect()
    } else {
        problem
            .samples
            .iter()
            .enumerate()
            .map(|(index, sample)| {
                (
                    format!("Sample {}", index + 1),
                    sample.input.clone(),
                    sample.output.clone(),
                )
            })
            .collect()
    };

    let mut results = Vec::new();
    let mut verdict = "AC".to_string();
    for (name, input, expected) in &cases {
        let outcome = run(&binary, &[], input, RUN_TIMEOUT).await;
        let (status, got) = match outcome {
            Ok(out) if tokens_match(&out, expected) => ("AC", out),
            Ok(out) => ("WA", out),
            Err(error) if error.to_string().contains("timed out") => ("TLE", String::new()),
            Err(error) => ("RE", trim_to(&error.to_string(), 400)),
        };
        if status != "AC" && verdict == "AC" {
            verdict = status.to_string();
        }
        results.push(json!({
            "name": name,
            "status": status,
            "input": trim_to(input, 600),
            "expected": trim_to(expected, 600),
            "got": trim_to(&got, 600),
        }));
        // LeetCode submit behavior: stop at the first failing hidden test.
        if status != "AC" && mode == "full" {
            break;
        }
    }
    let _ = std::fs::remove_dir_all(&work);
    Ok(json!({
        "verdict": verdict,
        "passed": results.iter().filter(|r| r["status"] == "AC").count(),
        "total": cases.len(),
        "results": results,
    }))
}

async fn compile(dir: &Path, name: &str, source: &str) -> Result<PathBuf> {
    let src = dir.join(format!("{name}.cpp"));
    let bin = dir.join(name);
    std::fs::write(&src, source)?;
    let output = tokio::time::timeout(
        COMPILE_TIMEOUT,
        tokio::process::Command::new("clang++")
            .arg("-std=c++17")
            .arg("-O2")
            .arg("-o")
            .arg(&bin)
            .arg(&src)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output(),
    )
    .await
    .map_err(|_| anyhow::anyhow!("compilation timed out"))?
    .context("running clang++ failed — are the Xcode command line tools installed?")?;
    if !output.status.success() {
        bail!("{}", String::from_utf8_lossy(&output.stderr));
    }
    Ok(bin)
}

async fn run(binary: &Path, args: &[String], stdin_data: &str, timeout: Duration) -> Result<String> {
    use tokio::io::AsyncWriteExt;
    let mut child = tokio::process::Command::new(binary)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        let data = stdin_data.as_bytes().to_vec();
        tokio::spawn(async move {
            let _ = stdin.write_all(&data).await;
        });
    }
    let output = tokio::time::timeout(timeout, child.wait_with_output())
        .await
        .map_err(|_| anyhow::anyhow!("timed out"))??;
    if !output.status.success() {
        bail!("exit status {}", output.status);
    }
    if output.stdout.len() > MAX_TEST_BYTES {
        bail!("output too large");
    }
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

/// Whitespace-token comparison: trailing newlines and spacing never decide
/// a verdict.
fn tokens_match(a: &str, b: &str) -> bool {
    a.split_whitespace().eq(b.split_whitespace())
}

fn trim_to(text: &str, max: usize) -> String {
    if text.len() <= max {
        return text.to_string();
    }
    let mut end = max;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}…", &text[..end])
}

/// Problems indexed newest-first for the app's list.
pub fn list(data_dir: &Path) -> Vec<CodeProblem> {
    let mut out: Vec<(std::time::SystemTime, CodeProblem)> = Vec::new();
    if let Ok(entries) = std::fs::read_dir(problems_dir(data_dir)) {
        for entry in entries.flatten() {
            let path = entry.path().join("problem.json");
            let Ok(bytes) = std::fs::read(&path) else { continue };
            let Ok(problem) = serde_json::from_slice::<CodeProblem>(&bytes) else { continue };
            let modified = entry
                .metadata()
                .and_then(|m| m.modified())
                .unwrap_or(std::time::UNIX_EPOCH);
            out.push((modified, problem));
        }
    }
    out.sort_by(|a, b| b.0.cmp(&a.0));
    out.into_iter().map(|(_, p)| p).collect()
}

#[allow(dead_code)]
pub fn tests_available(data_dir: &Path, id: &str) -> usize {
    std::fs::read_dir(problem_dir(data_dir, id).join("tests"))
        .map(|entries| entries.count() / 2)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_comparison_ignores_whitespace_shape() {
        assert!(tokens_match("1 2\n3\n", " 1  2 3"));
        assert!(!tokens_match("1 2 3", "1 2 4"));
    }

    #[tokio::test]
    async fn compile_run_and_judge_roundtrip() {
        if std::process::Command::new("clang++").arg("--version").output().is_err() {
            return; // no toolchain on this machine; skip
        }
        let dir = std::env::temp_dir().join(format!("ws-code-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let bin = compile(
            &dir,
            "echo2",
            "#include <iostream>\nint main(){long long a,b;std::cin>>a>>b;std::cout<<a+b<<\"\\n\";}",
        )
        .await
        .unwrap();
        let out = run(&bin, &[], "20 22\n", RUN_TIMEOUT).await.unwrap();
        assert!(tokens_match(&out, "42"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}

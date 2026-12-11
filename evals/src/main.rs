use std::fs;
use std::path::PathBuf;
use std::time::Instant;

use serde::Deserialize;
use shared::{validate_audit_result, AuditResult, Call, Verdict};

#[path = "../../worker/src/audit.rs"]
mod audit;

#[derive(Debug, Deserialize)]
struct LabelledCall {
    #[serde(flatten)]
    call: Call,
    labels: AuditResult,
}

fn verdict_name(verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::Pass => "pass",
        Verdict::Fail => "fail",
        Verdict::NotApplicable => "not_applicable",
    }
}

fn main() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("calls.json");
    let raw = fs::read_to_string(&path).expect("read evals/calls.json");
    let calls: Vec<LabelledCall> = serde_json::from_str(&raw).expect("parse labelled calls");

    let mut item_hits = [0usize; 6];
    let mut item_total = [0usize; 6];
    let mut verdict_hits = 0usize;
    let mut verdict_total = 0usize;
    let mut review = 0usize;
    let mut latencies = Vec::new();
    let mut confusion = std::collections::BTreeMap::<String, usize>::new();

    for sample in &calls {
        let _prompt = audit::build_prompt(&sample.call, None);
        let started = Instant::now();
        let predicted = audit::local_audit(&sample.call);
        latencies.push(started.elapsed().as_micros());
        if audit::checked(&sample.call, predicted.clone()).is_err()
            || validate_audit_result(&sample.call, &predicted).is_err()
        {
            review += 1;
        }
        let _ = audit::PROMPT_VERSION;
        let _ = audit::cost_usd(0, 0);
        for (index, ((_, got), (_, expected))) in
            predicted.iter().zip(sample.labels.iter()).enumerate()
        {
            item_total[index] += 1;
            verdict_total += 1;
            if got.verdict == expected.verdict {
                item_hits[index] += 1;
                verdict_hits += 1;
            }
            let key = format!(
                "{} -> {}",
                verdict_name(expected.verdict),
                verdict_name(got.verdict)
            );
            *confusion.entry(key).or_insert(0) += 1;
        }
    }

    latencies.sort_unstable();
    let p50 = percentile(&latencies, 50);
    let p95 = percentile(&latencies, 95);

    let names = [
        "greeting",
        "identity_check",
        "issue_restated",
        "commitment_in_policy",
        "data_handling",
        "closing",
    ];
    println!("calls: {}", calls.len());
    let mut report = format!("# Evaluation report\n\ncalls: {}\n\n", calls.len());
    for (index, name) in names.iter().enumerate() {
        let rate = item_hits[index] as f64 / item_total[index].max(1) as f64;
        println!("{name}: {:.0}%", rate * 100.0);
        report.push_str(&format!("{name}: {:.0}%\n", rate * 100.0));
    }
    let agreement = verdict_hits as f64 / verdict_total.max(1) as f64 * 100.0;
    println!("verdict agreement: {agreement:.0}%");
    println!("needs_review: {review}");
    println!("model: local-rules when LLM_API_KEY is empty");
    println!("p50_us: {p50}");
    println!("p95_us: {p95}");
    println!("tokens: 0");
    println!("cost_per_call: 0");

    report.push_str(&format!("\nverdict agreement: {agreement:.0}%\n"));
    report.push_str(&format!("needs_review: {review}\n"));
    report.push_str("model: local-rules when LLM_API_KEY is empty\n");
    report.push_str(&format!("p50_us: {p50}\n"));
    report.push_str(&format!("p95_us: {p95}\n"));
    report.push_str("tokens: 0\n");
    report.push_str("cost_per_call: 0\n\n");
    report.push_str("## Confusion\n\n");
    for (key, count) in &confusion {
        println!("{key}: {count}");
        report.push_str(&format!("{key}: {count}\n"));
    }

    let out = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("report.md");
    fs::write(out, report).expect("write evals/report.md");
}

fn percentile(sorted: &[u128], pct: usize) -> u128 {
    if sorted.is_empty() {
        return 0;
    }
    let index = ((sorted.len() - 1) * pct) / 100;
    sorted[index]
}

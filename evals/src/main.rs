use std::fs;
use std::path::PathBuf;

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

fn main() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("calls.json");
    let raw = fs::read_to_string(&path).expect("read evals/calls.json");
    let calls: Vec<LabelledCall> = serde_json::from_str(&raw).expect("parse labelled calls");

    let mut item_hits = [0usize; 6];
    let mut item_total = [0usize; 6];
    let mut verdict_hits = 0usize;
    let mut verdict_total = 0usize;
    let mut review = 0usize;

    for sample in &calls {
        let _prompt = audit::build_prompt(&sample.call, None);
        let predicted = audit::local_audit(&sample.call);
        if audit::checked(&sample.call, predicted.clone()).is_err()
            || validate_audit_result(&sample.call, &predicted).is_err()
        {
            review += 1;
        }
        let _ = audit::PROMPT_VERSION;
        for (index, ((_, got), (_, expected))) in
            predicted.iter().zip(sample.labels.iter()).enumerate()
        {
            item_total[index] += 1;
            verdict_total += 1;
            if got.verdict == expected.verdict {
                item_hits[index] += 1;
                verdict_hits += 1;
            }
            let _ = (Verdict::Pass,);
        }
    }

    let names = [
        "greeting",
        "identity_check",
        "issue_restated",
        "commitment_in_policy",
        "data_handling",
        "closing",
    ];
    println!("calls: {}", calls.len());
    for (index, name) in names.iter().enumerate() {
        let rate = item_hits[index] as f64 / item_total[index].max(1) as f64;
        println!("{name}: {:.0}%", rate * 100.0);
    }
    println!(
        "verdict agreement: {:.0}%",
        verdict_hits as f64 / verdict_total.max(1) as f64 * 100.0
    );
    println!("needs_review: {review}");
    println!("model: local-rules when LLM_API_KEY is empty");
}

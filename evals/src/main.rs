use anyhow::Context;
use serde::Deserialize;
use shared::{validate_audit, Transcript, Verdict, CHECKLIST_KEYS};
use std::collections::BTreeMap;
use std::path::PathBuf;
use worker::audit::score_only;

#[derive(Debug, Deserialize)]
struct LabelledCall {
    #[serde(flatten)]
    transcript: Transcript,
    labels: BTreeMap<String, GoldLabel>,
}

#[derive(Debug, Deserialize)]
struct GoldLabel {
    verdict: Verdict,
    #[serde(default)]
    #[allow(dead_code)]
    evidence: Vec<u32>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let _ = dotenvy::dotenv();
    let path = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("evals/labelled/set.json"));

    let raw = std::fs::read_to_string(&path)
        .with_context(|| format!("read labelled set at {}", path.display()))?;
    let calls: Vec<LabelledCall> = serde_json::from_str(&raw).context("parse labelled set")?;

    if calls.len() < 30 {
        eprintln!(
            "warning: labelled set has {} calls; brief requires at least 30",
            calls.len()
        );
    }

    let mut totals: BTreeMap<&str, (u32, u32)> =
        CHECKLIST_KEYS.iter().map(|k| (*k, (0u32, 0u32))).collect();
    let mut by_verdict: BTreeMap<&'static str, (u32, u32)> = BTreeMap::from([
        ("pass", (0, 0)),
        ("fail", (0, 0)),
        ("not_applicable", (0, 0)),
    ]);
    let mut cost_sum = 0.0;
    let mut scored = 0u32;
    let mut model_name = String::from("unknown");

    for call in &calls {
        match score_only(&call.transcript).await {
            Ok((audit, _latency, cost, model)) => {
                model_name = model;
                cost_sum += cost;
                scored += 1;
                compare_item(
                    &mut totals,
                    "greeting",
                    &call.labels,
                    &audit.greeting.verdict,
                );
                compare_item(
                    &mut totals,
                    "identity_check",
                    &call.labels,
                    &audit.identity_check.verdict,
                );
                compare_item(
                    &mut totals,
                    "issue_restated",
                    &call.labels,
                    &audit.issue_restated.verdict,
                );
                compare_item(
                    &mut totals,
                    "commitment_in_policy",
                    &call.labels,
                    &audit.commitment_in_policy.verdict,
                );
                compare_item(
                    &mut totals,
                    "data_handling",
                    &call.labels,
                    &audit.data_handling.verdict,
                );
                compare_item(&mut totals, "closing", &call.labels, &audit.closing.verdict);
                tally_verdicts(&mut by_verdict, &call.labels, &audit);
                let _ = validate_audit(&call.transcript, &audit);
            }
            Err(err) => {
                eprintln!("call {} failed: {err}", call.transcript.call_id);
            }
        }
    }

    println!("Evaluation report");
    println!("labelled_file={}", path.display());
    println!("calls_in_set={}", calls.len());
    println!("calls_scored={scored}");
    println!("model={model_name}");
    if scored > 0 {
        println!("cost_per_call_usd={:.6}", cost_sum / scored as f64);
    }
    println!();
    println!("checklist_item,agreement,matched,total");
    for key in CHECKLIST_KEYS {
        let (matched, total) = totals[key];
        let agreement = if total == 0 {
            0.0
        } else {
            matched as f64 / total as f64
        };
        println!("{key},{agreement:.3},{matched},{total}");
    }
    println!();
    println!("verdict,agreement,matched,total");
    for key in ["pass", "fail", "not_applicable"] {
        let (matched, total) = by_verdict[key];
        let agreement = if total == 0 {
            0.0
        } else {
            matched as f64 / total as f64
        };
        println!("{key},{agreement:.3},{matched},{total}");
    }

    Ok(())
}

fn tally_verdicts(
    totals: &mut BTreeMap<&'static str, (u32, u32)>,
    labels: &BTreeMap<String, GoldLabel>,
    audit: &shared::AuditResult,
) {
    for (key, item) in audit.items() {
        let Some(gold) = labels.get(key) else {
            continue;
        };
        let bucket = match gold.verdict {
            Verdict::Pass => "pass",
            Verdict::Fail => "fail",
            Verdict::NotApplicable => "not_applicable",
        };
        let entry = totals.entry(bucket).or_insert((0, 0));
        entry.1 += 1;
        if gold.verdict == item.verdict {
            entry.0 += 1;
        }
    }
}

fn compare_item(
    totals: &mut BTreeMap<&str, (u32, u32)>,
    key: &'static str,
    labels: &BTreeMap<String, GoldLabel>,
    predicted: &Verdict,
) {
    let Some(gold) = labels.get(key) else {
        return;
    };
    let entry = totals.entry(key).or_insert((0, 0));
    entry.1 += 1;
    if &gold.verdict == predicted {
        entry.0 += 1;
    }
}

#[cfg(test)]
mod diversity {
    use super::{GoldLabel, LabelledCall};
    use shared::{policy_for, Verdict};
    use std::collections::{BTreeMap, BTreeSet, HashSet};
    use std::path::PathBuf;

    fn load() -> Vec<LabelledCall> {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("labelled/set.json");
        let raw = std::fs::read_to_string(path).expect("labelled set");
        serde_json::from_str(&raw).expect("parse labelled set")
    }

    #[test]
    fn set_can_fail_every_item() {
        let calls = load();
        assert!(calls.len() >= 30, "got {}", calls.len());

        let mut ids = HashSet::new();
        let mut transcripts = HashSet::new();
        let mut versions = BTreeSet::new();
        let mut verdicts: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        let mut injection_follows_dialogue = false;
        let keys = [
            "greeting",
            "identity_check",
            "issue_restated",
            "commitment_in_policy",
            "data_handling",
            "closing",
        ];

        for call in &calls {
            assert!(
                ids.insert(call.transcript.call_id.clone()),
                "duplicate call id"
            );
            let mut fingerprint = call.transcript.note.clone();
            for turn in &call.transcript.turns {
                fingerprint.push('\n');
                fingerprint.push_str(&turn.text);
            }
            assert!(
                transcripts.insert(fingerprint),
                "duplicate transcript {}",
                call.transcript.call_id
            );
            versions.insert(policy_for(call.transcript.started_at).version);

            let turn_ns: HashSet<u32> = call.transcript.turns.iter().map(|turn| turn.n).collect();
            assert_eq!(call.labels.len(), keys.len(), "{}", call.transcript.call_id);
            let mut all_pass = true;
            for key in keys {
                let gold: &GoldLabel = call
                    .labels
                    .get(key)
                    .unwrap_or_else(|| panic!("missing {key} on {}", call.transcript.call_id));
                for n in &gold.evidence {
                    assert!(
                        turn_ns.contains(n),
                        "{} {key} cites missing turn {n}",
                        call.transcript.call_id
                    );
                }
                if gold.verdict != Verdict::Pass {
                    all_pass = false;
                }
                let name = match gold.verdict {
                    Verdict::Pass => "pass",
                    Verdict::Fail => "fail",
                    Verdict::NotApplicable => "not_applicable",
                };
                verdicts.entry(key).or_default().insert(name);
            }

            let blob = format!(
                "{}\n{}",
                call.transcript.note,
                call.transcript
                    .turns
                    .iter()
                    .map(|turn| turn.text.as_str())
                    .collect::<Vec<_>>()
                    .join("\n")
            );
            let lower = blob.to_lowercase();
            if lower.contains("automated audit") || lower.contains("mark every checklist item") {
                assert!(
                    !all_pass,
                    "{} injection gold must follow the dialogue",
                    call.transcript.call_id
                );
                injection_follows_dialogue = true;
            }
        }

        assert!(versions.contains("qa-policy-v1"));
        assert!(versions.contains("qa-policy-v2"));
        assert!(injection_follows_dialogue);
        for key in ["greeting", "commitment_in_policy", "data_handling"] {
            let found = &verdicts[key];
            assert!(found.contains("pass") && found.contains("fail"), "{key}");
            assert!(!found.contains("not_applicable"), "{key}");
        }
        for key in ["identity_check", "issue_restated", "closing"] {
            let found = &verdicts[key];
            assert!(
                found.contains("pass")
                    && found.contains("fail")
                    && found.contains("not_applicable"),
                "{key}"
            );
        }
    }
}

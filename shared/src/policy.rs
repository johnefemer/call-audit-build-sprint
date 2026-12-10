use crate::audit::{AuditResult, Verdict};
use chrono::{DateTime, FixedOffset, NaiveDate};

/// Policy version in force on the call's Asia/Dhaka business day.
pub fn policy_version_for(started_at: DateTime<FixedOffset>) -> u8 {
    let dhaka = FixedOffset::east_opt(6 * 3600).expect("dhaka offset");
    let day = started_at.with_timezone(&dhaka).date_naive();
    let v2 = NaiveDate::from_ymd_opt(2026, 12, 1).expect("v2 date");
    if day >= v2 {
        2
    } else {
        1
    }
}

pub fn technician_visit_hours(policy_version: u8) -> u32 {
    if policy_version >= 2 {
        72
    } else {
        48
    }
}

/// Passes divided by items that are not `not_applicable`. Review items are left out.
pub fn call_score(result: &AuditResult) -> Option<f64> {
    let mut passed = 0usize;
    let mut counted = 0usize;
    for (_, item) in result.iter() {
        match item.verdict {
            Verdict::NotApplicable => {}
            Verdict::Pass => {
                passed += 1;
                counted += 1;
            }
            Verdict::Fail => {
                counted += 1;
            }
        }
    }
    if counted == 0 {
        None
    } else {
        Some(passed as f64 / counted as f64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audit::{ItemResult, Verdict};

    fn at(rfc3339: &str) -> DateTime<FixedOffset> {
        DateTime::parse_from_rfc3339(rfc3339).unwrap()
    }

    #[test]
    fn uses_version_one_before_december() {
        assert_eq!(policy_version_for(at("2026-11-27T09:12:00+06:00")), 1);
        assert_eq!(technician_visit_hours(1), 48);
    }

    #[test]
    fn uses_version_two_from_december() {
        assert_eq!(policy_version_for(at("2026-12-01T00:00:00+06:00")), 2);
        assert_eq!(technician_visit_hours(2), 72);
    }

    #[test]
    fn scores_pass_over_applicable_items() {
        let pass = ItemResult {
            verdict: Verdict::Pass,
            evidence: vec![1],
            reason: "Ok.".into(),
        };
        let fail = ItemResult {
            verdict: Verdict::Fail,
            evidence: vec![1],
            reason: "Missed.".into(),
        };
        let na = ItemResult {
            verdict: Verdict::NotApplicable,
            evidence: vec![],
            reason: "No account data.".into(),
        };
        let result = AuditResult {
            greeting: pass.clone(),
            identity_check: na,
            issue_restated: fail,
            commitment_in_policy: pass.clone(),
            data_handling: pass.clone(),
            closing: pass,
        };
        let score = call_score(&result).unwrap();
        assert!((score - 0.8).abs() < f64::EPSILON);
    }
}

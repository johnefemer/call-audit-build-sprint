use chrono::{DateTime, Duration, Utc};

pub const OUTAGE_WINDOW: Duration = Duration::hours(2);
pub const PROCESSING_LEASE: Duration = Duration::minutes(3);

/// Backoff after this many outage failures, including the one just recorded.
pub fn backoff_after(failures: u32) -> std::time::Duration {
    let seconds = match failures {
        0 | 1 => 30,
        2 => 2 * 60,
        3 => 8 * 60,
        _ => 30 * 60,
    };
    std::time::Duration::from_secs(seconds)
}

#[derive(Debug, PartialEq, Eq)]
pub enum OutageDecision {
    Wait { delay: std::time::Duration },
    GiveUp,
}

/// `failures_so_far` is the count before this outage. The first failure waits 30 seconds.
pub fn decide_outage(
    first_outage_at: DateTime<Utc>,
    now: DateTime<Utc>,
    failures_so_far: i32,
) -> OutageDecision {
    let deadline = first_outage_at + OUTAGE_WINDOW;
    if now >= deadline {
        return OutageDecision::GiveUp;
    }
    let delay = chrono::Duration::from_std(backoff_after((failures_so_far.max(0) as u32) + 1))
        .unwrap_or(OUTAGE_WINDOW);
    let remaining = deadline - now;
    if delay >= remaining {
        OutageDecision::Wait {
            delay: remaining
                .to_std()
                .unwrap_or(std::time::Duration::from_secs(1)),
        }
    } else {
        OutageDecision::Wait {
            delay: delay.to_std().unwrap_or(std::time::Duration::from_secs(30)),
        }
    }
}

/// A model call is allowed only when no audit exists and the call is due.
/// A fresh `processing` row is left alone so a redelivery does not score it again.
pub fn claim_allowed(
    status: &str,
    next_attempt_at: Option<DateTime<Utc>>,
    processing_started_at: Option<DateTime<Utc>>,
    has_audit: bool,
    now: DateTime<Utc>,
) -> bool {
    if has_audit {
        return false;
    }
    match status {
        "pending" => next_attempt_at.map(|due| due <= now).unwrap_or(true),
        "processing" => processing_started_at
            .map(|started| now - started >= PROCESSING_LEASE)
            .unwrap_or(true),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(hour: u32, minute: u32) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(&format!("2026-12-14T{hour:02}:{minute:02}:00Z"))
            .unwrap()
            .with_timezone(&Utc)
    }

    #[test]
    fn first_outage_waits_thirty_seconds() {
        let now = at(10, 0);
        match decide_outage(now, now, 0) {
            OutageDecision::Wait { delay } => assert_eq!(delay.as_secs(), 30),
            OutageDecision::GiveUp => panic!("first failure must wait"),
        }
    }

    #[test]
    fn outage_gives_up_after_two_hours() {
        let first = at(10, 0);
        let now = first + Duration::hours(2);
        assert_eq!(decide_outage(first, now, 4), OutageDecision::GiveUp);
    }

    #[test]
    fn redelivery_does_not_claim_a_finished_or_waiting_call() {
        let now = at(10, 0);
        assert!(!claim_allowed("completed", None, None, true, now));
        assert!(!claim_allowed("pending", None, None, true, now));
        assert!(!claim_allowed(
            "pending",
            Some(now + Duration::seconds(30)),
            None,
            false,
            now
        ));
        assert!(claim_allowed("pending", None, None, false, now));
        assert!(!claim_allowed(
            "processing",
            None,
            Some(now - Duration::seconds(10)),
            false,
            now
        ));
        assert!(claim_allowed(
            "processing",
            None,
            Some(now - Duration::minutes(3)),
            false,
            now
        ));
    }

    #[test]
    fn a_second_success_is_not_a_second_audit() {
        let now = at(10, 0);
        let mut audits = 0u32;
        let mut status = "pending";
        if claim_allowed(status, None, None, audits > 0, now) {
            audits += 1;
            status = "completed";
        }
        assert!(!claim_allowed(status, None, None, audits > 0, now));
        assert_eq!(audits, 1);
    }
}

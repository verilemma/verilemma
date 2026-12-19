//! Budgeted search over trusted, synchronous local callbacks.
use crate::Proposal;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub attempts: u16,
    pub same_error: u16,
    pub elapsed: Duration,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Suggested(Proposal),
    Timeout,
    Exhausted,
    RepeatedError,
    NoCandidate,
}

/// Callbacks must return promptly. Late replies and late evaluations are discarded.
/// This is a cooperative deadline. External providers need process isolation.
pub fn search(
    limits: Limits,
    provider: impl FnMut() -> Option<String>,
    evaluate: impl FnMut(Proposal) -> Result<(), u16>,
) -> Outcome {
    let start = Instant::now();
    bounded(limits, provider, evaluate, || start.elapsed())
}

fn bounded(
    limits: Limits,
    mut provider: impl FnMut() -> Option<String>,
    mut evaluate: impl FnMut(Proposal) -> Result<(), u16>,
    elapsed: impl Fn() -> Duration,
) -> Outcome {
    let mut failures = std::collections::BTreeMap::new();
    if limits.same_error == 0 {
        return Outcome::RepeatedError;
    }
    for _ in 0..limits.attempts {
        if elapsed() >= limits.elapsed {
            return Outcome::Timeout;
        }
        let response = provider();
        if elapsed() >= limits.elapsed {
            return Outcome::Timeout;
        }
        let Some(input) = response else {
            return Outcome::NoCandidate;
        };
        let result = match Proposal::parse(&input) {
            Ok(p) => evaluate(p).map(|_| p).map_err(Some),
            Err(_) => Err(None),
        };
        if elapsed() >= limits.elapsed {
            return Outcome::Timeout;
        }
        let error = match result {
            Ok(p) => return Outcome::Suggested(p),
            Err(code) => code,
        };
        let count = failures.entry(error).or_insert(0u16);
        *count += 1;
        if *count >= limits.same_error {
            return Outcome::RepeatedError;
        }
    }
    Outcome::Exhausted
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    const LIMITS: Limits = Limits {
        attempts: 3,
        same_error: 2,
        elapsed: Duration::from_secs(1),
    };

    #[test]
    fn scripted_provider_stops_at_success_or_budget() {
        let mut inputs = ["bad", "x + y", "x * y", "extra"].into_iter();
        let result = search(
            LIMITS,
            || inputs.next().map(String::from),
            |p| {
                if p == Proposal::Multiply {
                    Ok(())
                } else {
                    Err(1)
                }
            },
        );
        assert_eq!(result, Outcome::Suggested(Proposal::Multiply));
        assert_eq!(inputs.next(), Some("extra"));
        let mut calls = 0;
        assert_eq!(
            search(
                LIMITS,
                || Some("x + y".into()),
                |_| {
                    calls += 1;
                    Err(calls)
                }
            ),
            Outcome::Exhausted
        );
        assert_eq!(calls, 3);
        assert_eq!(
            search(LIMITS, || None, |_| unreachable!()),
            Outcome::NoCandidate
        );
    }

    #[test]
    fn repeated_errors_include_nonconsecutive_and_invalid_replies() {
        let mut codes = [7, 8, 7].into_iter();
        assert_eq!(
            search(
                LIMITS,
                || Some("x & y".into()),
                |_| Err(codes.next().unwrap())
            ),
            Outcome::RepeatedError
        );
        assert_eq!(
            search(LIMITS, || Some("invalid".into()), |_| unreachable!()),
            Outcome::RepeatedError
        );
    }

    #[test]
    fn deadline_checked_before_and_after_both_callbacks() {
        for expire in 0..=2 {
            let stage = Cell::new(0);
            let result = bounded(
                LIMITS,
                || {
                    stage.set(1);
                    Some("x + y".into())
                },
                |_| {
                    stage.set(2);
                    Ok(())
                },
                || {
                    if stage.get() >= expire {
                        LIMITS.elapsed
                    } else {
                        Duration::ZERO
                    }
                },
            );
            assert_eq!(result, Outcome::Timeout);
            assert_eq!(stage.get(), expire);
        }
    }
}

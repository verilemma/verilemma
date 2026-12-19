#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Active,
    InputEnded,
    Completed,
    Aborted,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Session {
    phase: Phase,
    next_seq: u64,
    next_offset: u64,
    pending: u64,
}

const START: Session = Session {
    phase: Phase::Active,
    next_seq: 0,
    next_offset: 0,
    pending: 0,
};

impl Session {
    fn accept(
        &mut self,
        seq: u64,
        offset: u64,
        len: u64,
        chunk_cap: u64,
        pending_cap: u64,
    ) -> bool {
        if self.phase != Phase::Active
            || seq != self.next_seq
            || offset != self.next_offset
            || len > chunk_cap
        {
            return false;
        }
        let (Some(next_seq), Some(next_offset), Some(pending)) = (
            self.next_seq.checked_add(1),
            self.next_offset.checked_add(len),
            self.pending.checked_add(len),
        ) else {
            return false;
        };
        if pending > pending_cap {
            return false;
        }
        *self = Session {
            phase: self.phase,
            next_seq,
            next_offset,
            pending,
        };
        true
    }
}

#[test]
fn valid_chain_including_empty_chunk_reaches_exact_capacity() {
    let mut session = START;
    assert!(session.accept(0, 0, 3, 3, 5));
    assert!(session.accept(1, 3, 0, 3, 5));
    assert!(session.accept(2, 3, 2, 3, 5));
    let full = Session {
        next_seq: 3,
        next_offset: 5,
        pending: 5,
        ..START
    };
    assert_eq!(session, full);
    assert!(!session.accept(3, 5, 1, 3, 5));
    assert_eq!(session, full);
}

#[test]
fn rejects_terminal_states_and_misordered_chunks_without_mutation() {
    for phase in [
        Phase::InputEnded,
        Phase::Completed,
        Phase::Aborted,
        Phase::Failed,
    ] {
        let original = Session { phase, ..START };
        let mut session = original;
        assert!(!session.accept(0, 0, 0, 3, 5));
        assert_eq!(session, original);
    }
    let original = Session {
        next_seq: 1,
        next_offset: 2,
        ..START
    };
    for (seq, offset, len) in [(0, 2, 1), (2, 2, 1), (1, 1, 1), (1, 3, 1), (1, 2, 4)] {
        let mut session = original;
        assert!(!session.accept(seq, offset, len, 3, 5));
        assert_eq!(session, original);
    }
}

#[test]
fn independently_checks_every_counter_at_overflow_boundaries() {
    let values = [0, 1, u64::MAX - 1, u64::MAX];
    for next_seq in values {
        for next_offset in values {
            for pending in values {
                let original = Session {
                    next_seq,
                    next_offset,
                    pending,
                    ..START
                };
                for len in values {
                    let mut session = original;
                    let expected = [
                        u128::from(next_seq) + 1,
                        u128::from(next_offset) + u128::from(len),
                        u128::from(pending) + u128::from(len),
                    ];
                    let accepted = session.accept(next_seq, next_offset, len, u64::MAX, u64::MAX);
                    assert_eq!(
                        accepted,
                        expected.iter().all(|n| *n <= u128::from(u64::MAX))
                    );
                    if accepted {
                        assert_eq!(
                            [session.next_seq, session.next_offset, session.pending]
                                .map(u128::from),
                            expected
                        );
                    } else {
                        assert_eq!(session, original);
                    }
                }
            }
        }
    }
}

#[cfg(kani)]
#[kani::proof]
#[kani::unwind(10)]
fn transition() {
    let phase = match kani::any::<u8>() {
        0 => Phase::Active,
        1 => Phase::InputEnded,
        2 => Phase::Completed,
        3 => Phase::Aborted,
        _ => Phase::Failed,
    };
    let before = Session {
        phase,
        next_seq: kani::any(),
        next_offset: kani::any(),
        pending: kani::any(),
    };
    let (seq, offset, len, chunk_cap, pending_cap): (u64, u64, u64, u64, u64) = kani::any();
    let next = u128::from(before.next_seq) + 1;
    let end = u128::from(before.next_offset) + u128::from(len);
    let total = u128::from(before.pending) + u128::from(len);
    let max = u128::from(u64::MAX);
    let ordered = seq == before.next_seq && offset == before.next_offset;
    let valid = phase == Phase::Active
        && ordered
        && len <= chunk_cap
        && next <= max
        && end <= max
        && total <= u128::from(pending_cap);
    let mut after = before;
    let accepted = after.accept(seq, offset, len, chunk_cap, pending_cap);
    kani::cover!(
        valid && len > 0 && total == u128::from(pending_cap),
        "exact capacity"
    );
    kani::cover!(valid && len == 0, "empty chunk");
    kani::cover!(ordered && phase != Phase::Active, "closed input");
    kani::cover!(!ordered && phase == Phase::Active, "misordered");
    kani::cover!(
        ordered && phase == Phase::Active && end > max,
        "offset overflow"
    );
    let expected = if valid {
        Session {
            phase,
            next_seq: next as u64,
            next_offset: end as u64,
            pending: total as u64,
        }
    } else {
        before
    };
    assert!(
        accepted == valid && after == expected,
        "exact session transition"
    );
}

#[path = "release.rs"]
mod release;

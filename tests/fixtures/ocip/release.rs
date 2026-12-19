use super::Phase;

fn release(phase: Phase, authorized: bool, buffered: &mut Option<u8>) -> Option<u8> {
    match (phase, authorized) {
        (Phase::Completed, true) => buffered.take(),
        (Phase::Aborted | Phase::Failed, _) => {
            *buffered = None;
            None
        }
        _ => None,
    }
}

#[test]
fn holds_until_authorized_and_never_replays() {
    let mut buffer = Some(7);
    for phase in [Phase::Active, Phase::InputEnded] {
        assert_eq!(release(phase, true, &mut buffer), None);
    }
    assert_eq!(release(Phase::Completed, false, &mut buffer), None);
    assert_eq!(release(Phase::Completed, true, &mut buffer), Some(7));
    assert_eq!(release(Phase::Completed, true, &mut buffer), None);
    for phase in [Phase::Failed, Phase::Aborted] {
        let mut buffer = Some(1);
        assert_eq!(release(phase, true, &mut buffer), None);
        assert_eq!(buffer, None);
    }
}

#[cfg(kani)]
#[kani::proof]
#[kani::unwind(10)]
fn authorization() {
    let phase = match kani::any::<u8>() {
        0 => Phase::Active,
        1 => Phase::InputEnded,
        2 => Phase::Completed,
        3 => Phase::Aborted,
        _ => Phase::Failed,
    };
    let authorized: bool = kani::any();
    let original: Option<u8> = kani::any();
    let mut buffer = original;
    let output = release(phase, authorized, &mut buffer);
    let permit = phase == Phase::Completed && authorized;
    let discard = matches!(phase, Phase::Failed | Phase::Aborted);
    kani::cover!(output.is_some(), "permitted output");
    kani::cover!(
        phase == Phase::Completed && !authorized && buffer.is_some(),
        "withheld output"
    );
    kani::cover!(
        discard && original.is_some() && buffer.is_none(),
        "discarded output"
    );
    let expected = if permit { original } else { None };
    let retained = if permit || discard { None } else { original };
    assert!(
        output == expected
            && buffer == retained
            && release(phase, authorized, &mut buffer).is_none(),
        "P09 strict release"
    );
}

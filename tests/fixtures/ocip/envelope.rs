#[derive(Debug, PartialEq, Eq)]
enum Frame<'a> {
    NeedMore,
    Rejected,
    Complete { payload: &'a [u8], rest: &'a [u8] },
}

fn parse(bytes: &[u8], cap: u32) -> Frame<'_> {
    let [flag, a, b, c, d, body @ ..] = bytes else {
        return Frame::NeedMore;
    };
    let length = u32::from_be_bytes([*a, *b, *c, *d]);
    if *flag != 0 || length > cap {
        return Frame::Rejected;
    }
    let Ok(n) = usize::try_from(length) else {
        return Frame::Rejected;
    };
    match body.split_at_checked(n) {
        Some((payload, rest)) => Frame::Complete { payload, rest },
        None => Frame::NeedMore,
    }
}

// Independent byte-wise reference uses widened arithmetic and the full frame offset.
fn reference(bytes: &[u8], cap: u32) -> Frame<'_> {
    if bytes.len() < 5 {
        return Frame::NeedMore;
    }
    let length = bytes[1..5]
        .iter()
        .fold(0u64, |n, b| n * 256 + u64::from(*b));
    if bytes[0] != 0 || length > u64::from(cap) {
        return Frame::Rejected;
    }
    let end = 5 + length;
    if end > bytes.len() as u64 {
        return Frame::NeedMore;
    }
    Frame::Complete {
        payload: &bytes[5..end as usize],
        rest: &bytes[end as usize..],
    }
}

#[test]
fn short_headers_and_payloads_never_complete() {
    let frame = [0, 0, 0, 0, 2, 42, 43];
    for split in 0..frame.len() {
        assert_eq!(parse(&frame[..split], 2), Frame::NeedMore);
    }
    assert_eq!(parse(&frame[..5], 1), Frame::Rejected);
}

#[test]
fn returns_original_payload_and_suffix_including_zero_length() {
    let bytes = [0, 0, 0, 0, 2, 7, 8, 0, 0, 0, 0, 0];
    let Frame::Complete { payload, rest } = parse(&bytes, 2) else {
        panic!("valid frame rejected")
    };
    assert_eq!(payload, &[7, 8]);
    assert!(std::ptr::eq(payload, &bytes[5..7]));
    assert!(std::ptr::eq(rest, &bytes[7..]));
    assert_eq!(
        parse(rest, 0),
        Frame::Complete {
            payload: &[],
            rest: &[]
        }
    );
}

#[test]
fn all_flags_and_length_boundaries_match_independent_decoder() {
    for flag in 0..=u8::MAX {
        for n in [0u32, 1, 2, 3, 4, 255, 256, 65536, 0x01000000, u32::MAX] {
            let mut bytes = vec![flag];
            bytes.extend(n.to_be_bytes());
            bytes.extend([21, 22, 23]);
            for cap in [0, 1, 3, 255, 65535, u32::MAX] {
                for end in 0..=bytes.len() {
                    let input = &bytes[..end];
                    assert_eq!(
                        parse(input, cap),
                        reference(input, cap),
                        "flag={flag} n={n} cap={cap} end={end}"
                    );
                }
            }
        }
    }
}

#[cfg(kani)]
#[kani::proof]
#[kani::unwind(10)]
fn framing() {
    let bytes: [u8; 9] = kani::any();
    let n: usize = kani::any();
    kani::assume(n <= bytes.len());
    let cap: u32 = kani::any();
    let input = &bytes[..n];
    let result = parse(input, cap);
    let expected = reference(input, cap);
    kani::cover!(
        matches!(expected, Frame::Complete {payload, rest} if payload.len() == 4 && rest.is_empty()),
        "P01 full bounded body"
    );
    kani::cover!(
        n < 5 && matches!(expected, Frame::NeedMore),
        "P02 short header"
    );
    kani::cover!(
        n >= 5 && matches!(expected, Frame::NeedMore),
        "P02 short body"
    );
    kani::cover!(
        matches!(expected, Frame::Complete {payload, rest} if !payload.is_empty() && !rest.is_empty()),
        "P03 payload and suffix"
    );
    kani::cover!(
        n == 5
            && bytes[0] == 0
            && bytes[1..5] == [255; 4]
            && cap < u32::MAX
            && matches!(expected, Frame::Rejected),
        "P04 maximum length rejected"
    );
    kani::cover!(
        n == 5
            && bytes[0] == 0
            && bytes[1..5] == [255; 4]
            && cap == u32::MAX
            && matches!(expected, Frame::NeedMore),
        "P04 maximum length incomplete"
    );
    assert!(result == expected, "P01-P04 framing");
}

#[cfg(any(test, kani))]
#[path = "incremental.rs"]
mod incremental;

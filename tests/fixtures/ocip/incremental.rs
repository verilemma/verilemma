use super::{Frame, parse};

#[derive(Default)]
struct Decoder {
    seen: usize,
    flag: u8,
    length: u32,
    body: [u8; 4],
}

impl Decoder {
    fn feed(&mut self, input: &[u8]) {
        for &byte in input {
            match self.seen {
                0 => self.flag = byte,
                1..=4 => self.length = (self.length << 8) | u32::from(byte),
                pos => self.body[pos - 5] = byte,
            }
            self.seen += 1;
        }
    }

    fn view(&self, cap: u32) -> Frame<'_> {
        if self.seen < 5 {
            Frame::NeedMore
        } else if self.flag != 0 || self.length > cap {
            Frame::Rejected
        } else if self.length as usize > self.seen - 5 {
            Frame::NeedMore
        } else {
            let (payload, rest) = self.body[..self.seen - 5].split_at(self.length as usize);
            Frame::Complete { payload, rest }
        }
    }
}

fn agrees(input: &[u8], split: usize, cap: u32) -> bool {
    let mut decoder = Decoder::default();
    decoder.feed(&input[..split]);
    let prefix = decoder.view(cap) == parse(&input[..split], cap);
    decoder.feed(&input[split..]);
    prefix && decoder.view(cap) == parse(input, cap)
}

#[test]
fn every_split_and_prefix() {
    for flag in [0, 1] {
        for len in [0, 1, 2, 4, 5, 255] {
            let bytes = [flag, 0, 0, 0, len, 1, 2, 3, 4];
            for n in 0..=9 {
                for split in 0..=n {
                    for cap in [0, 2, 4, u32::MAX] {
                        assert!(agrees(&bytes[..n], split, cap));
                    }
                }
            }
        }
    }
}

#[cfg(kani)]
#[kani::proof]
#[kani::unwind(10)]
fn splits() {
    let bytes: [u8; 9] = kani::any();
    let (n, split, cap): (usize, usize, u32) = kani::any();
    kani::assume(split <= n && n <= 9);
    let input = &bytes[..n];
    kani::cover!(split > 0 && split < 5 && n >= 5, "partial header");
    kani::cover!(
        split == 6
            && matches!(parse(input,cap),Frame::Complete{payload, rest} if payload.len()==2 && !rest.is_empty()),
        "partial payload and suffix"
    );
    assert!(agrees(input, split, cap), "P07 split equivalence");
}

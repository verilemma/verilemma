//! Differential smoke test for the synthetic frame parser.
mod frame {
    include!("envelope.rs");

    pub fn compare(bytes: &[u8], cap: u32) {
        assert_eq!(
            parse(bytes, cap),
            reference(bytes, cap),
            "cap={cap} bytes={bytes:?}"
        );
    }
}

fn replay() {
    for row in include_str!("regressions.txt").lines() {
        let mut fields = row.split_whitespace();
        let cap = fields.next().unwrap().parse().unwrap();
        let bytes = fields.map(|s| s.parse().unwrap()).collect::<Vec<u8>>();
        frame::compare(&bytes, cap);
    }
}

#[test]
fn saved_frames() {
    replay();
}

#[cfg(not(test))]
fn main() {
    use std::time::{Duration, Instant};
    replay();
    let seconds: u64 = std::env::args().nth(1).unwrap().parse().unwrap();
    let start = Instant::now();
    let mut seed = 0xd1b54a32d192ed03_u64;
    let mut draw = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as u32
    };
    let mut count = 0u64;
    while start.elapsed() < Duration::from_secs(seconds) {
        let mut data = [0u8; 69];
        for chunk in data.chunks_mut(4) {
            chunk.copy_from_slice(&draw().to_le_bytes()[..chunk.len()]);
        }
        let n = draw() as usize % (data.len() + 1);
        let cap = match draw() % 4 {
            0 => u32::MAX,
            1 => draw(),
            _ => draw() % 65,
        };
        if draw() % 4 != 0 {
            data[0] = 0;
        }
        let len = match draw() % 6 {
            0 => cap,
            1 => cap.saturating_add(1),
            2 => n.saturating_sub(5) as u32,
            3 => u32::MAX,
            4 => draw() % 65,
            _ => draw(),
        };
        data[1..5].copy_from_slice(&len.to_be_bytes());
        frame::compare(&data[..n], cap);
        count += 1;
        if count % 100000 == 0 {
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    println!("Compared {count} generated frames in {:?}", start.elapsed());
}

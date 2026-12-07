// Writer-only test for the codec's construction using random defining points.
// The deterministic backend is linked only in this audit executable.
use ms_codec::{encode_shares, Payload, Tag, Threshold};
use std::{cell::Cell, collections::BTreeMap};

thread_local! { static TRIAL: Cell<u8> = const { Cell::new(0) }; }

#[no_mangle]
unsafe extern "Rust" fn __getrandom_v03_custom(
    dst: *mut u8,
    len: usize,
) -> Result<(), getrandom::Error> {
    // Over 256 trials, every contiguous window of up to eight bits in this
    // repeated byte is exactly balanced, including windows crossing bytes.
    // A four-character ID formed this way never hits a reserved word.
    unsafe { dst.write_bytes(TRIAL.get(), len) };
    Ok(())
}

fn check(payload: &Payload, tag: Tag, wire_bytes: usize, k: u8) -> usize {
    let columns = (wire_bytes * 8).div_ceil(5);
    let masks = usize::from(k - 1);
    let mut observed = vec![vec![[0u16; 32]; columns]; masks];
    let alphabet = b"qpzry9x8gf2tvdw0s3jn54khce6mua7l";
    for trial in 0..=255 {
        TRIAL.set(trial);
        let shares =
            encode_shares(tag, Threshold::new(k).unwrap(), usize::from(k), payload).unwrap();
        for (share, counts) in shares.iter().zip(&mut observed) {
            // All supported envelopes use a nine-character header and short checksum.
            assert_eq!(share.len(), 9 + columns + 13);
            for (&ch, bins) in share.as_bytes()[9..9 + columns].iter().zip(counts) {
                let symbol = alphabet.iter().position(|&x| x == ch).unwrap();
                bins[symbol] += 1;
            }
        }
    }
    // Interior columns form a positive control for the RNG link and the parser.
    for counts in &observed {
        assert!(counts[..columns - 1].iter().all(|bins| *bins == [8; 32]));
    }
    let mut sizes = observed.iter().map(|counts| {
        let last = &counts[columns - 1];
        let size = last.iter().filter(|&&count| count > 0).count();
        assert!(last
            .iter()
            .all(|&count| count == 0 || usize::from(count) * size == 256));
        size
    });
    let size = sizes.next().unwrap();
    assert!(sizes.all(|value| value == size));
    size
}

fn main() {
    let mut cases = Vec::new();
    for n in [16, 20, 24, 28, 32] {
        cases.push((
            format!("Entr/{n}"),
            Payload::Entr(vec![0; n]),
            Tag::ENTR,
            n + 1,
        ));
        for language in 0..10 {
            cases.push((
                format!("Mnem/{n}"),
                Payload::Mnem {
                    language,
                    entropy: vec![0; n],
                },
                Tag::ENTR,
                n + 2,
            ));
        }
    }
    #[cfg(feature = "preimage")]
    cases.push((
        "Preimage/32".into(),
        Payload::Preimage([0; 32].into()),
        Tag::HASH,
        33,
    ));

    let mut checked = 0;
    let mut deficient = 0;
    let mut sizes = BTreeMap::new();
    for (name, payload, tag, wire_bytes) in cases {
        for k in 2..=9 {
            checked += 1;
            let size = check(&payload, tag, wire_bytes, k);
            assert_eq!(*sizes.entry(name.clone()).or_insert(size), size);
            if size < 32 {
                deficient += 1;
            }
        }
    }
    println!("Final-column support across 256 synthetic RNG trials: {sizes:?}");
    println!(
        "{checked} payload/threshold cases; {} fully balanced; {deficient} deficient",
        checked - deficient
    );
    if deficient != 0 {
        std::process::exit(1);
    }
}

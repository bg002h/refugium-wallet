//! Save/load v0, P1d step 4 (SL-E16): the reference-machine KDF benchmark,
//! alone in its own test binary so the release profile builds it (the
//! `save_file` rows use `refugium_node::fake`, which only debug-assertion
//! builds have).

#![cfg(target_os = "linux")]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use refugium_view::saveload::file::{OpenFile, SaveServices};
use refugium_view::saveload::format::{KIND_CREATE_DRAFT, KdfParams, Password, Record};

/// A fresh scratch folder under Cargo's test tmpdir (never `/tmp`).
fn scratch(name: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("save-file")
        .join(name);
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

/// The first field of /proc/loadavg.
fn loadavg_first() -> String {
    let text = fs::read_to_string("/proc/loadavg").unwrap();
    text.split_whitespace().next().unwrap().to_string()
}

/// SL-E16, plan P1d step 4: the reference-machine benchmark. Run by the
/// controller only, in the release profile (never by this builder):
/// `cargo nextest run --locked --cargo-profile release -p refugium-view --test kdf_benchmark --run-ignored only --no-capture slp1_kdf_benchmark`
#[test]
#[ignore]
#[cfg(target_os = "linux")]
fn slp1_kdf_benchmark() {
    const LIMIT: f64 = 2.0;
    // Wait for a quiet machine: read every 15 s for at most 20 minutes.
    let started = Instant::now();
    let before = loop {
        let load = loadavg_first();
        if load.parse::<f64>().unwrap() < LIMIT {
            break load;
        }
        if started.elapsed() >= Duration::from_secs(20 * 60) {
            panic!(
                "load {load} stayed at or above 2.0 for 20 minutes: stop the other jobs on this machine (uptime shows the load), then run this command again"
            );
        }
        std::thread::sleep(Duration::from_secs(15));
    };

    let dir = scratch("kdf-benchmark");
    let mut found: Option<(u32, u128)> = None;
    for passes in 3..=10u32 {
        let mut svc = SaveServices::production();
        svc.kdf = KdfParams {
            m_kib: 262_144,
            passes,
            lanes: 1,
        };
        let path = dir.join(format!("bench-{passes}.dat"));
        let draft = Record {
            kind: KIND_CREATE_DRAFT,
            tier: 2,
            data: vec![1; 4],
        };
        drop(OpenFile::create(&svc, &path, Password::new("benchmark"), 1, vec![draft]).unwrap());
        // One warm-up unlock, then five timed ones through the production call.
        drop(OpenFile::open(&svc, &path, Password::new("benchmark")).unwrap());
        let mut times = Vec::new();
        for _ in 0..5 {
            let t = Instant::now();
            let f = OpenFile::open(&svc, &path, Password::new("benchmark")).unwrap();
            let ms = t.elapsed().as_millis();
            drop(f);
            println!("passes={passes} unlock {ms} ms");
            times.push(ms);
        }
        let min = *times.iter().min().unwrap();
        println!("passes={passes} min of 5 {min} ms");
        if min >= 1_000 {
            found = Some((passes, min));
            break;
        }
    }
    let Some((passes, min)) = found else {
        panic!("no passes up to 10 reach 1,000 ms");
    };

    let after = loadavg_first();
    if after.parse::<f64>().unwrap() >= LIMIT {
        panic!("load rose to {after} during the run: run this command again with no other job");
    }
    let cpuinfo = fs::read_to_string("/proc/cpuinfo").unwrap();
    let machine = cpuinfo
        .lines()
        .find_map(|l| {
            let (k, v) = l.split_once(':')?;
            (k.trim() == "model name").then(|| v.trim().to_string())
        })
        .expect("no model name in /proc/cpuinfo");
    println!(
        "KDF_FROZEN m_kib=262144 passes={passes} lanes=1 machine={machine}, Linux x86_64, release profile; min of 5 {min} ms; load {before}/{after}"
    );
}

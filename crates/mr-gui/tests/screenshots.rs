//! Addendum G-18: the screenshot harness. The binary's `--screenshot` mode
//! renders every shell state on the software renderer, under a
//! `FONTCONFIG_FILE` that lists only the app's own font directory, so no host
//! font can stand in (G-2). G-18 asks for an *empty* configuration, but with no
//! font at all fontique 0.11.1 (Slint 1.18.1) panics (`fontconfig.rs:685`,
//! `font_sort(..).unwrap()` on `NoMatch`), so the app's own fonts are the only
//! ones offered instead; see the U1 report. Every screen is rendered at 1.0,
//! 1.5 and 2.0 and compared pixel for pixel with the committed Linux-reference
//! goldens in `tests/goldens/` (`<name>@<scale>x.png`; REVIEW R1 I10).
//! `REFUGIUM_UPDATE_GOLDENS=1` rewrites the goldens. Fallback-face detection
//! is `tests/fonts.rs`.
#![cfg(target_os = "linux")]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::process::Command;

const EXE: &str = env!("CARGO_BIN_EXE_mr-gui");

fn render(scale: &str) -> PathBuf {
    let tmp = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("screenshots-{scale}"));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    let fc = tmp.join("empty-fonts.conf");
    let fonts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../mr-gui-ui/ui/fonts");
    let cache = tmp.join("fc-cache");
    std::fs::write(
        &fc,
        format!(
            "<?xml version=\"1.0\"?>\n<fontconfig><dir>{}</dir><cachedir>{}</cachedir></fontconfig>\n",
            fonts.display(),
            cache.display()
        ),
    )
    .unwrap();
    let out = tmp.join("png");
    let o = Command::new(EXE)
        .args(["--screenshot", out.to_str().unwrap(), scale])
        .env("FONTCONFIG_FILE", &fc)
        .env_remove("SLINT_DEFAULT_FONT")
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    out
}

fn decode(p: &Path) -> (u32, u32, Vec<u8>) {
    let dec = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(p).unwrap()));
    let mut r = dec.read_info().unwrap();
    let mut buf = vec![0; r.output_buffer_size().unwrap()];
    let info = r.next_frame(&mut buf).unwrap();
    buf.truncate(info.buffer_size());
    (info.width, info.height, buf)
}

fn pngs(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    v.sort();
    v
}

/// Render every screen at `scale` and compare each with its golden.
fn matches_goldens(scale: &str) {
    let out = render(scale);
    let goldens = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/goldens");
    let suffix = format!("@{scale}x.png");
    let update = std::env::var_os("REFUGIUM_UPDATE_GOLDENS").is_some();
    if update {
        std::fs::create_dir_all(&goldens).unwrap();
    }
    let mut failures = Vec::new();
    let rendered = pngs(&out);
    assert!(rendered.len() >= 30, "{rendered:?}");
    for p in &rendered {
        let name = p.file_name().unwrap();
        assert!(name.to_string_lossy().ends_with(&suffix), "{name:?}");
        let golden = goldens.join(name);
        if update {
            std::fs::copy(p, &golden).unwrap();
            continue;
        }
        if !golden.exists() {
            failures.push(format!(
                "{name:?}: no golden (run with REFUGIUM_UPDATE_GOLDENS=1)"
            ));
            continue;
        }
        let (a, b) = (decode(p), decode(&golden));
        if (a.0, a.1) != (b.0, b.1) {
            failures.push(format!(
                "{name:?}: size {}x{} vs golden {}x{}",
                a.0, a.1, b.0, b.1
            ));
        } else if a.2 != b.2 {
            let diff =
                a.2.chunks(3)
                    .zip(b.2.chunks(3))
                    .filter(|(x, y)| x != y)
                    .count();
            failures.push(format!(
                "{name:?}: {diff} pixels differ; actual at {}",
                p.display()
            ));
        }
    }
    // Every golden of this scale is still rendered (a removed screen removes
    // its golden).
    if !update && goldens.is_dir() {
        for g in pngs(&goldens) {
            let gname = g.file_name().unwrap().to_string_lossy().into_owned();
            if gname.ends_with(&suffix) && !rendered.iter().any(|p| p.file_name() == g.file_name())
            {
                failures.push(format!("{gname:?}: golden no longer rendered"));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "screenshot drift at {scale}x (G-18):\n{}",
        failures.join("\n")
    );
}

#[test]
fn screens_match_their_goldens_at_scale_1() {
    matches_goldens("1");
}

#[test]
fn screens_match_their_goldens_at_scale_1_5() {
    matches_goldens("1.5");
}

#[test]
fn screens_match_their_goldens_at_scale_2() {
    matches_goldens("2");
}

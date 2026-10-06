//! Addendum G-18: the screenshot harness. The binary's `--screenshot` mode
//! renders every shell state on the software renderer, under a
//! `FONTCONFIG_FILE` that lists only the app's own font directory, so no host
//! font can stand in (G-2). G-18 asks for an *empty* configuration, but with no
//! font at all fontique 0.11.1 (Slint 1.18.1) panics (`fontconfig.rs:685`,
//! `font_sort(..).unwrap()` on `NoMatch`), so the app's own fonts are the only
//! ones offered instead; see the U1 report. Scale 1.0 is compared
//! with the committed Linux-reference goldens in `tests/goldens/`; 1.5 and 2.0
//! are rendered and checked for size. `REFUGIUM_UPDATE_GOLDENS=1` rewrites the
//! goldens; the dashboard and wizard work each regenerate only their own
//! (`dashboard-*`, `wizard-*`).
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
    let fonts = Path::new(env!("CARGO_MANIFEST_DIR")).join("ui/fonts");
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

#[test]
fn shell_matches_its_goldens_at_scale_1() {
    let out = render("1");
    let goldens = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/goldens");
    let update = std::env::var_os("REFUGIUM_UPDATE_GOLDENS").is_some();
    if update {
        std::fs::create_dir_all(&goldens).unwrap();
    }
    let mut failures = Vec::new();
    let rendered = pngs(&out);
    assert!(rendered.len() >= 8, "{rendered:?}");
    for p in &rendered {
        let name = p.file_name().unwrap();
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
    // Every golden is still rendered (a removed screen removes its golden).
    if !update && goldens.is_dir() {
        for g in pngs(&goldens) {
            if !rendered.iter().any(|p| p.file_name() == g.file_name()) {
                failures.push(format!(
                    "{:?}: golden no longer rendered",
                    g.file_name().unwrap()
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "screenshot drift (G-18):\n{}",
        failures.join("\n")
    );
}

#[test]
fn shell_renders_at_scales_1_5_and_2() {
    for (scale, factor) in [("1.5", 1.5f32), ("2", 2.0)] {
        let out = render(scale);
        let start = out.join(format!("shell-start@{scale}x.png"));
        let (w, h, _) = decode(&start);
        assert_eq!((w, h), ((1440.0 * factor) as u32, (1080.0 * factor) as u32));
        assert!(pngs(&out).len() >= 8);
    }
}

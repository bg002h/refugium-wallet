//! Recipient-specific public kit inspection, QR and file export.
#![deny(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use crate::ui::CrPublicRecord;
use qrcodegen_no_heap::{QrCode, QrCodeEcc, Version};
use slint::{Image, Rgb8Pixel, SharedPixelBuffer};

pub(super) fn qr_image(value: &str) -> Image {
    let mut scratch = vec![0; Version::MAX.buffer_len()];
    if value.len() > scratch.len() || value.is_empty() {
        return Image::default();
    }
    scratch[..value.len()].copy_from_slice(value.as_bytes());
    let mut bytes = vec![0; scratch.len()];
    let Ok(code) = QrCode::encode_binary(
        &mut scratch,
        value.len(),
        &mut bytes,
        QrCodeEcc::Medium,
        Version::MIN,
        Version::MAX,
        None,
        true,
    ) else {
        return Image::default();
    };
    // Four unprinted modules on every side are part of the scannable image.
    let width = (code.size() + 8) as u32;
    let mut image = SharedPixelBuffer::<Rgb8Pixel>::new(width, width);
    for (i, pixel) in image.make_mut_slice().iter_mut().enumerate() {
        let x = (i as u32 % width) as i32 - 4;
        let y = (i as u32 / width) as i32 - 4;
        let shade = if code.get_module(x, y) { 0 } else { 255 };
        *pixel = Rgb8Pixel {
            r: shade,
            g: shade,
            b: shade,
        };
    }
    Image::from_rgb8(image)
}

/// One QR code as inline SVG (K1's printed page); `None` when the value does not fit a code.
pub(super) fn qr_svg(value: &str) -> Option<String> {
    let mut scratch = vec![0; Version::MAX.buffer_len()];
    if value.len() > scratch.len() || value.is_empty() {
        return None;
    }
    scratch[..value.len()].copy_from_slice(value.as_bytes());
    let mut bytes = vec![0; scratch.len()];
    let code = QrCode::encode_binary(
        &mut scratch,
        value.len(),
        &mut bytes,
        QrCodeEcc::Medium,
        Version::MIN,
        Version::MAX,
        None,
        true,
    )
    .ok()?;
    let n = code.size();
    let mut path = String::new();
    for y in 0..n {
        for x in 0..n {
            if code.get_module(x, y) {
                path.push_str(&format!("M{},{}h1v1h-1z", x + 4, y + 4));
            }
        }
    }
    let w = n + 8;
    Some(format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"256\" height=\"256\" viewBox=\"0 0 {w} {w}\" shape-rendering=\"crispEdges\"><rect width=\"{w}\" height=\"{w}\" fill=\"#fff\"/><path d=\"{path}\"/></svg>"
    ))
}

pub(super) fn close(app: &AppWindow, ctl: &mut Ctl) {
    app.global::<crate::ui::RestoreBridge>()
        .set_saved_view_open(false);
    let b = app.global::<CreateBridge>();
    ctl.public_kit_id = None;
    ctl.public_kit = None;
    ctl.kit_reader.select(app, None);
    b.set_public_kit_open(false);
    b.set_public_kit_title(SharedString::default());
    b.set_public_kit_file(SharedString::default());
    b.set_public_kit_rows(ModelRc::default());
    b.set_public_kit_text(SharedString::default());
    b.set_public_kit_message(SharedString::default());
}

pub(super) fn close_stale(app: &AppWindow, ctl: &mut Ctl) {
    if let Some(digest) = &ctl.public_kit_id
        && (ctl.model.minted().is_none_or(|m| &m.digest != digest)
            || !ctl.model.kit_save_gate().enabled)
    {
        close(app, ctl);
    }
}

/// `public-kit-<set>-<token>.txt`, with `-<role>` added only when it differs from the token
/// (two kits can share a token, told apart by role).
fn file_name(set_id: &str, token: &str, role: &str) -> String {
    if token == role {
        format!("public-kit-{set_id}-{token}.txt")
    } else {
        format!("public-kit-{set_id}-{token}-{role}.txt")
    }
}

pub(super) fn show(
    app: &AppWindow,
    ctl: &mut Ctl,
    kit: create::public_kit::PublicKit,
    filename: String,
    digest: Option<String>,
) {
    close(app, ctl);
    let b = app.global::<CreateBridge>();
    b.set_public_kit_title(kit.title.as_str().into());
    b.set_public_kit_file(ctl.home.join(filename).display().to_string().into());
    b.set_public_kit_text(kit.text().into());
    if kit.records.is_empty() {
        b.set_public_kit_message("This recipient has no public records in this kit.".into());
    }
    let rows: Vec<_> = kit
        .records
        .iter()
        .map(|r| CrPublicRecord {
            label: r.label.as_str().into(),
            value: r.value.as_str().into(),
        })
        .collect();
    b.set_public_kit_rows(ModelRc::new(VecModel::from(rows)));
    ctl.kit_reader.select(app, Some(&kit));
    ctl.public_kit_id = digest;
    ctl.public_kit = Some(kit);
    b.set_public_kit_open(true);
}

pub(super) fn install(app: &AppWindow, ctl: &Shared) {
    let b = app.global::<CreateBridge>();
    b.on_kit_qr(|value| qr_image(&value));
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_close_public_kit(move || {
        if let Some(app) = w.upgrade() {
            close(&app, &mut c.borrow_mut());
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_open_public_kit(move |index| {
        let Some(app) = w.upgrade() else { return };
        let mut ctl = c.borrow_mut();
        close(&app, &mut ctl);
        let Ok(index) = usize::try_from(index) else {
            return;
        };
        if !ctl.model.kit_save_gate().enabled {
            return;
        }
        let Some(card) = ctl
            .model
            .step5()
            .and_then(|s| s.cards.into_iter().nth(index))
        else {
            return;
        };
        let Some(mint) = ctl.model.minted() else {
            return;
        };
        let Some(kit) = ctl.model.public_kit(index) else {
            let b = app.global::<CreateBridge>();
            b.set_public_kit_title(card.title.into());
            b.set_public_kit_message("Could not prepare this kit’s public records.".into());
            b.set_public_kit_open(true);
            return;
        };
        let filename = file_name(&mint.set_id, &card.token, &card.role);
        let digest = mint.digest.clone();
        show(&app, &mut ctl, kit, filename, Some(digest));
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    b.on_save_public_kit(move |destination| {
        let Some(app) = w.upgrade() else { return };
        let mut ctl = c.borrow_mut();
        close_stale(&app, &mut ctl);
        let Some(kit) = &ctl.public_kit else { return };
        let path = Path::new(destination.as_str());
        let message = if let Some(reason) = ctl.save.export_refused(path) {
            reason
        } else {
            match kit.save_new(path) {
                Ok(()) => format!("Saved {}", path.display()),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                    "This filename is already in use. Choose a new name.".into()
                }
                Err(e) => format!("Could not save the public kit: {e}"),
            }
        };
        app.global::<CreateBridge>()
            .set_public_kit_message(message.into());
    });
}

//! Public Restore inputs that one physical kit's holder is entitled to receive.
mod saved;
use super::{CreateModel, finish};
use std::collections::BTreeSet;

/// The public records for one role, in the order they appear in the kit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicKit {
    /// Public recipient or role name printed above the kit.
    pub title: String,
    /// The title line the exported file carries: role tokens, never a name (STOP-5 (a)).
    pub file_title: String,
    /// Display and export order.
    pub records: Vec<PublicKitRecord>,
}

/// `value` is the exact text encoded by the row's QR.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicKitRecord {
    /// Description including seat and part when available.
    pub label: String,
    /// Mint-assigned mk1 seat when known. Used in bulk import text; individual QR codes preserve the engraved record.
    pub seat: Option<u8>,
    /// Copyable Restore record as encoded in the QR.
    pub value: String,
}

impl PublicKit {
    /// Publish a complete private-permission file without overwriting another export or wallet.
    pub fn save_new(&self, path: &std::path::Path) -> std::io::Result<()> {
        use std::io::Write;
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(std::path::Path::new("."));
        let mut tmp = tempfile::NamedTempFile::new_in(parent)?;
        tmp.write_all(self.text().as_bytes())?;
        tmp.as_file().sync_all()?;
        tmp.persist_noclobber(path)?;
        Ok(())
    }

    /// Versioned import text with one public record per line.
    pub fn text(&self) -> String {
        let mut out = String::from("# Refugium public kit v1\n");
        // Every metadata line stays a comment even if a display name contains a newline.
        let comment = |text: &str, out: &mut String| {
            for line in text.replace("\r\n", "\n").replace('\r', "\n").lines() {
                out.push_str("# ");
                out.push_str(line);
                out.push('\n');
            }
        };
        comment(&self.file_title, &mut out);
        for row in &self.records {
            comment(&row.label, &mut out);
            if let Some(seat) = row.seat {
                out.push_str(&format!("@{seat}="));
            }
            out.push_str(&row.value);
            out.push('\n');
        }
        out
    }
}

impl CreateModel {
    /// Build from the engraving rows assigned to this recipient and the Mint's
    /// printed notes for this exact role. An executor-held card stays in the
    /// executor's export when the heir receives a kit without the card.
    pub fn public_kit(&self, index: usize) -> Option<PublicKit> {
        let cards = self.kit_step(false)?.cards;
        let kit = cards.get(index)?;
        let mint = self.minted()?;
        let group = self
            .engrave_list()?
            .ok()?
            .into_iter()
            .find(|g| g.kit == Some(index))?;
        let mut records = Vec::new();
        let mut seats = BTreeSet::new();
        let mut key_seats = kit.key_seats.iter();
        for row in group.rows.into_iter().filter(|r| !r.label && !r.md1) {
            let (label, binding) = match row.kind_word {
                "mr1" => {
                    records.push(PublicKitRecord {
                        label: refugium_words::create::REFUGIUM_CARD_DIGEST.into(),
                        seat: None,
                        value: format!("card digest: {}", mint.digest),
                    });
                    (refugium_words::create::REFUGIUM_CARD.to_owned(), None)
                }
                "mk1" => {
                    let seat = *key_seats.next()?;
                    seats.insert(seat);
                    (
                        refugium_words::create::key_seat(&row.mark, seat),
                        Some(seat.try_into().ok()?),
                    )
                }
                _ => return None,
            };
            let parts = row.strings.len();
            if parts == 0 {
                return None;
            }
            for (i, value) in row.strings.into_iter().enumerate() {
                records.push(PublicKitRecord {
                    label: refugium_words::create::part_of_3(i + 1, &label, parts),
                    seat: binding,
                    value,
                });
            }
        }
        append_seat_records(&mut records, &kit.notes, &mint.set_id, &mut seats, &[])?;
        Some(PublicKit {
            title: kit.title.clone(),
            file_title: kit.file_title(),
            records,
        })
    }
}

fn append_seat_records(
    records: &mut Vec<PublicKitRecord>,
    notes: &[String],
    set_id: &str,
    seats: &mut BTreeSet<usize>,
    all_checks: &[String],
) -> Option<()> {
    let mut own = BTreeSet::new();
    for line in notes {
        let line = line.trim();
        if line.starts_with(mr_codec::seatkey::PREFIX) {
            let parsed = mr_codec::seatkey::parse(line).ok()?;
            let [binding] = parsed.as_slice() else {
                return None;
            };
            seats.insert(usize::from(binding.seat));
            own.insert(u32::from(binding.seat));
            records.push(PublicKitRecord {
                label: refugium_words::create::public_seat_key(binding.seat),
                seat: None,
                value: line.to_owned(),
            });
        }
    }
    let mut values = finish::seat_checks(notes, set_id);
    for value in all_checks {
        if !values.contains(value)
            && mr_codec::seatcheck::parse(value).is_ok_and(|a| own.contains(&a.seat))
        {
            values.push(value.clone());
        }
    }
    for value in values {
        let arg = mr_codec::seatcheck::parse(&value).ok()?;
        if !arg.former && seats.contains(&(arg.seat as usize)) {
            records.push(PublicKitRecord {
                label: refugium_words::create::mint_issued_seat_check(arg.seat),
                seat: None,
                value: format!("--seat-check {value}"),
            });
        }
    }
    Some(())
}

#[test]
fn kit_metadata_keeps_each_line_commented() {
    let kit = PublicKit {
        title: "Example".to_owned(),
        file_title: "Role\rsecond\r\nthird".to_owned(),
        records: vec![PublicKitRecord {
            label: "Label\rfourth\nfifth".to_owned(),
            seat: Some(2),
            value: "record".to_owned(),
        }],
    };
    assert_eq!(
        kit.text(),
        "# Refugium public kit v1\n# Role\n# second\n# third\n# Label\n# fourth\n# fifth\n@2=record\n"
    );
}

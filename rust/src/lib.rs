uniffi::setup_scaffolding!();

const ENTRY_TAG: u8 = 0x0a;
const WIRE_TYPE_MASK: u8 = 0x07;

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BackupScan {
    pub entry_count: i64,
    pub metadata_size: i64,
}

/// Scans protobuf backup framing without decoding backup payloads.
///
/// This intentionally implements only protobuf wire framing. Payload decoding stays
/// in the existing Kotlin serializers to preserve backup compatibility.
#[uniffi::export]
pub fn scan_backup(data: Vec<u8>) -> BackupScan {
    std::panic::catch_unwind(|| scan_backup_inner(data).unwrap_or_else(|_| invalid_scan()))
        .unwrap_or_else(|_| invalid_scan())
}

fn scan_backup_inner(data: Vec<u8>) -> Result<BackupScan, ()> {
    let mut entries = 0_i64;
    let mut offset = 0_usize;
    let mut metadata_size = 0_i64;

    while offset < data.len() {
        let (tag, tag_end) = read_varint(&data, offset).ok_or(())?;
        if tag == 0 {
            return Err(());
        }

        let field_number = (tag >> 3) & 0x0fff_ffff;
        let wire_type = (tag & u64::from(WIRE_TYPE_MASK)) as u8;
        if field_number == 0 {
            return Err(());
        }

        if tag == u64::from(ENTRY_TAG) {
            let (length, length_end) = read_varint(&data, tag_end).ok_or(())?;
            if length > i64::MAX as u64 || length > data.len() as u64 {
                return Err(());
            }
            let length = length as usize;
            let entry_end = length_end.checked_add(length).ok_or(())?;
            if entry_end > data.len() {
                return Err(());
            }
            offset = entry_end;
            entries = entries.checked_add(1).ok_or(())?;
        } else {
            let metadata_start = offset;
            offset = skip_field(&data, tag, wire_type, tag_end).ok_or(())?;
            metadata_size += (offset - metadata_start) as i64;
        }
    }

    Ok(BackupScan {
        entry_count: entries,
        metadata_size,
    })
}

fn invalid_scan() -> BackupScan {
    BackupScan {
        entry_count: -1,
        metadata_size: -1,
    }
}

fn skip_field(data: &[u8], tag: u64, wire_type: u8, offset: usize) -> Option<usize> {
    match wire_type {
        0 => read_varint(data, offset).map(|(_, end)| end),
        1 => offset.checked_add(8).filter(|end| *end <= data.len()),
        2 => {
            let (length, length_end) = read_varint(data, offset)?;
            let length = usize::try_from(length).ok()?;
            length_end
                .checked_add(length)
                .filter(|end| *end <= data.len())
        }
        5 => offset.checked_add(4).filter(|end| *end <= data.len()),
        _ => None,
    }
    .filter(|_| tag != 0)
}

fn read_varint(data: &[u8], offset: usize) -> Option<(u64, usize)> {
    let mut value = 0_u64;
    for shift in (0..64).step_by(7) {
        if offset + shift / 7 >= data.len() {
            return None;
        }
        let position = offset + shift / 7;
        let byte = data[position];
        if shift == 63 {
            if byte & 0xfe != 0 {
                return None;
            }
        } else {
            value |= u64::from(byte & 0x7f) << shift;
        }
        if byte & 0x80 == 0 {
            return Some((value, position + 1));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_entries_and_rejects_truncated_entries() {
        let data = [0x0a, 0x03, 0x01, 0x02, 0x03, 0x10, 0x01];
        assert_eq!(
            scan_backup(data.to_vec()),
            BackupScan {
                entry_count: 1,
                metadata_size: 2,
            }
        );

        assert_eq!(scan_backup(vec![0x0a, 0x10, 0x01]).entry_count, -1);
    }

    #[test]
    fn rejects_nonzero_field_zero_and_unsupported_wire_type() {
        assert_eq!(scan_backup(vec![0x02, 0x00]).entry_count, -1);
        assert_eq!(scan_backup(vec![0x0f]).entry_count, -1);
    }
}

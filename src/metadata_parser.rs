use log::{debug, trace};
use thiserror::Error;

#[derive(Error, Debug, Clone)]
pub enum ParseError {
    #[error("Invalid magic bytes")]
    InvalidMagic,
    #[error("Invalid version")]
    InvalidVersion,
    #[error("Data too short")]
    DataTooShort,
}

pub fn parse_global_metadata_size(data: &[u8]) -> Result<usize, ParseError> {
    debug!("Starting metadata parsing with {} bytes", data.len());

    if data.len() < 8 {
        debug!("Data too short: {} bytes, need at least 8", data.len());
        return Err(ParseError::DataTooShort);
    }

    // Check magic bytes: AF 1B B1 FA
    let magic = [data[0], data[1], data[2], data[3]];
    debug!("Magic bytes: {:02X?}", magic);
    if magic != [0xAF, 0x1B, 0xB1, 0xFA] {
        debug!("Invalid magic bytes, expected [AF, 1B, B1, FA]");
        return Err(ParseError::InvalidMagic);
    }

    // Check version (next 4 bytes, little endian) is less than 1000
    let version = u32::from_le_bytes([data[4], data[5], data[6], data[7]]);
    debug!("Version: {version}");
    if version >= 1000 {
        debug!("Invalid version: {version}, must be < 1000");
        return Err(ParseError::InvalidVersion);
    }

    let mut offset_cursor = 8;
    let mut next_offset = 0usize;
    let mut min_offset = usize::MAX;
    let mut entry_count = 0;

    debug!("Starting offset/size pair parsing from cursor position {offset_cursor}");

    loop {
        if offset_cursor + 8 > data.len() {
            debug!(
                "Reached end of data at cursor {offset_cursor}, total entries processed: {entry_count}"
            );
            break;
        }

        // Read offset (4 bytes, little endian)
        let offset = u32::from_le_bytes([
            data[offset_cursor],
            data[offset_cursor + 1],
            data[offset_cursor + 2],
            data[offset_cursor + 3],
        ]) as usize;

        // Read size (4 bytes, little endian)
        let size = u32::from_le_bytes([
            data[offset_cursor + 4],
            data[offset_cursor + 5],
            data[offset_cursor + 6],
            data[offset_cursor + 7],
        ]) as usize;

        trace!("Entry {entry_count}: offset=0x{offset:X} ({offset}), size=0x{size:X} ({size})");

        offset_cursor += 8;
        entry_count += 1;

        // Check loop termination condition
        if entry_count >= 2 && offset > 0 {
            let should_break =
                offset < min_offset || offset < next_offset || offset > next_offset + 16;
            if should_break {
                debug!(
                    "Breaking loop: offset={offset}, min_offset={min_offset}, next_offset={next_offset}, condition: offset < min_offset ({}) || offset < next_offset ({}) || offset > next_offset + 16 ({})",
                    offset < min_offset,
                    offset < next_offset,
                    offset > next_offset + 16
                );
                break;
            }
        }

        if offset > 0 {
            let new_next_offset = offset + size;
            debug!("Non-zero offset found: {offset} + {size} = {new_next_offset} (next_offset)");
            next_offset = new_next_offset;
            min_offset = min_offset.min(offset);
            debug!("Updated min_offset to: {min_offset}");
        }
    }

    debug!("Metadata parsing complete: next_offset={next_offset}, processed {entry_count} entries");

    Ok(next_offset)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_metadata() {
        let mut data = vec![0u8; 100];

        // Set magic bytes
        data[0..4].copy_from_slice(&[0xAF, 0x1B, 0xB1, 0xFA]);

        // Set version (little endian, version 24)
        data[4..8].copy_from_slice(&24u32.to_le_bytes());

        // Set first offset/size pair (offset=50, size=20)
        data[8..12].copy_from_slice(&50u32.to_le_bytes());
        data[12..16].copy_from_slice(&20u32.to_le_bytes());

        // Set second offset/size pair (offset=0, size=0) - terminates loop
        data[16..20].copy_from_slice(&0u32.to_le_bytes());
        data[20..24].copy_from_slice(&0u32.to_le_bytes());

        let result = parse_global_metadata_size(&data);
        assert_eq!(result.unwrap(), 70); // 50 + 20
    }

    #[test]
    fn test_invalid_magic() {
        let data = vec![0x00, 0x1B, 0xB1, 0xFA, 24, 0, 0, 0];
        let result = parse_global_metadata_size(&data);
        assert!(matches!(result, Err(ParseError::InvalidMagic)));
    }

    #[test]
    fn test_invalid_version() {
        let mut data = vec![0u8; 16];
        data[0..4].copy_from_slice(&[0xAF, 0x1B, 0xB1, 0xFA]);
        data[4..8].copy_from_slice(&1000u32.to_le_bytes());

        let result = parse_global_metadata_size(&data);
        assert!(matches!(result, Err(ParseError::InvalidVersion)));
    }

    #[test]
    fn test_data_too_short() {
        let data = vec![0xAF, 0x1B, 0xB1];
        let result = parse_global_metadata_size(&data);
        assert!(matches!(result, Err(ParseError::DataTooShort)));
    }
}

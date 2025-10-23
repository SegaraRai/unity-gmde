use std::fs::File;
use std::io::{BufReader, Read, Result, Seek, SeekFrom};
use std::path::Path;

pub struct BinarySearcher {
    chunk_size: usize,
    bad_char_table: [usize; 256],
    needle: Vec<u8>,
}

impl BinarySearcher {
    pub fn new(needle: &[u8], chunk_size: usize) -> Self {
        let bad_char_table = Self::build_bad_char_table(needle);
        Self {
            chunk_size,
            bad_char_table,
            needle: needle.to_vec(),
        }
    }

    fn build_bad_char_table(needle: &[u8]) -> [usize; 256] {
        let mut table = [needle.len(); 256];
        let needle_len = needle.len();

        for (i, &byte) in needle.iter().enumerate() {
            table[byte as usize] = needle_len - 1 - i;
        }

        table
    }

    fn search_in_chunk(&self, haystack: &[u8]) -> Vec<usize> {
        let mut positions = Vec::new();
        let needle_len = self.needle.len();
        let haystack_len = haystack.len();

        if needle_len == 0 || needle_len > haystack_len {
            return positions;
        }

        let mut i = 0;
        while i <= haystack_len - needle_len {
            let mut j = needle_len;

            while j > 0 && haystack[i + j - 1] == self.needle[j - 1] {
                j -= 1;
            }

            if j == 0 {
                positions.push(i);
                i += 1;
            } else {
                let bad_char = haystack[i + j - 1];
                let shift = self.bad_char_table[bad_char as usize];
                i += shift.max(1);
            }
        }

        positions
    }

    pub fn search_file<P: AsRef<Path>>(&self, file_path: P) -> Result<Vec<u64>> {
        let file = File::open(file_path)?;
        let mut reader = BufReader::new(file);
        let mut all_positions = Vec::new();
        let mut buffer = vec![0u8; self.chunk_size];
        let mut global_offset = 0u64;
        let overlap_size = if !self.needle.is_empty() {
            self.needle.len() - 1
        } else {
            0
        };

        loop {
            let bytes_read = reader.read(&mut buffer)?;
            if bytes_read == 0 {
                break;
            }

            let search_buffer = &buffer[..bytes_read];
            let local_positions = self.search_in_chunk(search_buffer);

            for pos in local_positions {
                all_positions.push(global_offset + pos as u64);
            }

            if bytes_read < self.chunk_size {
                break;
            }

            if overlap_size > 0 && bytes_read >= overlap_size {
                let seek_back = -(overlap_size as i64);
                reader.seek(SeekFrom::Current(seek_back))?;
                global_offset += (bytes_read - overlap_size) as u64;
            } else {
                global_offset += bytes_read as u64;
            }
        }

        Ok(all_positions)
    }
}

pub fn search_pattern_in_file<P: AsRef<Path>>(
    file_path: P,
    needle: &[u8],
    chunk_size: usize,
) -> Result<Vec<u64>> {
    let searcher = BinarySearcher::new(needle, chunk_size);
    searcher.search_file(file_path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_search_simple_pattern() {
        let mut temp_file = NamedTempFile::new().unwrap();
        let data = b"Hello world, this is a test. Hello again!";
        temp_file.write_all(data).unwrap();
        temp_file.flush().unwrap();

        let needle = b"Hello";
        let positions = search_pattern_in_file(temp_file.path(), needle, 1024).unwrap();

        assert_eq!(positions, vec![0, 29]);
    }

    #[test]
    fn test_search_4_byte_signature() {
        let mut temp_file = NamedTempFile::new().unwrap();
        let mut data = vec![0u8; 1000];
        data[100..104].copy_from_slice(&[0xDE, 0xAD, 0xBE, 0xEF]);
        data[500..504].copy_from_slice(&[0xDE, 0xAD, 0xBE, 0xEF]);
        temp_file.write_all(&data).unwrap();
        temp_file.flush().unwrap();

        let needle = &[0xDE, 0xAD, 0xBE, 0xEF];
        let positions = search_pattern_in_file(temp_file.path(), needle, 256).unwrap();

        assert_eq!(positions, vec![100, 500]);
    }

    #[test]
    fn test_search_with_overlap() {
        let mut temp_file = NamedTempFile::new().unwrap();
        let needle = b"ABCD";
        let mut data = vec![0u8; 1000];

        data[250..254].copy_from_slice(needle);
        temp_file.write_all(&data).unwrap();
        temp_file.flush().unwrap();

        let positions = search_pattern_in_file(temp_file.path(), needle, 252).unwrap();

        assert_eq!(positions, vec![250]);
    }

    #[test]
    fn test_empty_needle() {
        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(b"some data").unwrap();
        temp_file.flush().unwrap();

        let needle = b"";
        let positions = search_pattern_in_file(temp_file.path(), needle, 1024).unwrap();

        assert!(positions.is_empty());
    }

    #[test]
    fn test_needle_not_found() {
        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(b"Hello world").unwrap();
        temp_file.flush().unwrap();

        let needle = b"xyz";
        let positions = search_pattern_in_file(temp_file.path(), needle, 1024).unwrap();

        assert!(positions.is_empty());
    }
}

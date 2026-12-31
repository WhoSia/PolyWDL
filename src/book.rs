//! Polyglot book I/O: strict writer, in-memory reader, binary-search lookup.
//!
//! The writer validates every invariant before a single byte is written:
//! keys ascending, same-key rows contiguous, weights descending within a key,
//! no duplicate `(key, move)`, `weight >= 1`, `learn == 0`, and a per-position
//! weight sum of at most 65,535.

use std::fmt;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;

use crate::polyglot::{Entry, ENTRY_SIZE};
use crate::weighting::MAX_POSITION_WEIGHT_SUM;

/// Errors from validating or reading a Polyglot book.
#[derive(Debug)]
pub enum BookError {
    Io(io::Error),
    BadLength {
        bytes: usize,
    },
    WeightZero {
        index: usize,
    },
    LearnNonZero {
        index: usize,
        learn: u32,
    },
    KeyOrder {
        index: usize,
        prev: u64,
        key: u64,
    },
    WeightOrder {
        index: usize,
        prev: u16,
        weight: u16,
    },
    DuplicateMove {
        index: usize,
        key: u64,
        mv: u16,
    },
    PositionSumOverflow {
        key: u64,
        sum: u32,
    },
}

impl fmt::Display for BookError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BookError::Io(e) => write!(f, "I/O error: {e}"),
            BookError::BadLength { bytes } => {
                write!(f, "book size {bytes} is not a multiple of {ENTRY_SIZE}")
            }
            BookError::WeightZero { index } => write!(f, "entry {index} has weight 0"),
            BookError::LearnNonZero { index, learn } => {
                write!(f, "entry {index} has learn {learn} (must be 0)")
            }
            BookError::KeyOrder { index, prev, key } => {
                write!(
                    f,
                    "entry {index}: key {key:#018x} after {prev:#018x} (not ascending)"
                )
            }
            BookError::WeightOrder {
                index,
                prev,
                weight,
            } => {
                write!(f, "entry {index}: weight {weight} after {prev} within the same key (not descending)")
            }
            BookError::DuplicateMove { index, key, mv } => {
                write!(
                    f,
                    "entry {index}: duplicate move {mv:#06x} for key {key:#018x}"
                )
            }
            BookError::PositionSumOverflow { key, sum } => {
                write!(
                    f,
                    "position {key:#018x} weight sum {sum} exceeds {MAX_POSITION_WEIGHT_SUM}"
                )
            }
        }
    }
}

impl std::error::Error for BookError {}

impl From<io::Error> for BookError {
    fn from(e: io::Error) -> Self {
        BookError::Io(e)
    }
}

/// Check the strict writer invariants. Returns the index of the first violation.
pub fn validate_entries(entries: &[Entry]) -> Result<(), BookError> {
    let mut prev_key: Option<u64> = None;
    let mut prev_weight: u16 = 0;
    let mut sum: u32 = 0;
    let mut group_moves: Vec<u16> = Vec::new();
    for (i, e) in entries.iter().enumerate() {
        if e.weight == 0 {
            return Err(BookError::WeightZero { index: i });
        }
        if e.learn != 0 {
            return Err(BookError::LearnNonZero {
                index: i,
                learn: e.learn,
            });
        }
        let same_key = prev_key == Some(e.key);
        if let Some(pk) = prev_key {
            if e.key < pk {
                return Err(BookError::KeyOrder {
                    index: i,
                    prev: pk,
                    key: e.key,
                });
            }
        }
        if same_key {
            if e.weight > prev_weight {
                return Err(BookError::WeightOrder {
                    index: i,
                    prev: prev_weight,
                    weight: e.weight,
                });
            }
        } else {
            sum = 0;
            group_moves.clear();
        }
        if group_moves.contains(&e.mv) {
            return Err(BookError::DuplicateMove {
                index: i,
                key: e.key,
                mv: e.mv,
            });
        }
        group_moves.push(e.mv);
        sum += e.weight as u32;
        if sum > MAX_POSITION_WEIGHT_SUM {
            return Err(BookError::PositionSumOverflow { key: e.key, sum });
        }
        prev_key = Some(e.key);
        prev_weight = e.weight;
    }
    Ok(())
}

/// Validate, then write all entries as 16-byte big-endian records.
pub fn write_book<W: Write>(mut writer: W, entries: &[Entry]) -> Result<W, BookError> {
    validate_entries(entries)?;
    for e in entries {
        writer.write_all(&e.to_bytes())?;
    }
    writer.flush()?;
    Ok(writer)
}

/// Validate, then write an array of entries to `path`.
pub fn write_book_file(path: &Path, entries: &[Entry]) -> Result<(), BookError> {
    let writer = io::BufWriter::new(File::create(path)?);
    write_book(writer, entries)?;
    Ok(())
}

/// Decode a whole book held in memory (checks `len % 16 == 0`).
pub fn read_book_bytes(data: &[u8]) -> Result<Vec<Entry>, BookError> {
    let (chunks, remainder) = data.as_chunks::<ENTRY_SIZE>();
    if !remainder.is_empty() {
        return Err(BookError::BadLength { bytes: data.len() });
    }
    Ok(chunks.iter().map(Entry::from_bytes).collect())
}

/// Read a whole book file into memory.
pub fn read_book_file(path: &Path) -> Result<Vec<Entry>, BookError> {
    let data = std::fs::read(path)?;
    read_book_bytes(&data)
}

/// Seek-based reader: binary search on `key` (16-byte stride), then scan the
/// contiguous rows for that key — the same access pattern as standard
/// Polyglot readers, with no full-file load.
pub struct BinaryBook {
    file: File,
    entries: u64,
}

impl BinaryBook {
    pub fn open(path: &Path) -> Result<Self, BookError> {
        let file = File::open(path)?;
        let len = file.metadata()?.len() as usize;
        if !len.is_multiple_of(ENTRY_SIZE) {
            return Err(BookError::BadLength { bytes: len });
        }
        Ok(Self {
            file,
            entries: (len / ENTRY_SIZE) as u64,
        })
    }

    pub fn len(&self) -> u64 {
        self.entries
    }

    pub fn is_empty(&self) -> bool {
        self.entries == 0
    }

    fn entry_at(&mut self, index: u64) -> io::Result<Entry> {
        self.file.seek(SeekFrom::Start(index * ENTRY_SIZE as u64))?;
        let mut buf = [0u8; ENTRY_SIZE];
        self.file.read_exact(&mut buf)?;
        Ok(Entry::from_bytes(&buf))
    }

    /// All entries for `key`, in file order (weight descending for sorted books).
    pub fn lookup(&mut self, key: u64) -> io::Result<Vec<Entry>> {
        let (mut lo, mut hi) = (0u64, self.entries);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if self.entry_at(mid)?.key < key {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        let mut out = Vec::new();
        let mut idx = lo;
        while idx < self.entries {
            let e = self.entry_at(idx)?;
            if e.key != key {
                break;
            }
            out.push(e);
            idx += 1;
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::polyglot::encode_move;

    fn e(key: u64, mv: u16, weight: u16) -> Entry {
        Entry::new(key, mv, weight)
    }

    fn valid_book() -> Vec<Entry> {
        vec![
            e(10, encode_move(12, 28, 0), 40000),
            e(10, encode_move(11, 27, 0), 25000),
            e(20, encode_move(12, 36, 0), 65000),
        ]
    }

    #[test]
    fn valid_book_roundtrips_through_bytes() {
        let book = valid_book();
        assert!(validate_entries(&book).is_ok());
        let written = write_book(Vec::new(), &book).unwrap();
        assert_eq!(written.len(), book.len() * ENTRY_SIZE);
        assert_eq!(read_book_bytes(&written).unwrap(), book);
    }

    #[test]
    fn validation_rejects_broken_invariants() {
        assert!(matches!(
            validate_entries(&[e(1, 5, 0)]),
            Err(BookError::WeightZero { index: 0 })
        ));
        let mut x = e(1, 5, 10);
        x.learn = 7;
        assert!(matches!(
            validate_entries(&[x]),
            Err(BookError::LearnNonZero { .. })
        ));
        assert!(matches!(
            validate_entries(&[e(2, 5, 10), e(1, 6, 10)]),
            Err(BookError::KeyOrder { index: 1, .. })
        ));
        assert!(matches!(
            validate_entries(&[e(1, 5, 10), e(1, 6, 11)]),
            Err(BookError::WeightOrder { index: 1, .. })
        ));
        assert!(matches!(
            validate_entries(&[e(1, 5, 10), e(1, 5, 9)]),
            Err(BookError::DuplicateMove { index: 1, .. })
        ));
        assert!(matches!(
            validate_entries(&[e(1, 5, 40000), e(1, 6, 30000)]),
            Err(BookError::PositionSumOverflow { sum: 70000, .. })
        ));
        assert!(matches!(
            read_book_bytes(&[0u8; 17]),
            Err(BookError::BadLength { bytes: 17 })
        ));
    }

    #[test]
    fn duplicate_key_after_another_key_is_flagged_as_key_order() {
        let book = vec![e(1, 5, 10), e(2, 6, 10), e(1, 7, 10)];
        assert!(matches!(
            validate_entries(&book),
            Err(BookError::KeyOrder { index: 2, .. })
        ));
    }

    #[test]
    fn binary_search_lookup_finds_the_contiguous_group() {
        let book = valid_book();
        let path = std::env::temp_dir().join(format!("polywdl_test_{}.bin", std::process::id()));
        write_book_file(&path, &book).unwrap();
        let mut reader = BinaryBook::open(&path).unwrap();
        assert_eq!(reader.len(), 3);
        assert_eq!(reader.lookup(10).unwrap(), vec![book[0], book[1]]);
        assert_eq!(reader.lookup(20).unwrap(), vec![book[2]]);
        assert!(reader.lookup(15).unwrap().is_empty());
        assert!(reader.lookup(0).unwrap().is_empty());
        assert!(reader.lookup(99).unwrap().is_empty());
        drop(reader);
        std::fs::remove_file(&path).unwrap();
    }
}

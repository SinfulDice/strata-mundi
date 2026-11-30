use std::fs::File;
use std::io::{self, BufReader, Cursor, Read, Seek, SeekFrom};
use std::path::Path;

/// A streamed asset (music, recordings): a disk file, or bytes built into the executable.
#[derive(Debug)]
pub enum AssetReader {
    File(BufReader<File>),
    Memory(Cursor<&'static [u8]>),
}

impl AssetReader {
    pub fn file(path: &Path) -> io::Result<Self> {
        File::open(path).map(|file| Self::File(BufReader::new(file)))
    }

    pub fn memory(bytes: &'static [u8]) -> Self {
        Self::Memory(Cursor::new(bytes))
    }
}

impl Read for AssetReader {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        match self {
            Self::File(file) => file.read(buffer),
            Self::Memory(bytes) => bytes.read(buffer),
        }
    }
}

impl Seek for AssetReader {
    fn seek(&mut self, position: SeekFrom) -> io::Result<u64> {
        match self {
            Self::File(file) => file.seek(position),
            Self::Memory(bytes) => bytes.seek(position),
        }
    }
}

#![allow(unused_variables, dead_code)]
use std::fmt;
use std::io::{Cursor, Read};

use crc::Crc;

use crate::chunk_type::ChunkType;
use crate::{Error, Result};

#[derive(Debug)]
pub enum ChunkError {
    InvalidCrc,
    InvalidType,
}

impl fmt::Display for ChunkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let str = match self {
            ChunkError::InvalidCrc => "invalid CRC",
            ChunkError::InvalidType => "invalid chunk type",
        };
        write!(f, "{}", str)
    }
}

impl std::error::Error for ChunkError {}

#[derive(Debug, Clone)]
pub struct Chunk {
    /// Number of bytes in the chunk's `data` field.
    /// Zero is a valid length.
    length: u32,
    /// A 4-byte chunk type code.
    chunk_type: ChunkType,
    /// Data bytes.
    // TODO: maybe change to non owned bytes instead
    data: Vec<u8>,
    /// A 4-byte CRC (Cyclic Redundancy Check) calculated on the preceding bytes
    /// in the chunk, including the chunk type code and chunk data fields, but
    /// not including the length field.
    crc: u32,
}

fn read_u32_be(cursor: &mut Cursor<&[u8]>) -> Result<u32> {
    let mut buf = [0u8; 4];
    cursor.read_exact(&mut buf)?;
    Ok(u32::from_be_bytes(buf))
}

fn read_array<const N: usize>(cursor: &mut Cursor<&[u8]>) -> Result<[u8; N]> {
    let mut buf = [0u8; N];
    cursor.read_exact(&mut buf)?;
    Ok(buf)
}

impl TryFrom<&[u8]> for Chunk {
    type Error = Error;

    fn try_from(value: &[u8]) -> Result<Self> {
        Self::parse(value).map(|(chunk, _)| chunk)
    }
}

impl fmt::Display for Chunk {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let data_str = str::from_utf8(&self.data)
            .map(|s| match s.len() {
                0 => format!("<empty>"),
                0..20 => format!("\"{s}\""),
                20.. => format!("\"{}...\"", &s[..20]),
            })
            .unwrap_or_else(|_| format!("<{} Bytes>", self.data.len()));

        write!(
            f,
            "Chunk [{}] ({} Bytes) | Data: {} | CRC: {:#010x}",
            self.chunk_type,
            self.size(),
            data_str,
            self.crc()
        )
    }
}

impl Chunk {
    /// Constructs a valid chunk from its parts and
    /// computes the CRC.
    pub fn new(chunk_type: ChunkType, data: Vec<u8>) -> Chunk {
        if !chunk_type.is_valid() {
            panic!("Chunk type is not valid.");
        }

        let length: u32 = data
            .len()
            .try_into()
            .expect("Data length exceeded. Max: 2**31 B");

        let crc = Crc::<u32>::new(&crc::CRC_32_ISO_HDLC);
        let mut digest = crc.digest();

        digest.update(&chunk_type.bytes());
        digest.update(&data);
        let crc: u32 = digest.finalize();

        Self {
            length,
            chunk_type,
            data,
            crc,
        }
    }

    /// Parses a chunk from the given bytes and
    /// returns the next seek position into that byte slice.
    ///
    /// This extra information can be used to parse the next chunks.
    pub fn parse(input: &[u8]) -> Result<(Self, &[u8])> {
        let mut cursor = Cursor::new(input);

        let data_len = read_u32_be(&mut cursor)?;
        let chunk_type = ChunkType::try_from(read_array::<4>(&mut cursor)?)?;

        if !chunk_type.is_valid() {
            return Err(Box::new(ChunkError::InvalidType));
        }

        let mut data: Vec<u8> = vec![0; data_len as usize];
        cursor.read_exact(&mut data)?;

        let crc = read_u32_be(&mut cursor)?;
        let chunk = Self::new(chunk_type, data);

        if chunk.crc() == crc {
            Ok((chunk, &input[cursor.position() as usize..]))
        } else {
            Err(Box::new(ChunkError::InvalidCrc))
        }
    }

    /// Returns the amount of bytes the
    /// chunk occupies on memory.
    ///
    /// To get the data size see [`Self::length`]
    pub fn size(&self) -> usize {
        4 + // length
        4 + // chunk-type
        self.length as usize + // data length
        4 // crc
    }

    /// Returns the length in bytes of the
    /// chunk **data** section.
    ///
    /// To get the full chunk size see [`Self::size`]
    pub fn length(&self) -> u32 {
        self.length
    }

    pub fn chunk_type(&self) -> &ChunkType {
        &self.chunk_type
    }

    pub fn data(&self) -> &[u8] {
        &self.data
    }

    pub fn crc(&self) -> u32 {
        self.crc
    }

    /// Allocates an owning string from the chunk bytes
    pub fn data_as_string(&self) -> Result<String> {
        match String::from_utf8(self.data.clone()) {
            Ok(s) => Ok(s),
            Err(e) => Err(Box::new(e)),
        }
    }

    /// Allocates a copy of the full chunk memory layout
    pub fn as_bytes(&self) -> Vec<u8> {
        let mut b: Vec<u8> = Vec::new();

        b.extend_from_slice(&self.length.to_be_bytes());
        b.extend_from_slice(&self.chunk_type.bytes());
        b.append(&mut self.data.clone());
        b.extend_from_slice(&self.crc.to_be_bytes());

        b
    }
}

pub struct ChunkIter<'a> {
    input: &'a [u8],
}

impl<'a> ChunkIter<'a> {
    pub fn new(input: &'a [u8]) -> Self {
        Self { input }
    }
}

impl<'a> Iterator for ChunkIter<'a> {
    type Item = Result<Chunk>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.input.is_empty() {
            return None;
        }

        match Chunk::parse(self.input) {
            Ok((chunk, bytes)) => {
                self.input = bytes;
                Some(Ok(chunk))
            }
            Err(e) => {
                self.input = &[];
                Some(Err(e))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chunk_type::ChunkType;
    use std::str::FromStr;

    fn testing_chunk() -> Chunk {
        let data_length: u32 = 42;
        let chunk_type = "RuSt".as_bytes();
        let message_bytes = "This is where your secret message will be!".as_bytes();
        let crc: u32 = 2882656334;

        let chunk_data: Vec<u8> = data_length
            .to_be_bytes()
            .iter()
            .chain(chunk_type.iter())
            .chain(message_bytes.iter())
            .chain(crc.to_be_bytes().iter())
            .copied()
            .collect();

        Chunk::try_from(chunk_data.as_ref()).unwrap()
    }

    #[test]
    fn test_new_chunk() {
        let chunk_type = ChunkType::from_str("RuSt").unwrap();
        let data = "This is where your secret message will be!"
            .as_bytes()
            .to_vec();
        let chunk = Chunk::new(chunk_type, data);
        assert_eq!(chunk.length(), 42);
        assert_eq!(chunk.crc(), 2882656334);
    }

    #[test]
    fn test_chunk_length() {
        let chunk = testing_chunk();
        assert_eq!(chunk.length(), 42);
    }

    #[test]
    fn test_chunk_type() {
        let chunk = testing_chunk();
        assert_eq!(chunk.chunk_type().to_string(), String::from("RuSt"));
    }

    #[test]
    fn test_chunk_string() {
        let chunk = testing_chunk();
        let chunk_string = chunk.data_as_string().unwrap();
        let expected_chunk_string = String::from("This is where your secret message will be!");
        assert_eq!(chunk_string, expected_chunk_string);
    }

    #[test]
    fn test_chunk_crc() {
        let chunk = testing_chunk();
        assert_eq!(chunk.crc(), 2882656334);
    }

    #[test]
    fn test_valid_chunk_from_bytes() {
        let data_length: u32 = 42;
        let chunk_type = "RuSt".as_bytes();
        let message_bytes = "This is where your secret message will be!".as_bytes();
        let crc: u32 = 2882656334;

        let chunk_data: Vec<u8> = data_length
            .to_be_bytes()
            .iter()
            .chain(chunk_type.iter())
            .chain(message_bytes.iter())
            .chain(crc.to_be_bytes().iter())
            .copied()
            .collect();

        let chunk = Chunk::try_from(chunk_data.as_ref()).unwrap();

        let chunk_string = chunk.data_as_string().unwrap();
        let expected_chunk_string = String::from("This is where your secret message will be!");

        assert_eq!(chunk.length(), 42);
        assert_eq!(chunk.chunk_type().to_string(), String::from("RuSt"));
        assert_eq!(chunk_string, expected_chunk_string);
        assert_eq!(chunk.crc(), 2882656334);
    }

    #[test]
    fn test_invalid_chunk_from_bytes() {
        let data_length: u32 = 42;
        let chunk_type = "RuSt".as_bytes();
        let message_bytes = "This is where your secret message will be!".as_bytes();
        let crc: u32 = 2882656333;

        let chunk_data: Vec<u8> = data_length
            .to_be_bytes()
            .iter()
            .chain(chunk_type.iter())
            .chain(message_bytes.iter())
            .chain(crc.to_be_bytes().iter())
            .copied()
            .collect();

        let chunk = Chunk::try_from(chunk_data.as_ref());

        assert!(chunk.is_err());
    }

    #[test]
    pub fn test_chunk_trait_impls() {
        let data_length: u32 = 42;
        let chunk_type = "RuSt".as_bytes();
        let message_bytes = "This is where your secret message will be!".as_bytes();
        let crc: u32 = 2882656334;

        let chunk_data: Vec<u8> = data_length
            .to_be_bytes()
            .iter()
            .chain(chunk_type.iter())
            .chain(message_bytes.iter())
            .chain(crc.to_be_bytes().iter())
            .copied()
            .collect();

        let chunk: Chunk = TryFrom::try_from(chunk_data.as_ref()).unwrap();

        let _chunk_string = format!("{}", chunk);
    }
}

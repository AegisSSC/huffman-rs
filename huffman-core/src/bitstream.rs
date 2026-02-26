//! # Bitstream I/O
//!
//! **Article Section:** *How It Actually Works (internal plumbing)*
//!
//! Huffman codes are variable-length bit sequences. We can't write individual
//! bits to a byte-oriented I/O system, so we need a buffering layer that
//! accumulates bits and flushes whole bytes.
//!
//! This is where Rust's type system earns its keep — the `BitWriter` ensures
//! you flush the final partial byte, and the `BitReader` tracks exactly how
//! many bits remain.

use std::io::{self, Read, Write};

// ---------------------------------------------------------------------------
// BitWriter
// ---------------------------------------------------------------------------

/// Accumulates bits and writes them as whole bytes to an inner `Write`.
///
/// Bits are written MSB-first (big-endian bit order), which is the convention
/// for most Huffman implementations and matches how we naturally read binary.
pub struct BitWriter<W: Write> {
    inner: W,
    buffer: u8,
    bits_in_buffer: u8,
    total_bits_written: u64,
}

impl<W: Write> BitWriter<W> {
    pub fn new(inner: W) -> Self {
        Self {
            inner,
            buffer: 0,
            bits_in_buffer: 0,
            total_bits_written: 0,
        }
    }

    /// Write a single bit (0 or 1).
    pub fn write_bit(&mut self, bit: bool) -> io::Result<()> {
        self.buffer = (self.buffer << 1) | (bit as u8);
        self.bits_in_buffer += 1;
        self.total_bits_written += 1;

        if self.bits_in_buffer == 8 {
            self.inner.write_all(&[self.buffer])?;
            self.buffer = 0;
            self.bits_in_buffer = 0;
        }
        Ok(())
    }

    /// Write `len` bits from `bits` (MSB-first).
    ///
    /// The `len` lowest bits of `bits` are written, starting from the
    /// most significant of those `len` bits.
    pub fn write_bits(&mut self, bits: u64, len: u8) -> io::Result<()> {
        for i in (0..len).rev() {
            let bit = (bits >> i) & 1 == 1;
            self.write_bit(bit)?;
        }
        Ok(())
    }

    /// Flush the remaining partial byte, padding with zeros on the right.
    ///
    /// Returns the number of padding bits added (0..7).
    /// You'll need to store this value in the file header so the decoder
    /// knows when to stop.
    pub fn flush_with_padding(&mut self) -> io::Result<u8> {
        let padding = if self.bits_in_buffer > 0 {
            let pad = 8 - self.bits_in_buffer;
            self.buffer <<= pad;
            self.inner.write_all(&[self.buffer])?;
            self.buffer = 0;
            self.bits_in_buffer = 0;
            pad
        } else {
            0
        };
        self.inner.flush()?;
        Ok(padding)
    }

    /// Total bits written (not including padding).
    pub fn bits_written(&self) -> u64 {
        self.total_bits_written
    }

    /// Consume the writer and return the inner `Write`.
    pub fn into_inner(self) -> W {
        self.inner
    }
}

// ---------------------------------------------------------------------------
// BitReader
// ---------------------------------------------------------------------------

/// Reads individual bits from a byte-oriented `Read` source.
pub struct BitReader<R: Read> {
    inner: R,
    buffer: u8,
    bits_remaining: u8, // bits left in current buffer byte
    total_bits_read: u64,
}

impl<R: Read> BitReader<R> {
    pub fn new(inner: R) -> Self {
        Self {
            inner,
            buffer: 0,
            bits_remaining: 0,
            total_bits_read: 0,
        }
    }

    /// Read a single bit. Returns `None` at EOF.
    pub fn read_bit(&mut self) -> io::Result<Option<bool>> {
        if self.bits_remaining == 0 {
            let mut byte = [0u8];
            match self.inner.read(&mut byte)? {
                0 => return Ok(None), // EOF
                _ => {
                    self.buffer = byte[0];
                    self.bits_remaining = 8;
                }
            }
        }

        self.bits_remaining -= 1;
        let bit = (self.buffer >> self.bits_remaining) & 1 == 1;
        self.total_bits_read += 1;
        Ok(Some(bit))
    }

    /// Read `len` bits and return them as a u64.
    /// Returns `None` if EOF is reached before all bits are read.
    pub fn read_bits(&mut self, len: u8) -> io::Result<Option<u64>> {
        let mut result: u64 = 0;
        for _ in 0..len {
            match self.read_bit()? {
                Some(bit) => {
                    result = (result << 1) | (bit as u64);
                }
                None => return Ok(None),
            }
        }
        Ok(Some(result))
    }

    /// Total bits read so far.
    pub fn bits_read(&self) -> u64 {
        self.total_bits_read
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn roundtrip_bits() {
        let mut buf = Vec::new();
        {
            let mut writer = BitWriter::new(&mut buf);
            // Write: 1 0 1 1 0 0 1 0 | 1 1 (+ 6 bits padding)
            for bit in [true, false, true, true, false, false, true, false, true, true] {
                writer.write_bit(bit).unwrap();
            }
            let padding = writer.flush_with_padding().unwrap();
            assert_eq!(padding, 6);
        }

        assert_eq!(buf.len(), 2); // 10 bits → 2 bytes

        let mut reader = BitReader::new(Cursor::new(&buf));
        let expected = [true, false, true, true, false, false, true, false, true, true];
        for &exp in &expected {
            assert_eq!(reader.read_bit().unwrap(), Some(exp));
        }
    }

    #[test]
    fn write_bits_multi() {
        let mut buf = Vec::new();
        {
            let mut writer = BitWriter::new(&mut buf);
            // Write 5 bits: 10110 = 22
            writer.write_bits(0b10110, 5).unwrap();
            // Write 3 bits: 011 = 3
            writer.write_bits(0b011, 3).unwrap();
            writer.flush_with_padding().unwrap();
        }
        // Should be: 10110011 = 0xB3 = 179
        assert_eq!(buf, vec![0b10110011]);
    }
}

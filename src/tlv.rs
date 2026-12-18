use crate::{copy_malloc_array, Error, Result};
use ::freefare_sys;

/// Namespace for TLV encoding and decoding helpers.
pub struct TLV;

impl TLV {
    /// Encodes a TLV object
    pub fn encode(tlv_type: u8, input_stream: &[u8], output_size: &mut usize) -> Result<Vec<u8>> {
        let input_ptr = input_stream.as_ptr();
        if input_stream.len() >= usize::from(u16::MAX) {
            return Err(Error::new("TLV payload exceeds 65,534 bytes."));
        }
        let input_size = input_stream.len() as u16;

        let output_ptr = unsafe {
            freefare_sys::tlv_encode(tlv_type, input_ptr, input_size, output_size as *mut usize)
        };

        if output_ptr.is_null() {
            return Err(Error::new("Failed to encode TLV."));
        }

        copy_malloc_array(output_ptr, *output_size)
    }

    /// Decodes a TLV object
    pub fn decode(input_stream: &[u8], tlv_type: &mut u8, size: &mut u16) -> Result<Vec<u8>> {
        let mut length_size = 0;
        let mut value_size = 0;
        let end = Self::record_length(input_stream, &mut length_size, &mut value_size)?;
        *tlv_type = input_stream[0];
        *size = value_size as u16;
        Ok(input_stream[1 + length_size..end].to_vec())
    }

    /// Calculates the length of the first complete TLV record.
    pub fn record_length(
        input_stream: &[u8],
        field_length_size: &mut usize,
        field_value_size: &mut usize,
    ) -> Result<usize> {
        let (width, size) = match input_stream {
            [0x00 | 0xfe, ..] => (0, 0),
            [_, 0xff, hi, lo, ..] => (3, usize::from(u16::from_be_bytes([*hi, *lo]))),
            [_, 0xff, ..] => return Err(Error::new("Truncated extended TLV length.")),
            [_, len, ..] => (1, usize::from(*len)),
            _ => return Err(Error::new("Incomplete TLV header.")),
        };
        let end = 1 + width + size;
        if end > input_stream.len() {
            return Err(Error::new("Truncated TLV payload."));
        }
        *field_length_size = width;
        *field_value_size = size;
        Ok(end)
    }

    // Skip complete records so a payload byte of 0xfe is never a terminator.
    fn stream_end(stream: &[u8]) -> Result<usize> {
        let mut end = 0;
        while end < stream.len() && stream[end] != 0xfe {
            end += Self::record_length(&stream[end..], &mut 0, &mut 0)?;
        }
        Ok(end)
    }

    /// Joins streams through the second terminator, ignoring trailing padding.
    pub fn append(a: &[u8], b: &[u8]) -> Result<Vec<u8>> {
        let a = &a[..Self::stream_end(a)?];
        let end = Self::stream_end(b)?;
        let b = &b[..(end + 1).min(b.len())];
        let mut output = Vec::with_capacity(a.len() + b.len());
        output.extend_from_slice(a);
        output.extend_from_slice(b);
        Ok(output)
    }
}

#[cfg(test)]
mod tests {
    use super::TLV;

    #[test]
    fn tlv_round_trip() {
        let input = [0xAA, 0xBB, 0xCC];
        let mut encoded_size = 0;
        let encoded = TLV::encode(0x03, &input, &mut encoded_size).expect("encode");

        let mut decoded_type = 0;
        let mut decoded_size = 0;
        let decoded = TLV::decode(&encoded, &mut decoded_type, &mut decoded_size).expect("decode");

        assert_eq!(decoded_type, 0x03);
        assert_eq!(decoded_size as usize, input.len());
        assert_eq!(decoded, input);
    }

    #[test]
    fn tlv_append_preserves_both_records() {
        let mut first_len = 0;
        let first = TLV::encode(0x01, &[0x10, 0x11], &mut first_len).expect("first encode");

        let mut second_len = 0;
        let second = TLV::encode(0x02, &[0x20], &mut second_len).expect("second encode");

        let appended = TLV::append(&first, &second).expect("append");
        assert_eq!(appended.len(), first_len - 1 + second_len);
        assert_eq!(&appended[..first_len - 1], &first[..first_len - 1]);
        assert_eq!(&appended[first_len - 1..], &second);
    }
}

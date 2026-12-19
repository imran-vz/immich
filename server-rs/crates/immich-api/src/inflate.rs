use std::io::{ErrorKind, Read};

use brotli_decompressor::{BrotliDecompressStream, BrotliResult, BrotliState, StandardAlloc};
use flate2::{Crc, Decompress, FlushDecompress, Status};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InflateError {
    TooLarge,
    Unsupported,
    Corrupt(&'static str),
}

const UNEXPECTED_END: InflateError = InflateError::Corrupt("unexpected end of file");
const HEADER_CHECK: InflateError = InflateError::Corrupt("incorrect header check");
const CHUNK: usize = 64 * 1024;

fn check_limit(out: &[u8], limit: usize) -> Result<(), InflateError> {
    if out.len() > limit {
        Err(InflateError::TooLarge)
    } else {
        Ok(())
    }
}

fn inflate_raw(input: &[u8], out: &mut Vec<u8>, limit: usize) -> Result<usize, InflateError> {
    let mut stream = Decompress::new(false);
    loop {
        let consumed = usize::try_from(stream.total_in()).unwrap_or(usize::MAX);
        let remaining = input.get(consumed..).unwrap_or_default();
        out.reserve(CHUNK);
        let produced_before = out.len();
        let status = stream
            .decompress_vec(remaining, out, FlushDecompress::None)
            .map_err(|_| InflateError::Corrupt("invalid block type"))?;
        check_limit(out, limit)?;
        let consumed_after = usize::try_from(stream.total_in()).unwrap_or(usize::MAX);
        match status {
            Status::StreamEnd => return Ok(consumed_after),
            Status::Ok | Status::BufError => {
                let progressed = consumed_after != consumed || out.len() != produced_before;
                if !progressed && consumed_after >= input.len() {
                    return Err(UNEXPECTED_END);
                }
            }
        }
    }
}

fn adler32(data: &[u8]) -> u32 {
    const MOD: u32 = 65_521;
    let (mut a, mut b) = (1u32, 0u32);
    for chunk in data.chunks(5_552) {
        for byte in chunk {
            a += u32::from(*byte);
            b += a;
        }
        a %= MOD;
        b %= MOD;
    }
    (b << 16) | a
}

fn read_u32_be(input: &[u8], at: usize) -> Option<u32> {
    let bytes: [u8; 4] = input.get(at..at + 4)?.try_into().ok()?;
    Some(u32::from_be_bytes(bytes))
}

fn read_u32_le(input: &[u8], at: usize) -> Option<u32> {
    let bytes: [u8; 4] = input.get(at..at + 4)?.try_into().ok()?;
    Some(u32::from_le_bytes(bytes))
}

fn inflate_zlib(input: &[u8], limit: usize) -> Result<Vec<u8>, InflateError> {
    let (Some(&cmf), Some(&flg)) = (input.first(), input.get(1)) else {
        return Err(UNEXPECTED_END);
    };
    if (u16::from(cmf) << 8 | u16::from(flg)) % 31 != 0 {
        return Err(HEADER_CHECK);
    }
    if cmf & 0x0f != 8 {
        return Err(InflateError::Corrupt("unknown compression method"));
    }
    if cmf >> 4 > 7 {
        return Err(InflateError::Corrupt("invalid window size"));
    }
    if flg & 0x20 != 0 {
        return Err(InflateError::Corrupt("Missing dictionary"));
    }
    let mut out = Vec::new();
    let body = input.get(2..).unwrap_or_default();
    let consumed = inflate_raw(body, &mut out, limit)?;
    let expected = read_u32_be(body, consumed).ok_or(UNEXPECTED_END)?;
    if expected != adler32(&out) {
        return Err(InflateError::Corrupt("incorrect data check"));
    }
    Ok(out)
}

fn gzip_header_len(input: &[u8]) -> Result<usize, InflateError> {
    if input.len() < 10 {
        return match input {
            [0x1f, 0x8b, ..] | [0x1f] | [] => Err(UNEXPECTED_END),
            _ => Err(HEADER_CHECK),
        };
    }
    if input[0] != 0x1f || input[1] != 0x8b {
        return Err(HEADER_CHECK);
    }
    if input[2] != 8 {
        return Err(InflateError::Corrupt("unknown compression method"));
    }
    let flags = input[3];
    if flags & 0xe0 != 0 {
        return Err(InflateError::Corrupt("unknown header flags set"));
    }
    let mut at = 10;
    if flags & 0x04 != 0 {
        let extra = input.get(at..at + 2).ok_or(UNEXPECTED_END)?;
        at += 2 + usize::from(u16::from_le_bytes([extra[0], extra[1]]));
    }
    for flag in [0x08, 0x10] {
        if flags & flag != 0 {
            let rest = input.get(at..).ok_or(UNEXPECTED_END)?;
            let end = rest
                .iter()
                .position(|byte| *byte == 0)
                .ok_or(UNEXPECTED_END)?;
            at += end + 1;
        }
    }
    if flags & 0x02 != 0 {
        at += 2;
    }
    if at > input.len() {
        return Err(UNEXPECTED_END);
    }
    Ok(at)
}

fn inflate_gzip(input: &[u8], limit: usize) -> Result<Vec<u8>, InflateError> {
    let mut out = Vec::new();
    let mut offset = 0;
    loop {
        let member = input.get(offset..).unwrap_or_default();
        let header = gzip_header_len(member)?;
        let start = out.len();
        let consumed = inflate_raw(&member[header..], &mut out, limit)?;
        let trailer = header + consumed;
        let crc = read_u32_le(member, trailer).ok_or(UNEXPECTED_END)?;
        let size = read_u32_le(member, trailer + 4).ok_or(UNEXPECTED_END)?;
        let mut check = Crc::new();
        check.update(&out[start..]);
        if check.sum() != crc {
            return Err(InflateError::Corrupt("incorrect data check"));
        }
        if u64::from(size) != (out.len() - start) as u64 & 0xffff_ffff {
            return Err(InflateError::Corrupt("incorrect length check"));
        }
        offset += trailer + 8;
        if !input
            .get(offset..)
            .unwrap_or_default()
            .starts_with(&[0x1f, 0x8b])
        {
            return Ok(out);
        }
    }
}

fn inflate_brotli(input: &[u8], limit: usize) -> Result<Vec<u8>, InflateError> {
    let mut state = BrotliState::new(
        StandardAlloc::default(),
        StandardAlloc::default(),
        StandardAlloc::default(),
    );
    let mut out = Vec::new();
    let mut buffer = vec![0u8; CHUNK];
    let mut available_in = input.len();
    let mut input_offset = 0;
    let mut total_out = 0;
    loop {
        let mut available_out = buffer.len();
        let mut output_offset = 0;
        let result = BrotliDecompressStream(
            &mut available_in,
            &mut input_offset,
            input,
            &mut available_out,
            &mut output_offset,
            &mut buffer,
            &mut total_out,
            &mut state,
        );
        out.extend_from_slice(&buffer[..output_offset]);
        check_limit(&out, limit)?;
        match result {
            BrotliResult::ResultSuccess => return Ok(out),
            BrotliResult::NeedsMoreOutput => {}
            BrotliResult::NeedsMoreInput => return Err(UNEXPECTED_END),
            BrotliResult::ResultFailure => {
                return Err(InflateError::Corrupt("Decompression failed"));
            }
        }
    }
}

fn inflate_zstd(input: &[u8], limit: usize) -> Result<Vec<u8>, InflateError> {
    if input.len() < 4 {
        return Err(UNEXPECTED_END);
    }
    let mut source = input;
    let decoder =
        ruzstd::decoding::StreamingDecoder::new(&mut source).map_err(|error| match error {
            ruzstd::decoding::errors::FrameDecoderError::ReadFrameHeaderError(
                ruzstd::decoding::errors::ReadFrameHeaderError::BadMagicNumber(_),
            ) => InflateError::Corrupt("Unknown frame descriptor"),
            _ => UNEXPECTED_END,
        })?;
    let mut out = Vec::new();
    let limit_u64 = u64::try_from(limit).unwrap_or(u64::MAX);
    decoder
        .take(limit_u64.saturating_add(1))
        .read_to_end(&mut out)
        .map_err(|error| match error.kind() {
            ErrorKind::UnexpectedEof => UNEXPECTED_END,
            _ => InflateError::Corrupt("Data corruption detected"),
        })?;
    check_limit(&out, limit)?;
    Ok(out)
}

pub fn inflate(encoding: &str, input: &[u8], limit: usize) -> Result<Vec<u8>, InflateError> {
    match encoding {
        "deflate" => inflate_zlib(input, limit),
        "gzip" => inflate_gzip(input, limit),
        "br" => inflate_brotli(input, limit),
        "zstd" => inflate_zstd(input, limit),
        _ => Err(InflateError::Unsupported),
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use flate2::Compression;
    use flate2::write::{DeflateEncoder, GzEncoder, ZlibEncoder};

    use super::{InflateError, inflate};

    fn gzip(data: &[u8]) -> Vec<u8> {
        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(data).expect("write");
        encoder.finish().expect("finish")
    }

    #[test]
    fn decodes_supported_encodings() {
        let body = br#"{"name":"tag"}"#;
        assert_eq!(inflate("gzip", &gzip(body), 1024).expect("gzip"), body);
        let mut zlib = ZlibEncoder::new(Vec::new(), Compression::default());
        zlib.write_all(body).expect("write");
        let zlib = zlib.finish().expect("finish");
        assert_eq!(inflate("deflate", &zlib, 1024).expect("deflate"), body);
        let brotli = [
            0x0b, 0x08, 0x80, 0x7b, 0x22, 0x6e, 0x61, 0x6d, 0x65, 0x22, 0x3a, 0x22, 0x62, 0x72,
            0x2d, 0x74, 0x61, 0x67, 0x22, 0x7d, 0x03,
        ];
        assert_eq!(
            inflate("br", &brotli, 1024).expect("br"),
            br#"{"name":"br-tag"}"#
        );
        let zstd = [
            0x28, 0xb5, 0x2f, 0xfd, 0x20, 0x11, 0x89, 0x00, 0x00, 0x7b, 0x22, 0x6e, 0x61, 0x6d,
            0x65, 0x22, 0x3a, 0x22, 0x7a, 0x73, 0x2d, 0x74, 0x61, 0x67, 0x22, 0x7d,
        ];
        assert_eq!(
            inflate("zstd", &zstd, 1024).expect("zstd"),
            br#"{"name":"zs-tag"}"#
        );
        let mut members = gzip(b"ab");
        members.extend(gzip(b"cd"));
        assert_eq!(inflate("gzip", &members, 1024).expect("members"), b"abcd");
    }

    #[test]
    fn reports_node_zlib_messages() {
        let corrupt = |message| Err(InflateError::Corrupt(message));
        let mut raw = DeflateEncoder::new(Vec::new(), Compression::default());
        raw.write_all(b"{}").expect("write");
        let raw = raw.finish().expect("finish");
        assert_eq!(
            inflate("deflate", &raw, 1024),
            corrupt("incorrect header check")
        );
        assert_eq!(
            inflate("gzip", b"garbage", 1024),
            corrupt("incorrect header check")
        );
        assert_eq!(
            inflate("deflate", b"garbage", 1024),
            corrupt("incorrect header check")
        );
        assert_eq!(
            inflate("gzip", &gzip(b"{}")[..10], 1024),
            corrupt("unexpected end of file")
        );
        assert_eq!(
            inflate("br", b"garbage", 1024),
            corrupt("Decompression failed")
        );
        assert_eq!(
            inflate("zstd", b"garbage", 1024),
            corrupt("Unknown frame descriptor")
        );
        assert_eq!(inflate("x-foo", b"", 1024), Err(InflateError::Unsupported));
        assert_eq!(
            inflate("gzip", &gzip(&[b'a'; 4096]), 100),
            Err(InflateError::TooLarge)
        );
    }
}

use std::future::Future;
use std::io;
use std::path::Path;
use std::time::SystemTime;

use bytes::{Bytes, BytesMut};
use chrono::{DateTime, Datelike, Timelike, Utc};
use futures::SinkExt;
use futures::channel::mpsc;
use tokio::io::AsyncReadExt;

const SIG_LFH: u32 = 0x0403_4b50;
const SIG_DD: u32 = 0x0807_4b50;
const SIG_CFH: u32 = 0x0201_4b50;
const SIG_EOCD: u32 = 0x0605_4b50;
const SIG_ZIP64_EOCD: u32 = 0x0606_4b50;
const SIG_ZIP64_EOCD_LOC: u32 = 0x0706_4b50;
const ZIP64_MAGIC: u64 = 0xffff_ffff;
const ZIP64_MAGIC_SHORT: u64 = 0xffff;
const ZIP64_EXTRA_ID: u16 = 0x0001;
const METHOD_STORED: u16 = 0;
const MIN_VERSION_DATA_DESCRIPTOR: u16 = 20;
const MIN_VERSION_ZIP64: u16 = 45;
const VERSION_MADE_BY: u16 = 45;
const PLATFORM_UNIX: u16 = 3;
const FLAG_DATA_DESCRIPTOR: u16 = 1 << 3;
const FLAG_UTF8: u16 = 1 << 11;
const S_IFREG: u32 = 0o100_000;
const FILE_MODE: u32 = 0o644;
const DOS_ARCHIVE: u32 = 0x20;
const DOS_MIN: u32 = 2_162_688;
const DOS_MAX: u32 = 2_141_175_677;
const CHUNK_SIZE: usize = 64 * 1024;

pub trait ChunkSink {
    fn send(&mut self, chunk: Bytes) -> impl Future<Output = io::Result<()>> + Send;
}

impl ChunkSink for mpsc::Sender<io::Result<Bytes>> {
    async fn send(&mut self, chunk: Bytes) -> io::Result<()> {
        SinkExt::send(self, Ok(chunk))
            .await
            .map_err(|_| io::Error::new(io::ErrorKind::BrokenPipe, "client disconnected"))
    }
}

impl ChunkSink for Vec<u8> {
    async fn send(&mut self, chunk: Bytes) -> io::Result<()> {
        self.extend_from_slice(&chunk);
        Ok(())
    }
}

#[derive(Debug, Clone)]
struct CentralEntry {
    name: Vec<u8>,
    flags: u16,
    dos_time: u32,
    crc: u32,
    size: u64,
    offset: u64,
}

impl CentralEntry {
    fn is_zip64(&self) -> bool {
        self.size > ZIP64_MAGIC
    }
}

pub struct ZipStreamWriter<S> {
    sink: S,
    buffer: BytesMut,
    offset: u64,
    entries: Vec<CentralEntry>,
}

pub fn sanitize_entry_name(name: &str) -> String {
    let normalized = name.replace('\\', "/");
    let mut collapsed = String::with_capacity(normalized.len());
    let mut previous_slash = false;
    for c in normalized.chars() {
        if c == '/' && previous_slash {
            continue;
        }
        previous_slash = c == '/';
        collapsed.push(c);
    }
    let without_drive = match collapsed.find(':') {
        Some(index)
            if index > 0
                && collapsed[..index]
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_') =>
        {
            collapsed[index + 1..].to_owned()
        }
        _ => collapsed,
    };
    let mut rest = without_drive.as_str();
    loop {
        if let Some(stripped) = rest.strip_prefix("../") {
            rest = stripped;
        } else if let Some(stripped) = rest.strip_prefix('/') {
            rest = stripped;
        } else {
            break;
        }
    }
    rest.to_owned()
}

pub fn date_to_dos(date: DateTime<Utc>) -> u32 {
    let year = date.year();
    if year < 1980 {
        return DOS_MIN;
    }
    if year >= 2044 {
        return DOS_MAX;
    }
    ((year as u32 - 1980) << 25)
        | (date.month() << 21)
        | (date.day() << 16)
        | (date.hour() << 11)
        | (date.minute() << 5)
        | (date.second() / 2)
}

impl<S: ChunkSink + Send> ZipStreamWriter<S> {
    pub fn new(sink: S) -> Self {
        Self {
            sink,
            buffer: BytesMut::with_capacity(CHUNK_SIZE),
            offset: 0,
            entries: Vec::new(),
        }
    }

    async fn write(&mut self, data: &[u8]) -> io::Result<()> {
        self.buffer.extend_from_slice(data);
        self.offset += data.len() as u64;
        if self.buffer.len() >= CHUNK_SIZE {
            self.flush().await?;
        }
        Ok(())
    }

    async fn flush(&mut self) -> io::Result<()> {
        if self.buffer.is_empty() {
            return Ok(());
        }
        let chunk = self.buffer.split().freeze();
        self.sink.send(chunk).await
    }

    async fn write_u16(&mut self, value: u16) -> io::Result<()> {
        self.write(&value.to_le_bytes()).await
    }

    async fn write_u32(&mut self, value: u32) -> io::Result<()> {
        self.write(&value.to_le_bytes()).await
    }

    async fn write_u64(&mut self, value: u64) -> io::Result<()> {
        self.write(&value.to_le_bytes()).await
    }

    pub async fn add_file(&mut self, path: &Path, name: &str) -> io::Result<bool> {
        let metadata = match tokio::fs::symlink_metadata(path).await {
            Ok(metadata) if metadata.is_file() => metadata,
            Ok(_) => {
                tracing::warn!("Skipping non-file archive entry {}", path.display());
                return Ok(false);
            }
            Err(error) => {
                tracing::warn!("Unable to add {} to archive: {error}", path.display());
                return Ok(false);
            }
        };
        let modified = metadata.modified().unwrap_or_else(|_| SystemTime::now());
        let mut file = tokio::fs::File::open(path).await?;
        self.add_entry(name, DateTime::<Utc>::from(modified), &mut file)
            .await?;
        Ok(true)
    }

    pub async fn add_entry<R: tokio::io::AsyncRead + Unpin>(
        &mut self,
        name: &str,
        modified: DateTime<Utc>,
        reader: &mut R,
    ) -> io::Result<()> {
        let name = sanitize_entry_name(name);
        let flags = if name.is_ascii() {
            FLAG_DATA_DESCRIPTOR
        } else {
            FLAG_DATA_DESCRIPTOR | FLAG_UTF8
        };
        let name = name.into_bytes();
        let dos_time = date_to_dos(modified);
        let offset = self.offset;

        self.write_u32(SIG_LFH).await?;
        self.write_u16(MIN_VERSION_DATA_DESCRIPTOR).await?;
        self.write_u16(flags).await?;
        self.write_u16(METHOD_STORED).await?;
        self.write_u32(dos_time).await?;
        self.write_u32(0).await?;
        self.write_u32(0).await?;
        self.write_u32(0).await?;
        self.write_u16(name.len() as u16).await?;
        self.write_u16(0).await?;
        self.write(&name).await?;

        let mut hasher = crc32fast::Hasher::new();
        let mut size = 0u64;
        let mut chunk = vec![0u8; CHUNK_SIZE];
        loop {
            let read = reader.read(&mut chunk).await?;
            if read == 0 {
                break;
            }
            let data = &chunk[..read];
            hasher.update(data);
            size += read as u64;
            self.write(data).await?;
        }

        let entry = CentralEntry {
            name,
            flags,
            dos_time,
            crc: hasher.finalize(),
            size,
            offset,
        };

        self.write_u32(SIG_DD).await?;
        self.write_u32(entry.crc).await?;
        if entry.is_zip64() {
            self.write_u64(entry.size).await?;
            self.write_u64(entry.size).await?;
        } else {
            self.write_u32(entry.size as u32).await?;
            self.write_u32(entry.size as u32).await?;
        }

        self.entries.push(entry);
        Ok(())
    }

    async fn write_central_file_header(&mut self, entry: &CentralEntry) -> io::Result<()> {
        let zip64 = entry.is_zip64() || entry.offset > ZIP64_MAGIC;
        let (size, offset, version_needed) = if zip64 {
            (ZIP64_MAGIC as u32, ZIP64_MAGIC as u32, MIN_VERSION_ZIP64)
        } else {
            (
                entry.size as u32,
                entry.offset as u32,
                MIN_VERSION_DATA_DESCRIPTOR,
            )
        };
        let extra_length: u16 = if zip64 { 28 } else { 0 };

        self.write_u32(SIG_CFH).await?;
        self.write_u16((PLATFORM_UNIX << 8) | VERSION_MADE_BY)
            .await?;
        self.write_u16(version_needed).await?;
        self.write_u16(entry.flags).await?;
        self.write_u16(METHOD_STORED).await?;
        self.write_u32(entry.dos_time).await?;
        self.write_u32(entry.crc).await?;
        self.write_u32(size).await?;
        self.write_u32(size).await?;
        self.write_u16(entry.name.len() as u16).await?;
        self.write_u16(extra_length).await?;
        self.write_u16(0).await?;
        self.write_u16(0).await?;
        self.write_u16(0).await?;
        self.write_u32(((S_IFREG | FILE_MODE) << 16) | DOS_ARCHIVE)
            .await?;
        self.write_u32(offset).await?;
        self.write(&entry.name).await?;
        if zip64 {
            self.write_u16(ZIP64_EXTRA_ID).await?;
            self.write_u16(24).await?;
            self.write_u64(entry.size).await?;
            self.write_u64(entry.size).await?;
            self.write_u64(entry.offset).await?;
        }
        Ok(())
    }

    pub async fn finish(mut self) -> io::Result<S> {
        let central_offset = self.offset;
        let entries = std::mem::take(&mut self.entries);
        for entry in &entries {
            self.write_central_file_header(entry).await?;
        }
        let central_length = self.offset - central_offset;
        let count = entries.len() as u64;
        let zip64 = count > ZIP64_MAGIC_SHORT
            || central_length > ZIP64_MAGIC
            || central_offset > ZIP64_MAGIC;

        if zip64 {
            self.write_u32(SIG_ZIP64_EOCD).await?;
            self.write_u64(44).await?;
            self.write_u16(MIN_VERSION_ZIP64).await?;
            self.write_u16(MIN_VERSION_ZIP64).await?;
            self.write_u32(0).await?;
            self.write_u32(0).await?;
            self.write_u64(count).await?;
            self.write_u64(count).await?;
            self.write_u64(central_length).await?;
            self.write_u64(central_offset).await?;
            self.write_u32(SIG_ZIP64_EOCD_LOC).await?;
            self.write_u32(0).await?;
            self.write_u64(central_offset + central_length).await?;
            self.write_u32(1).await?;
        }

        let (records, size, offset) = if zip64 {
            (
                ZIP64_MAGIC_SHORT as u16,
                ZIP64_MAGIC as u32,
                ZIP64_MAGIC as u32,
            )
        } else {
            (count as u16, central_length as u32, central_offset as u32)
        };
        self.write_u32(SIG_EOCD).await?;
        self.write_u16(0).await?;
        self.write_u16(0).await?;
        self.write_u16(records).await?;
        self.write_u16(records).await?;
        self.write_u32(size).await?;
        self.write_u32(offset).await?;
        self.write_u16(0).await?;
        self.flush().await?;
        Ok(self.sink)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use std::io::Read;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn date(year: i32, month: u32, day: u32, h: u32, m: u32, s: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(year, month, day, h, m, s)
            .single()
            .unwrap_or_default()
    }

    #[test]
    fn dos_time() {
        assert_eq!(date_to_dos(date(1970, 1, 1, 0, 0, 0)), DOS_MIN);
        assert_eq!(date_to_dos(date(2050, 1, 1, 0, 0, 0)), DOS_MAX);
        assert_eq!(
            date_to_dos(date(2024, 3, 15, 13, 45, 31)),
            (44 << 25) | (3 << 21) | (15 << 16) | (13 << 11) | (45 << 5) | 15
        );
    }

    #[test]
    fn entry_names() {
        assert_eq!(sanitize_entry_name("a.jpg"), "a.jpg");
        assert_eq!(sanitize_entry_name("/../x.jpg"), "x.jpg");
        assert_eq!(sanitize_entry_name("C:\\dir\\x.jpg"), "dir/x.jpg");
    }

    #[tokio::test]
    async fn writes_readable_archive() -> TestResult {
        let mut writer = ZipStreamWriter::new(Vec::new());
        let modified = date(2024, 1, 2, 3, 4, 6);
        writer
            .add_entry("example.png", modified, &mut &b"hello world"[..])
            .await?;
        writer
            .add_entry("example+1.png", modified, &mut &b""[..])
            .await?;
        writer
            .add_entry("\u{fc}n\u{ef}code.jpg", modified, &mut &b"abc"[..])
            .await?;
        let bytes = writer.finish().await?;

        assert_eq!(&bytes[..4], &SIG_LFH.to_le_bytes());
        let eocd = &bytes[bytes.len() - 22..];
        assert_eq!(&eocd[..4], &SIG_EOCD.to_le_bytes());
        assert_eq!(u16::from_le_bytes([eocd[8], eocd[9]]), 3);

        let mut archive = ::zip::ZipArchive::new(std::io::Cursor::new(bytes))?;
        let mut entries = Vec::new();
        for index in 0..archive.len() {
            let mut file = archive.by_index(index)?;
            let mut content = Vec::new();
            file.read_to_end(&mut content)?;
            assert_eq!(file.unix_mode(), Some(0o100644));
            entries.push((file.name().to_owned(), content));
        }
        assert_eq!(
            entries,
            vec![
                ("example.png".to_owned(), b"hello world".to_vec()),
                ("example+1.png".to_owned(), Vec::new()),
                ("\u{fc}n\u{ef}code.jpg".to_owned(), b"abc".to_vec()),
            ]
        );
        Ok(())
    }

    struct FileSink(tokio::fs::File);

    impl ChunkSink for FileSink {
        async fn send(&mut self, chunk: Bytes) -> io::Result<()> {
            tokio::io::AsyncWriteExt::write_all(&mut self.0, &chunk).await
        }
    }

    #[tokio::test]
    #[ignore]
    async fn writes_zip64_archive() -> TestResult {
        let Ok(dir) = std::env::var("ZIP64_TEST_DIR") else {
            return Ok(());
        };
        let dir = std::path::PathBuf::from(dir);
        let file = tokio::fs::File::create(dir.join("out-rust.zip")).await?;
        let mut writer = ZipStreamWriter::new(FileSink(file));
        let order = std::env::var("ZIP64_TEST_ORDER")
            .unwrap_or_else(|_| "small.bin,large.bin,after.bin".to_owned());
        for name in order.split(',') {
            writer.add_file(&dir.join(name), name).await?;
        }
        let FileSink(mut file) = writer.finish().await?;
        tokio::io::AsyncWriteExt::flush(&mut file).await?;
        Ok(())
    }
}

use std::sync::Mutex;
use std::time::Instant;

const OWNER_MARKER_START: &[u8] = b"OWNER TO ";
const DATA_MARKER_START: &[u8] = b"FROM stdin";
const STDIN_START_MARKER: &[u8] = b"FROM stdin";
const STDIN_END_MARKER: &[u8] = b"\\.";
const LINE_END: u8 = b';';

#[derive(Debug)]
pub struct OwnerTransform {
    owner: Vec<u8>,
    owner_sequence_index: usize,
    replacing_owner_index: usize,
    replacing_owner: bool,
    reading_data_index: usize,
    data_part: bool,
}

impl OwnerTransform {
    pub fn new(database_username: &str) -> Self {
        Self {
            owner: format!("\"{database_username}\"").into_bytes(),
            owner_sequence_index: 0,
            replacing_owner_index: 0,
            replacing_owner: false,
            reading_data_index: 0,
            data_part: false,
        }
    }

    pub fn transform(&mut self, chunk: Vec<u8>) -> Vec<u8> {
        let mut result = chunk;
        if self.data_part {
            return result;
        }
        let mut index = 0;
        while index < result.len() {
            if self.replacing_owner {
                if result[index] == LINE_END {
                    let tail = self.owner[self.replacing_owner_index..].to_vec();
                    result.splice(index..index, tail);
                    self.replacing_owner = false;
                } else if self.replacing_owner_index < self.owner.len() {
                    result[index] = self.owner[self.replacing_owner_index];
                    self.replacing_owner_index += 1;
                } else {
                    result.remove(index);
                    continue;
                }
            }

            let byte = result[index];
            if byte == OWNER_MARKER_START[self.owner_sequence_index] {
                self.owner_sequence_index += 1;
            } else {
                self.owner_sequence_index = 0;
            }
            if self.owner_sequence_index == OWNER_MARKER_START.len() {
                self.owner_sequence_index = 0;
                self.replacing_owner = true;
                self.replacing_owner_index = 0;
            }

            if byte == DATA_MARKER_START[self.reading_data_index] {
                self.reading_data_index += 1;
            } else {
                self.reading_data_index = 0;
            }
            if self.reading_data_index == DATA_MARKER_START.len() {
                self.data_part = true;
                break;
            }
            index += 1;
        }
        result
    }
}

#[derive(Debug)]
struct ProgressState {
    is_reading_stdin: bool,
    sequence_index: usize,
    lines_sent: u64,
    lines_processed: u64,
    last_byte: Option<u8>,
    source_ended: bool,
    dirty: bool,
}

#[derive(Debug)]
pub struct SqlProgress {
    state: Mutex<ProgressState>,
    started_at: Instant,
}

impl Default for SqlProgress {
    fn default() -> Self {
        Self::new()
    }
}

impl SqlProgress {
    pub fn new() -> Self {
        Self {
            state: Mutex::new(ProgressState {
                is_reading_stdin: false,
                sequence_index: 0,
                lines_sent: 0,
                lines_processed: 0,
                last_byte: None,
                source_ended: false,
                dirty: false,
            }),
            started_at: Instant::now(),
        }
    }

    fn with_state<T>(&self, apply: impl FnOnce(&mut ProgressState) -> T) -> T {
        match self.state.lock() {
            Ok(mut guard) => apply(&mut guard),
            Err(poisoned) => apply(&mut poisoned.into_inner()),
        }
    }

    pub fn on_source(&self, chunk: &[u8]) {
        self.with_state(|state| {
            for &byte in chunk {
                if !state.is_reading_stdin && byte == b'\n' && state.last_byte != Some(b'\n') {
                    state.lines_sent += 1;
                }
                state.last_byte = Some(byte);
                let sequence = if state.is_reading_stdin {
                    STDIN_END_MARKER
                } else {
                    STDIN_START_MARKER
                };
                if sequence[state.sequence_index] == byte {
                    state.sequence_index += 1;
                    if sequence.len() == state.sequence_index {
                        state.sequence_index = 0;
                        state.is_reading_stdin = !state.is_reading_stdin;
                    }
                } else {
                    state.sequence_index = 0;
                }
            }
            state.dirty = true;
        });
    }

    pub fn on_sink(&self, chunk: &[u8]) {
        self.with_state(|state| {
            state.lines_processed += chunk.iter().filter(|&&byte| byte == b'\n').count() as u64;
            state.dirty = true;
        });
    }

    pub fn end_source(&self) {
        self.with_state(|state| state.source_ended = true);
    }

    pub fn take_progress(&self) -> Option<f64> {
        let elapsed = self.started_at.elapsed().as_millis() as f64;
        self.with_state(|state| {
            if !state.dirty {
                return None;
            }
            state.dirty = false;
            Some(if state.source_ended {
                js_min(1.0, state.lines_processed as f64 / state.lines_sent as f64)
            } else {
                js_min(0.3, 0.1 + elapsed / 1e4)
            })
        })
    }
}

fn js_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.min(b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(owner: &str, chunks: &[&str]) -> String {
        let mut transform = OwnerTransform::new(owner);
        let mut out = Vec::new();
        for chunk in chunks {
            out.extend(transform.transform(chunk.as_bytes().to_vec()));
        }
        String::from_utf8_lossy(&out).into_owned()
    }

    #[test]
    fn replaces_owners() {
        assert_eq!(
            run("immich", &["ALTER TABLE a OWNER TO postgres;\nSELECT 1;"]),
            "ALTER TABLE a OWNER TO \"immich\";\nSELECT 1;"
        );
        assert_eq!(
            run("a", &["ALTER TABLE a OWNER TO postgres;"]),
            "ALTER TABLE a OWNER TO \"a\";"
        );
        assert_eq!(
            run("postgres", &["ALTER TABLE a OWN", "ER TO pos", "tgres;\n"]),
            "ALTER TABLE a OWNER TO \"postgres\";\n"
        );
        assert_eq!(
            run(
                "x",
                &[
                    "COPY a FROM stdin;\nOWNER TO y;\n",
                    "ALTER TABLE b OWNER TO z;"
                ]
            ),
            "COPY a FROM stdin;\nOWNER TO y;\nALTER TABLE b OWNER TO z;"
        );
    }

    #[test]
    fn counts_lines_outside_copy_blocks() {
        let progress = SqlProgress::new();
        progress.on_source(b"SELECT 1;\n\nCOPY a FROM stdin;\n1\n2\n\\.\nSELECT 2;\n");
        progress.on_sink(b"SELECT 1;\nCOPY a FROM stdin;\n");
        progress.end_source();
        assert_eq!(progress.take_progress(), Some(2.0 / 3.0));
        assert_eq!(progress.take_progress(), None);
    }
}

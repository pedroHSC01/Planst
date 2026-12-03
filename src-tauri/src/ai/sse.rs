//! Generic SSE parser (`event:` and `data:` fields), used by both HTTP kinds.

/// Already interpreted event, shared by the `anthropic` and `openai` kinds.
#[derive(Debug, PartialEq)]
pub enum StreamEvent {
    Chunk(String),
    Done,
    /// The round ended because the model wants to call tools (the parser holds the calls).
    ToolUse,
    Error(String),
    Ignore,
}

/// A complete SSE message: event name (may be empty) and `data` already joined with `\n`.
#[derive(Debug, PartialEq, Clone)]
pub struct SseMessage {
    pub event: String,
    pub data: String,
}

#[derive(Default)]
pub struct SseParser {
    buf: Vec<u8>,
    event: String,
    data: Vec<String>,
}

impl SseParser {
    /// Feeds bytes; returns the complete messages. Pieces cut in the middle of a line stay in the buffer.
    pub fn feed(&mut self, bytes: &[u8]) -> Vec<SseMessage> {
        self.buf.extend_from_slice(bytes);
        let mut out = Vec::new();
        while let Some(pos) = self.buf.iter().position(|&b| b == b'\n') {
            let raw: Vec<u8> = self.buf.drain(..=pos).collect();
            let line = String::from_utf8_lossy(&raw);
            let line = line.trim_end_matches(['\n', '\r']);
            self.line(line, &mut out);
        }
        out
    }

    /// Call when the stream ends: delivers the pending message (a server that does not close with a blank line).
    pub fn finish(&mut self) -> Vec<SseMessage> {
        let mut out = Vec::new();
        if !self.buf.is_empty() {
            let raw = std::mem::take(&mut self.buf);
            let line = String::from_utf8_lossy(&raw).trim_end_matches(['\n', '\r']).to_string();
            self.line(&line, &mut out);
        }
        self.line("", &mut out);
        out
    }

    fn line(&mut self, line: &str, out: &mut Vec<SseMessage>) {
        if line.is_empty() {
            if !self.data.is_empty() {
                out.push(SseMessage { event: std::mem::take(&mut self.event), data: self.data.join("\n") });
            }
            self.event.clear();
            self.data.clear();
        } else if let Some(rest) = line.strip_prefix("event:") {
            self.event = rest.trim().to_string();
        } else if let Some(rest) = line.strip_prefix("data:") {
            self.data.push(rest.strip_prefix(' ').unwrap_or(rest).to_string());
        }
        // comments (`: ping`) and other fields are ignored
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_and_pieces_cut_mid_line() {
        let mut p = SseParser::default();
        assert!(p.feed(b"event: a\ndata: {\"x\"").is_empty());
        let m = p.feed(b":1}\n\n: comment\ndata: two\n\n");
        assert_eq!(
            m,
            vec![
                SseMessage { event: "a".into(), data: "{\"x\":1}".into() },
                SseMessage { event: "".into(), data: "two".into() },
            ]
        );
    }

    #[test]
    fn crlf_and_multiline_data() {
        let mut p = SseParser::default();
        let m = p.feed(b"data: a\r\ndata: b\r\n\r\n");
        assert_eq!(m, vec![SseMessage { event: "".into(), data: "a\nb".into() }]);
    }

    #[test]
    fn utf8_split_in_the_middle() {
        let mut p = SseParser::default();
        let bytes = "data: über\n\n".as_bytes();
        let (a, b) = bytes.split_at(7); // cuts inside the "ü" (2 bytes)
        assert!(p.feed(a).is_empty());
        assert_eq!(p.feed(b)[0].data, "über");
    }

    #[test]
    fn finish_delivers_the_pending_message() {
        let mut p = SseParser::default();
        assert!(p.feed(b"data: no-end").is_empty());
        assert_eq!(p.finish(), vec![SseMessage { event: "".into(), data: "no-end".into() }]);
        assert!(p.finish().is_empty());
    }
}

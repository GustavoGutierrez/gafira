//! The native messaging frame (spec 140, S140-01): a 32-bit length in
//! little-endian order, then that many bytes of UTF-8 JSON.

use std::io::{self, Read, Write};

/// The largest message the browser sends to a host.
pub const MAX_INCOMING: usize = 64 * 1024 * 1024;
/// The largest message a host may send to the browser.
pub const MAX_OUTGOING: usize = 1024 * 1024;

/// What one read from the browser gave.
#[derive(Debug, PartialEq, Eq)]
pub enum Incoming {
    /// A whole message.
    Message(Vec<u8>),
    /// A message over [`MAX_INCOMING`], read and dropped; its length.
    TooLarge(usize),
    /// The browser closed the pipe between messages.
    End,
}

/// Read one frame from `input`.
///
/// # Errors
/// When the pipe breaks in the middle of a frame.
pub fn read_frame(input: &mut impl Read) -> io::Result<Incoming> {
    let mut len = [0u8; 4];
    let mut got = 0;
    while got < len.len() {
        match input.read(&mut len[got..]) {
            Ok(0) if got == 0 => return Ok(Incoming::End),
            Ok(0) => return Err(io::ErrorKind::UnexpectedEof.into()),
            Ok(n) => got += n,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
    let len = usize::try_from(u32::from_le_bytes(len)).map_err(io::Error::other)?;
    if len > MAX_INCOMING {
        let skipped = io::copy(&mut input.take(len as u64), &mut io::sink())?;
        if skipped != len as u64 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        return Ok(Incoming::TooLarge(len));
    }
    let mut body = vec![0u8; len];
    input.read_exact(&mut body)?;
    Ok(Incoming::Message(body))
}

/// Write `json` as one frame to `output` and flush it.
///
/// # Errors
/// When `json` is over [`MAX_OUTGOING`] or the pipe breaks.
pub fn write_frame(output: &mut impl Write, json: &[u8]) -> io::Result<()> {
    if json.len() > MAX_OUTGOING {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "a reply over the browser's limit",
        ));
    }
    let len = u32::try_from(json.len()).map_err(io::Error::other)?;
    let mut frame = Vec::with_capacity(4 + json.len());
    frame.extend_from_slice(&len.to_le_bytes());
    frame.extend_from_slice(json);
    output.write_all(&frame)?;
    output.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(body: &[u8]) -> Vec<u8> {
        let mut out = u32::try_from(body.len())
            .expect("small")
            .to_le_bytes()
            .to_vec();
        out.extend_from_slice(body);
        out
    }

    // S140-01: a frame is a little-endian length and the JSON; messages
    // follow one another; a closed pipe between them is the end.
    #[test]
    fn s140_01_reads_frames_in_order_then_the_end() {
        let mut bytes = frame(br#"{"type":"ping"}"#);
        bytes.extend(frame(b"{}"));
        let mut input = bytes.as_slice();
        assert_eq!(
            read_frame(&mut input).expect("reads"),
            Incoming::Message(br#"{"type":"ping"}"#.to_vec())
        );
        assert_eq!(
            read_frame(&mut input).expect("reads"),
            Incoming::Message(b"{}".to_vec())
        );
        assert_eq!(read_frame(&mut input).expect("reads"), Incoming::End);
    }

    // S140-01: a pipe that breaks inside the length or the body is an
    // error, not a message.
    #[test]
    fn s140_01_a_cut_frame_is_an_error() {
        let mut short_len: &[u8] = &[5, 0];
        assert!(read_frame(&mut short_len).is_err());
        let cut = frame(b"{\"type\"");
        let mut short_body = &cut[..cut.len() - 2];
        assert!(read_frame(&mut short_body).is_err());
    }

    // S140-01: a message over the limit is read and dropped, so the next
    // one still reads.
    #[test]
    fn s140_01_an_oversized_message_is_skipped() {
        let big = MAX_INCOMING + 1;
        let mut bytes = u32::try_from(big).expect("fits").to_le_bytes().to_vec();
        bytes.resize(4 + big, b' ');
        bytes.extend(frame(b"{}"));
        let mut input = bytes.as_slice();
        assert_eq!(
            read_frame(&mut input).expect("reads"),
            Incoming::TooLarge(big)
        );
        assert_eq!(
            read_frame(&mut input).expect("reads"),
            Incoming::Message(b"{}".to_vec())
        );
    }

    // S140-01: what the host writes is framed the same way, and a reply
    // over the browser's limit is refused.
    #[test]
    fn s140_01_writes_frames_and_refuses_big_replies() {
        let mut out = Vec::new();
        write_frame(&mut out, br#"{"ok":true}"#).expect("writes");
        assert_eq!(out, frame(br#"{"ok":true}"#));
        let mut out = Vec::new();
        assert!(write_frame(&mut out, &vec![b' '; MAX_OUTGOING + 1]).is_err());
        assert!(out.is_empty(), "nothing half written");
    }
}

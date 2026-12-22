//! Client end of the conversation with the Windows drop helper (protocol
//! in `helper_proto`). The helper runs other programs' code and may hang,
//! crash or print nonsense, so every step has a deadline and every such
//! failure is an error. After an error the session is of no further use.

use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader};

use crate::file_transfer::helper_proto::{
    self, DeliverResult, HelperCommand, HelperLine, HelperTarget, MAX_LINE_BYTES,
};

pub(super) struct Session<R, W> {
    input: BufReader<R>,
    output: W,
}

/// Always `Other`: a timeout or closed pipe would otherwise be reported to
/// the user as a lost connection to the other computer.
fn broken(what: impl std::fmt::Display) -> io::Error {
    io::Error::other(format!("drop helper: {what}"))
}

impl<R: AsyncRead + Unpin, W: AsyncWrite + Unpin> Session<R, W> {
    pub(super) fn new(input: R, output: W) -> Self {
        Self {
            input: BufReader::new(input),
            output,
        }
    }

    /// Where the button was released.
    pub(super) async fn target(&mut self, limit: Duration) -> io::Result<HelperTarget> {
        match self.exchange(None, limit).await? {
            HelperLine::Target(target) => Ok(target),
            line => Err(broken(format!("expected a target, got {line:?}"))),
        }
    }

    /// Drop the files in `dir` on the target window.
    pub(super) async fn deliver(
        &mut self,
        dir: &Path,
        limit: Duration,
    ) -> io::Result<DeliverResult> {
        let command = helper_proto::encode_command(&HelperCommand::Deliver(dir.into()))?;
        match self.exchange(Some(command), limit).await? {
            HelperLine::Result(result) => Ok(result),
            line => Err(broken(format!("expected a result, got {line:?}"))),
        }
    }

    /// Show `paths` in Explorer.
    pub(super) async fn reveal(&mut self, paths: &[PathBuf], limit: Duration) -> io::Result<()> {
        let command = helper_proto::encode_command(&HelperCommand::Reveal(paths.to_vec()))
            // Thousands of names don't fit a line. One opens the folder too.
            .or_else(|_| {
                let first = paths.iter().take(1).cloned().collect();
                helper_proto::encode_command(&HelperCommand::Reveal(first))
            })?;
        match self.exchange(Some(command), limit).await? {
            HelperLine::Revealed(true) => Ok(()),
            line => Err(broken(format!("could not show the files: {line:?}"))),
        }
    }

    /// Ask the helper to exit, by command and by closing its input.
    pub(super) async fn end(mut self) {
        if let Ok(line) = helper_proto::encode_command(&HelperCommand::End) {
            let _ = self.output.write_all(line.as_bytes()).await;
            let _ = self.output.shutdown().await;
        }
    }

    async fn exchange(
        &mut self,
        command: Option<String>,
        limit: Duration,
    ) -> io::Result<HelperLine> {
        let answer = async {
            if let Some(command) = command {
                self.output.write_all(command.as_bytes()).await?;
                self.output.flush().await?;
            }
            self.read_line().await
        };
        match tokio::time::timeout(limit, answer).await {
            Ok(answer) => answer.map_err(broken),
            Err(_) => Err(broken("no answer in time")),
        }
    }

    async fn read_line(&mut self) -> io::Result<HelperLine> {
        let mut line = Vec::new();
        (&mut self.input)
            .take(MAX_LINE_BYTES as u64)
            .read_until(b'\n', &mut line)
            .await?;
        if line.last() != Some(&b'\n') {
            return Err(io::Error::other("exited or sent an endless line"));
        }
        let line = String::from_utf8(line).map_err(io::Error::other)?;
        helper_proto::parse_helper_line(&line)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file_transfer::failure::{self, FailureKind};
    use tokio::io::{DuplexStream, ReadHalf, WriteHalf};

    const LIMIT: Duration = Duration::from_secs(5);

    type Pipe = Session<ReadHalf<DuplexStream>, WriteHalf<DuplexStream>>;

    fn session() -> (Pipe, DuplexStream) {
        let (ours, helper) = tokio::io::duplex(MAX_LINE_BYTES * 2);
        let (r, w) = tokio::io::split(ours);
        (Session::new(r, w), helper)
    }

    #[tokio::test]
    async fn a_whole_conversation() {
        let (mut session, mut helper) = session();
        helper.write_all(b"target\tapp\t7\t8\t0\n").await.unwrap();
        assert_eq!(
            session.target(LIMIT).await.unwrap(),
            HelperTarget::App {
                hwnd: 7,
                pid: 8,
                elevated: false
            }
        );
        // Answers sent in one go are still taken one by one.
        helper
            .write_all(b"result\tinput_changed\nrevealed\tok\n")
            .await
            .unwrap();
        let result = session.deliver(Path::new("/s\t1"), LIMIT).await.unwrap();
        assert_eq!(result, DeliverResult::InputChanged);
        session.reveal(&["/a".into()], LIMIT).await.unwrap();
        session.end().await;
        let mut sent = String::new();
        helper.read_to_string(&mut sent).await.unwrap();
        assert_eq!(sent, "deliver\t/s%091\nreveal\t/a\nend\n");
    }

    #[tokio::test]
    async fn too_many_paths_reveal_the_first() {
        let (mut session, mut helper) = session();
        helper.write_all(b"revealed\tok\n").await.unwrap();
        let paths: Vec<PathBuf> = (0..100_000).map(|i| format!("/{i}").into()).collect();
        session.reveal(&paths, LIMIT).await.unwrap();
        session.end().await;
        let mut sent = String::new();
        helper.read_to_string(&mut sent).await.unwrap();
        assert_eq!(sent, "reveal\t/0\nend\n");
    }

    async fn error_after(answer: &[u8]) -> io::Error {
        let (mut session, mut helper) = session();
        helper.write_all(answer).await.unwrap();
        drop(helper);
        session.deliver(Path::new("/s"), LIMIT).await.unwrap_err()
    }

    #[tokio::test]
    async fn exits_and_bad_lines_are_errors_but_not_lost_connections() {
        let endless = vec![b'x'; MAX_LINE_BYTES + 10];
        for answer in [
            b"".as_slice(),
            b"result\taccep",
            b"\n",
            b"hello\n",
            b"result\tmaybe\n",
            b"\xff\xfe\n",
            // Valid, but not an answer to `deliver`.
            b"revealed\tok\n",
            &endless,
        ] {
            let err = error_after(answer).await;
            assert_eq!(failure::classify(&err), FailureKind::Other, "{err}");
        }
    }

    #[tokio::test]
    async fn a_silent_helper_times_out() {
        let (mut session, _helper) = session();
        let limit = Duration::from_millis(20);
        let err = session.target(limit).await.unwrap_err();
        assert_eq!(failure::classify(&err), FailureKind::Other);
        assert!(session.reveal(&["/a".into()], limit).await.is_err());
    }

    /// A helper that reads nothing must not block us once the pipe is full.
    #[tokio::test]
    async fn a_stuck_helper_times_out_while_writing() {
        let (ours, _helper) = tokio::io::duplex(8);
        let (r, w) = tokio::io::split(ours);
        let mut session = Session::new(r, w);
        let dir = PathBuf::from("/long".repeat(100));
        let limit = Duration::from_millis(20);
        assert!(session.deliver(&dir, limit).await.is_err());
    }
}

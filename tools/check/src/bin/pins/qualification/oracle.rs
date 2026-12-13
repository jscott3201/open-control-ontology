//! Bound both pySHACL streams and elapsed time, including silent hangs.

use super::Error;
use std::io::Read;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

fn drain(stream: impl Read, limit: usize) -> Result<Vec<u8>, Error> {
    let mut bytes = Vec::new();
    stream.take(limit as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err(Error::Output(limit));
    }
    Ok(bytes)
}

pub(super) fn capture(
    cmd: &mut Command,
    timeout: Duration,
    limit: usize,
) -> Result<[Vec<u8>; 2], Error> {
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let deadline = Instant::now() + timeout;
    let result = (|| {
        let stdout = child.stdout.take().ok_or(Error::Pipe)?;
        let stderr = child.stderr.take().ok_or(Error::Pipe)?;
        let (tx, rx) = mpsc::channel();
        let out = tx.clone();
        std::thread::Builder::new().spawn(move || {
            let _ = out.send((0, drain(stdout, limit)));
        })?;
        std::thread::Builder::new().spawn(move || {
            let _ = tx.send((1, drain(stderr, limit)));
        })?;
        let mut streams = [Vec::new(), Vec::new()];
        for _ in 0..2 {
            let (i, bytes) = rx
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .map_err(|e| match e {
                    mpsc::RecvTimeoutError::Timeout => Error::Timeout(timeout),
                    _ => Error::Pipe,
                })?;
            streams[i] = bytes?;
        }
        // A child may close its streams and keep running. Status is never a
        // conformance signal; the RDF report alone determines the outcome.
        while child.try_wait()?.is_none() {
            if Instant::now() >= deadline {
                return Err(Error::Timeout(timeout));
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        Ok(streams)
    })();
    if result.is_err() {
        let _ = child.kill();
        child.wait()?;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endless_stdout_and_stderr_are_killed() {
        for script in ["exec yes", "exec yes >&2"] {
            assert!(matches!(
                capture(
                    Command::new("sh").args(["-c", script]),
                    Duration::from_secs(3),
                    4096
                ),
                Err(Error::Output(4096))
            ));
        }
    }

    #[test]
    fn silent_hang_is_killed_even_after_streams_close() {
        for script in ["exec sleep 30", "exec sleep 30 >&- 2>&-"] {
            assert!(matches!(
                capture(
                    Command::new("sh").args(["-c", script]),
                    Duration::from_millis(150),
                    4096
                ),
                Err(Error::Timeout(_))
            ));
        }
    }
}

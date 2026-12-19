use std::path::PathBuf;

use anyhow::{Context, bail};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

const CHUNK_BYTES: usize = 64 * 1024;
const MAX_REPLY_BYTES: usize = 4096;
const TCP_PREFIX: &str = "tcp://";
const UNIX_PREFIX: &str = "unix:";
const INFECTED_SUFFIX: &str = " FOUND";
const ERROR_SUFFIX: &str = " ERROR";

pub trait Connection: AsyncRead + AsyncWrite + Unpin + Send {}

impl<T: AsyncRead + AsyncWrite + Unpin + Send> Connection for T {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    Clean,
    Infected(String),
}

#[derive(Debug, PartialEq, Eq)]
enum Address {
    Tcp(String),
    Unix(PathBuf),
}

fn parse_address(address: &str) -> Address {
    let address = address.trim();
    if let Some(path) = address.strip_prefix(UNIX_PREFIX) {
        return Address::Unix(PathBuf::from(path.trim_start_matches("//")));
    }
    if address.starts_with('/') {
        return Address::Unix(PathBuf::from(address));
    }
    Address::Tcp(address.strip_prefix(TCP_PREFIX).unwrap_or(address).to_string())
}

pub async fn connect(address: &str) -> anyhow::Result<Box<dyn Connection>> {
    match parse_address(address) {
        Address::Tcp(host_and_port) => {
            let stream = tokio::net::TcpStream::connect(&host_and_port)
                .await
                .with_context(|| format!("could not reach clamd at {host_and_port}"))?;
            Ok(Box::new(stream))
        }
        Address::Unix(path) => connect_unix(path).await,
    }
}

#[cfg(unix)]
async fn connect_unix(path: PathBuf) -> anyhow::Result<Box<dyn Connection>> {
    let stream = tokio::net::UnixStream::connect(&path)
        .await
        .with_context(|| format!("could not reach clamd at {}", path.display()))?;
    Ok(Box::new(stream))
}

#[cfg(not(unix))]
async fn connect_unix(_path: PathBuf) -> anyhow::Result<Box<dyn Connection>> {
    bail!("unix sockets are not supported on this system, use host:port for clamd")
}

async fn read_reply<C: AsyncRead + Unpin + ?Sized>(connection: &mut C) -> anyhow::Result<String> {
    let mut reply = Vec::new();
    let mut byte = [0u8; 1];
    while reply.len() < MAX_REPLY_BYTES {
        if connection.read(&mut byte).await? == 0 || byte[0] == 0 || byte[0] == b'\n' {
            break;
        }
        reply.push(byte[0]);
    }
    Ok(String::from_utf8_lossy(&reply).trim().to_string())
}

pub fn parse_reply(reply: &str) -> anyhow::Result<Verdict> {
    let message = reply.trim().trim_start_matches("stream:").trim();
    if message == "OK" {
        return Ok(Verdict::Clean);
    }
    if let Some(signature) = message.strip_suffix(INFECTED_SUFFIX) {
        return Ok(Verdict::Infected(signature.trim().to_string()));
    }
    if let Some(problem) = message.strip_suffix(ERROR_SUFFIX) {
        bail!("clamd could not scan the file: {}", problem.trim());
    }
    bail!("clamd sent an unexpected reply: {message}")
}

pub async fn scan<C, R>(connection: &mut C, content: &mut R) -> anyhow::Result<Verdict>
where
    C: AsyncRead + AsyncWrite + Unpin + ?Sized,
    R: AsyncRead + Unpin + ?Sized,
{
    connection.write_all(b"zINSTREAM\0").await?;
    let mut buffer = vec![0u8; CHUNK_BYTES];
    let sent = async {
        loop {
            let read = content.read(&mut buffer).await?;
            if read == 0 {
                break;
            }
            let length = u32::try_from(read).context("chunk is too large")?;
            connection.write_all(&length.to_be_bytes()).await?;
            connection.write_all(&buffer[..read]).await?;
        }
        connection.write_all(&0u32.to_be_bytes()).await?;
        connection.flush().await?;
        anyhow::Ok(())
    }
    .await;

    let reply = read_reply(connection).await;
    match (sent, reply) {
        (_, Ok(reply)) if !reply.is_empty() => parse_reply(&reply),
        (Err(error), _) => Err(error.context("clamd closed the connection while the file was being sent")),
        (Ok(()), Ok(_)) => bail!("clamd closed the connection without an answer"),
        (Ok(()), Err(error)) => Err(error),
    }
}

pub async fn version<C: AsyncRead + AsyncWrite + Unpin + ?Sized>(connection: &mut C) -> anyhow::Result<String> {
    connection.write_all(b"zVERSION\0").await?;
    connection.flush().await?;
    let reply = read_reply(connection).await?;
    if reply.is_empty() {
        bail!("clamd did not answer");
    }
    Ok(reply)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EICAR_MARKER: &[u8] = b"EICAR-STANDARD-ANTIVIRUS-TEST-FILE";

    async fn fake_clamd(mut server: tokio::io::DuplexStream) {
        let mut command = vec![0u8; b"zINSTREAM\0".len()];
        server.read_exact(&mut command).await.unwrap();
        assert_eq!(command, b"zINSTREAM\0");

        let mut received = Vec::new();
        loop {
            let mut length_bytes = [0u8; 4];
            server.read_exact(&mut length_bytes).await.unwrap();
            let length = u32::from_be_bytes(length_bytes) as usize;
            if length == 0 {
                break;
            }
            let mut chunk = vec![0u8; length];
            server.read_exact(&mut chunk).await.unwrap();
            received.extend_from_slice(&chunk);
        }

        let is_infected = received.windows(EICAR_MARKER.len()).any(|window| window == EICAR_MARKER);
        let reply: &[u8] = if is_infected { b"stream: Eicar-Test-Signature FOUND\0" } else { b"stream: OK\0" };
        server.write_all(reply).await.unwrap();
    }

    async fn scan_bytes(content: Vec<u8>) -> Verdict {
        let (mut client, server) = tokio::io::duplex(1024);
        let server_task = tokio::spawn(fake_clamd(server));
        let verdict = scan(&mut client, &mut content.as_slice()).await.unwrap();
        server_task.await.unwrap();
        verdict
    }

    #[test]
    fn replies_are_understood() {
        assert_eq!(parse_reply("stream: OK").unwrap(), Verdict::Clean);
        assert_eq!(
            parse_reply("stream: Win.Test.EICAR_HDB-1 FOUND").unwrap(),
            Verdict::Infected("Win.Test.EICAR_HDB-1".to_string())
        );
        assert!(parse_reply("INSTREAM size limit exceeded. ERROR").is_err());
        assert!(parse_reply("something else").is_err());
    }

    #[test]
    fn addresses_are_parsed() {
        assert_eq!(parse_address("clamav:3310"), Address::Tcp("clamav:3310".to_string()));
        assert_eq!(parse_address("tcp://127.0.0.1:3310"), Address::Tcp("127.0.0.1:3310".to_string()));
        assert_eq!(parse_address("unix:/run/clamav/clamd.ctl"), Address::Unix(PathBuf::from("/run/clamav/clamd.ctl")));
        assert_eq!(parse_address("/run/clamav/clamd.ctl"), Address::Unix(PathBuf::from("/run/clamav/clamd.ctl")));
    }

    #[tokio::test]
    async fn clean_files_pass() {
        let content = vec![b'a'; CHUNK_BYTES * 2 + 17];
        assert_eq!(scan_bytes(content).await, Verdict::Clean);
    }

    #[tokio::test]
    async fn infected_files_are_reported() {
        let mut content = b"X5O!P%@AP[4\\PZX54(P^)7CC)7}$".to_vec();
        content.extend_from_slice(EICAR_MARKER);
        content.extend_from_slice(b"!$H+H*");
        assert_eq!(
            scan_bytes(content).await,
            Verdict::Infected("Eicar-Test-Signature".to_string())
        );
    }

    #[tokio::test]
    async fn empty_files_are_scanned_too() {
        assert_eq!(scan_bytes(Vec::new()).await, Verdict::Clean);
    }
}

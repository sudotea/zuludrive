use std::net::SocketAddr;
use std::ops::Deref;
use std::sync::Arc;

use russh::client;
use russh::keys::PublicKeyOrCertificate;
use russh_sftp::client::SftpSession;
use tokio::io::{AsyncReadExt, AsyncSeekExt};
use tokio::net::TcpListener;

use crate::sftp::{keys, server};
use crate::state::AppState;
use crate::test_support::{self, TEST_PASSWORD, TestFolder};

const REPORT: &[u8] = b"Quarterly report: revenue went up, costs went down.";

struct TrustingClient;

impl client::Handler for TrustingClient {
    type Error = russh::Error;

    async fn check_server_key(&mut self, _server_key: &PublicKeyOrCertificate) -> Result<bool, Self::Error> {
        Ok(true)
    }
}

struct SftpTestServer {
    state: AppState,
    address: SocketAddr,
    _folder: TestFolder,
}

struct SftpClient {
    sftp: SftpSession,
    _connection: client::Handle<TrustingClient>,
}

impl SftpTestServer {
    async fn start() -> Self {
        let folder = TestFolder::new("sftp");
        let state = test_support::start_state(&folder).await;
        let host_key = keys::load_or_create_host_key(&state.config.ssh_host_key_path()).await.unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        server::spawn_on_listener(state.clone(), host_key, listener);
        Self {
            state,
            address,
            _folder: folder,
        }
    }

    async fn try_connect(&self, email: &str, password: &str) -> anyhow::Result<SftpClient> {
        let mut connection = client::connect(Arc::new(client::Config::default()), self.address, TrustingClient).await?;
        if !connection.authenticate_password(email, password).await?.success() {
            anyhow::bail!("sign-in was refused");
        }
        let channel = connection.channel_open_session().await?;
        channel.request_subsystem(true, "sftp").await?;
        let sftp = SftpSession::new(channel.into_stream()).await?;
        Ok(SftpClient {
            sftp,
            _connection: connection,
        })
    }

    async fn connect_as_new_user(&self, email: &str) -> SftpClient {
        test_support::add_user(&self.state, email).await;
        self.try_connect(email, TEST_PASSWORD).await.unwrap()
    }

    async fn count(&self, query: &str) -> i64 {
        sqlx::query_scalar(query).fetch_one(&self.state.database.reader).await.unwrap()
    }
}

impl Deref for SftpClient {
    type Target = SftpSession;

    fn deref(&self) -> &SftpSession {
        &self.sftp
    }
}

async fn names_in(sftp: &SftpSession, path: &str) -> Vec<String> {
    let mut names: Vec<String> = sftp
        .read_dir(path)
        .await
        .unwrap()
        .map(|entry| entry.file_name())
        .filter(|name| name != "." && name != "..")
        .collect();
    names.sort();
    names
}

#[tokio::test]
async fn wrong_passwords_are_refused() {
    let server = SftpTestServer::start().await;
    test_support::add_user(&server.state, "ann@example.com").await;
    assert!(server.try_connect("ann@example.com", "not the password").await.is_err());
    assert!(server.try_connect("nobody@example.com", TEST_PASSWORD).await.is_err());
    assert!(server.try_connect("ann@example.com", TEST_PASSWORD).await.is_ok());
}

#[tokio::test]
async fn files_written_over_sftp_read_back_the_same() {
    let server = SftpTestServer::start().await;
    let sftp = server.connect_as_new_user("ann@example.com").await;

    sftp.create_dir("/Reports").await.unwrap();
    sftp.write("/Reports/q1.txt", REPORT).await.unwrap();

    assert_eq!(names_in(&sftp, "/").await, vec!["Reports"]);
    assert_eq!(names_in(&sftp, "/Reports").await, vec!["q1.txt"]);
    assert_eq!(sftp.read("/Reports/q1.txt").await.unwrap(), REPORT);

    let metadata = sftp.metadata("/Reports/q1.txt").await.unwrap();
    assert_eq!(metadata.len(), REPORT.len() as u64);
    assert!(sftp.metadata("/Reports").await.unwrap().is_dir());

    let live_files = server
        .count("SELECT COUNT(*) FROM nodes WHERE kind = 'file' AND name = 'q1.txt' AND trashed_at IS NULL")
        .await;
    assert_eq!(live_files, 1);
}

#[tokio::test]
async fn reads_can_start_part_way_through_a_file() {
    let server = SftpTestServer::start().await;
    let sftp = server.connect_as_new_user("ann@example.com").await;
    sftp.write("/report.txt", REPORT).await.unwrap();

    let mut file = sftp.open("/report.txt").await.unwrap();
    file.seek(std::io::SeekFrom::Start(19)).await.unwrap();
    let mut part = vec![0u8; 7];
    file.read_exact(&mut part).await.unwrap();
    file.close().await.unwrap();
    assert_eq!(part, &REPORT[19..26]);
}

#[tokio::test]
async fn writing_the_same_path_again_adds_a_version() {
    let server = SftpTestServer::start().await;
    let sftp = server.connect_as_new_user("ann@example.com").await;
    sftp.write("/notes.txt", b"first draft").await.unwrap();
    sftp.write("/notes.txt", b"second draft").await.unwrap();

    assert_eq!(sftp.read("/notes.txt").await.unwrap(), b"second draft");
    assert_eq!(names_in(&sftp, "/").await, vec!["notes.txt"]);
    assert_eq!(server.count("SELECT COUNT(*) FROM file_versions").await, 2);
}

#[tokio::test]
async fn rename_moves_and_remove_puts_items_in_the_trash() {
    let server = SftpTestServer::start().await;
    let sftp = server.connect_as_new_user("ann@example.com").await;
    sftp.create_dir("/Archive").await.unwrap();
    sftp.write("/draft.txt", b"text").await.unwrap();

    sftp.rename("/draft.txt", "/Archive/final.txt").await.unwrap();
    assert_eq!(names_in(&sftp, "/").await, vec!["Archive"]);
    assert_eq!(names_in(&sftp, "/Archive").await, vec!["final.txt"]);

    sftp.remove_file("/Archive/final.txt").await.unwrap();
    assert!(names_in(&sftp, "/Archive").await.is_empty());
    sftp.remove_dir("/Archive").await.unwrap();
    assert!(names_in(&sftp, "/").await.is_empty());

    let trashed = server.count("SELECT COUNT(*) FROM nodes WHERE trashed_at IS NOT NULL").await;
    assert_eq!(trashed, 2);
}

#[tokio::test]
async fn each_person_only_sees_their_own_files() {
    let server = SftpTestServer::start().await;
    let ann = server.connect_as_new_user("ann@example.com").await;
    let bob = server.connect_as_new_user("bob@example.com").await;

    ann.create_dir("/Private").await.unwrap();
    ann.write("/Private/diary.txt", b"secret").await.unwrap();

    assert!(names_in(&bob, "/").await.is_empty());
    assert!(bob.read("/Private/diary.txt").await.is_err());
    assert!(bob.write("/Private/intruder.txt", b"hello").await.is_err());
    assert_eq!(ann.read("/Private/diary.txt").await.unwrap(), b"secret");
}

use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use russh::keys::PrivateKey;
use russh::server::{Auth, ChannelOpenHandle, Msg, Server, Session, VerifiedPublicKey};
use russh::{Channel, ChannelId};
use tokio::net::TcpListener;

use crate::models::user::User;
use crate::remote_access::drive::Drive;
use crate::remote_access::login::{self, Protocol};
use crate::sftp::handler::SftpHandler;
use crate::sftp::keys;
use crate::state::AppState;

const AUTH_REJECTION_DELAY: Duration = Duration::from_secs(1);
const INACTIVITY_TIMEOUT: Duration = Duration::from_secs(30 * 60);
const MAX_AUTH_ATTEMPTS: usize = 6;
const UNKNOWN_PEER: IpAddr = IpAddr::V4(Ipv4Addr::UNSPECIFIED);

#[derive(Clone)]
struct SftpServer {
    state: AppState,
}

struct SshConnection {
    state: AppState,
    client_ip: IpAddr,
    user: Option<User>,
    channels: HashMap<ChannelId, Channel<Msg>>,
}

impl Server for SftpServer {
    type Handler = SshConnection;

    fn new_client(&mut self, peer_addr: Option<SocketAddr>) -> Self::Handler {
        SshConnection {
            state: self.state.clone(),
            client_ip: peer_addr.map_or(UNKNOWN_PEER, |address| address.ip()),
            user: None,
            channels: HashMap::new(),
        }
    }
}

impl russh::server::Handler for SshConnection {
    type Error = anyhow::Error;

    async fn auth_password(&mut self, user: &str, password: &str) -> Result<Auth, Self::Error> {
        match login::by_password(&self.state, Protocol::Sftp, user, password, self.client_ip).await {
            Some(account) => {
                self.user = Some(account);
                Ok(Auth::Accept)
            }
            None => Ok(Auth::reject()),
        }
    }

    async fn auth_publickey(&mut self, user: &str, key: VerifiedPublicKey<'_>) -> Result<Auth, Self::Error> {
        let fingerprint = keys::fingerprint(&key.public_key);
        match login::by_key(&self.state, user, &fingerprint, self.client_ip).await {
            Some(account) => {
                self.user = Some(account);
                Ok(Auth::Accept)
            }
            None => Ok(Auth::reject()),
        }
    }

    async fn channel_open_session(
        &mut self,
        channel: Channel<Msg>,
        reply: ChannelOpenHandle,
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        self.channels.insert(channel.id(), channel);
        reply.accept().await;
        Ok(())
    }

    async fn channel_eof(&mut self, channel: ChannelId, session: &mut Session) -> Result<(), Self::Error> {
        session.close(channel)?;
        Ok(())
    }

    async fn subsystem_request(&mut self, channel_id: ChannelId, name: &str, session: &mut Session) -> Result<(), Self::Error> {
        let (Some(user), true) = (self.user.clone(), name == "sftp") else {
            session.channel_failure(channel_id)?;
            return Ok(());
        };
        let Some(channel) = self.channels.remove(&channel_id) else {
            session.channel_failure(channel_id)?;
            return Ok(());
        };
        session.channel_success(channel_id)?;
        let drive = Drive {
            state: self.state.clone(),
            user,
            via: "sftp",
        };
        russh_sftp::server::run(channel.into_stream(), SftpHandler::new(drive)).await;
        Ok(())
    }
}

fn server_config(host_key: PrivateKey) -> russh::server::Config {
    russh::server::Config {
        keys: vec![host_key],
        auth_rejection_time: AUTH_REJECTION_DELAY,
        auth_rejection_time_initial: Some(Duration::ZERO),
        inactivity_timeout: Some(INACTIVITY_TIMEOUT),
        max_auth_attempts: MAX_AUTH_ATTEMPTS,
        ..Default::default()
    }
}

pub async fn spawn(state: AppState, host_key: PrivateKey) {
    let address = state.config.sftp.bind_address;
    match TcpListener::bind(address).await {
        Ok(listener) => {
            tracing::info!(%address, "SFTP is listening");
            spawn_on_listener(state, host_key, listener);
        }
        Err(error) => tracing::error!(%error, %address, "the SFTP server could not start"),
    }
}

pub fn spawn_on_listener(state: AppState, host_key: PrivateKey, listener: TcpListener) {
    let config = Arc::new(server_config(host_key));
    let mut server = SftpServer { state };
    tokio::spawn(async move {
        if let Err(error) = server.run_on_socket(config, &listener).await {
            tracing::error!(%error, "the SFTP server stopped");
        }
    });
}

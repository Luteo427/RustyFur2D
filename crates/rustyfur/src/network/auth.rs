use super::NetworkMode;
use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};
use std::{
    io::{self, Read, Write},
    net::TcpStream,
    time::{Duration, Instant},
};

type Hmac256 = Hmac<Sha256>;
type Nonce = [u8; 32];
pub(super) const SIGNATURE_BYTES: usize = 40;

struct Credentials {
    key: [u8; 32],
    server: Nonce,
    client: Nonce,
}

pub(super) fn key(secret: &str) -> [u8; 32] {
    Sha256::digest(secret.as_bytes()).into()
}

pub(super) struct Authentication {
    credentials: Credentials,
    phase: Phase,
    incoming: Vec<u8>,
    outgoing: Vec<u8>,
    written: usize,
    deadline: Instant,
    sequence: u64,
}

#[derive(Clone, Copy)]
enum Phase {
    ClientChallenge,
    ServerProof,
    ClientProof,
    SendReply,
    Ready,
}

impl Authentication {
    pub(super) fn new(key: [u8; 32], mode: NetworkMode) -> io::Result<Self> {
        let mut nonce = [0; 32];
        getrandom::fill(&mut nonce).map_err(|error| io::Error::other(error.to_string()))?;
        let host = mode == NetworkMode::Host;
        let credentials = if host {
            Credentials {
                key,
                server: nonce,
                client: [0; 32],
            }
        } else {
            Credentials {
                key,
                server: [0; 32],
                client: nonce,
            }
        };
        Ok(Self {
            credentials,
            phase: if host {
                Phase::ClientProof
            } else {
                Phase::ClientChallenge
            },
            incoming: Vec::new(),
            outgoing: if host { nonce.to_vec() } else { Vec::new() },
            written: 0,
            deadline: Instant::now() + Duration::from_secs(5),
            sequence: 0,
        })
    }

    pub(super) fn advance(&mut self, stream: &mut TcpStream) -> io::Result<bool> {
        if matches!(self.phase, Phase::Ready) {
            return Ok(true);
        }
        if Instant::now() >= self.deadline {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "Network authentication timed out",
            ));
        }
        while self.written < self.outgoing.len() {
            match stream.write(&self.outgoing[self.written..]) {
                Ok(0) => return Err(io::ErrorKind::WriteZero.into()),
                Ok(count) => self.written += count,
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => return Ok(false),
                Err(error) => return Err(error),
            }
        }
        if matches!(self.phase, Phase::SendReply) {
            self.phase = Phase::Ready;
            return Ok(true);
        }
        let expected = if matches!(self.phase, Phase::ClientProof) {
            64
        } else {
            32
        };
        let mut bytes = [0; 64];
        while self.incoming.len() < expected {
            match stream.read(&mut bytes[..expected - self.incoming.len()]) {
                Ok(0) => return Err(io::ErrorKind::UnexpectedEof.into()),
                Ok(count) => self.incoming.extend_from_slice(&bytes[..count]),
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => return Ok(false),
                Err(error) => return Err(error),
            }
        }
        match self.phase {
            Phase::ClientChallenge => {
                self.credentials.server.copy_from_slice(&self.incoming);
                self.outgoing = self.credentials.client.to_vec();
                self.outgoing
                    .extend_from_slice(&self.credentials.code(b"client", &[]));
                self.phase = Phase::ServerProof;
            }
            Phase::ClientProof => {
                self.credentials
                    .client
                    .copy_from_slice(&self.incoming[..32]);
                self.credentials
                    .verify(b"client", &[], &self.incoming[32..])?;
                self.outgoing = self.credentials.code(b"server", &[]).to_vec();
                self.phase = Phase::SendReply;
            }
            Phase::ServerProof => {
                self.credentials.verify(b"server", &[], &self.incoming)?;
                self.phase = Phase::Ready;
            }
            Phase::SendReply | Phase::Ready => unreachable!(),
        }
        self.incoming.clear();
        self.written = 0;
        Ok(matches!(self.phase, Phase::Ready))
    }

    pub(super) fn sign(&mut self, output: &mut Vec<u8>, data: &[u8]) {
        self.sequence += 1;
        output.extend_from_slice(&((data.len() + SIGNATURE_BYTES) as u32).to_le_bytes());
        let sequence = self.sequence.to_le_bytes();
        output.extend_from_slice(&sequence);
        output.extend_from_slice(&self.credentials.code(b"snapshot", &[&sequence, data]));
        output.extend_from_slice(data);
    }

    pub(super) fn verify<'a>(&mut self, message: &'a [u8]) -> io::Result<&'a [u8]> {
        if message.len() <= SIGNATURE_BYTES {
            return Err(invalid());
        }
        let sequence: &[u8; 8] = message[..8].try_into().expect("Sequence bytes");
        let data = &message[SIGNATURE_BYTES..];
        if u64::from_le_bytes(*sequence) != self.sequence + 1 {
            return Err(invalid());
        }
        self.credentials
            .verify(b"snapshot", &[sequence, data], &message[8..SIGNATURE_BYTES])?;
        self.sequence += 1;
        Ok(data)
    }
}

impl Credentials {
    fn mac(&self, purpose: &[u8], parts: &[&[u8]]) -> Hmac256 {
        let mut mac = Hmac256::new_from_slice(&self.key).expect("HMAC key");
        mac.update(b"RustyFur2D/1/");
        mac.update(purpose);
        mac.update(&self.server);
        mac.update(&self.client);
        for part in parts {
            mac.update(part);
        }
        mac
    }

    fn code(&self, purpose: &[u8], parts: &[&[u8]]) -> [u8; 32] {
        self.mac(purpose, parts).finalize().into_bytes().into()
    }

    fn verify(&self, purpose: &[u8], parts: &[&[u8]], code: &[u8]) -> io::Result<()> {
        self.mac(purpose, parts)
            .verify_slice(code)
            .map_err(|_| invalid())
    }
}

fn invalid() -> io::Error {
    io::Error::new(
        io::ErrorKind::PermissionDenied,
        "Network authentication failed",
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    #[test]
    fn authenticates_both_endpoints_and_rejects_changed_or_replayed_snapshots() -> io::Result<()> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let mut client = TcpStream::connect(listener.local_addr()?)?;
        let (mut host, _) = listener.accept()?;
        host.set_nonblocking(true)?;
        client.set_nonblocking(true)?;
        let secret = key("this is a fixture key, not a project secret");
        let mut host_auth = Authentication::new(secret, NetworkMode::Host)?;
        let mut client_auth = Authentication::new(secret, NetworkMode::Client)?;
        let deadline = Instant::now() + Duration::from_secs(3);
        loop {
            if host_auth.advance(&mut host)? && client_auth.advance(&mut client)? {
                break;
            }
            client_auth.advance(&mut client)?;
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(1));
        }
        let mut packet = Vec::new();
        host_auth.sign(&mut packet, b"position");
        let mut tampered = packet.clone();
        *tampered.last_mut().unwrap() ^= 1;
        assert!(client_auth.verify(&tampered[4..]).is_err());
        assert_eq!(client_auth.verify(&packet[4..])?, b"position");
        assert!(client_auth.verify(&packet[4..]).is_err());
        Ok(())
    }
}

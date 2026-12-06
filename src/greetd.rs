//! Login through greetd's IPC socket. Without `GREETD_SOCK` (running on a
//! desktop for development) a mock accepts the PIN `1234`.

use std::os::unix::net::UnixStream;

use greetd_ipc::codec::SyncCodec;
use greetd_ipc::{AuthMessageType, ErrorType, Request, Response};

pub enum Outcome {
    /// Session started; the greeter should exit.
    Started,
    /// Wrong PIN/password — let the user try again.
    Rejected(String),
    /// Anything else (greetd unreachable, session failed to start…).
    Failed(String),
}

pub fn login(user: &str, secret: &str, cmd: Vec<String>, env: Vec<String>) -> Outcome {
    match std::env::var("GREETD_SOCK") {
        Ok(path) => match real_login(&path, user, secret, cmd, env) {
            Ok(o) => o,
            Err(e) => Outcome::Failed(e.to_string()),
        },
        Err(_) => mock_login(secret, &cmd),
    }
}

fn mock_login(secret: &str, cmd: &[String]) -> Outcome {
    std::thread::sleep(std::time::Duration::from_millis(500));
    if secret == "1234" {
        eprintln!("mosaic-greeter (mock): would start {cmd:?}");
        Outcome::Started
    } else {
        Outcome::Rejected("PIN incorreto (modo teste: use 1234)".into())
    }
}

fn real_login(
    sock: &str,
    user: &str,
    secret: &str,
    cmd: Vec<String>,
    env: Vec<String>,
) -> Result<Outcome, Box<dyn std::error::Error>> {
    let mut s = UnixStream::connect(sock)?;
    let mut secret_sent = false;

    Request::CreateSession { username: user.into() }.write_to(&mut s)?;
    loop {
        match Response::read_from(&mut s)? {
            Response::AuthMessage { auth_message_type, auth_message } => {
                let reply = match auth_message_type {
                    AuthMessageType::Secret | AuthMessageType::Visible => {
                        if secret_sent {
                            // PAM asked a second question (e.g. expired password):
                            // the PIN pad can't answer it.
                            Request::CancelSession.write_to(&mut s)?;
                            let _ = Response::read_from(&mut s);
                            return Ok(Outcome::Failed(auth_message));
                        }
                        secret_sent = true;
                        Some(secret.to_string())
                    }
                    AuthMessageType::Info | AuthMessageType::Error => {
                        eprintln!("mosaic-greeter: pam: {auth_message}");
                        None
                    }
                };
                Request::PostAuthMessageResponse { response: reply }.write_to(&mut s)?;
            }
            Response::Success => break,
            Response::Error { error_type, description } => {
                Request::CancelSession.write_to(&mut s)?;
                let _ = Response::read_from(&mut s);
                return Ok(match error_type {
                    ErrorType::AuthError => Outcome::Rejected("PIN incorreto".into()),
                    ErrorType::Error => Outcome::Failed(description),
                });
            }
        }
    }

    Request::StartSession { cmd, env }.write_to(&mut s)?;
    match Response::read_from(&mut s)? {
        Response::Success => Ok(Outcome::Started),
        Response::Error { description, .. } => {
            Request::CancelSession.write_to(&mut s)?;
            Ok(Outcome::Failed(description))
        }
        Response::AuthMessage { .. } => Ok(Outcome::Failed("resposta inesperada do greetd".into())),
    }
}

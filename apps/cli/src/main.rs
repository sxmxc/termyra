mod accounts;
mod vault;
use anyhow::{Result, ensure};
use crossterm::event::{Event, EventStream, KeyCode, KeyEventKind, KeyModifiers};
use futures_util::{SinkExt, StreamExt};
use protocol::{Client, LIMIT, Server, VERSION};
use ratatui::{
    DefaultTerminal,
    style::Stylize,
    text::Line,
    widgets::{Paragraph, Wrap},
};
use std::time::Duration;
use tokio::time::timeout;
use tokio_tungstenite::{
    connect_async_with_config,
    tungstenite::{Message, protocol::WebSocketConfig},
};

fn endpoint(address: &str) -> Result<String> {
    let addr: std::net::SocketAddrV4 = address.parse()?;
    ensure!(
        addr.ip().is_loopback() && addr.port() != 0,
        "expected IPv4 loopback and nonzero port"
    );
    Ok(format!("ws://{addr}/ws"))
}

enum Action {
    Connect,
    Disconnect,
    Quit,
    Redraw,
}
fn action(event: Event) -> Action {
    if let Event::Key(key) = event
        && key.kind == KeyEventKind::Press
    {
        match key.code {
            KeyCode::Char('q') => return Action::Quit,
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                return Action::Quit;
            }
            KeyCode::Enter => return Action::Connect,
            KeyCode::Esc => return Action::Disconnect,
            _ => {}
        }
    }
    Action::Redraw
}
fn draw(term: &mut DefaultTerminal, url: &str, status: &str, active: bool) -> Result<()> {
    term.draw(|frame| {
        let hint = if active {
            "[Esc] Disconnect"
        } else {
            "[Enter] Connect"
        };
        let lines = vec![
            Line::from("NETWORK  /  Session".bold()),
            url.dark_gray().into(),
            Line::default(),
            status.cyan().into(),
            Line::default(),
            Line::from(vec![hint.bold(), "    [q] Quit".into()]),
        ];
        frame.render_widget(
            Paragraph::new(lines).wrap(Wrap { trim: false }),
            frame.area(),
        );
    })?;
    Ok(())
}
fn describe(reply: Server) -> Result<(String, bool)> {
    match reply {
        Server::Welcome {
            version,
            title,
            realm,
            ruleset,
        } if version == VERSION => {
            ensure!(
                protocol::valid_label(&title) && protocol::valid_label(&realm),
                "invalid server labels"
            );
            Ok((
                format!(
                    "Connected · Protocol v{version} compatible · {title} / {realm} / {}",
                    ruleset.key()
                ),
                true,
            ))
        }
        Server::Welcome { version, .. } | Server::Incompatible { version } => Ok((
            format!("Incompatible protocol · server v{version}, client v{VERSION}"),
            false,
        )),
    }
}
type Socket =
    tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

async fn connect(url: &str) -> Result<(Socket, String, bool)> {
    let config = WebSocketConfig::default()
        .max_message_size(Some(LIMIT))
        .max_frame_size(Some(LIMIT));
    let (mut socket, _) = connect_async_with_config(url, Some(config), false).await?;
    let hello = serde_json::to_string(&Client::Hello { version: VERSION })?;
    socket.send(Message::Text(hello.into())).await?;
    let Some(Ok(Message::Text(raw))) = socket.next().await else {
        anyhow::bail!("missing welcome")
    };
    let (status, compatible) = describe(serde_json::from_str(&raw)?)?;
    Ok((socket, status, compatible))
}
async fn run(term: &mut DefaultTerminal, url: &str) -> Result<()> {
    let mut input = EventStream::new();
    let mut status = String::from("Disconnected");
    loop {
        draw(term, url, &status, false)?;
        match action(
            input
                .next()
                .await
                .transpose()?
                .ok_or_else(|| anyhow::anyhow!("input closed"))?,
        ) {
            Action::Connect => {}
            Action::Quit => return Ok(()),
            _ => continue,
        }
        draw(term, url, "Connecting…", true)?;
        let attempt = timeout(Duration::from_secs(6), connect(url));
        tokio::pin!(attempt);
        let result = loop {
            tokio::select! {
                result = &mut attempt => break Some(result),
                event = input.next() => match event.transpose()?.map(action) {
                    Some(Action::Quit) | None => return Ok(()),
                    Some(Action::Disconnect) => break None,
                    _ => draw(term, url, "Connecting…", true)?,
                }
            }
        };
        let (mut socket, info, compatible) = match result {
            None => {
                status = "Disconnected".into();
                continue;
            }
            Some(Ok(Ok(connection))) => connection,
            _ => {
                status = "Server unavailable or invalid handshake".into();
                continue;
            }
        };
        if !compatible {
            status = info;
            continue;
        }
        let quit = loop {
            draw(term, url, &info, true)?;
            tokio::select! {
                _ = socket.next() => {
                    status = "Connection lost".into();
                    break false
                }
                event = input.next() => match event.transpose()?.map(action) {
                    Some(Action::Quit) | None => break true,
                    Some(Action::Disconnect) => {
                        status = "Disconnected".into();
                        break false
                    }
                    _ => {}
                }
            }
        };
        let _ = timeout(Duration::from_secs(1), async {
            socket.close(None).await?;
            socket.next().await.transpose()
        })
        .await;
        if quit {
            return Ok(());
        }
    }
}
#[tokio::main]
async fn main() -> Result<()> {
    if let Some(origin) = std::env::var_os("ACCOUNT_ORIGIN") {
        let api = accounts::Api::load(
            origin
                .into_string()
                .map_err(|_| anyhow::anyhow!("Invalid origin"))?,
        )?;
        let mut term = ratatui::init();
        let result = accounts::menu(&mut term, api).await;
        ratatui::restore();
        return result;
    }
    let address = match std::env::var("SERVER_ADDR") {
        Err(std::env::VarError::NotPresent) => "127.0.0.1:8080".to_string(),
        result => result?,
    };
    let url = endpoint(&address)?;
    let mut term = ratatui::init();
    let result = run(&mut term, &url).await;
    ratatui::restore();
    result
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_endpoint() {
        assert!(endpoint("0.0.0.0:8080").is_err());
        assert!(endpoint("127.0.0.1:0").is_err());
        assert_eq!(
            endpoint("127.0.0.1:8081").unwrap(),
            "ws://127.0.0.1:8081/ws"
        );
    }
    #[test]
    fn keys_and_mismatch() {
        assert!(matches!(
            action(Event::Key(KeyCode::Enter.into())),
            Action::Connect
        ));
        assert!(matches!(
            action(Event::Key(KeyCode::Esc.into())),
            Action::Disconnect
        ));
        assert!(!describe(Server::Incompatible { version: 2 }).unwrap().1);
        assert!(
            describe(Server::Welcome {
                version: VERSION,
                title: "\x1b[2J".into(),
                realm: "safe".into(),
                ruleset: protocol::Ruleset::NormalV1
            })
            .is_err()
        );
    }
}

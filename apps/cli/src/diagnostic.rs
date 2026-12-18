//! Read-only v1 handshake for explicit loopback diagnostics.
use anyhow::{Result, ensure};
use protocol::{Server, VERSION};
use ratatui::{
    style::Stylize,
    text::Line,
    widgets::{Paragraph, Wrap},
};
pub fn endpoint(address: &str) -> Result<String> {
    let addr: std::net::SocketAddrV4 = address.parse()?;
    ensure!(
        addr.ip().is_loopback() && addr.port() != 0,
        "expected IPv4 loopback and nonzero port"
    );
    Ok(format!("ws://{addr}/ws"))
}

pub fn render(frame: &mut ratatui::Frame, url: &str, status: &str, active: bool) {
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
        Line::from(vec![
            hint.bold(),
            if cfg!(target_arch = "wasm32") {
                ""
            } else {
                "    [q] Quit"
            }
            .into(),
        ]),
    ];
    frame.render_widget(
        Paragraph::new(lines).wrap(Wrap { trim: false }),
        frame.area(),
    );
}
pub fn describe(reply: Server) -> Result<(String, bool)> {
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

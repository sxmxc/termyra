use super::*;
use reqwest::{Certificate, Client, Url};
use std::{env, fs};

pub struct Api {
    client: Client,
    origin: String,
}
impl Api {
    pub fn load(origin: String) -> Result<Self> {
        let url = Url::parse(&origin)?;
        ensure!(
            url.scheme() == "https" && url.origin().ascii_serialization() == origin,
            "Expected HTTPS account origin"
        );
        let mut builder = Client::builder()
            .https_only(true)
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(18));
        if let Some(file) = env::var_os("ACCOUNT_CA") {
            builder = builder.add_root_certificate(Certificate::from_pem(&fs::read(file)?)?);
        }
        Ok(Self {
            client: builder.build()?,
            origin,
        })
    }
    async fn ready(&self) -> bool {
        self.client
            .get(format!("{}/api/v1/ready", self.origin))
            .send()
            .await
            .is_ok_and(|r| r.status() == 204)
    }
}

pub async fn menu(term: &mut DefaultTerminal, api: Api) -> Result<()> {
    let mut input = EventStream::new();
    let mut status = "Check account service";
    loop {
        term.draw(|frame| {
            frame.render_widget(
                Paragraph::new(vec![
                    Line::from("ACCOUNTS".bold()),
                    Line::default(),
                    status.cyan().into(),
                    Line::default(),
                    "[Enter] Check connection    [q] Quit".into(),
                ])
                .wrap(Wrap { trim: false }),
                frame.area(),
            );
        })?;
        match input.next().await.transpose()?.map(action) {
            None | Some(Action::Quit) => return Ok(()),
            Some(Action::Connect) => {
                let ready = api.ready();
                tokio::pin!(ready);
                status = loop {
                    tokio::select! {
                    ok=&mut ready=>break if ok{"Service available"}else{"Unavailable · check connection and certificate"},
                    event=input.next()=>match event.transpose()?.map(action){
                    None|Some(Action::Quit)=>return Ok(()),
                    Some(Action::Disconnect)=>break "Cancelled",
                    _=>{}
                    }
                    }
                };
            }
            _ => {}
        }
    }
}

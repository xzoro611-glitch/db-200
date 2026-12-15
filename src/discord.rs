//! Minimal REST chat using the official bot API.
use serde::Deserialize;

#[derive(Deserialize, Clone, PartialEq)]
pub struct Author {
    pub username: String,
}

#[derive(Deserialize, Clone, PartialEq)]
pub struct Message {
    pub id: String,
    pub content: String,
    pub author: Author,
}

fn request(method: reqwest::Method, token: &str, channel: &str, query: &str) -> reqwest::RequestBuilder {
    let url = format!("https://discord.com/api/v10/channels/{}/messages{query}", channel.trim());
    reqwest::Client::new()
        .request(method, url)
        .header("User-Agent", "DiscordBot (https://example.com, 0.1)")
        .header("Authorization", format!("Bot {}", token.trim()))
}

pub async fn messages(token: &str, channel: &str) -> Result<Vec<Message>, reqwest::Error> {
    let res = request(reqwest::Method::GET, token, channel, "?limit=30").send().await?;
    let mut list: Vec<Message> = res.error_for_status()?.json().await?;
    list.reverse();
    Ok(list)
}

pub async fn send(token: &str, channel: &str, text: &str) -> Result<(), reqwest::Error> {
    let body = serde_json::json!({ "content": text });
    let res = request(reqwest::Method::POST, token, channel, "").json(&body).send().await?;
    res.error_for_status()?;
    Ok(())
}

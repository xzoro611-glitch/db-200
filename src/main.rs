mod audio;
mod discord;
mod theme;

use audio::{AudioPlugin, VolumeBoost};
use dioxus::prelude::*;

const CSS: &str = "
body{margin:0}
main{min-height:100vh;box-sizing:border-box;padding:calc(env(safe-area-inset-top) + 12px) 14px 24px;background:var(--bg);color:var(--text);font-family:system-ui}
nav{display:flex;gap:8px}
button,input,textarea{font:inherit;color:var(--text);background:var(--panel);border:1px solid var(--accent);border-radius:10px;padding:10px;margin:4px 0}
button.on{background:var(--accent);color:#fff}
input,textarea{width:100%;box-sizing:border-box}
input[type=range]{padding:0;accent-color:var(--accent)}
small{display:block}
";

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut tab = use_signal(|| 0);
    let theme = use_signal(|| theme::builtin()[0].clone());
    let input = use_signal(|| 100u32);
    let output = use_signal(|| 100u32);

    rsx! {
        style { {CSS} }
        main { style: theme.read().css_vars(),
            nav {
                for (i, name) in ["Chat", "Audio", "Themes"].into_iter().enumerate() {
                    button { class: if tab() == i { "on" }, onclick: move |_| tab.set(i), "{name}" }
                }
            }
            section { hidden: tab() != 0, Chat {} }
            section { hidden: tab() != 1,
                Volume { label: "Input (mic)", value: input }
                Volume { label: "Output (speaker)", value: output }
            }
            section { hidden: tab() != 2, Themes { theme } }
        }
    }
}

#[component]
fn Volume(label: &'static str, mut value: Signal<u32>) -> Element {
    let plugin = VolumeBoost { percent: value() };
    let name = plugin.name();
    let mut sample = [0.25_f32];
    plugin.process(&mut sample);
    let level = (sample[0] * 100.0).round();
    rsx! {
        h3 { "{label}: {value}%" }
        input { r#type: "range", min: "0", max: "300", value: "{value}",
            oninput: move |e| value.set(e.value().parse().unwrap_or(100)) }
        small { "{name}: a 25% signal becomes {level}%" }
        if value() > 200 {
            small { "Very loud. Turn your device volume down first." }
        }
    }
}

async fn refresh(token: String, channel: String, mut list: Signal<Vec<discord::Message>>, mut status: Signal<String>) {
    match discord::messages(&token, &channel).await {
        Ok(m) => {
            list.set(m);
            status.set(String::new());
        }
        Err(e) => status.set(e.to_string()),
    }
}

#[component]
fn Chat() -> Element {
    let mut token = use_signal(String::new);
    let mut channel = use_signal(String::new);
    let mut draft = use_signal(String::new);
    let list = use_signal(Vec::<discord::Message>::new);
    let mut status = use_signal(String::new);
    rsx! {
        input { r#type: "password", placeholder: "Bot token", value: "{token}", oninput: move |e| token.set(e.value()) }
        input { placeholder: "Channel ID", value: "{channel}", oninput: move |e| channel.set(e.value()) }
        button { onclick: move |_| refresh(token(), channel(), list, status), "Load messages" }
        small { "{status}" }
        for m in list() {
            p { key: "{m.id}", b { "{m.author.username}: " } "{m.content}" }
        }
        input { placeholder: "Message", value: "{draft}", oninput: move |e| draft.set(e.value()) }
        button {
            onclick: move |_| async move {
                match discord::send(&token(), &channel(), &draft()).await {
                    Ok(()) => {
                        draft.set(String::new());
                        refresh(token(), channel(), list, status).await;
                    }
                    Err(e) => status.set(e.to_string()),
                }
            },
            "Send"
        }
    }
}

#[component]
fn Themes(mut theme: Signal<theme::Theme>) -> Element {
    let mut json = use_signal(|| serde_json::to_string_pretty(&theme()).unwrap_or_default());
    let mut error = use_signal(String::new);
    rsx! {
        for t in theme::builtin() {
            button { key: "{t.name}", onclick: { let t = t.clone(); move |_| theme.set(t.clone()) }, "{t.name}" }
        }
        h3 { "Custom theme" }
        textarea { rows: "8", value: "{json}", oninput: move |e| json.set(e.value()) }
        button {
            onclick: move |_| match serde_json::from_str(&json()) {
                Ok(t) => {
                    theme.set(t);
                    error.set(String::new());
                }
                Err(e) => error.set(e.to_string()),
            },
            "Apply theme"
        }
        small { "{error}" }
    }
}

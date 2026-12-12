use futures::StreamExt;
use gloo_net::eventsource::futures::EventSource;
use leptos::prelude::*;

#[component]
pub fn StreamLetters(text: RwSignal<String>) -> impl IntoView {
    let output = RwSignal::new(String::new());
    let streaming = RwSignal::new(false);

    let start = move |_| {
        let input = text.get_untracked();
        output.set(String::new());
        streaming.set(true);
        leptos::task::spawn_local(async move {
            if receive_letters(input, output).await.is_err() {
                output.set("Stream interrupted. Try again.".into());
            }
            streaming.set(false);
        });
    };

    view! {
        <section>
            <h2>"Server · Live events"</h2>
            <button on:click=start disabled=streaming>
                {move || if streaming.get() { "Streaming…" } else { "Stream letters" }}
            </button>
            <output aria-label="Streamed letters">{output}</output>
        </section>
    }
}

async fn receive_letters(
    input: String,
    output: RwSignal<String>,
) -> Result<(), &'static str> {
    let query = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("text", &input)
        .finish();
    let mut source = EventSource::new(&format!("/api/letters?{query}"))
        .map_err(|_| "Connection failed")?;
    let mut messages = source
        .subscribe("message")
        .map_err(|_| "Connection failed")?;

    while let Some(message) = messages.next().await {
        let (_, event) = message.map_err(|_| "Connection failed")?;
        match event.last_event_id().as_str() {
            "done" => return Ok(()), // Dropping EventSource closes the connection.
            "0" => output.set(String::new()), // A reconnect starts a fresh stream.
            _ => {}
        }
        let letter = event.data().as_string().ok_or("Expected a text event")?;
        output.update(|text| text.push_str(&letter));
    }
    Err("Stream ended early".into())
}

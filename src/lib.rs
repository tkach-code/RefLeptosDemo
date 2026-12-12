use leptos::prelude::*;
mod letters;

// Leptos generates the HTTP call for the browser and runs this body on the server.
#[server(endpoint = "reverse")]
async fn reverse_text(text: String) -> Result<String, ServerFnError> {
    use unicode_segmentation::UnicodeSegmentation;
    Ok(text.graphemes(true).rev().collect())
}

#[component]
pub fn App() -> impl IntoView {
    let text = RwSignal::new(String::from("Hello, Rust!"));
    let uppercase = RwSignal::new(String::new());
    let reversed = RwSignal::new(String::new());
    let waiting = RwSignal::new(false);

    let uppercase_in_browser = move |_| {
        uppercase.set(text.get_untracked().to_uppercase());
    };

    let reverse_on_server = move |_| {
        let input = text.get_untracked();
        waiting.set(true);
        leptos::task::spawn_local(async move {
            match reverse_text(input).await {
                Ok(result) => reversed.set(result),
                Err(_) => reversed.set("Request failed. Try again.".into()),
            }
            waiting.set(false);
        });
    };

    view! {
        <main>
            <h1>"One input, three Rust demos"</h1>
            <label for="text">"Text to transform"</label>
            <input id="text" type="text" bind:value=text />
            <section>
                <h2>"Browser · WebAssembly"</h2>
                <button on:click=uppercase_in_browser>"Make uppercase"</button>
                <output aria-label="Uppercase result">{uppercase}</output>
            </section>
            <section>
                <h2>"Server · Native Rust"</h2>
                <button on:click=reverse_on_server disabled=waiting>
                    {move || if waiting.get() { "Reversing…" } else { "Reverse text" }}
                </button>
                <output aria-label="Reversed result">{reversed}</output>
            </section>
            <letters::StreamLetters text />
        </main>
    }
}

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    leptos::mount::hydrate_body(App);
}

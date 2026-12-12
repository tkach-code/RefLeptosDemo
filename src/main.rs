use axum::{
    Router,
    extract::Query,
    response::sse::{Event, Sse},
    routing::{get, post},
};
use futures::Stream;
use leptos::prelude::*;
use leptos_axum::{handle_server_fns, render_app_to_stream};
use leptos_text_demo::App;
use std::{convert::Infallible, time::Duration};
use tower_http::services::ServeDir;
use unicode_segmentation::UnicodeSegmentation;

#[derive(serde::Deserialize)]
struct LettersQuery {
    text: String,
}

async fn stream_letters(
    Query(input): Query<LettersQuery>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    Sse::new(async_stream::stream! {
        for (index, letter) in input.text.graphemes(true).enumerate() {
            if index > 0 {
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
            yield Ok(Event::default().id(index.to_string()).data(letter));
        }
        yield Ok(Event::default().id("done").data("done"));
    })
}

fn page(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <title>"Rust text demo"</title>
                <link rel="stylesheet" href="/style.css" />
                <HydrationScripts options />
            </head>
            <body><App /></body>
        </html>
    }
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    any_spawner::Executor::init_tokio().expect("initialize the Leptos executor");
    let options = get_configuration(None)
        .expect("Leptos configuration")
        .leptos_options;
    let listener = tokio::net::TcpListener::bind(options.site_addr).await?;
    let files = ServeDir::new(options.site_root.as_ref());
    let app = Router::new()
        .route(
            "/",
            get(render_app_to_stream(move || page(options.clone()))),
        )
        .route("/api/letters", get(stream_letters))
        .route("/api/{*name}", post(handle_server_fns))
        .fallback_service(files);

    println!("Open http://{}", listener.local_addr()?);
    axum::serve(listener, app).await
}

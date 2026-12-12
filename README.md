# One input, three Rust demos

This Leptos demo shows where a button click runs. Type `Hello, Rust!` in the input and try the three buttons.

| Button | Where the work happens | Text displayed |
| --- | --- | --- |
| Make uppercase | Rust compiled to WebAssembly in your browser | `HELLO, RUST!` |
| Reverse text | Native Rust on the server, reached through an HTTP POST | `!tsuR ,olleH` |
| Stream letters | The server sends a separate event for each letter | `H`, then `He`, then `Hel`, until the whole input appears |

Each button displays its answer beneath it. Edit the input and click again to update that answer.

## Run on Windows

1. Install [Rust using rustup](https://rustup.rs/). Use the stable MSVC toolchain and follow the installer's prompts for Visual Studio C++ Build Tools and the Windows SDK.
2. Open a new PowerShell window in the folder containing `Cargo.toml`.
3. Run the shared commands below.

## Run on Linux

Install a C compiler and linker, pkg-config, and OpenSSL development headers. On Ubuntu or Debian:

```sh
sudo apt update
sudo apt install build-essential pkg-config libssl-dev curl
```

Install [Rust using rustup](https://rustup.rs/), open a new terminal, and change to the folder containing `Cargo.toml`. Then run the same commands as on Windows.

## Build and start on either system

The first three commands set up the toolchain. If Rust is already installed, the first command updates it.

```sh
rustup update stable
rustup target add wasm32-unknown-unknown
cargo install cargo-leptos --version 0.3.13 --locked
cargo leptos serve
```

Open [the demo on localhost](http://127.0.0.1:3000). The first build compiles both the native server and the WebAssembly client and can take several minutes. For later runs, just use `cargo leptos serve`. Press Ctrl+C to stop.

## Follow a click in the code

Start with [src/lib.rs](src/lib.rs). It contains the page and both transformations.

1. **Read the input.** Think of `RwSignal` as a state value with a getter and setter. `bind:value=text` keeps the input and its signal in sync. Each click uses `get_untracked()` to read the current value once.
2. **Make uppercase.** The browser handler calls Rust's `to_uppercase()`, much like JavaScript's `toUpperCase()`. Setting the result signal updates its `<output>` element.
3. **Reverse text.** The browser handler starts an async task and awaits `reverse_text(input)`. Think of that call as a typed `fetch`: the `#[server]` attribute generates a browser client that sends the input to `/api/reverse`. The server runs the function body, reversing user-visible characters so joined emoji stay together. The browser receives the string and sets the second result signal.

[src/main.rs](src/main.rs) starts the server, sends the initial HTML, and routes the POST request. When the browser loads the WebAssembly, `hydrate()` connects the button handlers to that HTML.

**Stream letters.** The third button in [src/letters.rs](src/letters.rs) opens an `EventSource` connection with the current input in the URL. The `stream_letters` handler in [src/main.rs](src/main.rs) sends the first letter immediately and waits one second between subsequent letters. Each arrival appends one letter to the output signal. A final event with ID `done` tells the browser to close the connection and enables the button again.

## See the difference in DevTools

Open your browser's Network tab, select **Fetch/XHR**, and clear the log after the page loads. Click **Make uppercase**. The label updates with no network request. Click **Reverse text** and inspect the `POST /api/reverse` entry to see the submitted text and returned string.

To see SSE in Edge or Chrome, select **All**, enter `Cat`, then click **Stream letters**. Open the `letters?text=Cat` request and select **EventStream**. The three letter events arrive about a second apart over that single request.

# winy-drop

Sends and receives files on the local network. Speaks [LocalSend's protocol v2](https://github.com/localsend/protocol), so phones
use that app.

| Under `src/` | What |
|---|---|
| `net/` | the library `winy_drop_net`: identity, TLS, HTTP, discovery, sessions. No Windows call, no text for people |
| `layout.rs` | where everything stands in the window; pure |
| `window/` | the window: state, drawing, texts, dialogs |

Test on any system: `cargo test -p winy-drop --lib --test transfer`. Against the real LocalSend: its command line program and
`cargo run -p winy-drop --example drop -- receive <folder>` or `-- send <ip> <port> <file>`.

Keep these:

- Nothing is written before the person accepted, never more than was offered, never over an existing file, never outside the folder
  (`names.rs`, `save.rs`).
- Only encrypted. A device is listed after it proved the certificate it announced, and a file goes only to that certificate.
- The key is made at every start and never stored. Nothing listens when the window is closed.
- Received files carry the mark of the web, so SmartScreen checks programs.
- Port 53317 is fixed here and in `src/install/tools/drop.rs` (the firewall rules).

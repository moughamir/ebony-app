use dioxus::prelude::*;
use dioxus_desktop::{launch_cfg, Config};

fn app(cx: Scope) -> Element {
    cx.render(rsx!(
        div { class: "p-6",
          h1 { "eBony.md — Dioxus Desktop UI (Tailwind enabled)" }
          p { "This desktop app loads assets from web/dist (Tailwind-built CSS)." }
        }
    ))
}

fn main() {
    // Launch dioxus-desktop; this will create a window and render RSX.
    // We intentionally keep the UI simple here. For Tailwind-powered HTML,
    // build Dioxus -> wasm into web/dist and/or use the Tailwind-generated CSS
    // in app assets as needed per the Dioxus Tailwind example.
    launch_cfg(app, Config::default());
}

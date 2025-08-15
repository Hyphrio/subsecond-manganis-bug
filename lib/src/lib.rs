use dioxus_lib::{document, prelude::*};
use manganis::*;

pub const CSS: Asset = asset!("assets/lib.css");

#[component]
pub fn Provider() -> Element {
    rsx! {
        document::Stylesheet { href: CSS }
    }
}

#[component]
pub fn Hello() -> Element {
    rsx! {
        p { class: "text", "Hello Salmon!" }
    }
}

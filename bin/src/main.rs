use dioxus::prelude::*;

fn main() {
    dioxus::launch(app);
}

fn app() -> Element {
    rsx! {
        lib::Provider {}
        lib::Hello {}
    }
}

use js_sys::Array;
use leptos::prelude::*;
use log::debug;
use wasm_app::{FromWorkerMessage, ToWorkerMessage};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::Closure;
use web_sys::{Blob, BlobPropertyBag, MessageEvent, Url, Worker, window};

fn worker_new(name: &str) -> Worker {
    let origin = window()
        .expect("window to be available")
        .location()
        .origin()
        .expect("origin to be available");

    let pathname = window()
        .expect("window to be available")
        .location()
        .pathname()
        .expect("pathname to be available");

    let script = Array::new();
    script.push(
        &format!(r#"importScripts("{origin}{pathname}{name}.js");wasm_bindgen("{origin}{pathname}{name}_bg.wasm");"#)
            .into(),
    );

    let blob_type = BlobPropertyBag::new();
    blob_type.set_type("text/javascript");
    let blob = Blob::new_with_str_sequence_and_options(&script, &blob_type)
        .expect("blob creation succeeds");

    let url = Url::create_object_url_with_blob(&blob).expect("url creation succeeds");

    Worker::new(&url).expect("failed to spawn worker")
}

#[component]
fn App() -> impl IntoView {
    let src = include_str!("../../../mandel.cl");
    let (src, set_src) = signal(src.to_string());
    let (result, set_result) = signal("".to_string());

    let worker = worker_new("worker");

    debug!("APP");

    let onmessage = Closure::wrap(Box::new(move |msg: MessageEvent| {
        let msg: FromWorkerMessage = serde_wasm_bindgen::from_value(msg.data())
            .expect("Message from worker to be well formed");

        match msg {
            FromWorkerMessage::WorkerReady => {
                debug!("APP: Worker Ready");
            }
            FromWorkerMessage::Stdout(txt) => {
                set_result.update(|x| {
                    x.push_str(&txt);
                });
            }
            FromWorkerMessage::DebugProcessedSexp(_txt) => {
                // set_result.update(|x| {
                //     x.push_str(&format!("IN: {}\n", txt));
                // });
            }
            FromWorkerMessage::DebugSexpResult(_txt) => {
                // set_result.update(|x| {
                //     x.push_str(&format!("OUT: {}\n", txt));
                // });
            }
        }
    }) as Box<dyn Fn(MessageEvent)>);
    worker.set_onmessage(Some(onmessage.as_ref().unchecked_ref()));
    onmessage.forget();

    let worker_clone = worker.clone();

    view! {
        <h1>My Little Lisp</h1>
        <h2>Input</h2>
        <p>
        <textarea
            rows=25 cols=80
            on:input:target=move |ev| {
                set_src.set(ev.target().value());
            }

            prop:value=src
        />
        </p>

        <button on:click=move |_| {
            // run_lisp(&src.get(), set_result)
            let msg = ToWorkerMessage::Source(src.get());
            let msg = serde_wasm_bindgen::to_value(&msg).unwrap();
            worker_clone
                .post_message(&msg)
                .expect("Sending message to Worker to succeed");

            }>RUN</button>
        <h2>Output</h2>
        <p>
        <textarea
            rows=25 cols=80
            readonly
            prop:value=result
        />
        </p>
    }
}

fn main() {
    _ = console_log::init_with_level(log::Level::Debug);
    console_error_panic_hook::set_once();

    leptos::mount::mount_to_body(|| view! {<App/>});
}

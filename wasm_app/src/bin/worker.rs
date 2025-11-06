// use js_sys::Array;
use log::debug;
use wasm_app::{FromWorkerMessage, ToWorkerMessage};
use wasm_bindgen::{JsCast, prelude::*};
use web_sys::{DedicatedWorkerGlobalScope, MessageEvent};

use lib_lisp::{
    interpreter::{Environment, eval_s_exp},
    parser::Parser,
    scanner::Scanner,
    serializer::LispSerializer,
};
use std::cell::RefCell;
use wasm_bindgen::prelude::Closure;

fn send_message(scope: &DedicatedWorkerGlobalScope, message: FromWorkerMessage) {
    let msg = serde_wasm_bindgen::to_value(&message).unwrap();
    scope
        .post_message(&msg)
        .expect("Sending message to application to succeed");
}

struct MessageSendingWriter {
    output: DedicatedWorkerGlobalScope,
}

impl std::io::Write for MessageSendingWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let ascii = String::from_utf8_lossy(buf);
        let msg = FromWorkerMessage::Stdout(ascii.to_string());
        send_message(&self.output, msg);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn main() {
    console_error_panic_hook::set_once();
    _ = console_log::init_with_level(log::Level::Debug);

    debug!("Worker Loaded");

    let environment = Environment::new_root();

    let scope = DedicatedWorkerGlobalScope::from(JsValue::from(js_sys::global()));

    environment.set_print_output(std::rc::Rc::new(RefCell::new(MessageSendingWriter {
        output: scope.clone(),
    })));

    let scope_clone = scope.clone();
    let onmessage = Closure::wrap(Box::new(move |msg: MessageEvent| {
        debug!("got message");
        let msg: ToWorkerMessage = serde_wasm_bindgen::from_value(msg.data())
            .expect("Message from application to be well formed");

        match msg {
            ToWorkerMessage::Source(text) => {
                let scanner = Scanner::new(text.bytes().map(|x| x as char));
                let parser = Parser::new(scanner);

                let count = parser
                    .inspect(|x| {
                        if true {
                            let buf: Vec<u8> = Vec::new();
                            let mut ser = LispSerializer::new(buf, true);
                            x.visit(&mut ser).unwrap();
                            let buf = ser.get_writer();
                            let ascii = String::from_utf8_lossy(&buf);
                            send_message(
                                &scope_clone,
                                FromWorkerMessage::DebugProcessedSexp(ascii.to_string()),
                            );
                            debug!("IN: {}", ascii);
                        }
                    })
                    .inspect(|x| {
                        let result = eval_s_exp(&environment, &x).unwrap();
                        if true {
                            let buf: Vec<u8> = Vec::new();
                            let mut ser = LispSerializer::new(buf, true);
                            result.visit(&mut ser).unwrap();
                            let buf = ser.get_writer();
                            let ascii = String::from_utf8_lossy(&buf);
                            send_message(
                                &scope_clone,
                                FromWorkerMessage::DebugSexpResult(ascii.to_string()),
                            );
                            debug!("OUT: {}", ascii);
                        }
                    })
                    .count();
                debug!("Count: {:?}", count);
            }
        }
    }) as Box<dyn Fn(MessageEvent)>);
    scope.set_onmessage(Some(onmessage.as_ref().unchecked_ref()));
    onmessage.forget();

    let msg = FromWorkerMessage::WorkerReady;
    let msg = serde_wasm_bindgen::to_value(&msg).unwrap();
    scope
        .post_message(&msg)
        .expect("Sending message to Worker to succeed");
}

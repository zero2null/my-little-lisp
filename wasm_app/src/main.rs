use std::cell::RefCell;

use leptos::prelude::*;
use lib_lisp::{
    interpreter::{Environment, eval_s_exp},
    parser::Parser,
    scanner::Scanner,
    serializer::LispSerializer,
};
use log::debug;

struct SignalWriter {
    output: WriteSignal<String>,
}

impl std::io::Write for SignalWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let ascii = String::from_utf8_lossy(buf);
        let ascii = dbg!(ascii);
        self.output.update(|x| {
            x.push_str(&ascii);
            x.push('\n');
        });
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn run_lisp(src: &str, output: WriteSignal<String>) {
    let scanner = Scanner::new(src.bytes().map(|x| x as char));
    let parser = Parser::new(scanner);

    let environment = Environment::new_root();

    environment.set_print_output(std::rc::Rc::new(RefCell::new(SignalWriter { output })));

    let count = parser
        .inspect(|x| {
            if true {
                let buf: Vec<u8> = Vec::new();
                let mut ser = LispSerializer::new(buf, true);
                x.visit(&mut ser).unwrap();
                let buf = ser.get_writer();
                let ascii = String::from_utf8_lossy(&buf);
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
                debug!("OUT: {}", ascii);
                output.update(|x| {
                    x.push_str(&ascii);
                    x.push('\n');
                });
            }
        })
        .count();
    debug!("Count: {:?}", count);
}

#[component]
fn App() -> impl IntoView {
    let (src, set_src) = signal("(+ 1 2)\n(print \"Hallo Welt\")".to_string());
    let (result, set_result) = signal("".to_string());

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

        <button on:click=move |_| { run_lisp(&src.get(), set_result) }>RUN</button>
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

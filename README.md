# My Little Lisp
Minimal Lisp Interpreter written in Rust, supporting a subset of Common Lisp features.

## Features
- **Data Types:** Integers, Strings
- **Arithmetic:** `+`, `-`, `*`, `/`
- **Comparisons:** `<`, `>`, `<=`, `>=`
- **Special Forms:** `cons`, `car`, `cdr`, `defun`, `defvar`, `setf`, `return-from`, `let`, `progn`, `if`, `loop`, `while`
- **I/O:** Basic `print` to stdout

## Demo
A [WASM build](https://zero2null.github.io/my-little-lisp/) is available.

*Development status: Paused after implementing a Mandelbrot set calculator:*
```
❯ cargo run -- mandel.cl
   Compiling my-little-lisp v0.1.0 (/home/simon/Projects/my-little-lisp)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.69s
     Running `target/debug/my-little-lisp mandel.cl`

                                    0000
                                    0000
                              0  0000000000
                              00000000000000000
                            0000000000000000000
                           000000000000000000000
                 0000000  0000000000000000000000
                000000000 0000000000000000000000
     0    000000000000000000000000000000000000
                000000000 0000000000000000000000
                 0000000  0000000000000000000000
                           000000000000000000000
                            0000000000000000000
                              00000000000000000
                              0  0000000000
                                    0000
                                    0000


Processed 11 elements.
```

# My Little Lisp

A very simple and minimalist Lisp interpreter written in Rust. It is supposed to support some arbitrary subset of common Lisp.

So far it supports:
- Numeric (int) and string as elementary data types
- Some numeric operations: `+`, `-`, `*`, `/`
- Numeric comparison: `<`, `>`, `<=`, `>=`
- Some special forms: `cons`, `car`, `cdr`, `defun`, `defvar`, `setf`, `retunr-form`, `let`, `progn`, `if`, `loop`, `while`
- A very simple `print` to write strings to stdout.

However I stopped working when I was able to run a simple program for calculating a Mandelbrot set.:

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

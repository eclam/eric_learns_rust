// Macros - expand regular code.
// `name!()`, `name![]` or `name!{}` invoke a macro

// `println!()` is a macro
fn main() {
    println!("{}", "Hello there!");
}
// Full Version of `println!()`
fn main() {
    use std::io::{self, Write};
    io::stdout().lock().write_all(b"Hello there!\n").unwrap();
}

// `panic!()`
// Stops execution w/ err msg, file name & line num of err
fn main() {
    panic!("This panics"); // output: thread 'main' panicked at 'This panics', src/main.rs:3:5
}

// Funcs that panic
// `Option` panics when nothing is init
fn main() {
    let o1: Option<i32> = Some(128);
    o1.unwrap(); // this is fine

    let o2: Option<i32> = None;
    o2.unwrap(); // this panics!
}

// output: thread 'main' panicked at 'called `Option::unwrap()` on a `None` value', src/libcore/option.rs:378:21
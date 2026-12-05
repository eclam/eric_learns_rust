// Enums
// `Option`` is not a `struct` - it's an `enum`, w/ 2 variants.
enum Option<T> {
    None,
    Some(T),
}
impl<T> Option<T> {
    fn unwrap(self) -> T {
        // enums variants can be used in patterns:
        match self {
            Self::Some(t) => t,
            Self::None => panic!(".unwrap() called on a None option"),
        }
    }
}
use self::Option::{None, Some};
fn main() {
    let o1: Option<i32> = Some(128);
    o1.unwrap(); // this is fine

    let o2: Option<i32> = None;
    o2.unwrap(); // this panics!
}
// output: thread 'main' panicked at '.unwrap() called on a None option', src/main.rs:11:27
// It also panics when unwrapped and containing an error.

// Result is also an enum
// Can contain something or an Error
// Panics when unwrapped containing error
enum Result<T, E> {
    Ok(T),
    Err(E),
}


// Unwrap can be used to break out of functions when encountering an error
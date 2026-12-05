// Ownership & Reference Types
/*
- when we pass variables into a function, the variable is essentially used up bc the function takes ownership of variable
- to prevent the deallocation of a variable, use a reference to a string before passing into function
- view variables as if they're 1-time use objects
- references are immutable
 */

// WARNING: cannot make multiple mutable references
fn main() {
    let mut v:i32 = 45;
    change_var(v: &mut i32)
}
fn change_var(some_num: &i32) {
    change_var = 67;
}

// - there are "owned" and "non-owned" variants

// Strings: String is owned, &str is a reference.
// Paths: PathBuf is owned, &Path is a reference.
// Collections: Vec<T> is owned, &[T] is a reference.

// Slices
// - Refs to multiple contiguous elements
// can borrow a slice of a vector
fn main() {
    let v = vec![1, 2, 3, 4, 5];
    let v2 = &v[2..4];
    println!("v2 = {:?}", v2); // output: v2 = [3, 4]
}

// `..` (Operator Overloading)
// indexing operator (`foo[index]``) is overloaded w/ Index & IndexMut traits
// `..` syntax is just range literals (Ranges are just few structs defined in stdlib)
// can be open-ended & their rightmost bound can be inclusive if preceded by `=`
fn main() { // This example is an iterator
    // 0 or greater
    println!("{:?}", (0..).contains(&100)); // true

    // strictly less than 20
    println!("{:?}", (..20).contains(&20)); // false

    // 20 or less than 20
    println!("{:?}", (..=20).contains(&20)); // true

    // only 3, 4, 5
    println!("{:?}", (3..6).contains(&4)); // true
}

// Borrowing rules & slices
fn tail(s: &[u8]) -> &[u8] {
    &s[1..]
}
fn main() {
    let x = &[1, 2, 3, 4, 5];
    let y = tail(x);
    println!("y = {:?}", y);
}
// same as above
fn tail<'a>(s: &'a [u8]) -> &'a [u8] {
    &s[1..]
}
// This is also legal only bc [1, 2, 3, 4, 5] is a 'static array.
fn main() {
    let y = {
        let x = &[1, 2, 3, 4, 5];
        tail(x)
    };
    println!("y = {:?}", y);
}
// Illegal bc vector is heap-alloced & has non-'static lifetime
fn main() {
    let y = {
        let v = vec![1, 2, 3, 4, 5];
        tail(&v)
        // error: `v` does not live long enough
    };
    println!("y = {:?}", y);
}

// String slices (`&str`)
// `&str` vals are slices
fn file_ext(name: &str) -> Option<&str> {
    // this does not create a new string - it returns
    // a slice of the argument.
    name.split(".").last()
}
fn main() {
    let name = "Read me. Or don't.txt";
    if let Some(ext) = file_ext(name) {
        println!("file extension: {}", ext);
    } else {
        println!("no file extension");
    }
}

// borrow rules apply here too
fn main() {
    let ext = {
        let name = String::from("Read me. Or don't.txt");
        file_ext(&name).unwrap_or("")
        // error: `name` does not live long enough
    };
    println!("extension: {:?}", ext);
}

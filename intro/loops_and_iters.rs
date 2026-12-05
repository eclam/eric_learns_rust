// Loops & Iterators

fn main() {
    for i in vec![52, 49, 21] {
        println!("I like the number {}", i);
    }
}

fn main() {
    for i in &[52, 49, 21] {
        println!("I like the number {}", i);
    }
}
// output:
// I like the number 52
// I like the number 49
// I like the number 21

fn main() {
    // note: `&str` also has a `.bytes()` iterator.
    // Rust's `char` type is a "Unicode scalar value"
    for c in "rust".chars() {
        println!("Give me a {}", c);
    }
}
// output:
// Give me a r
// Give me a u
// Give me a s
// Give me a t

// Even if iter items are filtered, mapped & flattened:
fn main() {
    for c in "SuRPRISE INbOUND"
        .chars()
        .filter(|c| c.is_lowercase())
        .flat_map(|c| c.to_uppercase()) {
        print!("{}", c);
    }
    println!();
}

// output: UB

// `..` (Operator Overloading)
// indexing operator (`foo[index]``) is overloaded w/ Index & IndexMut traits
// `..` syntax is just range literals (Ranges are just few structs defined in stdlib)
// can be open-ended & their rightmost bound can be inclusive if preceded by `=`
fn main() {
    // This example is an iterator
    // 0 or greater
    println!("{:?}", (0..).contains(&100)); // true

    // strictly less than 20
    println!("{:?}", (..20).contains(&20)); // false

    // 20 or less than 20
    println!("{:?}", (..=20).contains(&20)); // true

    // only 3, 4, 5
    println!("{:?}", (3..6).contains(&4)); // true
}

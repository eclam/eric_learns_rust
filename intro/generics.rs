// Generics
// - similar to `Templates` in C++
fn foobar<T>(arg: T) {
    // do something with `arg`
}
// can have multiple type params instead of concrete types
fn foobar<L, R>(left: L, right: R) {
    // do something with `left` and `right`
}

// Type Parameter constraints (traits bounds)
// - Type params usually have constraints
// - simplest constraints are just trait names
fn print<T: Display>(value: T) {
    println!("value = {}", value);
}
fn print<T: Debug>(value: T) {
    println!("value = {:?}", value);
}
// Longer syntax for type parameter constraints
fn print<T>(value: T)
where
    T: Display,
{
    println!("value = {}", value);
}

// constraints can be more complicated
// Can require multiple types
use std::fmt::Debug;
fn compare<T>(left: T, right: T)
where
    T: Debug + PartialEq,
{
    println!("{:?} {} {:?}", left, if left == right { "==" } else { "!=" }, right);
}
fn main() {
    compare("tea", "coffee");
    // prints: "tea" != "coffee"
}


// Monomorphization
// Generic functions aka namespaces => containing an inf of funcs w/ diff concrete types
fn main() {
    use std::any::type_name;
    println!("{}", type_name::<i32>()); // prints "i32"
    println!("{}", type_name::<(f64, char)>()); // prints "(f64, char)"
}

// Generic Structs
struct Pair<T> {
    a: T,
    b: T,
}

fn print_type_name<T>(_val: &T) {
    println!("{}", std::any::type_name::<T>());
}

fn main() {
    let p1 = Pair { a: 3, b: 9 };
    let p2 = Pair { a: true, b: false };
    print_type_name(&p1); // prints "Pair<i32>"
    print_type_name(&p2); // prints "Pair<bool>"
}

// Example: Vec<T> ==> Std lib type `Vec`(heap alloc arr) is generic
fn main() {
    let mut v1 = Vec::new();
    v1.push(1);
    let mut v2 = Vec::new();
    v2.push(false);
    print_type_name(&v1); // prints "Vec<i32>"
    print_type_name(&v2); // prints "Vec<bool>"
}
// macro version of Vec
fn main() {
    let v1 = vec![1, 2, 3];
    let v2 = vec![true, false, true];
    print_type_name(&v1); // prints "Vec<i32>"
    print_type_name(&v2); // prints "Vec<bool>"
}
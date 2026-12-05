// Function Types & Closures
// - Closures are just functions of type `Fn`, `FnMut` or `FnOnce` w/ some captured context

// their parameters are a comma-separated list of names within a pair of pipes (|)
//  They dont need curly braces, unless you want to have multiple statements
fn for_each_planet<F>(f: F) where F: Fn(&'static str) {
    f("Earth");
    f("Mars");
    f("Jupiter");
}
fn main() {
    for_each_planet(|planet| println!("Hello, {}", planet));
    // prints:
    // Hello, Earth
    // Hello, Mars
    // Hello, Jupiter
}

// Borrow rule applies to them as well
fn for_each_planet<F>(f: F) where F: Fn(&'static str) {
    f("Earth");
    f("Mars");
    f("Jupiter");
}
fn main() {
    let greeting = String::from("Good to see you");
    for_each_planet(|planet| println!("{}, {}", greeting, planet));
    // our closure borrows `greeting`, so it cannot outlive it
}

// i.e. this does not work:
fn for_each_planet<F>(f: F) where F: Fn(&'static str) + 'static {
    // `F` must now have "'static" lifetime
    f("Earth");
    f("Mars");
    f("Jupiter");
}
fn main() {
    let greeting = String::from("Good to see you");
    for_each_planet(|planet| println!("{}, {}", greeting, planet));
    // error: closure may outlive the current function, but it borrows
    // `greeting`, which is owned by the current function
}

// This would:
fn main() {
    let greeting = String::from("You're doing great");
    for_each_planet(move |planet| println!("{}, {}", greeting, planet));
    // `greeting` is no longer borrowed, it is *moved* into
    // the closure.
}

// `FnMut` and borrowing rules
// - need to be mutably borrowed to be called
// - can only be called once at a time

// This is legal
fn foobar<F>(f: F) where F: Fn(i32) -> i32 {
    println!("{}", f(f(2)));
}
fn main() {
    foobar(|x| x * 2);
}
// output: 8

// NOT LEGAL
fn foobar<F>(mut f: F) where F: FnMut(i32) -> i32 {
    println!("{}", f(f(2)));
    // error: cannot borrow `f` as mutable more than once at a time
}
fn main() {
    foobar(|x| x * 2);
}

// legal
fn foobar<F>(mut f: F) where F: FnMut(i32) -> i32 {
    let tmp = f(2);
    println!("{}", f(tmp));
}
fn main() {
    foobar(|x| x * 2);
}
// output: 8

// `FnMut` exists bc some closures mutably borrow local vars:
fn foobar<F>(mut f: F) where F: FnMut(i32) -> i32 {
    let tmp = f(2);
    println!("{}", f(tmp));
}
fn main() {
    let mut acc = 2;
    foobar(|x| {
        acc += 1;
        x * acc
    });
}
// output: 24

// Those closures cannot be passed to funcs expecting `Fn`:
fn foobar<F>(f: F) where F: Fn(i32) -> i32 {
    println!("{}", f(f(2)));
}
fn main() {
    let mut acc = 2;
    foobar(|x| {
        acc += 1;
        // error: cannot assign to `acc`, as it is a
        // captured variable in a `Fn` closure.
        // the compiler suggests "changing foobar
        // to accept closures that implement `FnMut`"
        x * acc
    });
}

// `FnOnce` closures can only be called once.
// exist bc some closure move out vars that have been moved when captured:
fn foobar<F>(f: F) where F: FnOnce() -> String {
    println!("{}", f());
}
fn main() {
    let s = String::from("alright");
    foobar(move || s);
    // `s` was moved into our closure, and our
    // closures moves it to the caller by returning
    // it. Remember that `String` is not `Copy`.
}

// enforced naturally, as `FnOnce` closures need to be moved in order to be called
// ILLEGALS:
fn foobar<F>(f: F) where F: FnOnce() -> String {
    println!("{}", f());
    println!("{}", f());
    // error: use of moved value: `f`
}
fn main() {
    let s = String::from("alright");
    foobar(move || s);
    foobar(move || s);
    // use of moved value: `s`
}

// This is legal:
fn main() {
    let s = String::from("alright");
    foobar(|| s.clone());
    foobar(|| s.clone());
}

// Closure w/ 2 args
fn foobar<F>(x: i32, y: i32, is_greater: F) where F: Fn(i32, i32) -> bool {
    let (greater, smaller) = if is_greater(x, y) { (x, y) } else { (y, x) };
    println!("{} is greater than {}", greater, smaller);
}
fn main() {
    foobar(32, 64, |x, y| x > y);
}

// closure that ignores args
fn main() {
    foobar(32, 64, |_, _| panic!("Comparing is futile!"));
}

// troublesome closure
fn countdown<F>(count: usize, tick: F) where F: Fn(usize) {
    for i in (1..=count).rev() {
        tick(i);
    }
}

fn main() {
    countdown(3, |i| println!("tick {}...", i));
}

// output:
// tick 3...
// tick 2...
// tick 1...


// Returning Closures
fn make_tester(answer: String) -> impl Fn(&str) -> bool {
    move |challenge| {
        challenge == answer
    }
}

fn main() {
    // you can use `.into()` to perform conversions
    // between various types, here `&'static str` and `String`
    let test = make_tester("hunter2".into());
    println!("{}", test("******"));
    println!("{}", test("hunter2"));
}

// Capturing into a closure
// can move reference to some funcs args into a closure it returns
fn make_tester<'a>(answer: &'a str) -> impl Fn(&str) -> bool + 'a {
    move |challenge| {
        challenge == answer
    }
}
fn main() {
    let test = make_tester("hunter2");
    println!("{}", test("*******"));
    println!("{}", test("hunter2"));
}
// output:
// false
// true

// Or w/ elided lifetimes
fn make_tester(answer: &str) -> impl Fn(&str) -> bool + '_ {
    move |challenge| {
        challenge == answer
    }
}
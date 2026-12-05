// Lifetimes
// variables have bindings called `lifetime`
fn main() {
    // `x` doesn't exist yet
    {
        let x = 42; // `x` starts existing
        println!("x = {}", x);
        // `x` stops existing
    }
    // `x` no longer exists
}

// References also have life times too
fn main() {
    // `x` doesn't exist yet
    {
        let x = 42; // `x` starts existing
        let x_ref = &x; // `x_ref` starts existing - it borrows `x`
        println!("x_ref = {}", x_ref);
        // `x_ref` stops existing
        // `x` stops existing
    }
    // `x` no longer exists
}

// lifetime of a ref cannot exceed lifetime of variable binding it borrows
fn main() {
    let x_ref = {
        let x = 42;
        &x
    };
    println!("x_ref = {}", x_ref);
    // error: `x` does not live long enough
}

// lifetime example
fn example1() {
    let r;
    {
        let x = 42;
        r = &x;
    }
    println!("{}", *r); // Errors out bc r is out of scope. if line removed, is valid bc `r` lifetime is only in {}
    // lifetime of r only exists in {} and not outside due to initilization
}

// lifetime example 2
fn example2() {
    let foo = 69;
    let mut r;

    {
        let x = 42;
        r = &x;
        println!("{}", *r); // lifetime of 1st ver of `r` ends after this
    }

    r = &foo; // lifetime of 2nd ver of `r` starts here
    println!("{}", *r);
}

fn example2_alt() {
    let foo = 69;
    let mut r;

    {
        let x = 42;
        r = &foo; // Valid lifetime bc foo is outside of {}
        println!("{}", *r);
    }

    println!("{}", *r);
}

/*
- thinking of lifetimes this way is easier:
    - "what can the reference point to"
 */
fn longest<'a>(s1: &'a str, s2: &'a str) -> &'a str {}
fn main() {
    let x: &'x str = "hi";
    let y: &'y str = "hello";
    let z: &'z str = "hey";

    let l1: &'l1 str = longest(x, y);
    let l2: &'l2 str = longest(l1, z);

    // For this example, x,y subset l1
    // then => l1,z subset l2
}

// can have certain lifetimes outlive other ones
fn longest<'s1, 's2, 'out>(s1: &'s1 str, s2: &'s2 str) -> &'out str
where 's1: 'out, 's2,'out
{
    if s1.len() > s2.len() {
        s1
    }
    else {
        s2
    }
}
// Previous code is the same as this bc of subtyping & variants:
fn longest<'a>(s1: &'a str, s2: &'a str) -> &'a str
{
    if s1.len() > s2.len() {
        s1
    }
    else {
        s2
    }
}


// Borrowing Rules

// Borrowing rules - 1+ immutable borrows XOR one mutable borrow
// variable binding can be immutably borrowed multiple times
fn main() {
    let x = 42;
    let x_ref1 = &x;
    let x_ref2 = &x;
    let x_ref3 = &x;
    println!("{} {} {}", x_ref1, x_ref2, x_ref3);
}

// while borrowed, variable cannot be mutated
fn main() {
    let mut x = 42;
    let x_ref = &x;
    x = 13;
    println!("x_ref = {}", x_ref);
    // error: cannot assign to `x` because it is borrowed
}

// while immutably borrowed, variable cannot be mutably borrowed
fn main() {
    let mut x = 42;
    let x_ref1 = &x;
    let x_ref2 = &mut x;
    // error: cannot borrow `x` as mutable because it is also borrowed as immutable
    println!("x_ref1 = {}", x_ref1);
}

// Function generics over lifetimes
// Refs in func args also have lifetimes
fn print(x: &i32) {
    // `x` is borrowed (from the outside) for the
    // entire time this function is called.
}

// Functions w/ ref args can be called w/ borrows that have diff lifetimes
// => All funcs that take refs are generic
// => Lifetimes are generic parameters
fn print(x: &i32) {} // elided (non-named) lifetimes
fn print<'a>(x: &'a i32) {} // named lifetimes

// Allows for returning refs whose lifetime depends on lifetime of args
struct Number {
    value: i32,
}
fn number_value<'a>(num: &'a Number) -> &'a i32 {
    &num.value
}
fn main() {
    let n = Number { value: 47 };
    let v = number_value(&n);
    // `v` borrows `n` (immutably), thus: `v` cannot outlive `n`.
    // While `v` exists, `n` cannot be mutably borrowed, mutated, moved, etc.
}

// Lifetime Elision
// single input lifetime, it doesn't need to be named, and everything has the same lifetime
// ==> the 2 funcs below are equivalent:
fn number_value<'a>(num: &'a Number) -> &'a i32 {
    &num.value
}
fn number_value(num: &Number) -> &i32 {
    &num.value
}

// Structs Generic over lifetimes
// can be generic over lifetimes
// ==> allows them to hold refs
struct NumRef<'a> {
    x: &'a i32,
}
fn main() {
    let x: i32 = 99;
    let x_ref = NumRef { x: &x };
    // `x_ref` cannot outlive `x`, etc.
}

// same code but w/ additional func
struct NumRef<'a> {
    x: &'a i32,
}
fn as_num_ref<'a>(x: &'a i32) -> NumRef<'a> {
    NumRef { x: &x }
}
fn main() {
    let x: i32 = 99;
    let x_ref = as_num_ref(&x);
    // `x_ref` cannot outlive `x`, etc.
}

// same code but w/ "elided" lifetimes
struct NumRef<'a> {
    x: &'a i32,
}
fn as_num_ref(x: &i32) -> NumRef<'_> {
    NumRef { x: &x }
}
fn main() {
    let x: i32 = 99;
    let x_ref = as_num_ref(&x);
    // `x_ref` cannot outlive `x`, etc.
}

// Implementations generic over lifetimes
// `impl` blocks can be generic over lifetimes too
impl<'a> NumRef<'a> {
    fn as_i32_ref(&'a self) -> &'a i32 {
        self.x
    }
}
fn main() {
    let x: i32 = 99;
    let x_num_ref = NumRef { x: &x };
    let x_i32_ref = x_num_ref.as_i32_ref();
    // neither ref can outlive `x`
}

// But you can do elision (“to elide”) there too:
impl<'a> NumRef<'a> {
    fn as_i32_ref(&self) -> &i32 {
        self.x
    }
}
// can elide even harder if u never need name
impl NumRef<'_> {
    fn as_i32_ref(&self) -> &i32 {
        self.x
    }
}

// the ` 'static ` lifetime
// Special lifetime called: ` 'static `
// valid for entire program's lifetime
struct Person {
    name: &'static str,
}
fn main() {
    let p = Person {
        name: "fasterthanlime",
    };
}

// Refs to `String` are not static
struct Person {
    name: &'static str,
}
fn main() {
    let name = format!("fasterthan{}", "lime"); // of type str
    let p = Person { name: &name };
    // error: `name` does not live long enough
}

// To store a non-'static str in struct `Person`:
// A) be generic over a lifetime
struct Person<'a> {
    name: &'a str,
}

fn main() {
    let name = format!("fasterthan{}", "lime");
    let p = Person { name: &name };
    // `p` cannot outlive `name`
}
// B) take ownership of str
struct Person {
    name: String,
}
fn main() {
    let name = format!("fasterthan{}", "lime");
    let p = Person { name: name };
    // `name` was moved into `p`, their lifetimes are no longer tied.
}

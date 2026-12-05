// Basic Variable Binding
let declare_x; // declare "x"
declare_x = 42; // assign 42 to "x"
let direct_var_delare = 42; // Default: i32
let declare_num_var_type: i32; // num types: i8, i16, i32, i64, i128, u8, u16, u32, u64, u128
declare_num_var_type = 42;
let declare_num_var_type_and_init: i32 = 42; // Declare type & set

// Example of what not to do
let err_possibility_uninit;
foobar(err_possibility_uninit); // error: borrow of possibly-uninitialized variable: `err_possibility_uninit`
err_possibility_uninit = 42;

// Legal
let legal_x_var;
legal_x_var = 42;
foobar(legal_x_var); // the type of `x` will be inferred from here

// To throwaway use "_"
let _ = 42; // does *nothing* bc 42 is a constant
let _ = get_thing(); // this calls `get_thing` but throws away its result
let _x = 42; // may use `_x` eventually, but code WIP -> use to get rid of compiler warning

/* Shadowing
- Redeclaring a var using `let` ensures var remains immutable
- using `shadowing_var` after line only refers to 2nd `shadowing_var`
- 1st `shadowing_var` still exists (but dropped when going out of scope), you can no longer refer to it.
 */
let shadowing_var = 13;
let shadowing_var = shadowing_var + 3;
let shadowing_var = shadowing_var.to_string(); // `shadowing_var` == "16" of type str

// Tuples
let tuple_var = ('a', 17);
tuple_var.0; // this is 'a'
tuple_var.1; // this is 17
let var_declare_tuple_with_type: (char, i32) = ('a', 17);

// Destructuring Tuples
// now, `destructured_tuple_some_char` is 'a', & `destructured_tuple_some_int` is 17
let (destructured_tuple_some_char, destructured_tuple_some_int) = ('a', 17);
// useful when function returns tuples
let (destructured_tuple_left, destructured_tuple_right) = slice.split_at(middle);
// Throwaway tuple
let (_, right) = slice.split_at(middle);

// Statements
// Like C++, use `;` to end line => code can span multiple lines
let x = 3;
let y = 5;
let z = y + x;
let x = vec![1, 2, 3, 4, 5, 6, 7, 8]
    .iter()
    .map(|x| x + 3)
    .fold(0, |x, y| x + y);

// Functions
// Void Function
fn greet() {
    println!("Hi there!");
}

// Declare Function Return Type
fn fair_dice_roll() -> i32 {
    4
}

// pair of `{}`` declares a block => has own scope
fn main() {
    // This prints "in", then "out"
    let x = "out";
    {
        // this is a different `x`
        let x = "in";
        println!("{}", x);
    }
    println!("{}", x);
}

// Expressions return said value (aka lambdas)
// Blocks are Expressions (aka lambdas)
// These are the same:
let x = 42;
let x = { 42 };

let x = {
    let y = 1; // first statement
    let z = 2; // second statement
    y + z // this is the *tail* - what the whole block will evaluate to
};
// These are the same
fn fair_dice_roll() -> i32 {
    return 4;
}
fn fair_dice_roll() -> i32 {
    4
}
// `if` condition can also be expressions
fn fair_dice_roll() -> i32 {
    if feeling_lucky { 6 } else { 4 }
}
// `match` (aka switch in other langs)
fn fair_dice_roll() -> i32 {
    match feeling_lucky {
        true => 6,
        false => 4,
    }
}

// Field Accessing
let field_accessing = (10, 20);
field_accessing.0; // this is 10
let amos_field = get_some_struct();
amos_field.nickname; // this is "fasterthanlime"
let nick = "fasterthanlime";
nick.len(); // this is 14

// Modules
// std is a crate (aka libraries)  | cmp is a module (aka src file) | min is a func
let least = std::cmp::min(3, 8); // this is 3
// Like other programming langs, import lib to use func name
use std::cmp::min;
let least = min(7, 1); // this is 1

// These are all the same
use std::cmp::min;
use std::cmp::max;
// Called `globs`
use std::cmp::{ min, max };
use std::{ cmp::min, cmp::max };
use std::cmp::*; // Imports everything
// Types are namespaces as well
let x = "amos".len(); // returns 4
let x = str::len("amos"); // returns 4

// LibStd prelude - primitive & non-primitive types are in scope by default
let vector_var = Vec::new(); // `Vec` is a regular struct, not primitive type
let vector_var = std::vec::Vec::new(); // exactly same code, but with *full* path to `Vec`
use std::prelude::v1::*; // works bc Rust inserts this at beginning of every module
// Which in turns re-exports a lot of symbols, like Vec, String, Option & Result

// Structs
struct Vec2 {
    x: f64, // 64-bit floating point, aka "double precision"
    y: f64,
}
let v1 = Vec2 { x: 1.0, y: 3.0 };
let v2 = Vec2 { y: 2.0, x: 4.0 }; // the order does not matter, only the names do
let v3 = Vec2 {
    x: 14.0,
    ..v2 // Shortcut to init vars from another struct. CANNOT BE FOLLOWED BY A COMMA
};
let v4 = Vec2 { ..v3 }; // rest of fields can mean all the fields
// Splitting Structs
let (left, right) = slice.split_at(middle); // Structs can be split like tuples
let v = Vec2 { x: 3.0, y: 6.0 };
let Vec2 { x1, y1 } = v; // `x1` is now 3.0, `y1` is now `6.0`
let Vec2 { x, .. } = v; // this throws away `v.y`

// Struct literal assignment shorthand
// Easy easy to quickly map args
let p = Person { name: name };
let p = Person { name }; // same as one above


// Patterns & Destructuring
struct Number {
    odd: bool,
    value: i32,
}
fn main() {
    let one = Number { odd: true, value: 1 };
    let two = Number { odd: false, value: 2 };
    print_number(one); // Prints - Odd number: 1
    print_number(two); // Prints - Even number: 2
}
fn print_number(n: Number) {
    if let Number { odd: true, value } = n {
        println!("Odd number: {}", value);
    } else if let Number { odd: false, value } = n {
        println!("Even number: {}", value);
    }
}
// `match`` arms are patterns - Same functionality as prev func
fn print_number(n: Number) {
    match n {
        Number { odd: true, value } => println!("Odd number: {}", value),
        Number { odd: false, value } => println!("Even number: {}", value),
    }
}
// `match` has to be exhaustive: >=1 arm needs to match
fn print_number(n: Number) {
    match n {
        Number { value: 1, .. } => println!("One"),
        Number { value: 2, .. } => println!("Two"),
        Number { value, .. } => println!("{}", value),
        // if that last arm didn't exist, we would get a compile-time error
    }
}
// if cant match -> use `_` as catch-all pattern
fn print_number(n: Number) {
    match n.value {
        1 => println!("One"),
        2 => println!("Two"),
        _ => println!("{}", n.value),
    }
}

// Methods
// Can Declare methods for structs
struct Number {
    odd: bool,
    value: i32,
}
impl Number {
    fn is_strictly_positive(self) -> bool {
        self.value > 0
    }
}
fn main() {
    let minus_two = Number {
        odd: false,
        value: -2,
    };
    println!("positive? {}", minus_two.is_strictly_positive()); // this prints "positive? false"
}

// Immutability
fn main() {
    let n = Number {
        odd: true,
        value: 17,
    };
    n.odd = false; // error: cannot assign to `n.odd`,
    // as `n` is not declared to be mutable
}
// cannot be assigned to
fn main() {
    let n = Number {
        odd: true,
        value: 17,
    };
    n = Number {
        odd: false,
        value: 22,
    }; // error: cannot assign twice to immutable variable `n`
}
// Makes var mutable
fn main() {
    let mut n = Number {
        odd: true,
        value: 17,
    };
    n.value = 19; // all good
}

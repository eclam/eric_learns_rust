
/* Traits
    - multiple types can have in common
 */
trait Signed {
    fn is_strictly_negative(self) -> bool;
}
/* (Traits) Orphan Rules
    - one of your traits on anyone’s type
    - anyone’s trait on one of your types
    - but not a foreign trait on a foreign type
 */
// a trait on our `type`
impl Signed for Number {
    fn is_strictly_negative(self) -> bool {
        self.value < 0
    }
}
fn main() {
    let n = Number { odd: false, value: -44 };
    println!("{}", n.is_strictly_negative()); // prints "true"
}
// Our trait on foreign type (primitive type, even)
impl Signed for i32 {
    fn is_strictly_negative(self) -> bool {
        self < 0
    }
}
fn main() {
    let n: i32 = -44;
    println!("{}", n.is_strictly_negative()); // prints "true"
}
// Foreign trait on our type
// the `Neg` trait is used to overload `-`, the
// unary minus operator.
impl std::ops::Neg for Number {
    type Output = Number;

    fn neg(self) -> Number {
        Number {
            value: -self.value,
            odd: self.odd,
        }
    }
}
fn main() {
    let n = Number { odd: true, value: 987 };
    let m = -n; // this is only possible because we implemented `Neg`
    println!("{}", m.value); // prints "-987"
}

// `Self` type
// `impl` block always for a type => inside that block, `Self` means that type
impl std::ops::Neg for Number {
    type Output = Self;

    fn neg(self) -> Self {
        Self {
            value: -self.value,
            odd: self.odd,
        }
    }
}

// Marker Traits
// - Some traits are markers
fn main() {
    let a: i32 = 15;
    let b = a; // `a` is copied
    let c = a; // `a` is copied again
}
// Also works
fn print_i32(x: i32) {
    println!("x = {}", x);
}
fn main() {
    let a: i32 = 15;
    print_i32(a); // `a` is copied
    print_i32(a); // `a` is copied again
}
// `Number` struct is not `Copy` => does not work
fn main() {
    let n = Number { odd: true, value: 51 };
    let m = n; // `n` is moved into `m`
    let o = n; // error: use of moved value: `n`
}
// Neither does this work
fn print_number(n: Number) {
    println!("{} number {}", if n.odd { "odd" } else { "even" }, n.value);
}
fn main() {
    let n = Number { odd: true, value: 51 };
    print_number(n); // `n` is moved
    print_number(n); // error: use of moved value: `n`
}

// works IF print_number takes immutable reference
fn print_number(n: &Number) {
    println!("{} number {}", if n.odd { "odd" } else { "even" }, n.value);
}
fn main() {
    let n = Number { odd: true, value: 51 };
    print_number(&n); // `n` is borrowed for the time of the call
    print_number(&n); // `n` is borrowed again
}
// It also works if funct takes mutable ref => only if var binding is also `mut``.
fn invert(n: &mut Number) {
    n.value = -n.value;
}
fn print_number(n: &Number) {
    println!("{} number {}", if n.odd { "odd" } else { "even" }, n.value);
}
fn main() {
    // this time, `n` is mutable
    let mut n = Number { odd: true, value: 51 };
    print_number(&n);
    invert(&mut n); // `n is borrowed mutably - everything is explicit
    print_number(&n);
}

// Trait Method Receivers
// can take self by ref or mut ref
impl std::clone::Clone for Number {
    fn clone(&self) -> Self {
        Self { ..*self }
    }
}
// When invoking trait methods, receiver is borrowed implicitly:
fn main() {
    let n = Number { odd: true, value: 51 };
    let mut m = n.clone();
    m.value += 100;

    print_number(&n);
    print_number(&m);
}
//these are equivalent:
let m = n.clone();
let m = std::clone::Clone::clone(&n);

// Marker traits like `Copy`` have no methods:
impl std::clone::Clone for Number { // note: `Copy` requires that `Clone` is implemented too
    fn clone(&self) -> Self {
        Self { ..*self }
    }
}
impl std::marker::Copy for Number {}

// Now clone can be used
fn main() {
    let n = Number { odd: true, value: 51 };
    let m = n.clone();
    let o = n.clone();
}

// `Number` values can no longer be moved
fn main() {
    let n = Number { odd: true, value: 51 };
    let m = n; // `m` is a copy of `n`
    let o = n; // same. `n` is neither moved nor borrowed.
}

// Some traits are common, can be implemented automatically by using `derive` attr
#[derive(Clone, Copy)] // this expands to `impl Clone for Number` and `impl Copy for Number` blocks.
struct Number {
    odd: bool,
    value: i32,
}

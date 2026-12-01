#![feature(deref_patterns)]
#![allow(incomplete_features)]

fn main() {
    let x = 123;
    let y = Some(x);
    let z = if let Some(zz) = y { zz } else { panic!() };
    assert!(x == z);
}

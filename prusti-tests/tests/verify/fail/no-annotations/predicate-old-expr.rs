#![feature(nll)]
#![feature(deref_patterns)]
#![allow(incomplete_features)]

use std::borrow::BorrowMut;

struct List {
    value: u32,
    next: Option<Box<List>>,
}

fn lookup(head: &List, index: usize) -> u32 {
    if index == 0 {
        head.value
    } else {
        match head.next {
            Some(deref!(ref tail)) => lookup(tail, index - 1),
            None => unreachable!() //~ERROR: might not hold
        }
    }
}

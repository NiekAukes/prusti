//! Example of linked list

#![feature(deref_patterns)]
#![allow(incomplete_features)]

enum List {
    Nil,
    Const {
        val: i32,
        next: Box<List>
    },
}

fn head(list: List) -> Option<i32> {
    match list {
        List::Nil => None,
        List::Const { val, next: deref!(next) } => Some(val),
    }
}

fn tail(list: List) -> Option<List> {
    match list {
        List::Nil => None,
        List::Const { val, next: deref!(next) } => Some(next),
    }
}

fn length(list: List) -> u32 {
    match list {
        List::Nil => 0,
        List::Const { val, next: deref!(next) } => 1 + length(next),
    }
}

fn last_value(list: List) -> Option<i32> {
    match list {
        List::Nil => None,
        List::Const { val, next: deref!(next) } => match last_value(next) {
            None => Some(val),
            Some(last) => Some(last),
        }
    }
}

fn empty_list(val: i32) -> List {
    List::Nil
}

fn singleton_list(val: i32) -> List {
    List::Const {
        val,
        next: Box::new(List::Nil)
    }
}

fn prepend(val: i32, list: List) -> List {
    List::Const {
        val,
        next: Box::new(list)
    }
}

fn append(new_val: i32, list: List) -> List {
    match list {
        List::Nil => List::Const {
            val: new_val,
            next: Box::new(List::Nil)
        },
        List::Const { val, next: deref!(next) } => List::Const {
            val: val,
            next: Box::new(append(new_val, next))
        },
    }
}

fn revert(list: List) -> List {
    match list {
        List::Nil => List::Nil,
        List::Const { val, next: deref!(next) } => append(val, revert(next))
    }
}

//! `needless_list_snapshot` fixture: a `snapshot()` that feeds one
//! `BindingList` operation — `len`, `is_empty`, `get(i).cloned()`,
//! `first().cloned()`, `into_iter`, or a `for` head — warns; a snapshot
//! bound to a `let`, mutated, returned, indexed, iterated by reference, or
//! read by any other method stays silent.

#![allow(unknown_lints)]
#![warn(needless_list_snapshot)]

use waterui::Identifiable;
use waterui::reactive::collection::BindingList as ReactiveList;

#[derive(Identifiable, Clone, Copy, PartialEq, Eq)]
struct Item(#[id] u32);

fn keep(list: &ReactiveList<Item>, take: bool) -> Vec<Item> {
    if take {
        // Silent — the snapshot is the return value.
        return list.snapshot();
    }
    Vec::new()
}

fn takes_ref(list: &ReactiveList<Item>) {
    // Fires — `len` reads through `&BindingList` the same way.
    let _ = list.snapshot().len();
    // Fires — `&BindingList` receivers spell the same `list.iter()`: the call
    // auto-refs and returns the owned iterator.
    for x in list.snapshot() {
        let _ = x;
    }
}

fn main() {
    let list = ReactiveList::from(vec![Item(1), Item(2), Item(3)]);

    // Fires — `len` is inherent on `BindingList`.
    let _ = list.snapshot().len();
    // Fires — `is_empty` too.
    let _ = list.snapshot().is_empty();
    // Fires — `get(i).cloned()` is `list.get(i)`.
    let _ = list.snapshot().get(1).cloned();
    // Fires — `first().cloned()` is `list.get(0)`.
    let _ = list.snapshot().first().cloned();
    // Fires — `into_iter` is `list.iter()`; both are `vec::IntoIter<T>`.
    let _ = list.snapshot().into_iter();
    // Fires — `for x in list.iter()`; `BindingList::iter` returns the owned
    // iterator, so the borrow ends at the call and the body may still
    // move or `&mut`-borrow the list.
    for x in list.snapshot() {
        let _ = x;
    }

    // Silent — `snapshot().iter()` yields `&T` where `BindingList::iter` yields
    // owned `T`; no rewrite is type-preserving.
    let _ = list.snapshot().iter();
    // Silent — a `let`-bound snapshot is a held copy, however it is read.
    let items = list.snapshot();
    let _ = items.len();
    // Silent — indexing panics where `get` returns `None`.
    let _ = list.snapshot()[0];
    // Silent — the snapshot is mutated.
    list.snapshot().retain(|x| x.0 > 1);
    // Silent — `contains` is not an operation `BindingList` exposes.
    let _ = list.snapshot().contains(&Item(2));
    // Silent — `get` without `.cloned()` borrows the snapshot.
    let _ = list.snapshot().get(1);
    // Silent — `first` without `.cloned()` too.
    let _ = list.snapshot().first();

    takes_ref(&list);
    let _ = keep(&list, true);
}

//! `list_in_scroll` fixture: a `List`/`ListBuilder` passed to `scroll`,
//! `scroll_horizontal`, or `ScrollView::new` — bare or under
//! `Metadata` modifiers — warns; stacks, `VStack::for_each`, a sizing wrapper,
//! and a `List` on its own stay silent.

use waterui::Identifiable;
use waterui::component::list::List;
use waterui::layout::scroll::Axis;
use waterui::prelude::*;
use waterui::reactive::collection::BindingList as ReactiveList;

#[derive(Identifiable, Clone)]
struct Item {
    #[id]
    id: u32,
}

fn main() {
    let items = ReactiveList::from(vec![Item { id: 1 }]);

    // Fires — a `List` is the scroll view's content.
    let _ = scroll(List::for_each(items.clone(), |_| text("a")));
    // Fires — `Metadata` modifiers (`.on_appear`) are layout-transparent, the
    // list underneath still scrolls itself.
    let _ = scroll(List::for_each(items.clone(), |_| text("a")).on_appear(|| {}));
    // Fires — `.editing(..)` trades the `List` for a `ListBuilder`.
    let _ = scroll(List::for_each(items.clone(), |_| text("a")).editing(false));
    // Fires — `scroll_horizontal` is the horizontal spelling.
    let _ = scroll_horizontal(List::content((|| text("a"),)));
    // Fires — `ScrollView::new(Axis::Vertical, ..)` is the constructor `scroll(..)` wraps.
    let _ = ScrollView::new(Axis::Vertical, List::for_each(items.clone(), |_| text("a")));
    // Fires — `ScrollView::new(Axis::Horizontal, ..)` likewise.
    let _ = ScrollView::new(
        Axis::Horizontal,
        List::for_each(items.clone(), |_| text("a")),
    );

    // Silent — a `VStack` does not scroll itself.
    let _ = scroll(vstack((text("a"), text("b"))));
    // Silent — `VStack::for_each` is the remedy inside a scroll view.
    let _ = scroll(VStack::for_each(items.clone(), |_| text("a")));
    // Silent — `.padding()` sizes the list; the case is different and stays
    // silent by decision.
    let _ = scroll(List::for_each(items.clone(), |_| text("a")).padding());
    // Silent — a `List` on its own scrolls itself.
    let _ = List::for_each(items, |_| text("a"));
}

use waterui::prelude::*;

fn main() {
    // Fires: the outer `AnyView::new` wraps a value that is already an
    // `AnyView`. The inner `AnyView::new` sits in a `V: View` parameter, so
    // `needless_anyview` reports that one separately.
    let _v: AnyView = AnyView::new(AnyView::new(text("a")));

    // Fires: `AnyView::new` wraps a value that is already an `AnyView`.
    let v: AnyView = AnyView::new(text("a"));
    let _ = AnyView::new(v);

    // Fires: the `match` arms are already `AnyView` values — the wrapper
    // around the `match` erases them a second time.
    let a: AnyView = AnyView::new(text("a"));
    let b: AnyView = AnyView::new(text("b"));
    let flag = true;
    let _ = AnyView::new(match flag {
        true => a,
        false => b,
    });

    // Silent: erasing a concrete view once, into an `AnyView` binding.
    let _v: AnyView = AnyView::new(text("a"));

    // Silent: `Vec<AnyView>` built from `AnyView::new` calls — each element
    // erases a concrete `Text`, not an `AnyView`.
    let views: Vec<AnyView> = [text("a"), text("b")]
        .into_iter()
        .map(AnyView::new)
        .collect();
    let _ = views.len();
}

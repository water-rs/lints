use waterui::handler::AnyViewBuilder;
use waterui::prelude::*;
use waterui::signal::IntoSignal;
use waterui::text::IntoText;

/// `.snapshot()` in a plain function is a legitimate read — the lint keys on the
/// callee's parameter bounds, so nothing here is flagged.
fn count_now(signal: &Computed<i32>) -> i32 {
    signal.snapshot()
}

/// A local type with an `IntoText` impl: a struct literal carrying a `.snapshot()`
/// field still reports.
struct Wrapped {
    value: String,
}

impl IntoText for Wrapped {
    fn into_text(self) -> Text {
        text(self.value)
    }
}

/// The bound is on the callee's parameter, so plain generic functions fire
/// the same way waterui's own constructors do.
fn takes_signal(value: impl IntoSignal<f32>) -> Computed<f32> {
    value.into_signal().computed()
}

fn takes_computed(value: impl IntoSignal<i32>) -> Computed<i32> {
    value.into_computed()
}

fn main() {
    let fade: Binding<f32> = binding(0.5_f32);
    let count: Binding<i32> = binding(3_i32);
    let name: Binding<String> = binding("hello".to_string());

    // Fires: `.snapshot()` snapshot passed to a parameter bound by `IntoSignalF32`.
    let _ = text("hello").opacity(fade.snapshot());
    // Fires: `Signal::get` through a `Computed`.
    let _ = text("hello").opacity(fade.computed().snapshot());
    // Fires: `.snapshot()` inside `format!` feeding `IntoText`.
    let _ = text(format!("{}", count.snapshot()));
    // Fires: `.snapshot()` inside a method call feeding `IntoText`.
    let _ = text(count.snapshot().to_string());
    // Fires: `.snapshot()` snapshot passed to a parameter bound by `IntoLabel`.
    let _ = button(name.snapshot());
    // Fires: `.snapshot()` through an `as` cast.
    let _ = text("hello").opacity(fade.snapshot() as f64);
    // Fires: `.snapshot()` through arithmetic.
    let _ = text("hello").opacity(fade.snapshot() * 2.0);
    // Fires: `.snapshot()` through `.into()`.
    let _ = text(Into::<String>::into(name.snapshot()));
    // Fires: `.snapshot()` inside a struct-literal field feeding `IntoText`.
    let _ = text(Wrapped {
        value: name.snapshot(),
    });
    // Fires: `.snapshot()` snapshot passed to a parameter bound by `IntoSignal`.
    let _ = takes_signal(fade.snapshot());
    // Fires: `.snapshot()` snapshot passed to a parameter bound by `IntoSignal`
    // and `.into_computed()` inside.
    let _ = takes_computed(count.snapshot());
    // Fires: `.snapshot()` snapshot passed to a parameter bound by `View`.
    let title = name.computed().map(text);
    let _ = AnyView::new(title.snapshot());
    // Fires: `.snapshot()` snapshot passed to a parameter bound by `ViewBuilder`.
    let builder = name.computed().map(|s| move || text(s.clone()));
    let _ = AnyViewBuilder::new(builder.snapshot());

    // Silent: `.snapshot()` inside a `.map` closure stays reactive.
    let fade_for_map = fade.clone();
    let _ = text("hello").opacity(fade.map(move |_| fade_for_map.snapshot()));
    // Silent: `.snapshot()` inside a plain function.
    let _ = count_now(&count.computed());
    // Silent: `text!` subscribes to `count` itself; its expansion's reads are
    // not the user's.
    let _ = AnyView::new(text!("{count}"));
    // Silent: `.snapshot()` inside a button handler is a one-shot read.
    let _ = button("increment")
        .action(|State(count): State<Binding<i32>>| {
            let n = count.snapshot();
            count.set(n + 1);
        })
        .state(&count);
    // Silent: an unrelated method named `.snapshot()` is not a signal read.
    struct Cache(f32);
    impl Cache {
        fn snapshot(&self) -> f32 {
            self.0
        }
    }
    let cache = Cache(0.5);
    let _ = text("hello").opacity(cache.snapshot());
    // Silent: no snapshot at all.
    let _ = text("hello").opacity(0.5);
}

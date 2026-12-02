use clippy_utils::higher::ForLoop;
use clippy_utils::source::snippet_with_applicability;
use rustc_errors::Applicability;
use rustc_hir::{Expr, ExprKind};
use rustc_lint::{LateContext, LateLintPass};
use rustc_lint_defs::declare_lint_pass;
use rustc_middle::ty::{Ty, TyKind, TypeckResults};
use rustc_span::sym;

use crate::diagnostics::span_lint_and_then;
use crate::list::snapshot_receiver;

declare_waterui_lint! {
    /// ### What it does
    ///
    /// Flags a `list.snapshot()` (`nami::reactive::collection::BindingList`)
    /// whose result feeds exactly one operation `BindingList` exposes itself:
    /// `.len()`, `.is_empty()`, `.get(i).cloned()`, `.first().cloned()`,
    /// `.into_iter()`, or a `for` loop head.
    ///
    /// ### Why is this bad?
    ///
    /// For the reads, `snapshot()` clones the whole vector to answer what
    /// `BindingList` answers directly — a length, one element — and the
    /// `BindingList` method is the spelling. For `into_iter` and a `for` head,
    /// `BindingList` iterates directly (`BindingList::iter` returns the same owned
    /// `vec::IntoIter<T>`), so writing out the snapshot is noise. A
    /// `let`-bound, mutated, returned, or otherwise retained snapshot is
    /// the reader holding a stable copy on purpose and stays silent.
    ///
    /// ### Example
    ///
    /// ```rust,ignore
    /// let n = items.snapshot().len();
    /// for item in items.snapshot() { .. }
    /// ```
    ///
    /// Use instead:
    ///
    /// ```rust,ignore
    /// let n = items.len();
    /// for item in items.iter() { .. }
    /// ```
    ///
    /// ### Known problems
    ///
    /// `snapshot().iter()` is not flagged: `[T]::iter` yields `&T` while
    /// `BindingList::iter` yields owned `T`, so no rewrite is type-preserving.
    pub NEEDLESS_LIST_SNAPSHOT,
    style,
    "a `snapshot()` consumed by an operation `BindingList` exposes directly"
}

declare_lint_pass!(NeedlessListSnapshot => [NEEDLESS_LIST_SNAPSHOT]);

const COPY_MESSAGE: &str =
    "this `snapshot` copies the list to read what `BindingList` exposes directly";
const ITER_MESSAGE: &str =
    "`BindingList` iterates directly; `snapshot()` before the loop is spelled out";
const SUGGESTION_LABEL: &str = "use the `BindingList` method";

/// `ty` is `Option<&T>` over an element — the shape `Vec::get`/`Vec::first`
/// hand `.cloned()`. A ranged `get` yields `Option<&[T]>`, which
/// `BindingList::get` cannot spell.
fn is_option_ref(cx: &LateContext<'_>, ty: Ty<'_>) -> bool {
    let TyKind::Adt(def, args) = ty.kind() else {
        return false;
    };
    cx.tcx.is_diagnostic_item(sym::Option, def.did())
        && matches!(
            args[0].expect_ty().kind(),
            TyKind::Ref(_, inner, _) if !inner.is_slice()
        )
}

/// `expr` is `x.snapshot().get(i)`/`x.snapshot().first()` returning
/// `Option<&T>` — returns `(x, index)` where `index` is `Some(arg)` for
/// `get` and `None` for `first`.
fn snapshot_option_ref<'hir>(
    cx: &LateContext<'hir>,
    typeck: &TypeckResults<'hir>,
    expr: &'hir Expr<'hir>,
) -> Option<(&'hir Expr<'hir>, Option<&'hir Expr<'hir>>)> {
    let ExprKind::MethodCall(segment, snapshot, args, _) = expr.kind else {
        return None;
    };
    let index = match segment.ident.name.as_str() {
        "first" if args.is_empty() => None,
        "get" => match args {
            [arg] => Some(arg),
            _ => return None,
        },
        _ => return None,
    };
    let list = snapshot_receiver(cx, typeck, snapshot)?;
    is_option_ref(cx, typeck.expr_ty(expr)).then_some((list, index))
}

/// Emits the lint on `expr` with `replacement` as the fix.
fn report(
    cx: &LateContext<'_>,
    expr: &Expr<'_>,
    message: &'static str,
    replacement: String,
    applicability: Applicability,
) {
    span_lint_and_then(cx, NEEDLESS_LIST_SNAPSHOT, expr.span, message, |diag| {
        diag.span_suggestion(expr.span, SUGGESTION_LABEL, replacement, applicability);
    });
}

impl<'tcx> LateLintPass<'tcx> for NeedlessListSnapshot {
    fn check_expr(&mut self, cx: &LateContext<'tcx>, expr: &'tcx Expr<'tcx>) {
        // A `for` loop desugars into a `match` under an expansion mark, so
        // it is recognized before the expansion guard; the head expression
        // keeps its written span.
        if let Some(for_loop) = ForLoop::hir(expr) {
            let typeck = cx.typeck_results();
            let Some(list) = snapshot_receiver(cx, typeck, for_loop.arg) else {
                return;
            };
            let mut applicability = Applicability::MachineApplicable;
            let list = snippet_with_applicability(cx, list.span, "..", &mut applicability);
            // `for x in list.iter()` for every receiver shape —
            // `BindingList::iter(&self)` returns the owned `vec::IntoIter<T>`,
            // so the borrow ends at the call and the body may still move,
            // reassign, or `&mut`-borrow the receiver. `&BindingList`/`&mut
            // BindingList` and `Rc<BindingList>` receivers auto-ref at the call, so
            // the same text applies.
            report(
                cx,
                for_loop.arg,
                ITER_MESSAGE,
                format!("{list}.iter()"),
                applicability,
            );
            return;
        }
        if expr.span.from_expansion() {
            return;
        }
        let typeck = cx.typeck_results();
        let ExprKind::MethodCall(segment, receiver, args, _) = expr.kind else {
            return;
        };
        let name = segment.ident.name.as_str();
        // `x.snapshot().get(i).cloned()` / `x.snapshot().first().cloned()` —
        // only the `.cloned()` turns the borrowed `Option<&T>` into the
        // `Option<T>` `BindingList::get` returns; a bare `get`/`first` reads
        // the snapshot by reference and stays silent.
        if name == "cloned" && args.is_empty() {
            let Some((list, index)) = snapshot_option_ref(cx, typeck, receiver) else {
                return;
            };
            let mut applicability = Applicability::MachineApplicable;
            let list = snippet_with_applicability(cx, list.span, "..", &mut applicability);
            let replacement = match index {
                Some(arg) => {
                    let arg = snippet_with_applicability(cx, arg.span, "..", &mut applicability);
                    format!("{list}.get({arg})")
                }
                None => format!("{list}.get(0)"),
            };
            report(cx, expr, COPY_MESSAGE, replacement, applicability);
            return;
        }
        let Some(list) = snapshot_receiver(cx, typeck, receiver) else {
            return;
        };
        let (method, message) = match name {
            "len" | "is_empty" if args.is_empty() => (name, COPY_MESSAGE),
            // `into_iter` is `vec::IntoIter<T>` either way, and `iter()` is
            // the `BindingList` spelling. `snapshot().iter()` stays silent —
            // `[T]::iter` yields `&T` while `BindingList::iter` yields `T`.
            "into_iter" if args.is_empty() => ("iter", ITER_MESSAGE),
            _ => return,
        };
        let mut applicability = Applicability::MachineApplicable;
        let list = snippet_with_applicability(cx, list.span, "..", &mut applicability);
        report(
            cx,
            expr,
            message,
            format!("{list}.{method}()"),
            applicability,
        );
    }
}

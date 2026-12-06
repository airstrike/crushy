use crushy_utils::diagnostics::{span_lint_and_help, span_lint_and_sugg};
use crushy_utils::sym;
use rustc_errors::Applicability;
use rustc_hir::def::{CtorOf, DefKind, Res};
use rustc_hir::{Expr, ExprKind, QPath};
use rustc_lint::{LateContext, LateLintPass, LintContext};
use rustc_session::declare_lint_pass;
use rustc_span::{Span, Symbol};

declare_crushy_lint! {
    /// ### What it does
    /// Flags iced's `Length::Fill` when passed as a call argument (e.g.
    /// `.width(Length::Fill)`). Only `iced_core::Length` (also reached as
    /// `iced::Length`) counts; other types named `Length` and macro output are
    /// left alone. Other positions — struct fields, locals,
    /// `match` arms — are left alone, since the `Length` wrapper is unavoidable there.
    ///
    /// ### Why is this bad?
    /// iced re-exports `Fill` (and `Shrink`) at the crate root, and length-accepting
    /// methods take `impl Into<Length>`. `Length::Fill` is a noisy wrapper around
    /// what should be a bare `Fill`.
    ///
    /// ### Example
    /// ```rust,ignore
    /// container.width(Length::Fill);
    /// ```
    /// Use instead:
    /// ```rust,ignore
    /// container.width(Fill);
    /// ```
    #[crushy::version = "0.1.0"]
    pub LENGTH_FILL,
    style,
    "use of `Length::Fill` instead of iced's re-exported `Fill`"
}

declare_crushy_lint! {
    /// ### What it does
    /// Flags iced's `Length::Fixed(_)` when passed as a call argument (e.g.
    /// `.width(Length::Fixed(20.0))`). Only `iced_core::Length` (also reached as
    /// `iced::Length`) counts; other types named `Length` and macro output are
    /// left alone. Other positions — struct fields, locals,
    /// `match` arms — are left alone, since the `Length` wrapper is unavoidable there.
    ///
    /// ### Why is this bad?
    /// iced's length-accepting methods take `impl Into<Length>`, and `f32: Into<Length>`,
    /// so a bare number works. `Length::Fixed(20.0)` is a noisy wrapper around `20`.
    ///
    /// ### Example
    /// ```rust,ignore
    /// container.width(Length::Fixed(20.0));
    /// ```
    /// Use instead:
    /// ```rust,ignore
    /// container.width(20);
    /// ```
    #[crushy::version = "0.1.0"]
    pub LENGTH_FIXED,
    style,
    "use of `Length::Fixed(_)` instead of a bare number"
}

declare_lint_pass!(LengthFill => [LENGTH_FILL, LENGTH_FIXED]);

impl<'tcx> LateLintPass<'tcx> for LengthFill {
    fn check_expr(&mut self, cx: &LateContext<'tcx>, expr: &'tcx Expr<'tcx>) {
        // Only flag `Length::Fill` / `Length::Fixed(_)` when passed as a call
        // argument (e.g. `.width(Length::Fill)`). This avoids tripping on struct
        // fields, locals, and other positions where the wrapper is unavoidable.
        let args = match &expr.kind {
            ExprKind::Call(_, args) | ExprKind::MethodCall(_, _, args, _) => *args,
            _ => return,
        };
        for arg in args {
            check_arg(cx, arg);
        }
    }
}

fn check_arg(cx: &LateContext<'_>, arg: &Expr<'_>) {
    // Derives and other macros write `Length::Fill` on the author's behalf.
    if arg.span.from_expansion() {
        return;
    }
    match &arg.kind {
        ExprKind::Path(qpath) if iced_length_variant(cx, qpath, arg) == Some(sym::Fill) => {
            // `Fill` needs to be imported, so show the rewrite as a suggestion
            // rustc renders but `--fix` won't auto-apply (Unspecified).
            span_lint_and_sugg(
                cx,
                LENGTH_FILL,
                arg.span,
                "use `Fill` from `iced` instead of `Length::Fill`",
                "import `iced::Fill` and use it directly",
                "Fill".to_string(),
                Applicability::Unspecified,
            );
        },
        ExprKind::Call(callee, [inner]) => {
            if let ExprKind::Path(qpath) = &callee.kind
                && iced_length_variant(cx, qpath, callee) == Some(sym::Fixed)
            {
                let msg = "use a bare number instead of `Length::Fixed(_)`";
                // `Length::Fixed(x)` -> `x`: iced length methods take
                // `impl Into<Length>` and `f32: Into<Length>`, so the inner
                // number stands on its own. Machine-applicable.
                match cx.sess().source_map().span_to_snippet(inner.span) {
                    Ok(number) => span_lint_and_sugg(
                        cx,
                        LENGTH_FIXED,
                        arg.span,
                        msg,
                        "use the number directly",
                        number,
                        Applicability::MachineApplicable,
                    ),
                    Err(_) => emit(
                        cx,
                        arg.span,
                        msg,
                        "iced length-accepting methods take `impl Into<Length>`, so e.g. `.width(20)` works",
                    ),
                }
            }
        },
        _ => {},
    }
}

fn emit(cx: &LateContext<'_>, span: Span, msg: &'static str, help: &'static str) {
    span_lint_and_help(cx, LENGTH_FIXED, span, msg, None, help);
}

/// The variant name when `qpath` is written `Length::<Variant>` and resolves to
/// a variant constructor of iced's `Length`.
///
/// iced defines `Length` in `iced_core` and re-exports it from `iced`, so the
/// enum's defining crate settles it whichever path the author wrote. The
/// written path must still name `Length` ahead of the variant: a bare `Fill`
/// imported from `iced` is the form the lint recommends.
fn iced_length_variant(cx: &LateContext<'_>, qpath: &QPath<'_>, expr: &Expr<'_>) -> Option<Symbol> {
    let QPath::Resolved(None, path) = qpath else {
        return None;
    };
    let [.., enum_segment, _] = path.segments else {
        return None;
    };
    if enum_segment.ident.name != sym::Length {
        return None;
    }
    let Res::Def(DefKind::Ctor(CtorOf::Variant, _), ctor) = cx.qpath_res(qpath, expr.hir_id) else {
        return None;
    };
    let tcx = cx.tcx;
    let variant = tcx.parent(ctor);
    let length = tcx.parent(variant);
    let defined_by_iced = matches!(tcx.crate_name(length.krate), sym::iced_core | sym::iced);
    (defined_by_iced && tcx.item_name(length) == sym::Length).then(|| tcx.item_name(variant))
}

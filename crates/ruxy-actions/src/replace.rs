//! `replace.swap`: Kreuztausch zweier ganzer Wörter.

use ruxy_core::{Doc, RuxyError};
use ruxy_text::swap_words;

use crate::action::{Action, ActionMeta, Category, Ctx, Input, Output};
use crate::params::{ParamField, ParamKind, ParamSchema, Params};

const FIELDS: &[ParamField] = &[
    ParamField {
        name: "a",
        kind: ParamKind::Text,
        required: true,
        default: None,
    },
    ParamField {
        name: "b",
        kind: ParamKind::Text,
        required: true,
        default: None,
    },
];

/// Tauscht die Wörter `a` und `b` in einem Durchlauf (Spec: Kreuztausch ohne Platzhalter).
#[derive(Clone, Copy, Debug, Default)]
pub struct ReplaceSwap;

impl Action for ReplaceSwap {
    fn meta(&self) -> ActionMeta {
        ActionMeta {
            id: "replace.swap",
            category: Category::Replace,
            lossy: false,
            deterministic: true,
            since: "0.1.0",
        }
    }

    fn params(&self) -> ParamSchema {
        ParamSchema(FIELDS)
    }

    fn run(&self, input: Input, params: &Params, cx: &Ctx<'_>) -> Result<Output, RuxyError> {
        ParamSchema(FIELDS).validate(params)?;
        let a = params.require("a")?;
        let b = params.require("b")?;
        cx.cancel.check()?;
        let swap = |doc: &Doc| Doc {
            text: swap_words(&doc.text, a, b),
            kind: doc.kind,
            lang: doc.lang.clone(),
        };
        Ok(match input {
            Input::One(doc) => Output::One(swap(&doc)),
            Input::Many(docs) => Output::Many(docs.iter().map(swap).collect()),
        })
    }
}

#[cfg(test)]
mod tests {
    use ruxy_core::{CancelToken, ErrorCode, FixedClock, Kind, Limits};

    use super::*;

    fn cx<'a>(cancel: &'a CancelToken, clock: &'a FixedClock, limits: &'a Limits) -> Ctx<'a> {
        Ctx {
            cancel,
            clock,
            limits,
        }
    }

    #[test]
    fn swaps_in_single_element() {
        let token = CancelToken::new();
        let (clock, limits) = (FixedClock(0), Limits::default());
        let p = Params::new().with("a", "Anna").with("b", "Ben");
        let out = ReplaceSwap
            .run(
                Input::One(Doc::new("Anna und Ben", Kind::Text)),
                &p,
                &cx(&token, &clock, &limits),
            )
            .expect("Lauf");
        assert_eq!(out, Output::One(Doc::new("Ben und Anna", Kind::Text)));
    }

    #[test]
    fn batch_input_returns_batch_output() {
        let token = CancelToken::new();
        let (clock, limits) = (FixedClock(0), Limits::default());
        let p = Params::new().with("a", "x").with("b", "y");
        let input = Input::Many(vec![Doc::new("x", Kind::Text), Doc::new("y", Kind::Text)]);
        let out = ReplaceSwap
            .run(input, &p, &cx(&token, &clock, &limits))
            .expect("Lauf");
        assert_eq!(
            out,
            Output::Many(vec![Doc::new("y", Kind::Text), Doc::new("x", Kind::Text)])
        );
    }

    #[test]
    fn missing_term_names_the_field() {
        let token = CancelToken::new();
        let (clock, limits) = (FixedClock(0), Limits::default());
        let p = Params::new().with("a", "x");
        let err = ReplaceSwap
            .run(
                Input::One(Doc::new("x", Kind::Text)),
                &p,
                &cx(&token, &clock, &limits),
            )
            .err();
        assert_eq!(err.as_ref().map(|e| e.code), Some(ErrorCode::Param));
        assert_eq!(err.and_then(|e| e.field).as_deref(), Some("b"));
    }
}

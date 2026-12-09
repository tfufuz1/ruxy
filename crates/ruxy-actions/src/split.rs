//! `split.lines`: zerlegt einen Text in Zeilen.

use ruxy_core::{Doc, ErrorCode, RuxyError};

use crate::action::{Action, ActionMeta, Category, Ctx, Input, Output};
use crate::params::{ParamField, ParamKind, ParamSchema, Params};

const FIELDS: &[ParamField] = &[ParamField {
    name: "skip_empty",
    kind: ParamKind::Bool,
    required: false,
    default: Some("true"),
}];

/// Zerlegt jeden Eingabetext in Zeilen. `\r\n` und `\n` gelten beide als Zeilenende.
#[derive(Clone, Copy, Debug, Default)]
pub struct SplitLines;

impl Action for SplitLines {
    fn meta(&self) -> ActionMeta {
        ActionMeta {
            id: "split.lines",
            category: Category::Split,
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
        let skip_empty = params.flag("skip_empty", true)?;
        let mut out: Vec<Doc> = Vec::new();
        for doc in input.into_docs() {
            for line in doc.text.lines() {
                cx.cancel.check()?;
                if skip_empty && line.trim().is_empty() {
                    continue;
                }
                if out.len() >= cx.limits.max_output_items {
                    return Err(RuxyError::new(
                        ErrorCode::Limit,
                        format!("mehr als {} Ausgabeelemente", cx.limits.max_output_items),
                    ));
                }
                out.push(Doc {
                    text: line.to_owned(),
                    kind: doc.kind,
                    lang: doc.lang.clone(),
                });
            }
        }
        Ok(Output::Many(out))
    }
}

#[cfg(test)]
mod tests {
    use ruxy_core::{CancelToken, FixedClock, Kind, Limits};

    use super::*;

    fn run(
        text: &str,
        params: &Params,
        limits: &Limits,
        cancel: &CancelToken,
    ) -> Result<Output, RuxyError> {
        let clock = FixedClock(0);
        let cx = Ctx {
            cancel,
            clock: &clock,
            limits,
        };
        SplitLines.run(Input::One(Doc::new(text, Kind::Text)), params, &cx)
    }

    fn texts(output: Output) -> Vec<String> {
        match output {
            Output::Many(docs) => docs.into_iter().map(|d| d.text).collect(),
            _ => Vec::new(),
        }
    }

    #[test]
    fn splits_crlf_and_lf_and_skips_empty_by_default() {
        let out = run(
            "a\r\nb\n\nc",
            &Params::new(),
            &Limits::default(),
            &CancelToken::new(),
        );
        assert_eq!(texts(out.expect("Lauf")), vec!["a", "b", "c"]);
    }

    #[test]
    fn keeps_empty_lines_when_asked() {
        let p = Params::new().with("skip_empty", "false");
        let out = run("a\n\nc", &p, &Limits::default(), &CancelToken::new());
        assert_eq!(texts(out.expect("Lauf")), vec!["a", "", "c"]);
    }

    #[test]
    fn output_limit_is_enforced() {
        let limits = Limits {
            max_output_items: 2,
            ..Limits::default()
        };
        let err = run("1\n2\n3", &Params::new(), &limits, &CancelToken::new()).err();
        assert_eq!(err.map(|e| e.code), Some(ErrorCode::Limit));
    }

    #[test]
    fn cancelled_run_stops_with_cancelled_code() {
        let token = CancelToken::new();
        token.cancel();
        let err = run("1\n2", &Params::new(), &Limits::default(), &token).err();
        assert_eq!(err.map(|e| e.code), Some(ErrorCode::Cancelled));
    }

    #[test]
    fn unknown_parameter_is_refused() {
        let p = Params::new().with("gibt_es_nicht", "x");
        let err = run("a", &p, &Limits::default(), &CancelToken::new()).err();
        assert_eq!(err.map(|e| e.code), Some(ErrorCode::Param));
    }
}

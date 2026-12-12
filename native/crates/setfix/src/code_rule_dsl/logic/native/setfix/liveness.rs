//! What a step observes of the slots it reads (the walk's; the analyses' over plain steps are `rule::analyse`'s, the
//! sums and copies no one reads among them, `rule::analyse::sums`).
use super::*;

impl Step {
    /// A slot copy carries a deferred value. Other operations observe their inputs.
    pub(super) fn observes(&self, slot: usize) -> bool {
        let key = |k: &Key| matches!(k,Key::Slot(s) if *s==slot);
        match self {
            Step::Atom { keys, .. } => keys.iter().any(|(_, k)| key(k)),
            // A bounded min or max reads its bound too (decision 0511).
            Step::Scalar { bound: Some((b, _)), .. } if key(b) => true,
            Step::Scalar {
                keys, out, bind, ..
            }
            | Step::StrJoin {
                keys, out, bind, ..
            } => keys.iter().any(|(_, k)| key(k)) || !*bind && *out == slot,
            Step::Cat { a, b, out, bind } => key(a) || key(b) || !*bind && *out == slot,
            Step::Split {
                whole,
                a,
                b,
                ka,
                kb,
                ..
            } => key(whole) || a.is_none() && key(ka) || b.is_none() && key(kb),
            Step::Eq { a, b }
            | Step::Ne { a, b }
            | Step::Lt { a, b, .. }
            | Step::Doc { a, b, .. } => key(a) || key(b),
            Step::Func {
                args, out, bind, ..
            } => args.iter().any(key) || !*bind && *out == slot,
            Step::DocOf { n, out, bind } => key(n) || !*bind && *out == slot,
            Step::Test { s, p, .. } => key(s) || key(p),
            Step::In { a, .. } => key(a),
            Step::Let { .. } | Step::Unused { .. } => false,
        }
    }
}

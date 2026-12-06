//! The layout's levels in tier 1's records (decision 0732, items 99, 111, 117, 123): each record's level, the
//! `indented` levels open at it, and each extra's, made where the records are and read by tier 2 in place of the
//! columns it asked of the bytes.
//!
//! The levels follow tier 2's own: a level opens at a line's first token after a header's last token (the tokens the
//! grammar puts before the mark that enters an `indented` level), its line's column its indent; at any other line's
//! first token, the levels deeper than its column close, innermost first, as tier 2's `m_dedent` ends them. An extra
//! is within the levels open at it that are no deeper than its column, as `close_indented` keeps a level's comments.
//!
//! Tier 1 makes them twice, the same: by `lex`, in one pass over the records (`levels`), and by the strata's chunks,
//! each chunk on its own (`levels_by_chunks`): what a chunk does to the levels open at its start is the least column
//! it closes them to and the levels it leaves open of its own (`LevelRun`); the chunks' entries by look-back, each
//! one's runs composed; then each chunk's levels from its entry.

use ::bitlex::syntax::{Column, Gram, Stmt};
use std::collections::BTreeSet;

/// What the levels read of the grammar: the code's bit of a line's first token (the mark that enters a level), and
/// the words of a header's last token.
struct Spec {
    line: u8,
    headers: Vec<u32>,
}

/// The statements in order, those of blocks and trees too.
fn all(stmts: &[Stmt]) -> Vec<&Stmt> {
    let mut out = Vec::new();
    for s in stmts {
        out.push(s);
        if let Stmt::Block { body, .. } | Stmt::Rounds { body, .. } | Stmt::Tree { body, .. } = s {
            out.extend(all(body));
        }
    }
    out
}

/// A rule's parts, each once.
fn parts(g: &Gram) -> Vec<&Gram> {
    match g {
        Gram::Seq(v) | Gram::Alt(v) => v.iter().collect(),
        Gram::Opt(b) | Gram::Star(b) | Gram::Plus(b) | Gram::Field(_, b) | Gram::Retag(_, b) | Gram::Merge(_, b) | Gram::As(_, b) => vec![b],
        Gram::Inner { body, .. } | Gram::Wrap { body, .. } | Gram::Relabel { body, .. } | Gram::Fold { body, .. } | Gram::Reread { body, .. } | Gram::Flag { body, .. } | Gram::Unless { body, .. } => vec![body],
        Gram::Lit(_) | Gram::Sym(_) | Gram::Balanced { .. } | Gram::Any(_) | Gram::Leaf { .. } => vec![],
    }
}

/// Whether `g` starts with one of `names`.
fn starts(g: &Gram, names: &BTreeSet<String>) -> bool {
    match g {
        Gram::Sym(n) => names.contains(n),
        Gram::Seq(v) => v.first().is_some_and(|f| starts(f, names)),
        Gram::Alt(v) => v.iter().any(|a| starts(a, names)),
        _ => parts(g).first().is_some_and(|b| starts(b, names)),
    }
}

/// Each sequence in `g`.
fn seqs<'a>(g: &'a Gram, out: &mut Vec<&'a [Gram]>) {
    if let Gram::Seq(v) = g {
        out.push(v);
    }
    for p in parts(g) {
        seqs(p, out);
    }
}

/// The token `g` is: a quoted one, or one implied where it is missing (`A as IMPLIED`), which is that token where it is
/// there.
fn token(g: &Gram) -> Option<&String> {
    match g {
        Gram::Lit(t) => Some(t),
        Gram::As(_, b) => token(b),
        _ => None,
    }
}

/// The levels' reads of the grammar, where it has an `indented` level.
fn spec(x: &super::Input<'_>) -> Result<Option<Spec>, String> {
    let stmts = all(x.stmts);
    if !stmts.iter().any(|s| matches!(s, Stmt::Indented(_))) {
        return Ok(None);
    }
    let marks: Vec<&Stmt> = stmts.iter().copied().filter(|s| matches!(s, Stmt::Mark { .. } | Stmt::TokenMark { .. })).collect();
    let deeper = marks.iter().position(|s| matches!(s, Stmt::Mark { column: Some(Column::Deeper), .. })).ok_or("the layout's levels: an `indented` level and no `deeper` mark")?;
    let Stmt::Mark { kind: name, at, .. } = marks[deeper] else { unreachable!() };
    // The levels close where tier 2 asks the `shallower` mark: the lines the `deeper` mark holds at.
    for s in &marks {
        if let Stmt::Mark { kind, at: a, column: Some(Column::Shallower), .. } = s
            && a != at
        {
            return Err(format!("the layout's levels: mark `{kind}` asks a level where `{name}` holds none"));
        }
    }
    let line = x.mark_bits.get(deeper).copied().flatten().ok_or_else(|| format!("the layout's levels: mark `{name}` has no bit in a record's code"))?;
    if x.tier2_reads.is_some_and(|r| r >> line & 1 == 0) {
        return Err(format!("the layout's levels: mark `{name}`'s bit is not written"));
    }
    // The rules that start with the mark, and the token before each of them or the mark: a header's last.
    let rules: Vec<(&str, &Gram)> = stmts
        .iter()
        .filter_map(|s| match s {
            Stmt::Node { kind, body, .. } => Some((kind.as_str(), body)),
            Stmt::Choice { name, body, .. } => Some((name.as_str(), body)),
            _ => None,
        })
        .collect();
    let mut entering = BTreeSet::from([name.clone()]);
    loop {
        let more: Vec<String> = rules.iter().filter(|(n, g)| !entering.contains(*n) && starts(g, &entering)).map(|(n, _)| n.to_string()).collect();
        if more.is_empty() {
            break;
        }
        entering.extend(more);
    }
    let mut all_seqs = Vec::new();
    for (_, g) in &rules {
        seqs(g, &mut all_seqs);
    }
    let mut headers = BTreeSet::new();
    for v in all_seqs {
        for i in 1..v.len() {
            if !starts(&v[i], &entering) {
                continue;
            }
            let Some(t) = token(&v[i - 1]) else {
                return Err(format!("the layout's levels: a level entered after {:?}, not a token", v[i - 1]));
            };
            let w = x.words.iter().position(|w| w.as_slice() == t.as_bytes()).ok_or_else(|| format!("the layout's levels: header token `{t}` is no word"))?;
            headers.insert(w as u32 + 1);
        }
    }
    if headers.is_empty() {
        return Err("the layout's levels: no token before a level".into());
    }
    Ok(Some(Spec { line, headers: headers.into_iter().collect() }))
}

/// Tier 1's text with the levels, where the grammar has an `indented` level: `Lexed`'s two blocks of them, `lex`'s
/// pass, and the strata's by chunks.
pub(super) fn with_layout(mut out: String, x: &super::Input<'_>) -> Result<String, String> {
    let Some(sp) = spec(x)? else { return Ok(out) };
    let (f, to) = ("    pub refused: bool,\n}\n", "    pub refused: bool,\n    /// Each record's level (`levels`): the `indented` levels open at it.\n    pub levels: Vec<u8>,\n    /// Each extra's level: those open at it no deeper than its column.\n    pub xlevels: Vec<u8>,\n}\n");
    if out.matches(f).count() != 1 {
        return Err("the layout's levels: `Lexed`'s place".into());
    }
    out = out.replacen(f, to, 1);
    // Each `Lexed` made: its levels none until they are made.
    let mut at = 0;
    while let Some(k) = out[at..].find("Lexed {").map(|k| at + k) {
        at = k + "Lexed {".len();
        // Its type's own, or a function's that returns one: none made.
        if out[..k].ends_with("struct ") || out[..k].ends_with("-> ") || out[..k].ends_with("-> super::") {
            continue;
        }
        let mut depth = 1;
        let mut end = at;
        for (i, c) in out[at..].char_indices() {
            match c {
                '{' => depth += 1,
                '}' => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                end = at + i;
                break;
            }
        }
        let body = out[at..end].trim_end();
        let kept = body.trim_end_matches(',').len();
        let tail = out[at + body.len()..end].to_owned();
        let made = format!("{}, levels: Vec::new(), xlevels: Vec::new(){tail}", &out[at..at + kept]);
        out.replace_range(at..end, &made);
        at += made.len();
    }
    // The lexer from the middle (decision 0621): its levels by its own chunks, the strata's way where they are.
    let mid = "    (Lexed { recs, extras, refused, levels: Vec::new(), xlevels: Vec::new() }, again)\n}\n";
    if out.contains(mid) {
        let by = if out.contains("\npub mod strata {") {
            "    // Its levels by its chunks, as the strata's (`strata::levels_by_chunks`).\n    let chunks: Vec<(usize, usize)> = starts.iter().enumerate().map(|(c, &q)| (q, starts.get(c + 1).copied().unwrap_or(nw.max(1)))).collect();\n    strata::levels_by_chunks(src, &chunks, &mut lx);\n"
        } else {
            "    laid(src, &mut lx);\n"
        };
        out = out.replacen(mid, &format!("    let mut lx = Lexed {{ recs, extras, refused, levels: Vec::new(), xlevels: Vec::new() }};\n{by}    (lx, again)\n}}\n"), 1);
    }
    let lex = "    lex_best(buf, n)\n}\n";
    if out.matches(lex).count() != 1 {
        return Err("the layout's levels: `lex`'s place".into());
    }
    out = out.replacen(lex, "    let mut lx = lex_best(buf, n);\n    laid(buf, &mut lx);\n    lx\n}\n", 1);
    // The strata's levels by chunks, where the strata are.
    let (f, to) = ("        records_end(m, &w, &mut out);\n        out\n", "        records_end(m, &w, &mut out);\n        levels_by_chunks(src, &[(0, m.b.len())], &mut out);\n        out\n");
    if out.contains("\npub mod strata {") {
        if out.matches(f).count() != 1 {
            return Err("the layout's levels: the strata's `records`".into());
        }
        out = out.replacen(f, to, 1);
        let (f, to) = ("        records_end(&m, &w, &mut out);\n        (out, counts)\n", "        records_end(&m, &w, &mut out);\n        levels_by_chunks(src, &chunks, &mut out);\n        (out, counts)\n");
        if out.matches(f).count() != 1 {
            return Err("the layout's levels: the strata's `lex_chunked_to`".into());
        }
        out = out.replacen(f, to, 1);
        let end = out.rfind("\n}\n").ok_or("the layout's levels: the strata's end")?;
        out.insert_str(end + 1, CHUNKED);
    }
    let headers: Vec<String> = sp.headers.iter().map(u32::to_string).collect();
    out.push_str(&format!(
        r#"
/// The code's bit of a line's first token: where a level opens or the levels close (decision 0732).
pub const LINE: u32 = {line};

/// Whether a token of word `w` is a header's last: a level opens at the line's first token after it.
#[inline(always)]
pub const fn header(w: u32) -> bool {{
    matches!(w, {headers})
}}

/// The column of byte `s`: the bytes back to its line's start, as tier 2 asked it of the bytes.
#[inline(always)]
pub fn column(src: &[u8], s: u32) -> u32 {{
    let s = s as usize;
    (s - src[..s].iter().rposition(|&b| b == b'\n').map_or(0, |i| i + 1)) as u32
}}

/// How many of the levels `open` (their indents, outermost first) a line or an extra at column `c` is within: those
/// to the innermost no deeper than `c`, the rest closing there.
#[inline(always)]
pub fn within(open: &[u32], c: u32) -> usize {{
    open.iter().rposition(|&o| o <= c).map_or(0, |i| i + 1)
}}

/// Each record's level and each extra's (`Lexed::levels`), in one pass over the records; `None` past 255 levels.
pub fn levels(src: &[u8], recs: &[Rec], extras: &[Rec]) -> Option<(Vec<u8>, Vec<u8>)> {{
    let mut open: Vec<u32> = Vec::new();
    let (mut levels, mut xlevels) = (Vec::with_capacity(recs.len()), Vec::with_capacity(extras.len()));
    let (mut x, mut before) = (0, 0);
    for r in recs {{
        while let Some(e) = extras.get(x).filter(|e| e.start < r.start) {{
            xlevels.push(u8::try_from(within(&open, column(src, e.start))).ok()?);
            x += 1;
        }}
        if r.code >> (16 + LINE) & 1 == 1 {{
            let c = column(src, r.start);
            if header(before) {{
                if c <= open.last().copied().unwrap_or(0) {{
                    return None;
                }}
                open.push(c);
            }} else {{
                open.truncate(within(&open, c));
            }}
        }}
        levels.push(u8::try_from(open.len()).ok()?);
        before = r.code >> 8 & 0xff;
    }}
    for e in &extras[x..] {{
        xlevels.push(u8::try_from(within(&open, column(src, e.start))).ok()?);
    }}
    Some((levels, xlevels))
}}

/// `lx` with its levels (`levels`), or refused past 255 levels.
pub fn laid(src: &[u8], lx: &mut Lexed) {{
    match levels(src, &lx.recs, &lx.extras) {{
        Some((l, x)) => (lx.levels, lx.xlevels) = (l, x),
        None => lx.refused = true,
    }}
}}
"#,
        line = sp.line,
        headers = headers.join(" | "),
    ));
    Ok(out)
}

/// The strata's levels by chunks.
const CHUNKED: &str = r#"
    /// What a chunk does to the levels open at its start (item 99): the least column it closes them to (`u32::MAX`:
    /// none) and the levels it leaves open of its own, their indents outermost first.
    pub struct LevelRun {
        pub least: u32,
        pub open: Vec<u32>,
        pub checks: Vec<(u32, u32)>,
        pub bad: bool,
    }

    /// The levels open after a chunk whose entry's are `entry` and whose run is `run`: the entry's within its least
    /// column, then its own. `None` where a header was followed by a line no deeper than the open indent.
    pub fn level_then(entry: &[u32], run: &LevelRun) -> Option<Vec<u32>> {
        if run.bad {
            return None;
        }
        for &(least, c) in &run.checks {
            if c <= entry[..super::within(entry, least)].last().copied().unwrap_or(0) {
                return None;
            }
        }
        let mut e = entry[..super::within(entry, run.least)].to_vec();
        e.extend_from_slice(&run.open);
        Some(e)
    }

    /// Pass 1 of a chunk's levels: its records `recs` and extras `xs` on their own, the token before them of word
    /// `before`; each one's level as the least column it closes the entry's levels to and its own levels open (`at`,
    /// `xat`), and the chunk's run.
    pub fn level_run(src: &[u8], recs: &[super::Rec], xs: &[super::Rec], mut before: u32, at: &mut Vec<(u32, u32)>, xat: &mut Vec<(u32, u32)>) -> LevelRun {
        let mut run = LevelRun { least: u32::MAX, open: Vec::new(), checks: Vec::new(), bad: false };
        let mut x = 0;
        // An extra's level: the chunk's own within its column, else the entry's within the least of the two.
        let extra = |run: &LevelRun, c: u32| match super::within(&run.open, c) {
            0 => (run.least.min(c), 0),
            k => (run.least, k as u32),
        };
        for r in recs {
            while let Some(e) = xs.get(x).filter(|e| e.start < r.start) {
                xat.push(extra(&run, super::column(src, e.start)));
                x += 1;
            }
            if r.code >> (16 + super::LINE) & 1 == 1 {
                let c = super::column(src, r.start);
                if super::header(before) {
                    if let Some(&o) = run.open.last() {
                        if c <= o {
                            run.bad = true;
                        }
                    } else if c == 0 {
                        run.bad = true;
                    } else {
                        run.checks.push((run.least, c));
                    }
                    run.open.push(c);
                } else {
                    let k = super::within(&run.open, c);
                    if k == 0 {
                        run.least = run.least.min(c);
                    }
                    run.open.truncate(k);
                }
            }
            at.push((run.least, run.open.len() as u32));
            before = r.code >> 8 & 0xff;
        }
        for e in &xs[x..] {
            xat.push(extra(&run, super::column(src, e.start)));
        }
        run
    }

    /// `out`'s levels by its chunks (blocks `from..to` each): each chunk's run on its own (pass 1, `level_run`), each
    /// one's entry by look-back from the runs (pass 2, `level_then`), its levels from its entry (pass 3). Refused past
    /// 255 levels or where a header opens no deeper level.
    pub fn levels_by_chunks(src: &[u8], chunks: &[(usize, usize)], out: &mut super::Lexed) {
        let (recs, xs) = (&out.recs, &out.extras);
        let (mut at, mut xat) = (Vec::with_capacity(recs.len()), Vec::with_capacity(xs.len()));
        let mut runs = Vec::with_capacity(chunks.len());
        let (mut r0, mut x0) = (0, 0);
        for &(_, t) in chunks {
            let end = (t * 64) as u32;
            let r1 = r0 + recs[r0..].partition_point(|r| r.start < end);
            let x1 = x0 + xs[x0..].partition_point(|r| r.start < end);
            let before = if r0 > 0 { recs[r0 - 1].code >> 8 & 0xff } else { 0 };
            runs.push((r0, r1, x0, x1, level_run(src, &recs[r0..r1], &xs[x0..x1], before, &mut at, &mut xat)));
            (r0, x0) = (r1, x1);
        }
        let (mut levels, mut xlevels) = (Vec::with_capacity(recs.len()), Vec::with_capacity(xs.len()));
        let mut entry: Vec<u32> = Vec::new();
        let level = |entry: &[u32], (least, own): (u32, u32)| u8::try_from(super::within(entry, least) as u32 + own).ok();
        for (r0, r1, x0, x1, run) in &runs {
            for &a in &at[*r0..*r1] {
                levels.push(level(&entry, a));
            }
            for &a in &xat[*x0..*x1] {
                xlevels.push(level(&entry, a));
            }
            let Some(next) = level_then(&entry, run) else {
                out.refused = true;
                return;
            };
            entry = next;
        }
        match (levels.into_iter().collect::<Option<Vec<u8>>>(), xlevels.into_iter().collect::<Option<Vec<u8>>>()) {
            (Some(l), Some(x)) => (out.levels, out.xlevels) = (l, x),
            _ => out.refused = true,
        }
    }
"#;

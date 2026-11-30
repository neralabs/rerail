//! One arm for a sigil's string, as the lean lexer reads one in one place (`string_end`): the token loop's rows of one
//! token whose regions are a sigil's string kinds (decision 0699: one kind for each of its quotes, one or three, and its
//! sigils, one or two) read their string the same way but for those, and for the template a close at its sigil opens.
//! Their arms become one, which reads them from its row (`triple`, `two`, `tk`), as `sclose` reads them from its
//! arguments; only what differs past them (an escape that holds in one kind and not another) stays the row's.
//!
//! This runs last, on the written loop: the passes before it read each row's arm by its row (`chunked`, the middle's
//! entries) and each `sclose`'s flags (`bytes`, its stops' closers).

/// An arm of the token loop: its row, its token (the comment's text before its read), its lines (its head's and its
/// closing brace's not among them), and its string's quotes, sigils, `sclose`'s offset and template kind.
struct Arm {
    row: usize,
    token: String,
    kinds: String,
    body: Vec<String>,
    triple: bool,
    two: bool,
    from: usize,
    tk: Option<usize>,
}

const HEAD: &str = "                ";
const READ: &str = "`: read ";
const PARTS: &str = " parts, to its closer";

/// The arm at line `i` of `lines` and the line after its end (its `,`'s), where it reads a sigil's string's parts.
fn arm_at(lines: &[&str], i: usize) -> Option<(Arm, usize)> {
    let row: usize = lines[i].strip_prefix(HEAD)?.strip_suffix(" => {")?.parse().ok()?;
    let comment = lines.get(i + 1)?.strip_prefix("                    // `")?;
    let (token, kinds) = comment.split_once(READ)?;
    let kinds = kinds.strip_suffix(PARTS)?;
    let end = (i + 2..lines.len()).find(|&j| lines[j] == "                }")?;
    if lines.get(end + 1) != Some(&",") {
        return None;
    }
    let body: Vec<String> = lines[i + 2..end].iter().map(|l| (*l).to_owned()).collect();
    // Its one closer: `sclose(n, src, s + O, T, W)`.
    let calls: Vec<&str> = body.iter().filter_map(|l| l.find("sclose(n, src, s + ").map(|k| &l[k + "sclose(n, src, s + ".len()..])).collect();
    let [call] = calls.as_slice() else { return None };
    let args: Vec<&str> = call.split(')').next()?.split(", ").collect();
    let [from, triple, two] = args.as_slice() else { return None };
    let flag = |a: &str| match a {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    };
    let (from, triple, two) = (from.parse().ok()?, flag(triple)?, flag(two)?);
    // Its template's kind: each `template = K;` and `nest[depth] = K;` the same.
    let mut tks: Vec<usize> = Vec::new();
    for l in &body {
        for pat in ["template = ", "nest[depth] = "] {
            if let Some(v) = l.trim().strip_prefix(pat).and_then(|v| v.strip_suffix(';')).and_then(|v| v.parse().ok()) {
                tks.push(v);
            }
        }
    }
    tks.dedup();
    let tk = match tks.as_slice() {
        [] => None,
        [k] => Some(*k),
        _ => return None,
    };
    Some((Arm { row, token: token.to_owned(), kinds: kinds.to_owned(), body, triple, two, from, tk }, end + 2))
}

/// `a`'s lines with its quotes, sigils and template kind read from its row's (`triple`, `two`, `tk`); its closer read
/// from `s + if triple { 3 } else { 1 }` where `by_triple`.
fn named(a: &Arm, by_triple: bool) -> Vec<String> {
    let call = format!("sclose(n, src, s + {}, {}, {})", a.from, a.triple, a.two);
    let from = if by_triple { "if triple { 3 } else { 1 }".to_owned() } else { a.from.to_string() };
    let last = format!("if template_at(src, n, c, {}) {{ c + {} }} else {{ c + {} }}", a.two, 1 + usize::from(a.two), 2 * usize::from(a.triple));
    a.body
        .iter()
        .map(|l| {
            let mut l = l.replace(&call, &format!("sclose(n, src, s + {from}, triple, two)"));
            l = l.replace(&last, "if template_at(src, n, c, two) { c + 1 + usize::from(two) } else if triple { c + 2 } else { c }");
            for v in ["c", "close"] {
                l = l.replace(&format!("template_at(src, n, {v}, {})", a.two), &format!("template_at(src, n, {v}, two)"));
            }
            if let Some(k) = a.tk {
                for pat in ["template = ", "nest[depth] = "] {
                    let t = l.trim_start();
                    if t == format!("{pat}{k};") {
                        l = format!("{}{pat}tk;", &l[..l.len() - t.len()]);
                    }
                }
            }
            l
        })
        .collect()
}

/// The brackets `{` less `}` of `l`, outside its strings and its byte and char literals.
fn depth(l: &str) -> i64 {
    let b = l.as_bytes();
    let mut d = 0;
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'"' => {
                i += 1;
                while i < b.len() && b[i] != b'"' {
                    i += if b[i] == b'\\' { 2 } else { 1 };
                }
            }
            // A char literal (`'x'`, `'\x'`), not a lifetime or a label.
            b'\'' if b.get(i + 2) == Some(&b'\'') => i += 2,
            b'\'' if b.get(i + 1) == Some(&b'\\') && b.get(i + 3) == Some(&b'\'') => i += 3,
            b'{' => d += 1,
            b'}' => d -= 1,
            _ => {}
        }
        i += 1;
    }
    d
}

/// The arms of `group` as one: its lines from its row, the lines where they differ (from the first to the last,
/// widened to whole statements) the row's.
fn merged(group: &[Arm]) -> Option<String> {
    let by_triple = group.iter().all(|a| a.from == 1 + 2 * usize::from(a.triple));
    if !by_triple && group.iter().any(|a| a.from != group[0].from) {
        return None;
    }
    let tk = group.iter().any(|a| a.tk.is_some());
    if tk && group.iter().any(|a| a.tk.is_none()) {
        return None;
    }
    let bodies: Vec<Vec<String>> = group.iter().map(|a| named(a, by_triple)).collect();
    // The lines all have before they differ, and after.
    let min = bodies.iter().map(Vec::len).min()?;
    let pre = (0..min).find(|&i| bodies.iter().any(|b| b[i] != bodies[0][i])).unwrap_or(min);
    let mut post = (0..min - pre).find(|&i| bodies.iter().any(|b| b[b.len() - 1 - i] != bodies[0][bodies[0].len() - 1 - i])).unwrap_or(min - pre);
    // Widened to whole statements: each row's lines between close what they open, and no more.
    let whole = |ls: &[String]| {
        let mut d = 0;
        ls.iter().all(|l| {
            d += depth(l);
            d >= 0
        }) && d == 0
    };
    while post > 0 && bodies.iter().any(|b| !whole(&b[pre..b.len() - post])) {
        post -= 1;
    }
    if bodies.iter().any(|b| !whole(&b[pre..b.len() - post])) {
        return None;
    }
    let rows: Vec<String> = group.iter().map(|a| a.row.to_string()).collect();
    let kinds: Vec<&str> = group.iter().map(|a| a.kinds.as_str()).collect();
    let mut out = format!("{HEAD}{} => {{\n", rows.join(" | "));
    out.push_str(&format!(
        "                    // `{}`: read a string's parts ({}), to its closer: its quotes (`triple`), its sigils (`two`){}, by its row.\n",
        group[0].token,
        kinds.join(", "),
        if tk { " and the template its sigil opens (`tk`)" } else { "" }
    ));
    let each: Vec<String> = group
        .iter()
        .map(|a| match a.tk {
            Some(k) => format!("{} => ({}, {}, {k})", a.row, a.triple, a.two),
            None => format!("{} => ({}, {})", a.row, a.triple, a.two),
        })
        .collect();
    let (names, last) = if tk { ("(triple, two, tk)", "_ => unreachable!()") } else { ("(triple, two)", "_ => unreachable!()") };
    out.push_str(&format!("                    let {names} = match row {{\n"));
    for e in &each {
        out.push_str(&format!("                        {e},\n"));
    }
    out.push_str(&format!("                        {last},\n                    }};\n"));
    for l in &bodies[0][..pre] {
        out.push_str(l);
        out.push('\n');
    }
    // Where the rows differ: each its own, the rows of the same lines together.
    if bodies.iter().any(|b| b.len() - post != pre) {
        let mut parts: Vec<(Vec<usize>, &[String])> = Vec::new();
        for (a, b) in group.iter().zip(&bodies) {
            let mid = &b[pre..b.len() - post];
            match parts.iter_mut().find(|p| p.1 == mid) {
                Some(p) => p.0.push(a.row),
                None => parts.push((vec![a.row], mid)),
            }
        }
        let mids: Vec<&[String]> = bodies.iter().map(|b| &b[pre..b.len() - post]).collect();
        if let Some(walk) = one_walk(group, &mids) {
            for l in walk {
                out.push_str(&l);
                out.push('\n');
            }
        } else if parts.len() == 1 {
            for l in parts[0].1 {
                out.push_str(l);
                out.push('\n');
            }
        } else {
            let ind = bodies[0][pre..].iter().chain(&bodies[0][..pre]).find(|l| !l.trim().is_empty()).map(|l| l.len() - l.trim_start().len()).unwrap_or(20);
            let sp = " ".repeat(ind);
            out.push_str(&format!("{sp}// The escapes each row's kind tests.\n{sp}match row {{\n"));
            for (k, (rs, mid)) in parts.iter().enumerate() {
                let head = if k + 1 == parts.len() { "_".to_owned() } else { rs.iter().map(usize::to_string).collect::<Vec<_>>().join(" | ") };
                out.push_str(&format!("{sp}    {head} => {{\n"));
                for l in *mid {
                    if l.trim().is_empty() {
                        out.push('\n');
                    } else {
                        out.push_str(&format!("        {l}\n"));
                    }
                }
                out.push_str(&format!("{sp}    }}\n"));
            }
            out.push_str(&format!("{sp}}}\n"));
        }
    }
    for l in &bodies[0][bodies[0].len() - post..] {
        out.push_str(l);
        out.push('\n');
    }
    out.push_str(&format!("{HEAD}}}\n,\n"));
    Some(out)
}

/// `e` split at its `||`s outside its brackets and its byte literals.
fn terms(e: &str) -> Vec<&str> {
    let b = e.as_bytes();
    let mut out = Vec::new();
    let (mut d, mut from, mut i) = (0i64, 0, 0);
    while i < b.len() {
        match b[i] {
            b'\'' if b.get(i + 2) == Some(&b'\'') => i += 2,
            b'\'' if b.get(i + 1) == Some(&b'\\') && b.get(i + 3) == Some(&b'\'') => i += 3,
            b'(' | b'[' | b'{' => d += 1,
            b')' | b']' | b'}' => d -= 1,
            b'|' if d == 0 && b.get(i + 1) == Some(&b'|') => {
                out.push(e[from..i].trim());
                from = i + 2;
                i += 1;
            }
            _ => {}
        }
        i += 1;
    }
    out.push(e[from..].trim());
    out
}

/// The test that holds at exactly rows `rs` of `group`: by its quotes or its sigils where they tell them, else by its
/// row; none where it holds at every row.
fn rows_test(group: &[Arm], rs: &[usize]) -> Option<String> {
    if group.iter().all(|a| rs.contains(&a.row)) {
        return None;
    }
    let by = |f: &dyn Fn(&Arm) -> bool| group.iter().all(|a| f(a) == rs.contains(&a.row));
    Some(if by(&|a| a.triple) {
        "triple".to_owned()
    } else if by(&|a| !a.triple) {
        "!triple".to_owned()
    } else if by(&|a| a.two) {
        "two".to_owned()
    } else if by(&|a| !a.two) {
        "!two".to_owned()
    } else {
        format!("matches!(row, {})", rs.iter().map(usize::to_string).collect::<Vec<_>>().join(" | "))
    })
}

/// The rows' escapes at the string's stops in one walk (`sany`), as the lean parser's `string_literal` tells each at its
/// byte: each row's lines its reasons (`// …`), then its walk, then the same lines; each test, with its reason, once,
/// where it holds at only some rows behind the test of those (`rows_test`). None where a row's lines are not so.
fn one_walk(group: &[Arm], mids: &[&[String]]) -> Option<Vec<String>> {
    const HEAD: &str = "if sany(";
    const ARG: &str = "|q: usize| ";
    let mut lists: Vec<Vec<(String, String)>> = Vec::new();
    let (mut head, mut rest, mut ind): (Option<String>, Option<&[String]>, String) = (None, None, String::new());
    for mid in mids {
        let at = mid.iter().position(|l| l.trim_start().starts_with(HEAD))?;
        let whys: Vec<String> = mid[..at].iter().map(|l| l.trim().strip_prefix("// ").map(str::to_owned)).collect::<Option<_>>()?;
        let line = mid[at].trim_start();
        let k = line.find(ARG)? + ARG.len();
        let h = &line[..k];
        let body = line[k..].strip_suffix(") {")?;
        if head.as_deref().is_some_and(|x| x != h) || rest.is_some_and(|r| r != &mid[at + 1..]) {
            return None;
        }
        head = Some(h.to_owned());
        rest = Some(&mid[at + 1..]);
        ind = mid[at][..mid[at].len() - line.len()].to_owned();
        let ts = terms(body);
        if ts.len() != whys.len() {
            return None;
        }
        lists.push(whys.into_iter().zip(ts.into_iter().map(str::to_owned)).collect());
    }
    // Their tests in each row's order: one a row has and no row before, before the next it has that one had.
    let mut all: Vec<((String, String), Vec<usize>)> = Vec::new();
    for (a, list) in group.iter().zip(&lists) {
        for (i, t) in list.iter().enumerate() {
            match all.iter_mut().find(|x| x.0 == *t) {
                Some(x) => x.1.push(a.row),
                None => {
                    let at = list[i + 1..].iter().find_map(|u| all.iter().position(|x| x.0 == *u)).unwrap_or(all.len());
                    all.insert(at, (t.clone(), vec![a.row]));
                }
            }
        }
    }
    let mut out = Vec::new();
    let mut tests = Vec::new();
    for ((why, t), rs) in &all {
        match rows_test(group, rs) {
            Some(c) => {
                out.push(format!("{ind}// {why} (`{c}`)"));
                tests.push(format!("({c} && {t})"));
            }
            None => {
                out.push(format!("{ind}// {why}"));
                tests.push(t.clone());
            }
        }
    }
    out.push(format!("{ind}{}{}) {{", head?, tests.join(" || ")));
    out.extend(rest?.iter().cloned());
    Some(out)
}

/// `t` with each run of arms that read one token's sigil strings (two or more, one after another) one arm.
pub(super) fn sigil_arms_merged(t: &str) -> String {
    let lines: Vec<&str> = t.split('\n').collect();
    let mut out = String::new();
    let mut i = 0;
    while i < lines.len() {
        let mut group: Vec<Arm> = Vec::new();
        let mut j = i;
        while let Some((a, next)) = arm_at(&lines, j) {
            if group.first().is_some_and(|g| g.token != a.token) {
                break;
            }
            group.push(a);
            j = next;
        }
        if group.len() >= 2
            && let Some(m) = merged(&group)
        {
            out.push_str(&m);
            i = j;
            continue;
        }
        out.push_str(lines[i]);
        if i + 1 < lines.len() {
            out.push('\n');
        }
        i += 1;
    }
    out
}

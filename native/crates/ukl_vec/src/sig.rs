//! A kernel's Rust given its source's signature: each argument its C name, each buffer a pointer to its element type
//! (`*const` where the kernel's parameter points to `const`, else `*mut`), each structure argument a reference to the
//! structure, which the module defines `#[repr(C)]` as C lays it out (its size and each field's offset asserted, so a
//! layout C and Rust disagree on does not compile), and a read of one of its fields that field.
//!
//! The emitter (`rs::Em`) names a kernel's buffers and structures `arg{k}`, argument `k`'s, in every function that is
//! passed them, and addresses their bytes through them: its analyses read those names (`rs::root`). This pass renames
//! them once the module's text is done, each use by its form: a cast to the element's pointer type is the typed
//! pointer, an address computed in bytes is of its bytes (`.cast::<u8>()`), a field read is the field. A scalar
//! argument is named in the launch's entry, where it is read.

use crate::lower::{Func, Program};
use crate::ty::Ty;

/// Rust's keywords, which a C name may be: such a name takes a `_`.
const KEYWORDS: [&str; 51] = [
    "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use", "where", "while", "async", "await", "dyn", "abstract", "become", "box", "do", "final", "macro", "override", "priv", "typeof", "unsized", "virtual", "yield", "try",
];

fn ident(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// Whether `text` has `w` as a whole word.
fn has_word(text: &str, w: &str) -> bool {
    let b = text.as_bytes();
    let mut from = 0;
    while let Some(k) = text[from..].find(w) {
        let i = from + k;
        let j = i + w.len();
        if (i == 0 || !ident(b[i - 1])) && (j == b.len() || !ident(b[j])) {
            return true;
        }
        from = j;
    }
    false
}

/// `text` with each whole word `tok` replaced as `f` says, given the text before and after it: how much of each it
/// takes, and what goes in their place.
fn rewrite(text: &str, tok: &str, f: impl Fn(&str, &str) -> (usize, usize, String)) -> String {
    let b = text.as_bytes();
    let mut o = String::with_capacity(text.len());
    let mut done = 0;
    let mut from = 0;
    while let Some(k) = text[from..].find(tok) {
        let i = from + k;
        let j = i + tok.len();
        if (i > 0 && ident(b[i - 1])) || (j < b.len() && ident(b[j])) {
            from = j;
            continue;
        }
        let (before, after, with) = f(&text[done..i], &text[j..]);
        o.push_str(&text[done..i - before]);
        o.push_str(&with);
        done = j + after;
        from = done;
    }
    o.push_str(&text[done..]);
    o
}

/// The parameters' names of each function `text` defines.
fn signatures(text: &str) -> std::collections::HashMap<String, Vec<String>> {
    let mut out = std::collections::HashMap::new();
    let mut from = 0;
    while let Some(k) = text[from..].find("fn ") {
        let i = from + k;
        from = i + 3;
        if i > 0 && ident(text.as_bytes()[i - 1]) {
            continue;
        }
        let rest = &text[i + 3..];
        let Some(open) = rest.find('(') else { break };
        let name = &rest[..open];
        if name.is_empty() || !name.bytes().all(|c| ident(c) || c == b'<' || c == b'>' || c == b',' || c == b' ' || c == b':') {
            continue;
        }
        let name = name.split('<').next().unwrap_or(name).trim().to_string();
        let Some(args) = group(&rest[open..]) else { continue };
        let names = split_top(args).iter().map(|a| a.split(':').next().unwrap_or("").trim().trim_start_matches("mut ").to_string()).collect();
        out.insert(name, names);
    }
    out
}

/// The text inside the parentheses `s` starts with, to their match.
fn group(s: &str) -> Option<&str> {
    let mut depth = 0i32;
    for (k, c) in s.char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(&s[1..k]);
                }
            }
            _ => {}
        }
    }
    None
}

/// `s` split at its commas outside brackets.
fn split_top(s: &str) -> Vec<&str> {
    let (mut depth, mut at, mut out) = (0i32, 0, Vec::new());
    for (k, c) in s.char_indices() {
        match c {
            '(' | '[' | '{' | '<' => depth += 1,
            ')' | ']' | '}' | '>' => depth -= 1,
            ',' if depth == 0 => {
                out.push(&s[at..k]);
                at = k + 1;
            }
            _ => {}
        }
    }
    if !s[at..].trim().is_empty() {
        out.push(&s[at..]);
    }
    out
}

/// The marker of argument `k` passed whole to a function's parameter that is argument `k` too (`arg{k}`, the emitter's
/// name in every function): its typed name there, where elsewhere it is its bytes' address.
fn marker(k: usize) -> String {
    format!("\u{1}{k}\u{1}")
}

/// `text` with each argument `arg{k}` of `ks` passed whole to a parameter named `arg{k}` marked (`marker`).
fn mark_passed(text: &str, ks: &[usize]) -> String {
    let sigs = signatures(text);
    let b = text.as_bytes();
    let mut spans: Vec<(usize, usize, usize)> = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if !ident(b[i]) || (i > 0 && ident(b[i - 1])) {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < b.len() && ident(b[j]) {
            j += 1;
        }
        // A call (not the definition) of a function the module defines: its arguments by position.
        if let Some(params) = sigs.get(&text[i..j])
            && !text[..i].ends_with("fn ")
            && b.get(j) == Some(&b'(')
            && let Some(args) = group(&text[j..])
        {
            let base = j + 1;
            for (n, a) in split_top(args).into_iter().enumerate() {
                let t = a.trim();
                let Some(k) = t.strip_prefix("arg").and_then(|d| d.parse::<usize>().ok()).filter(|k| ks.contains(k)) else { continue };
                if params.get(n).is_some_and(|p| p == t) {
                    let at = base + (a.as_ptr() as usize - args.as_ptr() as usize) + (a.len() - a.trim_start().len());
                    spans.push((at, at + t.len(), k));
                }
            }
        }
        i = j;
    }
    spans.sort_unstable();
    spans.dedup();
    let mut out = String::with_capacity(text.len());
    let mut done = 0;
    for (s, e, k) in spans {
        out.push_str(&text[done..s]);
        out.push_str(&marker(k));
        done = e;
    }
    out.push_str(&text[done..]);
    out
}

/// A name for C name `c` that is no keyword and no word of `text` (nor one of `taken`).
fn fresh(c: &str, text: &str, taken: &[String]) -> String {
    let mut n: String = c.chars().map(|ch| if ch.is_ascii_alphanumeric() || ch == '_' { ch } else { '_' }).collect();
    if n.is_empty() || n.as_bytes()[0].is_ascii_digit() {
        n.insert(0, '_');
    }
    while KEYWORDS.contains(&n.as_str()) || has_word(text, &n) || taken.contains(&n) {
        n.push('_');
    }
    n
}

/// A field's name: C's, a keyword raw (`r#type`).
fn field_name(c: &str, k: usize) -> String {
    if c.is_empty() {
        return format!("_f{k}");
    }
    if matches!(c, "self" | "Self" | "super" | "crate") {
        return format!("{c}_");
    }
    if KEYWORDS.contains(&c) { format!("r#{c}") } else { c.to_string() }
}

/// The module's names: of each structure it defines.
struct Names {
    structs: Vec<(u32, String)>,
}

impl Names {
    fn of(&self, s: u32) -> &str {
        &self.structs.iter().find(|x| x.0 == s).expect("a structure named").1
    }

    /// Rust's type for `t`: a scalar's, an array's, a structure's (its name here); a pointer as bytes' address.
    fn ty(&self, t: &Ty) -> Option<String> {
        Some(match t {
            Ty::Bool => "bool".into(),
            Ty::Int { bits, signed } => format!("{}{bits}", if *signed { 'i' } else { 'u' }),
            Ty::Float(32) => "f32".into(),
            Ty::Float(64) => "f64".into(),
            // No `f16` on stable: its bits.
            Ty::Float(16) => "u16".into(),
            Ty::Ptr(_) => "*const u8".into(),
            Ty::Array(e, n) => format!("[{}; {n}]", self.ty(e)?),
            Ty::Struct(s) => self.of(*s).to_string(),
            _ => return None,
        })
    }
}

/// Structure `s` and those its fields hold, each once, into `out` (the ones it holds first).
fn reach(prog: &Program, t: &Ty, out: &mut Vec<u32>) {
    match t {
        Ty::Struct(s) if !out.contains(s) => {
            for (_, f, _) in &prog.structs[*s as usize].fields {
                reach(prog, f, out);
            }
            out.push(*s);
        }
        Ty::Array(e, _) => reach(prog, e, out),
        _ => {}
    }
}

/// Each scalar a value of type `t` at `at` holds: its offset, Rust type and path from the value (`.n`, `.a[2].x`).
fn leaves(prog: &Program, names: &Names, t: &Ty, at: u64, path: &str, out: &mut Vec<(u64, String, String)>) {
    match t {
        Ty::Struct(s) => {
            for (k, (n, f, off)) in prog.structs[*s as usize].fields.iter().enumerate() {
                leaves(prog, names, f, at + off, &format!("{path}.{}", field_name(n, k)), out);
            }
        }
        Ty::Array(e, n) => {
            let es = e.size(&prog.structs);
            for i in 0..(*n).min(256) {
                leaves(prog, names, e, at + i * es, &format!("{path}[{i}]"), out);
            }
        }
        t => {
            if let Some(r) = names.ty(t) {
                out.push((at, r, path.to_string()));
            }
        }
    }
}

/// Structure `s`'s definition, as C lays it out: `#[repr(C)]`, its size and fields' offsets asserted.
fn define(prog: &Program, names: &Names, s: u32) -> String {
    let st = &prog.structs[s as usize];
    let n = names.of(s);
    let kind = if st.union { "union" } else { "struct" };
    let mut o = format!("/// `{}`, as C lays it out.\n#[repr(C)]\n#[derive(Clone, Copy)]\npub {kind} {n} {{\n", if st.name.is_empty() { n } else { &st.name });
    let mut checks = vec![format!("size_of::<{n}>() == {}", st.size)];
    for (k, (f, t, off)) in st.fields.iter().enumerate() {
        let f = field_name(f, k);
        o.push_str(&format!("\tpub {f}: {},\n", names.ty(t).unwrap_or_else(|| "u8".into())));
        checks.push(format!("core::mem::offset_of!({n}, {f}) == {off}"));
    }
    o.push_str("}\n");
    o.push_str(&format!("const _: () = assert!({});\n", checks.join(" && ")));
    o
}

/// The kernel's function in `prog`.
fn kernel<'a>(prog: &'a Program, name: &str) -> Option<&'a Func> {
    prog.funcs.iter().find(|f| f.kernel && f.name == name)
}

/// Kernel `name`'s module text `text` (`rs`'s, at any target) with its arguments named and typed as its source's.
pub fn apply(text: &str, prog: &Program, name: &str) -> String {
    let Some(f) = kernel(prog, name) else { return text.to_string() };
    // The structures its arguments are, or its buffers hold, and those they hold.
    let mut ids = Vec::new();
    for t in &f.params {
        match t {
            Ty::Ptr(e) => reach(prog, e, &mut ids),
            t => reach(prog, t, &mut ids),
        }
    }
    let mut taken: Vec<String> = Vec::new();
    let mut structs = Vec::new();
    for &s in &ids {
        let c = &prog.structs[s as usize].name;
        let n = fresh(if c.is_empty() { "Struct" } else { c }, text, &taken);
        taken.push(n.clone());
        structs.push((s, n));
    }
    let names = Names { structs };
    // Each buffer's and structure's whole passing to the parameter that is it, marked: those keep its type.
    let passed: Vec<usize> = f.params.iter().enumerate().filter(|(_, t)| matches!(t, Ty::Ptr(_) | Ty::Struct(_))).map(|(k, _)| k).collect();
    let mut out = mark_passed(text, &passed);
    let mut named: Vec<(usize, String)> = Vec::new();
    for (k, t) in f.params.iter().enumerate() {
        let tok = format!("arg{k}");
        let c = f.names.get(k).map_or("", |s| s.as_str());
        let n = fresh(if c.is_empty() { &tok } else { c }, &out, &taken);
        match t {
            // A buffer whose binding is never a variable the code moves (`let mut arg1`): its elements' pointer.
            Ty::Ptr(e) if has_word(&out, &tok) && !out.contains(&format!("mut {tok}")) => {
                let Some(el) = names.ty(e).filter(|_| !matches!(**e, Ty::Ptr(_))) else { continue };
                let ro = f.ro.get(k).copied().unwrap_or(false);
                let p = format!("{} {el}", if ro { "*const" } else { "*mut" });
                out = buffer(&out, &tok, &n, &el, &p, k);
                named.push((k, n.clone()));
                taken.push(n);
            }
            Ty::Struct(s) if has_word(&out, &tok) => {
                let sn = names.of(*s).to_string();
                let mut ls = Vec::new();
                leaves(prog, &names, t, 0, "", &mut ls);
                out = structure(&out, &tok, &n, &sn, &ls, k);
                named.push((k, n.clone()));
                taken.push(n);
            }
            Ty::Bool | Ty::Int { .. } | Ty::Float(_) => {
                let renamed = scalar(&out, k, &n);
                if renamed != out {
                    out = renamed;
                    taken.push(n);
                }
            }
            _ => {}
        }
    }
    // The group's threadgroup memory (`let arg{k}: *const u8 = tg.as_mut_ptr() ...`, past the kernel's arguments):
    // `shared`, its bytes, and the values the emitter names after it (`arg{k}_x13`) `shared_x13`.
    if let Some(at) = out.find(": *const u8 = tg.as_mut_ptr() as *const u8;")
        && let Some(st) = out[..at].rfind("let arg")
        && let Ok(k) = out[st + 7..at].parse::<usize>()
    {
        let tok = format!("arg{k}");
        let n = fresh("shared", &out, &taken);
        out = rewrite(&out, &tok, |_, _| (0, 0, n.clone()));
        out = out.replace(&format!("{tok}_x"), &format!("{n}_x"));
        taken.push(n);
    }
    // The marks: the typed name where it was given one, else the emitter's.
    for &k in &passed {
        let n = named.iter().find(|x| x.0 == k).map_or_else(|| format!("arg{k}"), |x| x.1.clone());
        out = out.replace(&marker(k), &n);
    }
    if names.structs.is_empty() {
        return out;
    }
    // The structures, after the module's `use` lines.
    let defs: String = names.structs.iter().map(|(s, _)| format!("\n{}", define(prog, &names, *s))).collect();
    let at = out.match_indices("\nuse ").last().map(|(i, _)| i + 1 + out[i + 1..].find('\n').unwrap_or(0) + 1).unwrap_or(0);
    out.insert_str(at, &defs);
    out
}

/// Buffer `tok` as `n`, a pointer `p` to elements `el`.
fn buffer(text: &str, tok: &str, n: &str, el: &str, p: &str, k: usize) -> String {
    let entry = format!(": *const u8 = (*argv.add({k}) as *const *const u8)");
    let casts = [format!(" as *const {el})"), format!(" as *mut {el})")];
    rewrite(text, tok, |before, after| {
        if after.starts_with(&entry) {
            return (0, entry.len(), format!("{n}: {p} = (*argv.add({k}) as *const {p})"));
        }
        if after.starts_with(": *const u8") {
            return (0, ": *const u8".len(), format!("{n}: {p}"));
        }
        // A cast to its elements' pointer, in parentheses: the pointer itself.
        if before.ends_with('(')
            && let Some(c) = casts.iter().find(|c| after.starts_with(c.as_str()))
        {
            return (1, c.len(), n.to_string());
        }
        // Any other cast (a pointer's, an address's) is of the pointer; a method is of its bytes' address.
        if after.starts_with(" as ") || after.starts_with(".is_null()") {
            return (0, 0, n.to_string());
        }
        // Elsewhere (a method, a value bound or stored, an argument of a parameter that is not this buffer): its
        // bytes' address, as the emitter wrote it.
        (0, 0, format!("({n} as *const u8)"))
    })
}

/// Structure argument `tok` as `n`, a reference to structure `sn` whose scalars are `ls`.
fn structure(text: &str, tok: &str, n: &str, sn: &str, ls: &[(u64, String, String)], k: usize) -> String {
    let entry = format!(": *const u8 = *argv.add({k});");
    let field = |off: u64, ty: &str| ls.iter().find(|l| l.0 == off && l.1 == ty).map(|l| format!("{n}{}", l.2));
    rewrite(text, tok, |before, after| {
        if after.starts_with(&entry) {
            return (0, entry.len(), format!("{n}: &{sn} = &(*argv.add({k}) as *const {sn}).read_unaligned();"));
        }
        if after.starts_with(": *const u8") {
            return (0, ": *const u8".len(), format!("{n}: &{sn}"));
        }
        // A field's read, at its offset as its type: the field.
        if before.ends_with('(') {
            let (off, rest) = match after.strip_prefix(".wrapping_add(") {
                Some(r) => {
                    let d = r.find(|c: char| !c.is_ascii_digit()).unwrap_or(0);
                    let tail = &r[d..];
                    let tail = tail.strip_prefix("usize").unwrap_or(tail);
                    match (r[..d].parse::<u64>(), tail.strip_prefix(')')) {
                        (Ok(o), Some(t)) => (Some(o), t),
                        _ => (None, after),
                    }
                }
                None => (Some(0), after),
            };
            if let Some(off) = off
                && let Some(r) = rest.strip_prefix(" as *const ")
                && let Some(e) = r.find(").read_unaligned()")
                && let Some(x) = field(off, &r[..e])
            {
                let used = after.len() - r.len() + e + ").read_unaligned()".len();
                return (1, used, x);
            }
        }
        // Elsewhere: its bytes' address.
        (0, 0, format!("core::ptr::from_ref({n}).cast::<u8>()"))
    })
}

/// Scalar argument `k` named `n` in each launch's entry that reads it (`let x{off}: T = (*argv.add(k) ...`).
fn scalar(text: &str, k: usize, n: &str) -> String {
    let read = format!(" = (*argv.add({k}) as *const ");
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    // Each entry: from its signature to its closing brace at the top level.
    while let Some(s) = rest.find("(argv: *const *const u8") {
        let e = rest[s..].find("\n}\n").map_or(rest.len(), |e| s + e + 3);
        let (head, body, tail) = (&rest[..s], &rest[s..e], &rest[e..]);
        out.push_str(head);
        let var = body.lines().find_map(|l| {
            let l = l.trim_start();
            let v = l.strip_prefix("let ")?;
            let (name, r) = v.split_once(':')?;
            (r.contains(&read) && name.starts_with('x')).then(|| name.to_string())
        });
        match var {
            Some(v) => out.push_str(&rewrite(body, &v, |_, _| (0, 0, n.to_string()))),
            None => out.push_str(body),
        }
        rest = tail;
    }
    out.push_str(rest);
    out
}

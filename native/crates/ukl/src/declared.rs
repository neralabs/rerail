//! The kernels of a source as static declarations (decision 0731), as MLDB's CPU shim made them: each
//! `UKL_DEFINE_KERNEL`'s library, name and rows, known on the host without compiling the kernel or reading a device's
//! module. A build step preprocesses the source for the CPU with `UKL_DECLARATIONS` defined (`ukl_cpu_shim.h`), which
//! writes each kernel as one marker, `__ukl_declared_kernel("Library", "Name", "rows as written, expanded")`, and
//! `declarations` reads the markers. The rows are expanded first, so a kernel that gives them as a macro (a grid's
//! shared rows) is declared with its own. Each `UKL_REFLECT_STRUCT` is declared too (`__ukl_declared_struct`): an
//! `ARGS` row's structure and its fields' names, the parameters a launch fills it with.

use crate::{Backend, Preprocess};

/// One row of a kernel: `ROBUFFER, uint32_t, keys, "[n]"`. `bounds` is the row's fourth field as written, a string
/// literal's text without its quotes (`[n]`), a number (a `SHARED` row's count), or empty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub access: String,
    pub ty: String,
    pub name: String,
    pub bounds: String,
}

/// A kernel declared in a source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kernel {
    pub library: String,
    pub name: String,
    pub rows: Vec<Row>,
}

/// A structure an `ARGS` row passes, and its fields' names, as `UKL_REFLECT_STRUCT` names them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
    pub name: String,
    pub fields: Vec<String>,
    /// Each field's type, from the structure's definition (`struct_types`): empty where it is not a plain
    /// `type name;` (an array, a bit field) or the definition is not found.
    pub types: Vec<String>,
}

/// What a source declares: its kernels and its structures, each in the source's order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Declarations {
    pub kernels: Vec<Kernel>,
    pub structs: Vec<Struct>,
}

pub use rerail_ukl_rows::{size_of, Declared, DeclaredRow, DeclaredStruct};

/// `d` as Rust items, `pub static KERNELS: &[Declared]` and `pub static STRUCTS: &[DeclaredStruct]`, for a build
/// step's output (`include!`).
pub fn rust(d: &Declarations) -> String {
    let mut out = String::from("pub static STRUCTS: &[rerail_ukl::declared::DeclaredStruct] = &[\n");
    for s in &d.structs {
        out += &format!("    rerail_ukl::declared::DeclaredStruct {{ name: {:?}, fields: &{:?}, types: &{:?} }},\n", s.name, s.fields, s.types);
    }
    out += "];\npub static KERNELS: &[rerail_ukl::declared::Declared] = &[\n";
    for k in &d.kernels {
        out += &format!("    rerail_ukl::declared::Declared {{ library: {:?}, name: {:?}, rows: &[\n", k.library, k.name);
        for r in &k.rows {
            out += &format!(
                "        rerail_ukl::declared::DeclaredRow {{ access: {:?}, ty: {:?}, name: {:?}, bounds: {:?} }},\n",
                r.access, r.ty, r.name, r.bounds
            );
        }
        out += "    ] },\n";
    }
    out + "];\n"
}

/// The markers the declarations shim writes for each kernel and structure.
const MARKER: &str = "__ukl_declared_kernel";
const STRUCT_MARKER: &str = "__ukl_declared_struct";

/// The kernels `main` defines, its includes searched in `dirs` first, then UKL's own.
pub fn declarations(main: &str, dirs: &[&str]) -> Result<Declarations, String> {
    let mut p = Preprocess::new(Backend::Cpu).define("UKL_DECLARATIONS", None);
    for d in dirs {
        p = p.dir(*d);
    }
    let text = p.run(main).map_err(|e| format!("{main}: {e}"))?;
    read(&text)
}

/// The kernels the source `text` defines (named `name`, its includes UKL's): `declarations` of a text a program
/// holds, such as a run's own kernels compiled at run time (`rerail-gpu`'s `kernels::program`).
pub fn declarations_of(name: &str, text: &str) -> Result<Declarations, String> {
    let path = format!("/<kernels>/{name}");
    let text = Preprocess::new(Backend::Cpu).define("UKL_DECLARATIONS", None).file(&path, text).run(&path).map_err(|e| format!("{name}: {e}"))?;
    read(&text)
}

impl Declarations {
    /// The declarations as the static tables a build step writes (`rust`), made once and kept for the process: what
    /// a checker of declarations read at run time takes (`rerail_uglycl::check`).
    pub fn leak(self) -> (&'static [Declared], &'static [DeclaredStruct]) {
        fn s(v: String) -> &'static str {
            Box::leak(v.into_boxed_str())
        }
        let structs = self.structs.into_iter().map(|t| DeclaredStruct { name: s(t.name), fields: t.fields.into_iter().map(s).collect::<Vec<_>>().leak(), types: t.types.into_iter().map(s).collect::<Vec<_>>().leak() });
        let kernels = self.kernels.into_iter().map(|k| Declared {
            library: s(k.library),
            name: s(k.name),
            rows: k.rows.into_iter().map(|r| DeclaredRow { access: s(r.access), ty: s(r.ty), name: s(r.name), bounds: s(r.bounds) }).collect::<Vec<_>>().leak(),
        });
        (kernels.collect::<Vec<_>>().leak(), structs.collect::<Vec<_>>().leak())
    }
}

/// What a source preprocessed with `UKL_DECLARATIONS` declares: its markers, in the source's order.
pub fn read(text: &str) -> Result<Declarations, String> {
    let mut structs = Vec::new();
    let mut at = 0;
    while let Some(found) = text[at..].find(STRUCT_MARKER) {
        let start = at + found + STRUCT_MARKER.len();
        let open = start + text[start..].find('(').ok_or("a marker without its arguments")?;
        let (name, i) = literal(text, open + 1)?;
        let (fields, i) = literal(text, i)?;
        let fields: Vec<String> = split_top(&fields).into_iter().filter(|f| !f.is_empty()).map(str::to_owned).collect();
        let declared = struct_types(text, &name);
        let types = fields.iter().map(|f| declared.iter().find(|(n, _)| n == f).map(|(_, t)| t.clone()).unwrap_or_default()).collect();
        structs.push(Struct { name, fields, types });
        at = i;
    }
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(found) = text[at..].find(MARKER) {
        let start = at + found + MARKER.len();
        let open = start + text[start..].find('(').ok_or("a marker without its arguments")?;
        let mut args = Vec::new();
        let mut i = open + 1;
        for _ in 0..3 {
            let (s, next) = literal(text, i)?;
            args.push(s);
            i = next;
        }
        let [library, name, rows]: [String; 3] = args.try_into().expect("three arguments");
        let fields = split_top(&rows);
        if !fields.len().is_multiple_of(4) {
            return Err(format!("kernel {name}: {} row fields, not four a row", fields.len()));
        }
        let rows = fields
            .chunks(4)
            .map(|f| Row { access: f[0].to_owned(), ty: f[1].to_owned(), name: f[2].to_owned(), bounds: unquoted(f[3]) })
            .collect();
        out.push(Kernel { library, name, rows });
        at = i;
    }
    Ok(Declarations { kernels: out, structs })
}

/// The fields of structure `name`'s definition in `text` (`struct name { ... }` or `typedef struct name { ... } name;`,
/// or `typedef struct { ... } name;`): each plain `type field;` declaration's (field, type). Arrays, bit fields and
/// declarations of several names are left out.
fn struct_types(text: &str, name: &str) -> Vec<(String, String)> {
    let is_ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
    // The body of the definition: after `struct name {`, or before `} name;` of a typedef.
    let mut body = None;
    let mut at = 0;
    while let Some(f) = text[at..].find("struct") {
        let s = at + f;
        at = s + 6;
        if text[..s].chars().next_back().is_some_and(is_ident) || text[at..].chars().next().is_some_and(is_ident) {
            continue;
        }
        let rest = text[at..].trim_start();
        let named = rest.strip_prefix(name).filter(|r| !r.starts_with(is_ident)).map(str::trim_start);
        let open = match named {
            Some(r) if r.starts_with('{') => text.len() - r.len(),
            _ if rest.starts_with('{') => text.len() - rest.len(),
            _ => continue,
        };
        let Some(close) = text[open..].find('}').map(|c| open + c) else { break };
        // An anonymous typedef's body is `name`'s only where `} name;` follows it.
        if named.is_none() && !text[close + 1..].trim_start().strip_prefix(name).is_some_and(|r| r.trim_start().starts_with(';')) {
            continue;
        }
        body = Some(&text[open + 1..close]);
        break;
    }
    let Some(body) = body else { return Vec::new() };
    let mut out = Vec::new();
    for decl in body.split(';') {
        // Comments the preprocessor kept are gone; a line's leftover attributes are not fields.
        let decl = decl.trim();
        if decl.is_empty() || decl.contains(['[', ':', ',', '(']) {
            continue;
        }
        let words: Vec<&str> = decl.split_whitespace().collect();
        if let [ty @ .., field] = &words[..]
            && !ty.is_empty()
            && field.chars().all(is_ident)
        {
            out.push(((*field).to_owned(), ty.join(" ")));
        }
    }
    out
}

/// The string literals from `i` on, adjacent ones joined (the preprocessor's stringizing writes one), and past them.
fn literal(text: &str, mut i: usize) -> Result<(String, usize), String> {
    let b = text.as_bytes();
    let mut out = String::new();
    let mut found = false;
    loop {
        while i < b.len() && (b[i].is_ascii_whitespace() || (b[i] == b',' && !found)) {
            i += 1;
        }
        if b.get(i) != Some(&b'"') {
            break;
        }
        found = true;
        i += 1;
        while i < b.len() && b[i] != b'"' {
            if b[i] == b'\\' && i + 1 < b.len() {
                i += 1;
                out.push(match b[i] {
                    b'n' => '\n',
                    b't' => '\t',
                    c => c as char,
                });
            } else {
                // A multi-byte character whole.
                let ch = text[i..].chars().next().expect("a character");
                out.push(ch);
                i += ch.len_utf8() - 1;
            }
            i += 1;
        }
        i += 1;
    }
    if !found {
        return Err(format!("a marker's argument is not a string at byte {i}"));
    }
    Ok((out, i))
}

/// `"[n]"` as `[n]`; any other field as written.
fn unquoted(f: &str) -> String {
    let t = f.trim();
    if t.len() >= 2 && t.starts_with('"') && t.ends_with('"') { t[1..t.len() - 1].to_owned() } else { t.to_owned() }
}

/// `s` split at its top-level commas: not inside brackets, parentheses or a string, nor a template's `<...>` (outside
/// parentheses only, where `<` and `>` are not comparisons), as `rerail-device`'s rows reader splits them.
fn split_top(s: &str) -> Vec<&str> {
    let (mut out, mut depth, mut parens, mut quoted, mut start) = (Vec::new(), 0i32, 0i32, false, 0);
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'\\' if quoted => i += 1,
            b'"' => quoted = !quoted,
            b'(' if !quoted => {
                depth += 1;
                parens += 1;
            }
            b')' if !quoted => {
                depth -= 1;
                parens -= 1;
            }
            b'[' if !quoted => depth += 1,
            b']' if !quoted => depth -= 1,
            b'<' if !quoted && parens == 0 => depth += 1,
            b'>' if !quoted && parens == 0 => depth -= 1,
            b',' if !quoted && depth == 0 => {
                out.push(s[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    out.push(s[start..].trim());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A structure's fields' types from its definition, in each form a source defines one; an array, a bit field and a
    /// declaration of two names have none.
    #[test]
    fn a_structures_field_types_are_its_definitions() {
        let text = "typedef struct Depth { uint32_t depth; uint32_t numActive; } Depth;\n\
                    typedef struct { uint16_t a; unsigned int b; float c[4]; uint32_t d : 3; uint32_t e, f; } Anon;\n\
                    struct DepthAfter { int x; };\n";
        let own = |v: &[(&str, &str)]| v.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect::<Vec<_>>();
        assert_eq!(struct_types(text, "Depth"), own(&[("depth", "uint32_t"), ("numActive", "uint32_t")]));
        assert_eq!(struct_types(text, "Anon"), own(&[("a", "uint16_t"), ("b", "unsigned int")]));
        assert_eq!(struct_types(text, "DepthAfter"), own(&[("x", "int")]));
        assert!(struct_types(text, "Missing").is_empty());
        let d = rerail_ukl_rows::DeclaredStruct { name: "Anon", fields: &["a", "b"], types: &["uint16_t", "unsigned int"] };
        assert_eq!((d.field("a"), d.field("b"), d.size()), (Some((0, "uint16_t")), Some((4, "unsigned int")), Some(8)));
    }

    /// A kernel's rows as declared, its body not compiled; rows given as a macro are its own, expanded.
    #[test]
    fn a_sources_kernels_are_declared_with_their_rows() {
        let src = "#include <ukl>\n\
                   struct Args { uint32_t n; float scale; };\n\
                   UKL_REFLECT_STRUCT(Args, n, scale)\n\
                   #define SHARED_ROWS ROBUFFER, uint32_t, keys, \"[n]\", GID0, uint32_t, id, \n\
                   UKL_DEFINE_KERNEL(lib, first, SHARED_ROWS, RWBUFFER, uint32_t, out, \"[n + 1]\")\n\
                   { out[id] = keys[id] + undefined_in_this_build(id); }\n\
                   UKL_DEFINE_KERNEL(lib, second, SHARED, uint32_t, tile, 2, RWLOCAL, float, w, \"[threads]\")\n\
                   { }\n";
        let text = Preprocess::new(Backend::Cpu).define("UKL_DECLARATIONS", None).file("/k/main.ukl", src).run("/k/main.ukl").unwrap();
        let d = read(&text).unwrap();
        assert_eq!(d.structs, [Struct { name: "Args".into(), fields: vec!["n".into(), "scale".into()], types: vec!["uint32_t".into(), "float".into()] }]);
        let k = d.kernels;
        let row = |a: &str, t: &str, n: &str, b: &str| Row { access: a.into(), ty: t.into(), name: n.into(), bounds: b.into() };
        assert_eq!(
            k,
            [
                Kernel {
                    library: "lib".into(),
                    name: "first".into(),
                    rows: vec![row("ROBUFFER", "uint32_t", "keys", "[n]"), row("GID0", "uint32_t", "id", ""), row("RWBUFFER", "uint32_t", "out", "[n + 1]")],
                },
                Kernel { library: "lib".into(), name: "second".into(), rows: vec![row("SHARED", "uint32_t", "tile", "2"), row("RWLOCAL", "float", "w", "[threads]")] },
            ]
        );
    }

    /// The contract's rows (decision 0731) on every backend: the bound ones are the kernel's parameters, the launch
    /// facts are none, and every row is declared.
    #[test]
    fn the_contract_rows_preprocess_on_every_backend() {
        let src = "#include <ukl>\n\
                   UKL_DEFINE_KERNEL(lib, contract,\n\
                   DOMAIN,   uint32_t, t,       \"[n]\",\n\
                   ROBUFFER, uint32_t, keys,    \"[n]\",\n\
                   OUTBUF,   uint32_t, starts,  \"[n + 1]\",\n\
                   ROOM,     uint32_t, rkeys,   \"[runs]\",\n\
                   WORD,     uint32_t, runs,    \"[1]\",\n\
                   SCRATCH,  uint32_t, heads,   \"[n]\",\n\
                   LOCAL,    uint32_t, tile,    \"[threads]\",\n\
                   TUNE,     uint32_t, threads, 256,\n\
                   GRID,     uint32_t, groups,  \"[ceilDiv(n, threads)]\",\n\
                   GRID,     uint32_t, threads, \"[threads]\",\n\
                   SOLVE,    uint32_t, m,       \"n + 1\",\n\
                   GID0,     uint32_t, id,      )\n\
                   { if (id < keys[0]) starts[id] = rkeys[id] + runs[0] + heads[id] + tile[0]; }\n";
        for backend in [Backend::Metal { version: 310 }, Backend::Cuda { sm: 90 }, Backend::Hip { wave: 32 }, Backend::Cpu, Backend::OpenCl, Backend::Vec] {
            let mut p = Preprocess::new(backend).file("/k/main.ukl", src);
            if backend.is_c() {
                p = p.define("UKL_SIMD_WIDTH", Some("32u"));
            }
            let text = p.run("/k/main.ukl").unwrap_or_else(|e| panic!("{backend:?}: {e}"));
            let body = &text[text.rfind("contract").map_or(0, |i| i.saturating_sub(4000))..];
            for kind in ["DOMAIN", "OUTBUF", "ROOM", "WORD", "SCRATCH", "LOCAL", "TUNE", "GRID", "SOLVE"] {
                assert!(!body.contains(&format!("_{kind}(")), "{backend:?}: a {kind} row not expanded:\n{body}");
            }
            for name in ["keys", "starts", "rkeys", "runs", "heads", "tile"] {
                assert!(body.contains(name), "{backend:?}: no parameter {name}");
            }
            // A launch fact is no parameter: every list of the kernel's inner parameters names none of them.
            let mut at = 0;
            while let Some(i) = body[at..].find("contract_inner(") {
                let start = at + i + "contract_inner(".len();
                let end = start + body[start..].find(')').unwrap();
                let names: Vec<&str> = body[start..end].split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).collect();
                for fact in ["t", "groups", "threads", "m"] {
                    assert!(!names.contains(&fact), "{backend:?}: the fact {fact} is a parameter: {}", &body[start..end]);
                }
                at = end;
            }
            assert!(at > 0, "{backend:?}: no contract_inner");
        }
        let d = Preprocess::new(Backend::Cpu).define("UKL_DECLARATIONS", None).file("/k/main.ukl", src).run("/k/main.ukl").unwrap();
        let k = &read(&d).unwrap().kernels[0];
        let kinds: Vec<&str> = k.rows.iter().map(|r| r.access.as_str()).collect();
        assert_eq!(kinds, ["DOMAIN", "ROBUFFER", "OUTBUF", "ROOM", "WORD", "SCRATCH", "LOCAL", "TUNE", "GRID", "GRID", "SOLVE", "GID0"]);
        assert_eq!((k.rows[7].bounds.as_str(), k.rows[8].bounds.as_str()), ("256", "[ceilDiv(n, threads)]"));
    }
}

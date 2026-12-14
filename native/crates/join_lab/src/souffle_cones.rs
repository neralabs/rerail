//! Soufflé baseline backend for the cone lab (`souffle` interpreter and `souffle-c` compiled C++).
//!
//! Translates a `cones::Plan` into a Soufflé `.dl` program over the same numeric base tables (`b_*`) and symbol table
//! (`sym`, loaded via SQLite so embedded tabs/newlines stay intact), verifies every exit's rows bit-for-bit against the
//! engine's capture (`cones::compare`), extracts pure compute time (`runtime + copytime`, excluding TSV/SQLite I/O) from
//! Soufflé's JSON profile (`-p`), and records the transformed RAM + chosen indexes (`--show=transformed-ram`) as JSON
//! for the side-by-side plan viewer.

use crate::cones::{self, Bases, Dom, Lit, Plan, Rule, Source, Term, Want, compare, json_str, pg_group, pg_rx, rule_doms, table};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

type Res<T> = Result<T, String>;

const NULL_NUM_SENTINEL: i64 = -9_223_372_036_854_775_807;
const NULL_STR_SENTINEL: &str = "__RR_NULL_SENTINEL__";

/// All Soufflé functors compiled once into a shared library (for the interpreter) and linked into `souffle-c` binaries.
const FUNCTORS_CPP: &str = r##"
#include <algorithm>
#include <array>
#include <cctype>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <regex>
#include <string>
#include <unordered_map>
#include <vector>

namespace {
constexpr int64_t kNullNum = -9223372036854775807LL;
constexpr const char* kNullStr = "__RR_NULL_SENTINEL__";

// UTF-8 codepoint byte offsets (indices 0..=n_chars).
std::vector<size_t> utf8_offsets(const std::string& s) {
    std::vector<size_t> off;
    off.reserve(s.size() + 1);
    size_t i = 0;
    while (i < s.size()) {
        off.push_back(i);
        unsigned char c = static_cast<unsigned char>(s[i]);
        if (c < 0x80) i += 1;
        else if ((c & 0xE0) == 0xC0) i += 2;
        else if ((c & 0xF0) == 0xE0) i += 3;
        else if ((c & 0xF8) == 0xF0) i += 4;
        else i += 1;
    }
    off.push_back(s.size());
    return off;
}

const std::regex* get_regex(const char* pat) {
    if (!pat) return nullptr;
    thread_local std::unordered_map<std::string, std::pair<bool, std::regex>> cache;
    std::string key(pat);
    auto it = cache.find(key);
    if (it != cache.end()) return it->second.first ? &it->second.second : nullptr;
    // Translate leading Rust/PCRE inline flags `(?ism-u)` for std::regex ECMAScript.
    std::string p = key;
    auto flags = std::regex::ECMAScript;
    bool dotall = false;
    while (p.size() >= 3 && p[0] == '(' && p[1] == '?') {
        size_t close = p.find(')');
        if (close == std::string::npos) break;
        std::string fl = p.substr(2, close - 2);
        bool only_flags = !fl.empty();
        for (char c : fl) {
            if (c != 'i' && c != 's' && c != 'm' && c != 'u' && c != 'U' && c != 'x' && c != '-') {
                only_flags = false;
                break;
            }
        }
        if (!only_flags) break;
        bool neg = false;
        for (char c : fl) {
            if (c == '-') { neg = true; continue; }
            if (!neg && c == 'i') flags |= std::regex::icase;
            if (!neg && c == 's') dotall = true;
        }
        p.erase(0, close + 1);
    }
    if (dotall) {
        std::string expanded;
        expanded.reserve(p.size() + 16);
        bool in_class = false;
        for (size_t i = 0; i < p.size(); ++i) {
            if (p[i] == '\\' && i + 1 < p.size()) {
                expanded.push_back(p[i]);
                expanded.push_back(p[i + 1]);
                ++i;
            } else if (in_class) {
                if (p[i] == ']') in_class = false;
                expanded.push_back(p[i]);
            } else if (p[i] == '[') {
                in_class = true;
                expanded.push_back(p[i]);
            } else if (p[i] == '.') {
                expanded.append("[\\s\\S]");
            } else {
                expanded.push_back(p[i]);
            }
        }
        p = std::move(expanded);
    }
    try {
        auto [ins, _] = cache.emplace(key, std::make_pair(true, std::regex(p, flags)));
        return &ins->second.second;
    } catch (...) {
        cache.emplace(key, std::make_pair(false, std::regex()));
        return nullptr;
    }
}

std::string sha256_hex(const std::string& input) {
    static const uint32_t k[64] = {
        0x428a2f98,0x71374491,0xb5c0fbcf,0xe9b5dba5,0x3956c25b,0x59f111f1,0x923f82a4,0xab1c5ed5,
        0xd807aa98,0x12835b01,0x243185be,0x550c7dc3,0x72be5d74,0x80deb1fe,0x9bdc06a7,0xc19bf174,
        0xe49b69c1,0xefbe4786,0x0fc19dc6,0x240ca1cc,0x2de92c6f,0x4a7484aa,0x5cb0a9dc,0x76f988da,
        0x983e5152,0xa831c66d,0xb00327c8,0xbf597fc7,0xc6e00bf3,0xd5a79147,0x06ca6351,0x14292967,
        0x27b70a85,0x2e1b2138,0x4d2c6dfc,0x53380d13,0x650a7354,0x766a0abb,0x81c2c92e,0x92722c85,
        0xa2bfe8a1,0xa81a664b,0xc24b8b70,0xc76c51a3,0xd192e819,0xd6990624,0xf40e3585,0x106aa070,
        0x19a4c116,0x1e376c08,0x2748774c,0x34b0bcb5,0x391c0cb3,0x4ed8aa4a,0x5b9cca4f,0x682e6ff3,
        0x748f82ee,0x78a5636f,0x84c87814,0x8cc70208,0x90befffa,0xa4506ceb,0xbef9a3f7,0xc67178f2
    };
    auto rotr = [](uint32_t x, uint32_t n) { return (x >> n) | (x << (32 - n)); };
    uint32_t h[8] = {
        0x6a09e667,0xbb67ae85,0x3c6ef372,0xa54ff53a,0x510e527f,0x9b05688c,0x1f83d9ab,0x5be0cd19
    };
    std::vector<uint8_t> msg(input.begin(), input.end());
    uint64_t bitlen = static_cast<uint64_t>(msg.size()) * 8;
    msg.push_back(0x80);
    while ((msg.size() % 64) != 56) msg.push_back(0);
    for (int i = 7; i >= 0; --i) msg.push_back(static_cast<uint8_t>((bitlen >> (i * 8)) & 0xff));
    for (size_t off = 0; off < msg.size(); off += 64) {
        uint32_t w[64];
        for (int i = 0; i < 16; ++i) {
            w[i] = (uint32_t(msg[off + 4*i]) << 24) | (uint32_t(msg[off + 4*i + 1]) << 16)
                 | (uint32_t(msg[off + 4*i + 2]) << 8) | uint32_t(msg[off + 4*i + 3]);
        }
        for (int i = 16; i < 64; ++i) {
            uint32_t s0 = rotr(w[i-15], 7) ^ rotr(w[i-15], 18) ^ (w[i-15] >> 3);
            uint32_t s1 = rotr(w[i-2], 17) ^ rotr(w[i-2], 19) ^ (w[i-2] >> 10);
            w[i] = w[i-16] + s0 + w[i-7] + s1;
        }
        uint32_t a=h[0], b=h[1], c=h[2], d=h[3], e=h[4], f=h[5], g=h[6], hh=h[7];
        for (int i = 0; i < 64; ++i) {
            uint32_t S1 = rotr(e, 6) ^ rotr(e, 11) ^ rotr(e, 25);
            uint32_t ch = (e & f) ^ ((~e) & g);
            uint32_t t1 = hh + S1 + ch + k[i] + w[i];
            uint32_t S0 = rotr(a, 2) ^ rotr(a, 13) ^ rotr(a, 22);
            uint32_t maj = (a & b) ^ (a & c) ^ (b & c);
            uint32_t t2 = S0 + maj;
            hh = g; g = f; f = e; e = d + t1; d = c; c = b; b = a; a = t1 + t2;
        }
        h[0]+=a; h[1]+=b; h[2]+=c; h[3]+=d; h[4]+=e; h[5]+=f; h[6]+=g; h[7]+=hh;
    }
    char out[65];
    for (int i = 0; i < 8; ++i) std::snprintf(out + i*8, 9, "%08x", h[i]);
    out[64] = '\0';
    return std::string(out);
}
} // namespace

extern "C" {

const char* rr_cat(const char* a, const char* b) {
    thread_local std::string buf;
    if (!a || a[0] == '\0') buf = b ? b : "";
    else { buf.assign(a); buf.push_back('.'); if (b) buf.append(b); }
    return buf.c_str();
}

int64_t rr_strlen(const char* s) {
    if (!s) return 0;
    auto off = utf8_offsets(s);
    return static_cast<int64_t>(off.size() - 1);
}

int64_t rr_contains(const char* s, const char* sub) {
    if (!s || !sub) return 0;
    return std::strstr(s, sub) != nullptr ? 1 : 0;
}

int64_t rr_prefix(const char* s, const char* p) {
    if (!s || !p) return 0;
    size_t pl = std::strlen(p);
    return std::strncmp(s, p, pl) == 0 ? 1 : 0;
}

int64_t rr_suffix(const char* s, const char* p) {
    if (!s || !p) return 0;
    size_t sl = std::strlen(s), pl = std::strlen(p);
    if (pl > sl) return 0;
    return std::memcmp(s + sl - pl, p, pl) == 0 ? 1 : 0;
}

int64_t rr_sql_instr(const char* s, const char* sub) {
    if (!s || !sub) return 0;
    if (sub[0] == '\0') return 1;
    std::string ss(s);
    size_t pos = ss.find(sub);
    if (pos == std::string::npos) return 0;
    auto off = utf8_offsets(ss);
    auto it = std::lower_bound(off.begin(), off.end(), pos);
    return static_cast<int64_t>(it - off.begin()) + 1;
}

const char* rr_sql_trim(const char* s) {
    thread_local std::string buf;
    if (!s) { buf.clear(); return buf.c_str(); }
    const char* l = s;
    const char* r = s + std::strlen(s);
    while (l < r && *l == ' ') ++l;
    while (r > l && *(r - 1) == ' ') --r;
    buf.assign(l, r);
    return buf.c_str();
}

const char* rr_ascii_lower(const char* s) {
    thread_local std::string buf;
    buf = s ? s : "";
    for (char& c : buf) if (c >= 'A' && c <= 'Z') c = static_cast<char>(c - 'A' + 'a');
    return buf.c_str();
}

const char* rr_head(const char* s) {
    thread_local std::string buf;
    if (!s) { buf.clear(); return buf.c_str(); }
    const char* dot = std::strchr(s, '.');
    if (dot) buf.assign(s, dot);
    else buf.assign(s);
    return buf.c_str();
}

const char* rr_pkg_up(const char* s, int64_t k) {
    thread_local std::string buf;
    if (!s || s[0] == '\0') { buf.clear(); return buf.c_str(); }
    std::string ss(s);
    std::vector<std::string> parts;
    size_t start = 0;
    while (true) {
        size_t pos = ss.find('.', start);
        if (pos == std::string::npos) { parts.push_back(ss.substr(start)); break; }
        parts.push_back(ss.substr(start, pos - start));
        start = pos + 1;
    }
    int64_t drop = k < 0 ? 0 : k;
    size_t keep = drop >= static_cast<int64_t>(parts.size()) ? 0 : parts.size() - static_cast<size_t>(drop);
    buf.clear();
    for (size_t i = 0; i < keep; ++i) {
        if (i) buf.push_back('.');
        buf.append(parts[i]);
    }
    return buf.c_str();
}

const char* rr_zero_pad(int64_t v, int64_t w) {
    thread_local std::string buf;
    bool neg = v < 0;
    uint64_t av = neg ? static_cast<uint64_t>(-(v + 1)) + 1 : static_cast<uint64_t>(v);
    std::string digits = std::to_string(av);
    int64_t target = w < 0 ? 0 : w;
    if (neg) {
        int64_t pad = target - 1 - static_cast<int64_t>(digits.size());
        buf = "-";
        if (pad > 0) buf.append(static_cast<size_t>(pad), '0');
        buf.append(digits);
    } else {
        int64_t pad = target - static_cast<int64_t>(digits.size());
        buf.clear();
        if (pad > 0) buf.append(static_cast<size_t>(pad), '0');
        buf.append(digits);
    }
    return buf.c_str();
}

const char* rr_substr(const char* s, int64_t i, int64_t n) {
    thread_local std::string buf;
    if (!s) { buf.clear(); return buf.c_str(); }
    std::string ss(s);
    auto off = utf8_offsets(ss);
    int64_t len = static_cast<int64_t>(off.size() - 1);
    int64_t start, end;
    if (n < 0) {
        int64_t pos = i;
        if (pos < 0) pos = len + pos + 1;
        end = std::max<int64_t>(0, std::min(len, pos));
        start = std::max<int64_t>(0, std::min(len, pos + n));
    } else {
        int64_t pos = i;
        if (pos < 0) pos = len + pos;
        start = std::max<int64_t>(0, std::min(len, pos));
        end = std::max<int64_t>(start, std::min(len, pos + n));
    }
    buf = ss.substr(off[static_cast<size_t>(start)], off[static_cast<size_t>(end)] - off[static_cast<size_t>(start)]);
    return buf.c_str();
}

int64_t rr_to_number(const char* s) {
    if (!s) return kNullNum;
    const char* p = s;
    while (*p == ' ' || *p == '\t' || *p == '\n' || *p == '\r') ++p;
    if (*p == '\0') return kNullNum;
    char* end = nullptr;
    long long v = std::strtoll(p, &end, 10);
    if (end == p) return kNullNum;
    while (*end == ' ' || *end == '\t' || *end == '\n' || *end == '\r') ++end;
    if (*end != '\0') return kNullNum;
    return static_cast<int64_t>(v);
}

int64_t rr_rx_find(const char* s, const char* pat) {
    if (!s || !pat) return 0;
    const std::regex* re = get_regex(pat);
    if (!re) return 0;
    return std::regex_search(s, *re) ? 1 : 0;
}

const char* rr_rx_replace(const char* s, const char* pat, const char* repl) {
    thread_local std::string buf;
    if (!s || !pat || !repl) { buf = kNullStr; return buf.c_str(); }
    const std::regex* re = get_regex(pat);
    if (!re) { buf = kNullStr; return buf.c_str(); }
    buf = std::regex_replace(std::string(s), *re, std::string(repl));
    return buf.c_str();
}

const char* rr_rx_extract(const char* s, const char* pat, int64_t grp) {
    thread_local std::string buf;
    if (!s || !pat || grp < 0) { buf = kNullStr; return buf.c_str(); }
    const std::regex* re = get_regex(pat);
    if (!re) { buf = kNullStr; return buf.c_str(); }
    std::cmatch m;
    if (!std::regex_search(s, m, *re)) { buf = kNullStr; return buf.c_str(); }
    if (static_cast<size_t>(grp) >= m.size() || !m[static_cast<size_t>(grp)].matched) { buf = kNullStr; return buf.c_str(); }
    buf = m[static_cast<size_t>(grp)].str();
    return buf.c_str();
}

const char* rr_sha256(const char* s) {
    thread_local std::string buf;
    buf = sha256_hex(s ? std::string(s) : std::string());
    return buf.c_str();
}

int64_t rr_doc(int64_t x) { return x >> 32; }

int64_t rr_rx_count(const char* s, const char* pat) {
    if (!s || !pat) return 0;
    const std::regex* re = get_regex(pat);
    if (!re) return 0;
    std::string ss(s);
    auto begin = std::sregex_iterator(ss.begin(), ss.end(), *re);
    auto end = std::sregex_iterator();
    return static_cast<int64_t>(std::distance(begin, end));
}

const char* rr_ascii_upper(const char* s) {
    thread_local std::string buf;
    buf = s ? s : "";
    for (char& c : buf) if (c >= 'a' && c <= 'z') c = static_cast<char>(c - 'a' + 'A');
    return buf.c_str();
}

const char* rr_slice(const char* s, int64_t a, int64_t b) {
    int64_t n = b > a ? (b - a) : 0;
    return rr_substr(s, a, n);
}

const char* rr_json_str(const char* s) {
    thread_local std::string buf;
    buf = "\"";
    if (s) {
        for (const unsigned char* p = reinterpret_cast<const unsigned char*>(s); *p; ++p) {
            unsigned char c = *p;
            if (c == '"') buf.append("\\\"");
            else if (c == '\\') buf.append("\\\\");
            else if (c == '\b') buf.append("\\b");
            else if (c == '\f') buf.append("\\f");
            else if (c == '\n') buf.append("\\n");
            else if (c == '\r') buf.append("\\r");
            else if (c == '\t') buf.append("\\t");
            else if (c < 0x20) {
                char hex[8];
                std::snprintf(hex, sizeof(hex), "\\u%04x", c);
                buf.append(hex);
            } else {
                buf.push_back(static_cast<char>(c));
            }
        }
    }
    buf.push_back('"');
    return buf.c_str();
}

} // extern "C"
"##;

pub struct SouffleProg {
    pub dl: String,
    pub uses_sym: bool,
    pub uses_functors: bool,
    pub uses_cat_split: bool,
    pub uses_glob_rx: bool,
    pub fn_tables: BTreeSet<String>,
    pub width: usize,
}

fn dl_str(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '\\' => o.push_str("\\\\"),
            '"' => o.push_str("\\\""),
            '\n' => o.push_str("\\n"),
            '\t' => o.push_str("\\t"),
            '\r' => o.push_str("\\r"),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

fn dl_var(v: &str) -> String {
    let mut out = String::from("v_");
    for c in v.chars() {
        if c.is_ascii_alphanumeric() || c == '_' {
            out.push(c);
        } else {
            out.push('_');
        }
    }
    out
}

struct DlGen<'a> {
    plan: &'a Plan,
    uses_sym: bool,
    uses_cat_split: bool,
    uses_glob_rx: bool,
    functors: BTreeSet<&'static str>,
    fn_tables: BTreeSet<String>,
    extra_decls: Vec<String>,
    extra_rules: Vec<String>,
    fresh: usize,
}

impl<'a> DlGen<'a> {
    fn new(plan: &'a Plan) -> Self {
        Self {
            plan,
            uses_sym: false,
            uses_cat_split: false,
            uses_glob_rx: false,
            functors: BTreeSet::new(),
            fn_tables: BTreeSet::new(),
            extra_decls: Vec::new(),
            extra_rules: Vec::new(),
            fresh: 0,
        }
    }

    fn next_id(&mut self) -> usize {
        self.fresh += 1;
        self.fresh
    }

    fn dom(&self, rel: &str, c: usize) -> Dom {
        self.plan.doms.get(&(rel.to_owned(), c)).copied().unwrap_or(Dom::Name)
    }

    fn konst(&self, t: &Term, d: Dom) -> Res<i64> {
        match t {
            Term::Str(s) if d == Dom::Name => self.plan.consts.get(s).copied().ok_or_else(|| format!("const {s:?} missing")),
            Term::Str(s) => Ok(self.plan.kinds.get(&(s.clone(), d)).copied().unwrap_or(-1)),
            Term::Int(i) => Ok(*i),
            _ => Err(format!("{t:?} is not a constant")),
        }
    }

    fn sym_to_num(&mut self, sym_expr: String, extra_lits: &mut Vec<String>) -> String {
        self.uses_sym = true;
        let id = format!("id_{}", self.next_id());
        extra_lits.push(format!("sym({id}, {sym_expr})"));
        id
    }

    fn num_to_sym(&mut self, num_expr: String, extra_lits: &mut Vec<String>) -> String {
        self.uses_sym = true;
        let t = format!("tx_{}", self.next_id());
        extra_lits.push(format!("sym({num_expr}, {t})"));
        t
    }

    fn expr_num(
        &mut self,
        t: &Term,
        num_bound: &HashMap<String, String>,
        txt_bound: &HashMap<String, String>,
        d: Dom,
        vars: &HashMap<String, Dom>,
        extra_lits: &mut Vec<String>,
    ) -> Res<String> {
        match t {
            Term::Var(v) => {
                if let Some(e) = num_bound.get(v) {
                    Ok(e.clone())
                } else if let Some(s) = txt_bound.get(v) {
                    Ok(self.sym_to_num(s.clone(), extra_lits))
                } else {
                    Err(format!("${v} unbound"))
                }
            }
            Term::Str(_) | Term::Int(_) => Ok(self.konst(t, d)?.to_string()),
            Term::Call(f, args) => {
                let (e, is_txt) = self.call(f, args, num_bound, txt_bound, vars, extra_lits)?;
                Ok(if is_txt { self.sym_to_num(e, extra_lits) } else { e })
            }
            Term::Any | Term::Ident(_) => Err(format!("{t:?} in numeric expression")),
        }
    }

    fn expr_sym(
        &mut self,
        t: &Term,
        num_bound: &HashMap<String, String>,
        txt_bound: &HashMap<String, String>,
        vars: &HashMap<String, Dom>,
        extra_lits: &mut Vec<String>,
    ) -> Res<String> {
        match t {
            Term::Str(s) => Ok(dl_str(s)),
            Term::Int(i) => Ok(dl_str(&i.to_string())),
            Term::Var(v) => {
                if let Some(s) = txt_bound.get(v) {
                    Ok(s.clone())
                } else if let Some(n) = num_bound.get(v) {
                    Ok(self.num_to_sym(n.clone(), extra_lits))
                } else {
                    Err(format!("${v} unbound"))
                }
            }
            Term::Call(f, args) => {
                let (e, is_txt) = self.call(f, args, num_bound, txt_bound, vars, extra_lits)?;
                Ok(if is_txt { e } else { format!("to_string({e})") })
            }
            Term::Any | Term::Ident(_) => Err(format!("{t:?} in text expression")),
        }
    }

    fn make_eqset(&mut self, items: &[i64]) -> String {
        let name = format!("eqset_{}", self.next_id());
        self.extra_decls.push(format!(".decl {name}(c0: number)"));
        for k in items {
            self.extra_rules.push(format!("{name}({k})."));
        }
        name
    }

    /// Translate `@f(args)` into a Soufflé expression and whether it returns `symbol` (`true`) or `number` (`false`).
    fn call(
        &mut self,
        f: &str,
        args: &[Term],
        num_bound: &HashMap<String, String>,
        txt_bound: &HashMap<String, String>,
        vars: &HashMap<String, Dom>,
        extra_lits: &mut Vec<String>,
    ) -> Res<(String, bool)> {
        let dom_of = |t: &Term| match t {
            Term::Var(v) => vars.get(v).copied().unwrap_or(Dom::Name),
            _ => Dom::Name,
        };
        let rx_arg = |this: &mut Self, t: &Term, lits: &mut Vec<String>| -> Res<String> {
            match t {
                Term::Str(p) => Ok(dl_str(&pg_rx(p))),
                _ => this.expr_sym(t, num_bound, txt_bound, vars, lits),
            }
        };
        Ok(match (f, args.len()) {
            ("equals", 2) => {
                let Term::Call(set, items) = &args[1] else { return Err("@equals of no @set".into()) };
                if set != "set" {
                    return Err("@equals of no @set".into());
                }
                let d = dom_of(&args[0]);
                let e = self.expr_num(&args[0], num_bound, txt_bound, d, vars, extra_lits)?;
                let vals: Res<Vec<i64>> = items.iter().map(|t| self.konst(t, d)).collect();
                let vals = vals?;
                if vals.is_empty() {
                    ("0".to_owned(), false)
                } else {
                    // Use bitwise-or of equality checks or helper: Soufflé doesn't have boolean-as-int expressions,
                    // so fold via a helper relation when used in equality, or fallback here to error if used as value.
                    // Actually we can build a tiny 2-col helper or handle `equals` at comparison level!
                    // For safety if called directly as a value, emit an eqset and return sentinel error if not handled.
                    return Err(format!("@equals({e}, @set(..)) outside comparison"));
                }
            }
            ("concat", 2) => {
                let a = self.expr_sym(&args[0], num_bound, txt_bound, vars, extra_lits)?;
                let b = self.expr_sym(&args[1], num_bound, txt_bound, vars, extra_lits)?;
                (format!("cat({a}, {b})"), true)
            }
            ("cat", 2) => {
                self.functors.insert("rr_cat");
                let a = self.expr_sym(&args[0], num_bound, txt_bound, vars, extra_lits)?;
                let b = self.expr_sym(&args[1], num_bound, txt_bound, vars, extra_lits)?;
                (format!("@rr_cat({a}, {b})"), true)
            }
            ("strlen", 1) => {
                self.functors.insert("rr_strlen");
                let a = self.expr_sym(&args[0], num_bound, txt_bound, vars, extra_lits)?;
                (format!("@rr_strlen({a})"), false)
            }
            ("contains", 2) => {
                self.functors.insert("rr_contains");
                let a = self.expr_sym(&args[0], num_bound, txt_bound, vars, extra_lits)?;
                let b = self.expr_sym(&args[1], num_bound, txt_bound, vars, extra_lits)?;
                (format!("@rr_contains({a}, {b})"), false)
            }
            ("prefix" | "suffix", 2) if matches!(&args[1], Term::Call(set, _) if set == "set") => {
                let Term::Call(_, items) = &args[1] else { unreachable!() };
                let fun = if f == "prefix" { "rr_prefix" } else { "rr_suffix" };
                self.functors.insert(fun);
                let a = self.expr_sym(&args[0], num_bound, txt_bound, vars, extra_lits)?;
                if items.is_empty() {
                    ("0".to_owned(), false)
                } else {
                    let mut acc = {
                        let b = self.expr_sym(&items[0], num_bound, txt_bound, vars, extra_lits)?;
                        format!("@{fun}({a}, {b})")
                    };
                    for t in &items[1..] {
                        let b = self.expr_sym(t, num_bound, txt_bound, vars, extra_lits)?;
                        acc = format!("({acc} bor @{fun}({a}, {b}))");
                    }
                    (acc, false)
                }
            }
            ("prefix", 2) => {
                self.functors.insert("rr_prefix");
                let a = self.expr_sym(&args[0], num_bound, txt_bound, vars, extra_lits)?;
                let b = self.expr_sym(&args[1], num_bound, txt_bound, vars, extra_lits)?;
                (format!("@rr_prefix({a}, {b})"), false)
            }
            ("suffix", 2) => {
                self.functors.insert("rr_suffix");
                let a = self.expr_sym(&args[0], num_bound, txt_bound, vars, extra_lits)?;
                let b = self.expr_sym(&args[1], num_bound, txt_bound, vars, extra_lits)?;
                (format!("@rr_suffix({a}, {b})"), false)
            }
            ("sql_instr", 2) => {
                self.functors.insert("rr_sql_instr");
                let a = self.expr_sym(&args[0], num_bound, txt_bound, vars, extra_lits)?;
                let b = self.expr_sym(&args[1], num_bound, txt_bound, vars, extra_lits)?;
                (format!("@rr_sql_instr({a}, {b})"), false)
            }
            ("sql_trim", 1) => {
                self.functors.insert("rr_sql_trim");
                let a = self.expr_sym(&args[0], num_bound, txt_bound, vars, extra_lits)?;
                (format!("@rr_sql_trim({a})"), true)
            }
            ("ascii_lower" | "lower", 1) => {
                self.functors.insert("rr_ascii_lower");
                let a = self.expr_sym(&args[0], num_bound, txt_bound, vars, extra_lits)?;
                (format!("@rr_ascii_lower({a})"), true)
            }
            ("ascii_upper" | "upper", 1) => {
                self.functors.insert("rr_ascii_upper");
                let a = self.expr_sym(&args[0], num_bound, txt_bound, vars, extra_lits)?;
                (format!("@rr_ascii_upper({a})"), true)
            }
            ("doc", 1) => {
                self.functors.insert("rr_doc");
                let a = self.expr_num(&args[0], num_bound, txt_bound, Dom::Name, vars, extra_lits)?;
                (format!("@rr_doc({a})"), false)
            }
            ("div", 2) => {
                let a = self.expr_num(&args[0], num_bound, txt_bound, Dom::Name, vars, extra_lits)?;
                let b = self.expr_num(&args[1], num_bound, txt_bound, Dom::Name, vars, extra_lits)?;
                (format!("({a} / {b})"), false)
            }
            ("mod", 2) => {
                let a = self.expr_num(&args[0], num_bound, txt_bound, Dom::Name, vars, extra_lits)?;
                let b = self.expr_num(&args[1], num_bound, txt_bound, Dom::Name, vars, extra_lits)?;
                (format!("({a} % {b})"), false)
            }
            ("slice", 3) => {
                self.functors.insert("rr_slice");
                let s = self.expr_sym(&args[0], num_bound, txt_bound, vars, extra_lits)?;
                let a = self.expr_num(&args[1], num_bound, txt_bound, Dom::Name, vars, extra_lits)?;
                let b = self.expr_num(&args[2], num_bound, txt_bound, Dom::Name, vars, extra_lits)?;
                (format!("@rr_slice({s}, {a}, {b})"), true)
            }
            ("icontains", 2) => {
                self.functors.insert("rr_contains");
                self.functors.insert("rr_ascii_lower");
                let a = self.expr_sym(&args[0], num_bound, txt_bound, vars, extra_lits)?;
                let b = self.expr_sym(&args[1], num_bound, txt_bound, vars, extra_lits)?;
                (format!("@rr_contains(@rr_ascii_lower({a}), @rr_ascii_lower({b}))"), false)
            }
            ("iprefix" | "isuffix", 2) if matches!(&args[1], Term::Call(set, _) if set == "set") => {
                let Term::Call(_, items) = &args[1] else { unreachable!() };
                let fun = if f == "iprefix" { "rr_prefix" } else { "rr_suffix" };
                self.functors.insert(fun);
                self.functors.insert("rr_ascii_lower");
                let a = format!("@rr_ascii_lower({})", self.expr_sym(&args[0], num_bound, txt_bound, vars, extra_lits)?);
                if items.is_empty() {
                    ("0".to_owned(), false)
                } else {
                    let mut acc = {
                        let b = format!("@rr_ascii_lower({})", self.expr_sym(&items[0], num_bound, txt_bound, vars, extra_lits)?);
                        format!("@{fun}({a}, {b})")
                    };
                    for t in &items[1..] {
                        let b = format!("@rr_ascii_lower({})", self.expr_sym(t, num_bound, txt_bound, vars, extra_lits)?);
                        acc = format!("({acc} bor @{fun}({a}, {b}))");
                    }
                    (acc, false)
                }
            }
            ("iprefix" | "isuffix", 2) => {
                let fun = if f == "iprefix" { "rr_prefix" } else { "rr_suffix" };
                self.functors.insert(fun);
                self.functors.insert("rr_ascii_lower");
                let a = self.expr_sym(&args[0], num_bound, txt_bound, vars, extra_lits)?;
                let b = self.expr_sym(&args[1], num_bound, txt_bound, vars, extra_lits)?;
                (format!("@{fun}(@rr_ascii_lower({a}), @rr_ascii_lower({b}))"), false)
            }
            ("count_matches", 2) => {
                self.functors.insert("rr_rx_count");
                let a = self.expr_sym(&args[0], num_bound, txt_bound, vars, extra_lits)?;
                let p = rx_arg(self, &args[1], extra_lits)?;
                (format!("@rr_rx_count({a}, {p})"), false)
            }
            ("head", 1) => {
                self.functors.insert("rr_head");
                let a = self.expr_sym(&args[0], num_bound, txt_bound, vars, extra_lits)?;
                (format!("@rr_head({a})"), true)
            }
            ("to_string", 1) => {
                let a = self.expr_num(&args[0], num_bound, txt_bound, Dom::Name, vars, extra_lits)?;
                (format!("to_string({a})"), true)
            }
            ("to_number", 1) => {
                self.functors.insert("rr_to_number");
                let a = self.expr_sym(&args[0], num_bound, txt_bound, vars, extra_lits)?;
                let v = format!("tn_{}", self.next_id());
                extra_lits.push(format!("{v} = @rr_to_number({a})"));
                extra_lits.push(format!("{v} != {NULL_NUM_SENTINEL}"));
                (v, false)
            }
            ("add", 2) => {
                let a = self.expr_num(&args[0], num_bound, txt_bound, Dom::Name, vars, extra_lits)?;
                let b = self.expr_num(&args[1], num_bound, txt_bound, Dom::Name, vars, extra_lits)?;
                (format!("({a} + {b})"), false)
            }
            ("sub", 2) => {
                let a = self.expr_num(&args[0], num_bound, txt_bound, Dom::Name, vars, extra_lits)?;
                let b = self.expr_num(&args[1], num_bound, txt_bound, Dom::Name, vars, extra_lits)?;
                (format!("({a} - {b})"), false)
            }
            ("mul", 2) => {
                let a = self.expr_num(&args[0], num_bound, txt_bound, Dom::Name, vars, extra_lits)?;
                let b = self.expr_num(&args[1], num_bound, txt_bound, Dom::Name, vars, extra_lits)?;
                (format!("({a} * {b})"), false)
            }
            ("rx", 2) => {
                self.functors.insert("rr_rx_find");
                let a = self.expr_sym(&args[0], num_bound, txt_bound, vars, extra_lits)?;
                let p = rx_arg(self, &args[1], extra_lits)?;
                (format!("@rr_rx_find({a}, {p})"), false)
            }
            ("rx_replace" | "replace_all", 3) => {
                self.functors.insert("rr_rx_replace");
                let a = self.expr_sym(&args[0], num_bound, txt_bound, vars, extra_lits)?;
                let p = rx_arg(self, &args[1], extra_lits)?;
                let r = self.expr_sym(&args[2], num_bound, txt_bound, vars, extra_lits)?;
                let v = format!("rxr_{}", self.next_id());
                extra_lits.push(format!("{v} = @rr_rx_replace({a}, {p}, {r})"));
                extra_lits.push(format!("{v} != {}", dl_str(NULL_STR_SENTINEL)));
                (v, true)
            }
            ("rx_extract", 3) => {
                self.functors.insert("rr_rx_extract");
                let a = self.expr_sym(&args[0], num_bound, txt_bound, vars, extra_lits)?;
                let p = rx_arg(self, &args[1], extra_lits)?;
                let g = self.expr_num(&args[2], num_bound, txt_bound, Dom::Name, vars, extra_lits)?;
                let v = format!("rxe_{}", self.next_id());
                extra_lits.push(format!("{v} = @rr_rx_extract({a}, {p}, {g})"));
                extra_lits.push(format!("{v} != {}", dl_str(NULL_STR_SENTINEL)));
                (v, true)
            }
            ("rx_group", 3) => {
                self.functors.insert("rr_rx_extract");
                let (Term::Str(p), Term::Str(g)) = (&args[1], &args[2]) else {
                    return Err("@rx_group of non-constant pattern/group".into());
                };
                let (p, k) = pg_group(p, g).ok_or_else(|| format!("@rx_group: no group {g} in {p}"))?;
                let a = self.expr_sym(&args[0], num_bound, txt_bound, vars, extra_lits)?;
                let v = format!("rxg_{}", self.next_id());
                extra_lits.push(format!("{v} = @rr_rx_extract({a}, {}, {k})", dl_str(&p)));
                extra_lits.push(format!("{v} != {}", dl_str(NULL_STR_SENTINEL)));
                (v, true)
            }
            ("zero_pad", 2) => {
                self.functors.insert("rr_zero_pad");
                let i = self.expr_num(&args[0], num_bound, txt_bound, Dom::Name, vars, extra_lits)?;
                let w = self.expr_num(&args[1], num_bound, txt_bound, Dom::Name, vars, extra_lits)?;
                (format!("@rr_zero_pad({i}, {w})"), true)
            }
            ("substr", 3) => {
                self.functors.insert("rr_substr");
                let s = self.expr_sym(&args[0], num_bound, txt_bound, vars, extra_lits)?;
                let i = self.expr_num(&args[1], num_bound, txt_bound, Dom::Name, vars, extra_lits)?;
                let n = self.expr_num(&args[2], num_bound, txt_bound, Dom::Name, vars, extra_lits)?;
                (format!("@rr_substr({s}, {i}, {n})"), true)
            }
            ("pkg_up", 2) => {
                self.functors.insert("rr_pkg_up");
                let a = self.expr_sym(&args[0], num_bound, txt_bound, vars, extra_lits)?;
                let k = self.expr_num(&args[1], num_bound, txt_bound, Dom::Name, vars, extra_lits)?;
                (format!("@rr_pkg_up({a}, {k})"), true)
            }
            ("glob", 2) => {
                self.uses_glob_rx = true;
                self.uses_sym = true;
                self.functors.insert("rr_rx_find");
                let path = self.expr_sym(&args[0], num_bound, txt_bound, vars, extra_lits)?;
                let gid = self.expr_num(&args[1], num_bound, txt_bound, Dom::Name, vars, extra_lits)?;
                let rid = format!("gr_{}", self.next_id());
                let rtx = format!("gt_{}", self.next_id());
                extra_lits.push(format!("glob_rx({gid}, {rid})"));
                extra_lits.push(format!("sym({rid}, {rtx})"));
                (format!("@rr_rx_find({path}, {rtx})"), false)
            }
            ("text_len" | "indent" | "line_text_len" | "line_indent" | "node_path" | "path_node" | "path_unit" | "path_spelling" | "path_file" | "tree_digest_hex" | "rr_node_str" | "rr_node_value" | "rr_node_text_any" | "rr_node_text", 1) => {
                self.fn_tables.insert(f.to_owned());
                let n = self.expr_num(&args[0], num_bound, txt_bound, Dom::Name, vars, extra_lits)?;
                let v = format!("fn_{}", self.next_id());
                extra_lits.push(format!("b_fn_{f}({n}, {v})"));
                if matches!(f, "path_spelling" | "path_file" | "tree_digest_hex" | "rr_node_str" | "rr_node_value" | "rr_node_text_any" | "rr_node_text") {
                    let t = self.num_to_sym(v, extra_lits);
                    (t, true)
                } else {
                    (v, false)
                }
            }
            ("sha256", 1) => {
                self.functors.insert("rr_sha256");
                let a = self.expr_sym(&args[0], num_bound, txt_bound, vars, extra_lits)?;
                (format!("@rr_sha256({a})"), true)
            }
            ("json_str", 1) => {
                self.functors.insert("rr_json_str");
                let a = self.expr_sym(&args[0], num_bound, txt_bound, vars, extra_lits)?;
                (format!("@rr_json_str({a})"), true)
            }
            _ => return Err(format!("the function @{f}/{} (souffle)", args.len())),
        })
    }

    fn is_text_call(&self, t: &Term) -> bool {
        let Term::Call(f, args) = t else { return false };
        matches!(
            (f.as_str(), args.len()),
            ("concat" | "cat" | "sql_trim" | "ascii_lower" | "lower" | "ascii_upper" | "upper" | "slice" | "head" | "to_string" | "rx_replace" | "replace_all" | "rx_extract" | "rx_group" | "zero_pad" | "substr" | "pkg_up" | "sha256" | "json_str", _)
                | ("path_spelling" | "path_file" | "tree_digest_hex" | "rr_node_str" | "rr_node_value" | "rr_node_text_any" | "rr_node_text", 1)
        )
    }

    fn conj(
        &mut self,
        body: &[Lit],
        vars: &HashMap<String, Dom>,
        num_bound: &mut HashMap<String, String>,
        txt_bound: &mut HashMap<String, String>,
    ) -> Res<Vec<String>> {
        let mut lits = Vec::new();
        let dom_of = |t: &Term| match t {
            Term::Var(v) => vars.get(v).copied().unwrap_or(Dom::Name),
            _ => Dom::Name,
        };
        // 1. Positive atoms.
        for l in body {
            let Lit::Atom { neg: false, rel, args } = l else { continue };
            let mut a_strs = Vec::with_capacity(args.len());
            for (j, a) in args.iter().enumerate() {
                match a {
                    Term::Var(v) => {
                        if let Some(existing) = num_bound.get(v) {
                            a_strs.push(existing.clone());
                        } else {
                            let vn = dl_var(v);
                            num_bound.insert(v.clone(), vn.clone());
                            a_strs.push(vn);
                        }
                    }
                    Term::Any => a_strs.push("_".to_owned()),
                    Term::Str(_) | Term::Int(_) => a_strs.push(self.konst(a, self.dom(rel, j))?.to_string()),
                    _ => return Err(format!("{a:?} as an argument of {rel}")),
                }
            }
            lits.push(format!("{}({})", table(self.plan, rel), a_strs.join(", ")));
        }

        // 2. Binding equalities and aggregates (fixpoint).
        let mut used: HashSet<usize> = HashSet::new();
        loop {
            let mut grew = false;
            for (i, l) in body.iter().enumerate() {
                if used.contains(&i) {
                    continue;
                }
                match l {
                    // `@cat` split: `w = @cat(x, y)` where `w` is bound and `x` or `y` is unbound.
                    Lit::Cmp { op, a, b }
                        if op == "="
                            && let Some((w, parts)) = [(a, b), (b, a)].into_iter().find_map(|(x, y)| match (x, y) {
                                (Term::Var(w), Term::Call(f, parts))
                                    if f == "cat"
                                        && parts.len() == 2
                                        && num_bound.contains_key(w)
                                        && parts.iter().all(|p| matches!(p, Term::Var(_)))
                                        && parts.iter().any(|p| matches!(p, Term::Var(v) if !num_bound.contains_key(v) && !txt_bound.contains_key(v))) =>
                                {
                                    Some((w, parts))
                                }
                                _ => None,
                            }) =>
                    {
                        self.uses_cat_split = true;
                        let vw = num_bound[w].clone();
                        let mut p_vars = Vec::with_capacity(2);
                        for p in parts {
                            let Term::Var(v) = p else { unreachable!() };
                            if let Some(ex) = num_bound.get(v) {
                                p_vars.push(ex.clone());
                            } else {
                                let vn = dl_var(v);
                                num_bound.insert(v.clone(), vn.clone());
                                p_vars.push(vn);
                            }
                        }
                        lits.push(format!("cat_split({vw}, {}, {})", p_vars[0], p_vars[1]));
                        used.insert(i);
                        grew = true;
                    }
                    Lit::Cmp { op, a, b } if op == "=" => {
                        for (x, y) in [(a, b), (b, a)] {
                            if let Term::Var(v) = x
                                && !num_bound.contains_key(v)
                                && !txt_bound.contains_key(v)
                            {
                                // Skip @equals as a binding RHS.
                                if matches!(y, Term::Call(f, _) if f == "equals") {
                                    continue;
                                }
                                let mut tmp = Vec::new();
                                if self.is_text_call(y) || matches!(y, Term::Var(u) if txt_bound.contains_key(u)) {
                                    if let Ok(sym_e) = self.expr_sym(y, num_bound, txt_bound, vars, &mut tmp) {
                                        let tv = format!("ts_{}", self.next_id());
                                        lits.extend(tmp);
                                        lits.push(format!("{tv} = {sym_e}"));
                                        txt_bound.insert(v.clone(), tv);
                                        used.insert(i);
                                        grew = true;
                                        break;
                                    }
                                } else if let Ok(num_e) = self.expr_num(y, num_bound, txt_bound, dom_of(x), vars, &mut tmp) {
                                    let vn = dl_var(v);
                                    lits.extend(tmp);
                                    lits.push(format!("{vn} = {num_e}"));
                                    num_bound.insert(v.clone(), vn);
                                    used.insert(i);
                                    grew = true;
                                    break;
                                }
                            }
                        }
                    }
                    Lit::Agg { func, .. } if func == "join" => {
                        return Err("join aggregate not supported in souffle".into());
                    }
                    Lit::Agg { out, func, arg, body: inner, .. } => {
                        let mut in_num = num_bound.clone();
                        let mut in_txt = txt_bound.clone();
                        let mut inner_lits = self.conj(inner, vars, &mut in_num, &mut in_txt)?;
                        let agg_expr = match (func.as_str(), arg) {
                            ("count", _) => format!("count : {{ {} }}", inner_lits.join(", ")),
                            (f @ ("min" | "max" | "sum"), Some(x)) => {
                                let mut tmp = Vec::new();
                                let xe = self.expr_num(x, &in_num, &in_txt, dom_of(x), vars, &mut tmp)?;
                                inner_lits.extend(tmp);
                                let target = if xe.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                                    xe
                                } else {
                                    let av = format!("av_{}", self.next_id());
                                    inner_lits.push(format!("{av} = {xe}"));
                                    av
                                };
                                format!("{f} {target} : {{ {} }}", inner_lits.join(", "))
                            }
                            (f, _) => return Err(format!("aggregate {f} not supported in souffle")),
                        };
                        if let Some(ex) = num_bound.get(out) {
                            lits.push(format!("{ex} = {agg_expr}"));
                        } else {
                            let vn = dl_var(out);
                            lits.push(format!("{vn} = {agg_expr}"));
                            num_bound.insert(out.clone(), vn);
                        }
                        used.insert(i);
                        grew = true;
                    }
                    _ => {}
                }
            }
            if !grew {
                break;
            }
        }

        // 3. Remaining comparisons and negations.
        for (i, l) in body.iter().enumerate() {
            match l {
                Lit::Cmp { op, a, b } if !used.contains(&i) => {
                    // Handle `@equals(x, @set(...)) = 1/0` (or `!= 0/1`) cleanly as a helper relation.
                    if let Some((arg0, items, want_in)) = [(a, b), (b, a)].into_iter().find_map(|(x, y)| {
                        let Term::Call(f, args) = x else { return None };
                        if f != "equals" || args.len() != 2 {
                            return None;
                        }
                        let Term::Call(set, items) = &args[1] else { return None };
                        if set != "set" {
                            return None;
                        }
                        let Term::Int(k) = y else { return None };
                        let want_in = match (op.as_str(), *k) {
                            ("=", 1) | ("!=", 0) => true,
                            ("=", 0) | ("!=", 1) => false,
                            _ => return None,
                        };
                        Some((&args[0], items, want_in))
                    }) {
                        let d = dom_of(arg0);
                        let e = self.expr_num(arg0, num_bound, txt_bound, d, vars, &mut lits)?;
                        let vals: Res<Vec<i64>> = items.iter().map(|t| self.konst(t, d)).collect();
                        let set_rel = self.make_eqset(&vals?);
                        if want_in {
                            lits.push(format!("{set_rel}({e})"));
                        } else {
                            lits.push(format!("!{set_rel}({e})"));
                        }
                        continue;
                    }

                    let a_is_txt = self.is_text_call(a) || matches!(a, Term::Var(v) if txt_bound.contains_key(v));
                    let b_is_txt = self.is_text_call(b) || matches!(b, Term::Var(v) if txt_bound.contains_key(v));
                    if a_is_txt || b_is_txt {
                        let sa = self.expr_sym(a, num_bound, txt_bound, vars, &mut lits)?;
                        let sb = self.expr_sym(b, num_bound, txt_bound, vars, &mut lits)?;
                        lits.push(format!("{sa} {op} {sb}"));
                    } else {
                        let ea = self.expr_num(a, num_bound, txt_bound, dom_of(b), vars, &mut lits)?;
                        let eb = self.expr_num(b, num_bound, txt_bound, dom_of(a), vars, &mut lits)?;
                        lits.push(format!("{ea} {op} {eb}"));
                    }
                }
                Lit::Atom { neg: true, rel, args } => {
                    // Check if any unbound variable repeats inside the negated atom (Soufflé disallows ungrounded
                    // repeated vars in `!rel(u, u)` directly, so factor into a helper projection if so).
                    let mut unbound_counts: HashMap<&str, usize> = HashMap::new();
                    for a in args {
                        if let Term::Var(v) = a
                            && !num_bound.contains_key(v)
                            && !txt_bound.contains_key(v)
                        {
                            *unbound_counts.entry(v.as_str()).or_default() += 1;
                        }
                    }
                    let has_repeated_unbound = unbound_counts.values().any(|&c| c > 1);
                    if !has_repeated_unbound {
                        let mut a_strs = Vec::with_capacity(args.len());
                        for (j, a) in args.iter().enumerate() {
                            match a {
                                Term::Var(v) => {
                                    if let Some(e) = num_bound.get(v) {
                                        a_strs.push(e.clone());
                                    } else if let Some(s) = txt_bound.get(v) {
                                        a_strs.push(self.sym_to_num(s.clone(), &mut lits));
                                    } else {
                                        a_strs.push("_".to_owned());
                                    }
                                }
                                Term::Any => a_strs.push("_".to_owned()),
                                Term::Str(_) | Term::Int(_) => a_strs.push(self.konst(a, self.dom(rel, j))?.to_string()),
                                _ => return Err(format!("{a:?} in negated {rel}")),
                            }
                        }
                        lits.push(format!("!{}({})", table(self.plan, rel), a_strs.join(", ")));
                    } else {
                        // Factor into helper relation `neg_K(bound_vars...) :- rel(...).`
                        let helper = format!("neg_{}", self.next_id());
                        let mut bound_args = Vec::new();
                        let mut helper_head = Vec::new();
                        let mut helper_atom = Vec::new();
                        for (j, a) in args.iter().enumerate() {
                            match a {
                                Term::Var(v) if num_bound.contains_key(v) || txt_bound.contains_key(v) => {
                                    let e = if let Some(e) = num_bound.get(v) {
                                        e.clone()
                                    } else {
                                        self.sym_to_num(txt_bound[v].clone(), &mut lits)
                                    };
                                    let hv = format!("hb_{j}");
                                    bound_args.push(e);
                                    helper_head.push(hv.clone());
                                    helper_atom.push(hv);
                                }
                                Term::Var(v) => {
                                    if unbound_counts.get(v.as_str()).copied().unwrap_or(0) > 1 {
                                        helper_atom.push(dl_var(v));
                                    } else {
                                        helper_atom.push("_".to_owned());
                                    }
                                }
                                Term::Any => helper_atom.push("_".to_owned()),
                                Term::Str(_) | Term::Int(_) => helper_atom.push(self.konst(a, self.dom(rel, j))?.to_string()),
                                _ => return Err(format!("{a:?} in negated {rel}")),
                            }
                        }
                        let decl_cols = (0..helper_head.len()).map(|c| format!("c{c}: number")).collect::<Vec<_>>().join(", ");
                        self.extra_decls.push(format!(".decl {helper}({decl_cols})"));
                        self.extra_rules.push(format!("{helper}({}) :- {}({}).", helper_head.join(", "), table(self.plan, rel), helper_atom.join(", ")));
                        lits.push(format!("!{helper}({})", bound_args.join(", ")));
                    }
                }
                _ => {}
            }
        }
        Ok(lits)
    }

    fn rule(&mut self, r: &Rule) -> Res<String> {
        let vars = rule_doms(r, &self.plan.doms);
        let mut num_bound = HashMap::new();
        let mut txt_bound = HashMap::new();
        let mut body = self.conj(&r.body, &vars, &mut num_bound, &mut txt_bound).map_err(|e| format!("{e}: {}", r.text))?;
        let mut head_cols = Vec::with_capacity(r.head.len());
        for (c, t) in r.head.iter().enumerate() {
            head_cols.push(self.expr_num(t, &num_bound, &txt_bound, self.dom(&r.rel, c), &vars, &mut body).map_err(|e| format!("{e}: {}", r.text))?);
        }
        let head = format!("{}({})", table(self.plan, &r.rel), head_cols.join(", "));
        if body.is_empty() {
            Ok(format!("{head}."))
        } else {
            Ok(format!("{head} :- {}.", body.join(", ")))
        }
    }
}

pub fn generate_dl(plan: &Plan, sym_db: &Path) -> Res<SouffleProg> {
    let mut g = DlGen::new(plan);
    let mut rule_lines = Vec::new();
    for (rel, rs) in &plan.rules {
        for r in rs {
            rule_lines.push(g.rule(r)?);
        }
        let _ = rel;
    }

    let mut dl = String::new();
    // Functors.
    for f in &g.functors {
        let sig = match *f {
            "rr_cat" => ".functor rr_cat(a: symbol, b: symbol): symbol",
            "rr_strlen" => ".functor rr_strlen(s: symbol): number",
            "rr_contains" => ".functor rr_contains(s: symbol, sub: symbol): number",
            "rr_prefix" => ".functor rr_prefix(s: symbol, p: symbol): number",
            "rr_suffix" => ".functor rr_suffix(s: symbol, p: symbol): number",
            "rr_sql_instr" => ".functor rr_sql_instr(s: symbol, sub: symbol): number",
            "rr_sql_trim" => ".functor rr_sql_trim(s: symbol): symbol",
            "rr_ascii_lower" => ".functor rr_ascii_lower(s: symbol): symbol",
            "rr_ascii_upper" => ".functor rr_ascii_upper(s: symbol): symbol",
            "rr_doc" => ".functor rr_doc(x: number): number",
            "rr_rx_count" => ".functor rr_rx_count(s: symbol, pat: symbol): number",
            "rr_slice" => ".functor rr_slice(s: symbol, a: number, b: number): symbol",
            "rr_head" => ".functor rr_head(s: symbol): symbol",
            "rr_pkg_up" => ".functor rr_pkg_up(s: symbol, k: number): symbol",
            "rr_zero_pad" => ".functor rr_zero_pad(v: number, w: number): symbol",
            "rr_substr" => ".functor rr_substr(s: symbol, i: number, n: number): symbol",
            "rr_to_number" => ".functor rr_to_number(s: symbol): number",
            "rr_rx_find" => ".functor rr_rx_find(s: symbol, pat: symbol): number",
            "rr_rx_replace" => ".functor rr_rx_replace(s: symbol, pat: symbol, repl: symbol): symbol",
            "rr_rx_extract" => ".functor rr_rx_extract(s: symbol, pat: symbol, grp: number): symbol",
            "rr_sha256" => ".functor rr_sha256(s: symbol): symbol",
            "rr_json_str" => ".functor rr_json_str(s: symbol): symbol",
            other => return Err(format!("unknown souffle functor {other}")),
        };
        let _ = writeln!(dl, "{sig}");
    }

    // Symbol table (only when needed; loaded via SQLite so embedded tabs/newlines work cleanly).
    if g.uses_sym {
        let _ = writeln!(dl, ".decl sym(id: number, text: symbol)");
        let _ = writeln!(dl, ".input sym(IO=\"sqlite\", dbname={})", dl_str(&sym_db.display().to_string()));
    }
    if g.uses_cat_split {
        let _ = writeln!(dl, ".decl cat_split(c0: number, c1: number, c2: number)\n.input cat_split");
    }
    if g.uses_glob_rx {
        let _ = writeln!(dl, ".decl glob_rx(c0: number, c1: number)\n.input glob_rx");
    }
    for f in &g.fn_tables {
        let _ = writeln!(dl, ".decl b_fn_{f}(c0: number, c1: number)\n.input b_fn_{f}");
    }

    // Base relations.
    let mut declared = BTreeSet::new();
    for (rel, src) in &plan.sources {
        if matches!(src, Source::Rows(_) | Source::Facts | Source::Empty) {
            let t = table(plan, rel);
            if declared.insert(t.clone()) {
                let k = plan.arity[rel];
                let cols = (0..k).map(|c| format!("c{c}: number")).collect::<Vec<_>>().join(", ");
                let _ = writeln!(dl, ".decl {t}({cols})\n.input {t}");
            }
        }
    }
    // Derived relations.
    for rel in plan.rules.keys() {
        let t = table(plan, rel);
        if declared.insert(t.clone()) {
            let k = plan.arity[rel];
            let cols = (0..k).map(|c| format!("c{c}: number")).collect::<Vec<_>>().join(", ");
            let _ = writeln!(dl, ".decl {t}({cols})");
        }
    }
    for d in &g.extra_decls {
        let _ = writeln!(dl, "{d}");
    }
    // Exits: one output relation per exit (avoids null-padding mixed arities in Soufflé).
    for (x, e) in plan.exits.iter().enumerate() {
        let k = plan.arity[e];
        let cols = (0..k).map(|c| format!("c{c}: number")).collect::<Vec<_>>().join(", ");
        let vars = (0..k).map(|c| format!("c{c}")).collect::<Vec<_>>().join(", ");
        let _ = writeln!(dl, ".decl lab_exit_{x}({cols})\n.output lab_exit_{x}");
        let _ = writeln!(dl, "lab_exit_{x}({vars}) :- {}({vars}).", table(plan, e));
    }
    for r in &g.extra_rules {
        let _ = writeln!(dl, "{r}");
    }
    for r in &rule_lines {
        let _ = writeln!(dl, "{r}");
    }

    let width = plan.exits.iter().map(|e| plan.arity[e]).max().unwrap_or(0);
    Ok(SouffleProg {
        dl,
        uses_sym: g.uses_sym,
        uses_functors: !g.functors.is_empty(),
        uses_cat_split: g.uses_cat_split,
        uses_glob_rx: g.uses_glob_rx,
        fn_tables: g.fn_tables,
        width,
    })
}

/// Ensure the shared C++ functor library and source exist in a shared temp directory (compiled once across workers).
fn ensure_functors() -> Res<(PathBuf, PathBuf)> {
    let dir = std::env::temp_dir().join("rerail-conelab-souffle-v3");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let cpp = dir.join("conelab_functors.cpp");
    let lib_ext = if cfg!(target_os = "macos") { "dylib" } else { "so" };
    let lib = dir.join(format!("libconelab_functors.{lib_ext}"));
    if !cpp.exists() || std::fs::read_to_string(&cpp).ok().as_deref() != Some(FUNCTORS_CPP) {
        let tmp_cpp = dir.join(format!("conelab_functors.{}.cpp", std::process::id()));
        std::fs::write(&tmp_cpp, FUNCTORS_CPP).map_err(|e| e.to_string())?;
        let _ = std::fs::rename(&tmp_cpp, &cpp);
    }
    if !lib.exists() {
        let tmp_lib = dir.join(format!("libconelab_functors.{}.{lib_ext}", std::process::id()));
        let mut cmd = Command::new("clang++");
        cmd.args(["-std=c++17", "-O2", "-shared", "-fPIC"]).arg(&cpp).arg("-o").arg(&tmp_lib);
        let out = cmd.output().map_err(|e| format!("clang++ functors: {e}"))?;
        if !out.status.success() {
            return Err(format!("clang++ functors failed: {}", String::from_utf8_lossy(&out.stderr)));
        }
        let _ = std::fs::rename(&tmp_lib, &lib);
    }
    Ok((dir, cpp))
}

fn souffle_include_dirs() -> Vec<String> {
    let mut dirs = Vec::new();
    for cand in ["/opt/homebrew/include/souffle", "/usr/local/include/souffle", "/usr/include/souffle"] {
        if Path::new(cand).is_dir() {
            dirs.push(format!("-I{cand}"));
        }
    }
    dirs
}

fn run_with_timeout(mut cmd: Command, timeout_secs: u64) -> Res<(std::process::Output, f64)> {
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    let t0 = Instant::now();
    let mut child = cmd.spawn().map_err(|e| format!("spawn: {e}"))?;
    let limit = Duration::from_secs(timeout_secs.max(1));
    let mut sleep_ms = 2u64;
    loop {
        match child.try_wait().map_err(|e| e.to_string())? {
            Some(_) => {
                let wall = t0.elapsed().as_secs_f64();
                let out = child.wait_with_output().map_err(|e| e.to_string())?;
                return Ok((out, wall));
            }
            None => {
                if t0.elapsed() >= limit {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(format!("timeout after {timeout_secs}s"));
                }
                std::thread::sleep(Duration::from_millis(sleep_ms));
                sleep_ms = (sleep_ms * 2).min(25);
            }
        }
    }
}

struct SouffleProfSummary {
    load_s: f64,
    compute_s: f64,
    save_s: f64,
    relations_json: String,
}

fn span_us(obj: &serde_json::Value, key: &str) -> u64 {
    let Some(s) = obj.get(key) else { return 0 };
    let a = s.get("start").and_then(|v| v.as_u64()).unwrap_or(0);
    let b = s.get("end").and_then(|v| v.as_u64()).unwrap_or(0);
    b.saturating_sub(a)
}

fn parse_souffle_profile(path: &Path) -> Res<SouffleProfSummary> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("souffle profile {}: {e}", path.display()))?;
    let v: serde_json::Value = serde_json::from_str(&text).map_err(|e| format!("souffle profile json: {e}"))?;
    let rels = v.pointer("/root/program/relation").and_then(|x| x.as_object());
    let mut load_us = 0u64;
    let mut compute_us = 0u64;
    let mut save_us = 0u64;
    let mut rel_entries = Vec::new();
    if let Some(rels) = rels {
        for (name, r) in rels {
            let l = span_us(r, "loadtime");
            let sv = span_us(r, "savetime");
            load_us += l;
            save_us += sv;
            let is_input = l > 0 && r.get("non-recursive-rule").is_none() && r.get("iteration").is_none();
            if is_input {
                continue;
            }
            let mut rt = span_us(r, "runtime");
            let mut ct = span_us(r, "copytime");
            let mut iters = 0usize;
            let mut rule_entries = Vec::new();
            if let Some(nrr) = r.get("non-recursive-rule").and_then(|x| x.as_object()) {
                for (rtxt, robj) in nrr {
                    let r_us = span_us(robj, "runtime");
                    let tup = robj.get("num-tuples").and_then(|x| x.as_u64()).unwrap_or(0);
                    rule_entries.push(format!("{{\"rule\":{},\"ms\":{:.4},\"tuples\":{tup}}}", json_str(rtxt.trim()), r_us as f64 * 1e-3));
                }
            }
            if let Some(itmap) = r.get("iteration").and_then(|x| x.as_object()) {
                iters = itmap.len();
                let mut rec_totals: BTreeMap<String, (u64, u64)> = BTreeMap::new();
                for (_k, it) in itmap {
                    rt += span_us(it, "runtime");
                    ct += span_us(it, "copytime");
                    if let Some(rrs) = it.get("recursive-rule").and_then(|x| x.as_object()) {
                        for (rtxt, versions) in rrs {
                            if let Some(vmap) = versions.as_object() {
                                for (_ver, robj) in vmap {
                                    let entry = rec_totals.entry(rtxt.trim().to_owned()).or_default();
                                    entry.0 += span_us(robj, "runtime");
                                    entry.1 += robj.get("num-tuples").and_then(|x| x.as_u64()).unwrap_or(0);
                                }
                            }
                        }
                    }
                }
                for (rtxt, (r_us, tup)) in rec_totals {
                    rule_entries.push(format!("{{\"rule\":{},\"ms\":{:.4},\"tuples\":{tup},\"recursive\":true}}", json_str(&rtxt), r_us as f64 * 1e-3));
                }
            }
            // Exclude lab_exit_N wrapper copy from compute if tiny, or include all derived relations (including lab_exit) consistently.
            compute_us += rt + ct;
            let tuples = r.get("num-tuples").and_then(|x| x.as_u64()).unwrap_or(0);
            rel_entries.push(format!(
                "{{\"name\":{},\"tuples\":{tuples},\"runtime_ms\":{:.4},\"copy_ms\":{:.4},\"iters\":{iters},\"rules\":[{}]}}",
                json_str(name),
                rt as f64 * 1e-3,
                ct as f64 * 1e-3,
                rule_entries.join(",")
            ));
        }
    }
    Ok(SouffleProfSummary {
        load_s: load_us as f64 * 1e-6,
        compute_s: compute_us as f64 * 1e-6,
        save_s: save_us as f64 * 1e-6,
        relations_json: format!("[{}]", rel_entries.join(",")),
    })
}

/// Extract the RAM program's declarations, chosen indexes, and query loops into a compact string list.
fn compact_ram(ram: &str) -> Vec<String> {
    let mut lines = Vec::new();
    for l in ram.lines() {
        let t = l.trim();
        if t.is_empty() || t.starts_with("IO ") || t.starts_with("DEBUG ") || t == "END DEBUG" {
            continue;
        }
        lines.push(l.chars().take(240).collect());
        if lines.len() >= 400 {
            lines.push("... (truncated)".to_owned());
            break;
        }
    }
    lines
}

fn write_sym_sqlite(path: &Path, syms: &BTreeMap<i64, String>) -> Res<()> {
    let _ = std::fs::remove_file(path);
    let e = |x: rusqlite::Error| x.to_string();
    let db = rusqlite::Connection::open(path).map_err(e)?;
    db.execute_batch("PRAGMA synchronous = OFF; PRAGMA journal_mode = OFF; CREATE TABLE sym (id INTEGER, text TEXT);").map_err(e)?;
    let tx = db.unchecked_transaction().map_err(e)?;
    {
        let mut st = tx.prepare("INSERT INTO sym VALUES (?1, ?2)").map_err(e)?;
        for (id, text) in syms {
            st.execute(rusqlite::params![id, text]).map_err(e)?;
        }
    }
    tx.commit().map_err(e)?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub fn run_souffle(
    engine: &str,
    compiled: bool,
    plan: &Plan,
    bases: &Bases,
    syms: &BTreeMap<i64, String>,
    want: &Want,
    repeat: usize,
    work: &Path,
    timeout_secs: u64,
) -> Res<cones::Ran> {
    std::fs::create_dir_all(work).map_err(|e| e.to_string())?;
    let facts_dir = work.join("facts");
    let out_dir = work.join("out");
    std::fs::create_dir_all(&facts_dir).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;
    let sym_db = std::fs::canonicalize(&facts_dir).unwrap_or_else(|_| facts_dir.clone()).join("sym.sqlite");
    let prog = generate_dl(plan, &sym_db)?;
    let dl_path = work.join("cone.dl");
    std::fs::write(&dl_path, &prog.dl).map_err(|e| e.to_string())?;

    // Write numeric base facts as TSV.
    for (t, (_k, rows)) in bases {
        let mut buf = String::with_capacity(rows.len() * 16);
        for r in rows {
            for (i, v) in r.iter().enumerate() {
                if i > 0 {
                    buf.push('\t');
                }
                let _ = write!(buf, "{v}");
            }
            buf.push('\n');
        }
        std::fs::write(facts_dir.join(format!("{t}.facts")), buf).map_err(|e| e.to_string())?;
    }
    if prog.uses_sym {
        write_sym_sqlite(&sym_db, syms)?;
    }

    let (functor_dir, functor_cpp) = if prog.uses_functors {
        let (d, c) = ensure_functors()?;
        (Some(d), Some(c))
    } else {
        (None, None)
    };

    // Capture transformed RAM plan (untimed).
    let mut ram_cmd = Command::new("souffle");
    ram_cmd.arg("--show=transformed-ram");
    if let Some(d) = &functor_dir {
        ram_cmd.arg("-L").arg(d).args(["-l", "conelab_functors"]);
    }
    ram_cmd.arg("-F").arg(&facts_dir).arg("-D").arg(&out_dir).arg(&dl_path);
    let ram_text = run_with_timeout(ram_cmd, timeout_secs.min(60)).ok().map(|(o, _)| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();

    let prof_path = work.join("prof.json");
    let mut compile_s = 0.0f64;
    let bin_path = work.join("cone_bin");
    if compiled {
        let cpp_path = work.join("cone.cpp");
        let t_comp = Instant::now();
        let mut gen_cmd = Command::new("souffle");
        gen_cmd.arg("-p").arg(&prof_path).arg("-g").arg(&cpp_path);
        if let Some(d) = &functor_dir {
            gen_cmd.arg("-L").arg(d).args(["-l", "conelab_functors"]);
        }
        gen_cmd.arg(&dl_path);
        let (gen_out, _) = run_with_timeout(gen_cmd, timeout_secs)?;
        if !gen_out.status.success() {
            return Err(format!("souffle -g: {}", String::from_utf8_lossy(&gen_out.stderr).trim()));
        }
        let mut cc = Command::new("clang++");
        cc.args(["-std=c++17", "-O2", "-DNDEBUG", "-DRAM_DOMAIN_SIZE=64", "-DUSE_SQLITE", "-Wno-deprecated-declarations"]);
        for inc in souffle_include_dirs() {
            cc.arg(inc);
        }
        if Path::new("/opt/homebrew/lib").is_dir() {
            cc.arg("-L/opt/homebrew/lib");
        }
        cc.arg(&cpp_path);
        if let Some(fcpp) = &functor_cpp {
            cc.arg(fcpp);
        }
        cc.arg("-o").arg(&bin_path).args(["-lsqlite3", "-lz", "-lpthread"]);
        let (cc_out, _) = run_with_timeout(cc, timeout_secs)?;
        if !cc_out.status.success() {
            return Err(format!("clang++ souffle-c: {}", String::from_utf8_lossy(&cc_out.stderr).lines().take(4).collect::<Vec<_>>().join(" | ")));
        }
        compile_s = t_comp.elapsed().as_secs_f64();
    }

    let n_runs = repeat.max(2);
    let (mut first_cpu, mut first_wall) = (f64::MAX, f64::MAX);
    let (mut best_cpu, mut best_wall) = (f64::MAX, f64::MAX);
    let mut best_prof: Option<SouffleProfSummary> = None;
    let mut rows = 0usize;
    let mut wrong = None;

    for i in 0..n_runs {
        let _ = std::fs::remove_file(&prof_path);
        let cmd = if compiled {
            let mut c = Command::new(&bin_path);
            c.arg("-F").arg(&facts_dir).arg("-D").arg(&out_dir).arg("-p").arg(&prof_path);
            c
        } else {
            let mut c = Command::new("souffle");
            c.arg("-w");
            if let Some(d) = &functor_dir {
                c.arg("-L").arg(d).args(["-l", "conelab_functors"]);
            }
            c.arg("-F").arg(&facts_dir).arg("-D").arg(&out_dir).arg("-p").arg(&prof_path).arg(&dl_path);
            c
        };
        let (out, wall) = run_with_timeout(cmd, timeout_secs)?;
        if !out.status.success() {
            return Err(format!("{engine}: {}", String::from_utf8_lossy(&out.stderr).lines().take(3).collect::<Vec<_>>().join(" | ")));
        }
        let prof = parse_souffle_profile(&prof_path)?;
        if i == 0 {
            if compiled {
                first_cpu = compile_s + prof.compute_s;
                first_wall = compile_s + wall;
            } else {
                // Interpreter first run: total wall minus TSV/SQLite load & save (includes Soufflé RAM compilation + compute).
                first_cpu = (wall - prof.load_s - prof.save_s).max(prof.compute_s);
                first_wall = wall;
            }
            // Read and verify exits once on first run.
            let mut got: BTreeSet<Vec<Option<i64>>> = BTreeSet::new();
            for x in 0..plan.exits.len() {
                let csv_path = out_dir.join(format!("lab_exit_{x}.csv"));
                let text = std::fs::read_to_string(&csv_path).map_err(|e| format!("read {}: {e}", csv_path.display()))?;
                for l in text.lines() {
                    if l.is_empty() {
                        continue;
                    }
                    let mut v = vec![Some(x as i64)];
                    for cell in l.split('\t') {
                        v.push(cell.parse::<i64>().ok());
                    }
                    v.resize(prog.width + 1, None);
                    got.insert(v);
                }
            }
            rows = got.len();
            wrong = compare(&got, want);
        }
        if prof.compute_s < best_cpu {
            best_cpu = prof.compute_s;
            best_wall = wall;
            best_prof = Some(prof);
        }
    }

    let prof = best_prof.unwrap();
    let ram_lines = compact_ram(&ram_text);
    let ram_json = ram_lines.iter().map(|l| json_str(l)).collect::<Vec<_>>().join(",");
    let plan_json = format!(
        "{{\"engine\":{},\"compile_ms\":{:.3},\"load_ms\":{:.3},\"compute_ms\":{:.3},\"save_ms\":{:.3},\"relations\":{},\"ram\":[{}]}}",
        json_str(engine),
        compile_s * 1e3,
        prof.load_s * 1e3,
        prof.compute_s * 1e3,
        prof.save_s * 1e3,
        prof.relations_json,
        ram_json
    );
    Ok(cones::Ran {
        engine: engine.to_owned(),
        first: first_cpu,
        first_wall,
        cpu: best_cpu,
        wall: best_wall,
        jit: false,
        rows,
        wrong,
        plan: plan_json,
        counts: Vec::new(),
    })
}

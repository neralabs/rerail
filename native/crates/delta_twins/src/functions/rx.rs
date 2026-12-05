//! Regexes (R13, the *R13 Regexes and Semver* page). So far: a pattern's named groups, which K0 binds to a rule's
//! variables of the same names (`k0::statement`, T7).
//!
//! A named group is `(?<name>…)` or `(?P<name>…)`, outside a class and not escaped, in the regex dialect's grammar
//! (decision 0495). `(?<=` and `(?<!` are look-behinds, which the dialect refuses: no group. Groups are numbered in the
//! order they open, named ones only, from 0. UKL's `rx_group_of` (`ukl/delta/rx.h`) is this, step for step.

/// The lexer's states over a pattern's bytes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum St {
    /// Outside a class.
    Out,
    /// Past a `\` outside a class: the next byte is its own.
    Esc,
    /// Past `(`, `(?` and `(?P`.
    Paren,
    Q,
    Qp,
    /// Past `(?<` or `(?P<`: a name, unless a look-behind's `=` or `!` follows.
    Lt,
    /// In a group's name.
    Name,
    /// In a class: just opened (a `^` and then a `]` are its own characters), past its `^`, within it, past a `\`.
    Open,
    Caret,
    In,
    InEsc,
}

/// Which named group a name is: the lexer fed a pattern's bytes one at a time (`feed`), comparing each group's name
/// with `name` as it reads it. O(1) work a byte, nothing kept but its state.
pub struct GroupOf<'n> {
    name: &'n [u8],
    st: St,
    depth: u32,
    ord: u32,
    at: usize,
    same: bool,
    found: Option<u32>,
}

impl<'n> GroupOf<'n> {
    pub fn new(name: &'n [u8]) -> GroupOf<'n> {
        GroupOf { name, st: St::Out, depth: 0, ord: 0, at: 0, same: true, found: None }
    }

    /// The pattern's next byte.
    pub fn feed(&mut self, b: u8) {
        match self.st {
            St::Out => self.out(b),
            St::Esc => self.st = St::Out,
            St::Paren if b == b'?' => self.st = St::Q,
            St::Q if b == b'P' => self.st = St::Qp,
            St::Q | St::Qp if b == b'<' => self.st = St::Lt,
            St::Paren | St::Q | St::Qp => self.out(b),
            St::Lt if matches!(b, b'=' | b'!' | b'>') => self.st = St::Out,
            St::Lt => {
                (self.st, self.at, self.same) = (St::Name, 0, true);
                self.name_byte(b);
            }
            St::Name if b == b'>' => {
                if self.same && self.at == self.name.len() && self.found.is_none() {
                    self.found = Some(self.ord);
                }
                self.ord += 1;
                self.st = St::Out;
            }
            St::Name => self.name_byte(b),
            St::Open if b == b'^' => self.st = St::Caret,
            St::Open | St::Caret if b == b']' => self.st = St::In,
            St::Open | St::Caret | St::In => self.class(b),
            St::InEsc => self.st = St::In,
        }
    }

    /// The group `name` is, by its place among the named groups, once the whole pattern is fed.
    pub fn found(&self) -> Option<u32> {
        self.found
    }

    fn out(&mut self, b: u8) {
        self.st = match b {
            b'\\' => St::Esc,
            b'[' => {
                self.depth = 1;
                St::Open
            }
            b'(' => St::Paren,
            _ => St::Out,
        };
    }

    fn class(&mut self, b: u8) {
        self.st = match b {
            b'\\' => St::InEsc,
            b'[' => {
                self.depth += 1;
                St::Open
            }
            b']' => {
                self.depth -= 1;
                if self.depth == 0 { St::Out } else { St::In }
            }
            _ => St::In,
        };
    }

    fn name_byte(&mut self, b: u8) {
        self.same &= self.name.get(self.at) == Some(&b);
        self.at += 1;
    }
}

/// Which named group of pattern `p` (its bytes) is named `name`.
pub fn group_of(p: &[u8], name: &[u8]) -> Option<u32> {
    let mut g = GroupOf::new(name);
    p.iter().for_each(|&b| g.feed(b));
    g.found()
}

#[cfg(test)]
mod tests {
    use super::group_of;

    /// Named groups in the order they open, `(?<n>` and `(?P<n>` alike; none in a class, past an escape, or in a
    /// look-behind; unnamed groups not counted.
    #[test]
    fn a_name_is_its_groups_place_among_the_named() {
        let p = br#""(?<k>[a-z_]+)": (?P<v>-?[0-9]+|null)"#;
        assert_eq!((group_of(p, b"k"), group_of(p, b"v"), group_of(p, b"x")), (Some(0), Some(1), None));
        let p = br"(a)(?:b)(?<x>c)\(?<y>d)[(?<z>e)](?<w>f)";
        assert_eq!((group_of(p, b"x"), group_of(p, b"y"), group_of(p, b"z"), group_of(p, b"w")), (Some(0), None, None, Some(1)));
        let p = br"[]a(?<q>][^](?<r>)][[:alpha:](?<s>)](?<t>u)(?<=v)(?<!w)(?<ab>c)";
        assert_eq!((group_of(p, b"q"), group_of(p, b"t"), group_of(p, b"ab"), group_of(p, b"a")), (None, Some(0), Some(1), None));
        assert_eq!(group_of(br"(?i)(?<n>x)(?P<nn>y)", b"nn"), Some(1));
    }
}

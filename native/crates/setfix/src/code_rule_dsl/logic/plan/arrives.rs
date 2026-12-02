//! The order a relation's rows arrive in (the design "Planned Row Orders", AD-005): a property of the writer
//! that makes them, carried from the order of what it reads, noted where the rows land (`runs::Sorted`), and read by
//! the plans of the relation's readers. No writer sorts its rows or scans them to find their order.

/// How many runs a relation's rows arrive in, each in the order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Runs {
    /// One run: every row in the order.
    One,
    /// A run a wave (a recursion's depths: each depth's rows made from the last depth's, in their order).
    PerWave,
    /// A run a part of what it read (a writer reading several runs, or several writers' rows).
    Many,
}

/// The order rows arrive in: on `cols` in turn (ascending, ties allowed), in `runs`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Arrives {
    pub cols: Vec<usize>,
    pub runs: Runs,
}

impl Arrives {
    /// The order a writer's rows arrive in when each is made from a row of this order, column `c` of it becoming the
    /// writer's column `to(c)` (`None`: not carried). Rows made from rows in order lie in order on the columns carried
    /// from the order's leading columns, up to the first that is not; a writer's rows from one read row are
    /// contiguous, so ties keep the read rows' order. The runs are the read rows'.
    pub fn carried(&self, to: impl Fn(usize) -> Option<usize>) -> Arrives {
        Arrives { cols: carried(&self.cols, to), runs: self.runs }
    }
}

/// `Arrives::carried` of bare columns: `order`'s leading columns as `to` carries them, up to the first it does not
/// (a column carried twice is in order already, and is not repeated).
pub fn carried(order: &[usize], to: impl Fn(usize) -> Option<usize>) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::with_capacity(order.len());
    for &c in order {
        let Some(t) = to(c) else { break };
        if !out.contains(&t) {
            out.push(t);
        }
    }
    out
}

/// `carried` where the writer's row is the read row with column `replaced` made anew (a closure's walk: its walking
/// column), every other column kept where it is.
pub fn carried_but(order: &[usize], replaced: usize) -> Vec<usize> {
    carried(order, |c| (c != replaced).then_some(c))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An order carried through a writer keeps its leading columns as the writer places them, up to the first the
    /// writer does not carry.
    #[test]
    fn an_order_is_carried_up_to_its_first_column_not_carried() {
        assert_eq!(carried_but(&[0, 1, 2, 3], 2), vec![0, 1]);
        assert_eq!(carried_but(&[0, 1, 2, 3], 0), Vec::<usize>::new());
        assert_eq!(carried_but(&[1, 0], 2), vec![1, 0]);
        // A head `h(b, a)` of a read row `(a, b)` in order on `[0, 1]`: in order on `[1, 0]`.
        assert_eq!(carried(&[0, 1], |c| Some(1 - c)), vec![1, 0]);
        // A head that keeps `b` alone: in order on nothing (its rows in `a`'s order, not `b`'s).
        assert_eq!(carried(&[0, 1], |c| (c == 1).then_some(0)), Vec::<usize>::new());
        let a = Arrives { cols: vec![0, 1, 2], runs: Runs::PerWave };
        assert_eq!(a.carried(|c| (c != 1).then_some(c)), Arrives { cols: vec![0], runs: Runs::PerWave });
    }
}

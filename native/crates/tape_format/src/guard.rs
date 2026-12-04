//! A lean parser's guard: the two limits every hand-written parser keeps, so no input makes a
//! parse grow without bound or run past its caller's deadline.
//!
//! - **Tokens**: a file holds no more tokens than bytes. Every token but the end of the file spans
//!   a byte at least, so a buffer past the source's length (and `SLACK`) holds a token that did not
//!   advance: the parse stops (`Stop::Runaway`) where the buffer would grow.
//! - **The budget**: the caller's budget (`true`: spent) is read at the first step and every
//!   `STRIDE` steps after, so a parse past its deadline stops (`Stop::Deadline`).
//!
//! A stop unwinds the parse to `run`, the parse's entry, which gives it back as `Err`, and the parser
//! refuses the file: the parse's state is dropped whole, so a loop that never looks at its result
//! (a look-ahead that reads on past the end of the file) is stopped as well. Where panics abort
//! (the browser's wasm build) a stop aborts the instance as a panic does, so there the budget is
//! left to the caller's own checks after the parse, and only a runaway buffer stops.

/// Why a guarded parse stopped before its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Stop {
    /// The parse buffered more tokens than the source has bytes (and `SLACK`).
    Runaway,
    /// The caller's budget was spent.
    Deadline,
}

/// The tokens a buffer may hold past the source's length: the end-of-file token, the copies of it
/// a look-ahead past the end reads, and the zero-width tokens a grammar makes at its end.
pub const SLACK: usize = 16;

/// The steps between two reads of the budget: a step is a token read, so a read every few
/// microseconds of parsing.
pub const STRIDE: u32 = 4096;

/// A parse's limits: its token cap and its budget, with the steps left to the budget's next read.
#[derive(Clone, Copy)]
pub struct Guard<'a> {
    budget: &'a dyn Fn() -> bool,
    cap: usize,
    steps: u32,
}

impl<'a> Guard<'a> {
    /// The guard of a parse of `len` bytes: at most `len + SLACK` tokens, and `budget`.
    pub fn new(len: usize, budget: &'a dyn Fn() -> bool) -> Self {
        Self::with_cap(len.saturating_add(SLACK), budget)
    }

    /// A guard of at most `cap` tokens, and `budget`.
    pub fn with_cap(cap: usize, budget: &'a dyn Fn() -> bool) -> Self {
        Self { budget, cap, steps: 1 }
    }

    /// The parse about to buffer a token, `buffered` held: stops it where the buffer holds its cap.
    #[inline(always)]
    pub fn tokens(&self, buffered: usize) {
        if buffered >= self.cap {
            stop(Stop::Runaway);
        }
    }

    /// One step of the parse: the budget read where `STRIDE` steps have passed since the last read.
    #[inline(always)]
    pub fn step(&mut self) {
        self.steps -= 1;
        if self.steps == 0 {
            self.read_budget();
        }
    }

    #[cold]
    #[inline(never)]
    fn read_budget(&mut self) {
        self.steps = STRIDE;
        if cfg!(panic = "unwind") && (self.budget)() {
            stop(Stop::Deadline);
        }
    }
}

/// The guarded parse stopped, for `why`: unwound to `run`.
#[cold]
pub fn stop(why: Stop) -> ! {
    // `resume_unwind`, not `panic!`: no panic hook runs, so a stop prints nothing.
    std::panic::resume_unwind(Box::new(why))
}

/// `parse` run, a stop of its guard given back as `Err`. Any other panic goes on unwinding.
pub fn run<X>(parse: impl FnOnce() -> X) -> Result<X, Stop> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(parse)) {
        Ok(x) => Ok(x),
        Err(payload) => match payload.downcast::<Stop>() {
            Ok(why) => Err(*why),
            Err(other) => std::panic::resume_unwind(other),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn a_buffer_past_its_cap_stops_the_parse() {
        let never = || false;
        let guard = Guard::new(4, &never);
        assert_eq!(run(|| guard.tokens(4 + SLACK - 1)), Ok(()));
        assert_eq!(run(|| guard.tokens(4 + SLACK)), Err(Stop::Runaway));
    }

    #[test]
    fn a_spent_budget_stops_the_parse_at_its_first_step() {
        let spent = || true;
        let mut guard = Guard::new(1 << 20, &spent);
        assert_eq!(run(|| guard.step()), Err(Stop::Deadline));
    }

    #[test]
    fn the_budget_is_read_every_stride_steps() {
        let reads = Cell::new(0u32);
        let budget = || {
            reads.set(reads.get() + 1);
            reads.get() > 2
        };
        let mut guard = Guard::new(0, &budget);
        let mut steps = 0u64;
        let stopped = run(|| {
            while steps < 10 * u64::from(STRIDE) {
                guard.step();
                steps += 1;
            }
        });
        assert_eq!(stopped, Err(Stop::Deadline));
        assert_eq!(reads.get(), 3);
        // Read at the first step, then at steps STRIDE + 1 and 2 * STRIDE + 1.
        assert_eq!(steps, 2 * u64::from(STRIDE));
    }

    #[test]
    fn another_panic_goes_on_unwinding() {
        let caught = std::panic::catch_unwind(|| run::<()>(|| std::panic::resume_unwind(Box::new(7u8))));
        assert_eq!(caught.err().and_then(|p| p.downcast::<u8>().ok()).map(|b| *b), Some(7));
    }
}

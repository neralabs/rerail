//! `uglycl_gate`: an UglyCL program's gate (decision 0731) as a delta operation. One item runs the gate's code over
//! the run's control words, both read in place from their blocks' bodies: the code's `code` words, and the control
//! block's first `words`. Code that is no gate's program (an operation it has none of, a stack past its bound, a
//! control word past the run's) is refused, its fault's kind its why.

use crate::{Ctx, Tile, TwinPhase};
use rerail_blocks::gens::BODY_AT;
use rerail_uglycl::gate::{Fault, LeCode, LeWords, run_in};

crate::params! {
    /// The gate's code's words, and the run's control words.
    pub struct GateP {
        pub code: u32,
        pub words: u32,
    }
}

/// The slots of `uglycl_gate`.
pub const G_CTL: usize = 0;
pub const G_CODE: usize = 1;

/// Its refusals' whys: by the fault's kind.
pub const WHY: [&str; 5] = ["", "an operation the gate has none of", "an operation without its operand", "a stack past its bound or below none", "a control word past the run's"];

fn run(c: &mut Ctx<'_, '_, '_>, _: Tile) {
    let p = <GateP as crate::Params>::read(c.params);
    let ([code], [ctl]) = c.views([G_CODE], [G_CTL]);
    let (code_end, ctl_end) = (BODY_AT + 4 * p.code as usize, BODY_AT + 4 * p.words as usize);
    let fault = if code_end > code.len() || ctl_end > ctl.len() {
        Some(Fault::Control(p.words, ctl.len().saturating_sub(BODY_AT) / 4))
    } else {
        run_in(&LeCode(&code[BODY_AT..code_end]), &mut LeWords(&mut ctl[BODY_AT..ctl_end])).err()
    };
    if let Some(f) = fault {
        let why = match f {
            Fault::NoOperation(..) => 1,
            Fault::NoOperand(_) => 2,
            Fault::Stack(_) => 3,
            Fault::Control(..) => 4,
        };
        c.meter.fault.get_or_insert(crate::Fault::Refused(why));
    }
}

pub const GATE_PHASES: &[TwinPhase] = &[TwinPhase { name: "run", items: |_| 1, run, again: None }];

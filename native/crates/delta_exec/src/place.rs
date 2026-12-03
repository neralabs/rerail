//! Placement (AD-003 A1): the runner chooses each launch's side, the CPU or its device, by cost. A launch's cost on a
//! side is its work (the bytes of the blocks it reads) times that side's measured cost per byte for its operation,
//! plus each input's move there: its bytes times the link's cost per byte, for an input with no copy on that side.
//! The cheapest side wins; a move is a transfer queued with the launch, the residency's (`Directory::place`). A side
//! not yet measured for the operation is tried first, so each is measured once.

use std::cell::RefCell;
use std::collections::HashMap;

/// A launch's side.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Side {
    Cpu,
    Device,
}

/// What a launch costs to place: its work in bytes read, and the bytes each side lacks a copy of.
#[derive(Clone, Copy, Debug, Default)]
pub struct Need {
    pub work: u64,
    /// The inputs' bytes with no copy in the device's memory.
    pub to_device: u64,
    /// The inputs' bytes with no current copy in the host's (a block a device wrote, not yet moved).
    pub to_host: u64,
}

/// The runner's costs: each operation's measured nanoseconds per byte of work on each side (a running mean), and the
/// link's per byte moved.
/// An operation's mean cost per byte on a side, and its launches measured.
type PerByte = HashMap<(&'static str, Side), (f64, u32)>;

pub struct Costs {
    per_byte: RefCell<PerByte>,
    link_ns_per_byte: f64,
}

impl Default for Costs {
    fn default() -> Self {
        // A link of about 20 GB/s: 0.05 ns a byte, until measured.
        Costs { per_byte: RefCell::new(HashMap::new()), link_ns_per_byte: 0.05 }
    }
}

impl Costs {
    pub fn with_link(link_ns_per_byte: f64) -> Costs {
        Costs { link_ns_per_byte, ..Costs::default() }
    }

    /// The side `op`'s launch of `need` costs least on; a side not yet measured for `op` first (the device, then the
    /// CPU), so each is measured.
    pub fn choose(&self, op: &'static str, need: Need) -> Side {
        let m = self.per_byte.borrow();
        let (Some(&(cpu, _)), Some(&(dev, _))) = (m.get(&(op, Side::Cpu)), m.get(&(op, Side::Device))) else {
            return if m.contains_key(&(op, Side::Device)) { Side::Cpu } else { Side::Device };
        };
        let w = need.work as f64;
        let on_cpu = w * cpu + need.to_host as f64 * self.link_ns_per_byte;
        let on_dev = w * dev + need.to_device as f64 * self.link_ns_per_byte;
        if on_dev < on_cpu { Side::Device } else { Side::Cpu }
    }

    /// A launch of `op` on `side` over `work` bytes measured at `ns`: its cost per byte's mean updated.
    pub fn record(&self, op: &'static str, side: Side, work: u64, ns: u64) {
        if work == 0 {
            return;
        }
        let x = ns as f64 / work as f64;
        let mut m = self.per_byte.borrow_mut();
        let e = m.entry((op, side)).or_insert((x, 0));
        e.1 += 1;
        e.0 += (x - e.0) / f64::from(e.1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_side_is_measured_then_the_cheapest_wins() {
        let c = Costs::with_link(1.0);
        let need = Need { work: 1000, to_device: 0, to_host: 0 };
        assert_eq!(c.choose("op", need), Side::Device, "unmeasured: the device first");
        c.record("op", Side::Device, 1000, 1000);
        assert_eq!(c.choose("op", need), Side::Cpu, "then the CPU");
        c.record("op", Side::Cpu, 1000, 4000);
        assert_eq!(c.choose("op", need), Side::Device, "1 ns a byte against 4");
        // Its inputs on the host: moving 10 000 bytes at 1 ns a byte costs more than the device saves.
        assert_eq!(c.choose("op", Need { work: 1000, to_device: 10_000, to_host: 0 }), Side::Cpu);
        // Written on the device: the CPU pays the move back.
        assert_eq!(c.choose("op", Need { work: 1000, to_device: 0, to_host: 10_000 }), Side::Device);
    }
}

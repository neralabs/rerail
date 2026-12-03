//! `mix_lanes` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust `rs.rs` from its vector tape: do
//! not edit; `UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _kernels_rust_is` writes it again.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w32::*;

/// `MixArgs`, as C lays it out.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MixArgs {
	pub n: u32,
	pub rounds: u32,
	pub pad1: u32,
	pub pad2: u32,
}
const _: () = assert!(size_of::<MixArgs>() == 16 && core::mem::offset_of!(MixArgs, n) == 0 && core::mem::offset_of!(MixArgs, rounds) == 4 && core::mem::offset_of!(MixArgs, pad1) == 8 && core::mem::offset_of!(MixArgs, pad2) == 12);

/// `mix_lanes_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2g_p(l: &Launch, lid0: u32, k: R<8>, in_: *mut u32, out: *mut u32, args: &MixArgs) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = args.n;
    let a1: u32 = args.rounds;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x4, mut x5, mut x6] = [Z8; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(gid0);
	let t1 = splat(a0);
	let t2 = cge_r(t0, t1);
	let t3 = live & t2;
	{
		live = live & !t3;
	}
	if any(&live) {
		let mut t4: R<8>;
		if all(&live) {
			let t5 = in_.add(gid0 as usize);
			t4 = R([vld1q_u32(t5.add(0)), vld1q_u32(t5.add(4)), vld1q_u32(t5.add(8)), vld1q_u32(t5.add(12)), vld1q_u32(t5.add(16)), vld1q_u32(t5.add(20)), vld1q_u32(t5.add(24)), vld1q_u32(t5.add(28))]);
		} else {
			let t6 = ix_on(live, t0);
			let t7 = in_ as *const u32;
			let mut t8 = Z8;
			let t9 = words8(t6);
			t8 = ldj_u32(|j| t7.add(t9[j] as usize) as *const u8);
			t4 = t8;
		}
		x4 = t4;
		let t10 = splat(1u32);
		let t11 = x4 & t10;
		let t12 = tst_r(t11, t11);
		let t13 = live & t12;
		{
			let t14 = splat(3u32);
			let t15 = x4 * t14;
			let t16 = t15 + t10;
			x5 = bsl_r(t13, t16, x5);
		}
		let t17 = live & !t12;
		{
			let t18: R<8> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32)))));
			x5 = bsl_r(t17, t18, x5);
		}
		let t19 = splat(4026531840u32);
		let t20 = clt_r(x4, t19);
		let t21 = live & t20;
		{
			let t22 = x5 + x4;
			x5 = bsl_r(t21, t22, x5);
		}
		let t23 = Z8;
		let t24 = ceq_r(x4, t23);
		let t25 = live & t24;
		{
			let t26 = splat(57005u32);
			x5 = bsl_r(t25, t26, x5);
		}
		let t27 = live & !t24;
		{
			let t28 = splat(7u32);
			let t29 = x5 ^ t28;
			x5 = bsl_r(t27, t29, x5);
		}
		x6 = t23;
		x7 = 0u32;
		x8 = 0u32;
		let mut t30 = live;
		loop {
			// Lanes part: each its own rounds.
			let t31 = splat(15u32);
			let t32 = x4 & t31;
			let t33 = splat(x8);
			let t34 = clt_r(t33, t32);
			t30 = t30 & t34;
			if !any(&t30) { break; }
			let t35 = bits(&t30);
			if t35.count_ones() <= 2 {
				let mut t36 = t35;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = words8(x4);
					let mut x4_j: u32 = t37[j];
					let t38 = words8(x5);
					let mut x5_j: u32 = t38[j];
					let t39 = words8(x6);
					let mut x6_j: u32 = t39[j];
					let mut x8_j: u32 = x8;
					loop {
						if !(x8_j < (x4_j & 15u32)) { break; }
						x6_j = x6_j.wrapping_add(x8_j.wrapping_mul(x5_j));
						let t40 = x8_j;
						x8_j = x8_j.wrapping_add(1u32);
					}
					let mut t41 = words8(x6);
					t41[j] = x6_j as u32;
					x6 = regs8(t41);
				}
				break;
			}
			let t42 = splat(x8);
			let t43 = t42 * x5;
			let t44 = x6 + t43;
			x6 = bsl_r(t30, t44, x6);
			let t45 = t30 & live;
			let t46 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		loop {
			// Rounds of one condition: every lane goes on.
			if !(x7 < a1) { break; }
			let t47 = splat(31u32);
			let t48 = x6 * t47;
			let t49 = splat(x7);
			x6 = t48 + t49;
			let t50 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t51 = x5 + x6;
		let t52 = out.add(gid0 as usize);
		if all(&live) {
			vst1q_u32(t52.add(0), t51[0]);
			vst1q_u32(t52.add(4), t51[1]);
			vst1q_u32(t52.add(8), t51[2]);
			vst1q_u32(t52.add(12), t51[3]);
			vst1q_u32(t52.add(16), t51[4]);
			vst1q_u32(t52.add(20), t51[5]);
			vst1q_u32(t52.add(24), t51[6]);
			vst1q_u32(t52.add(28), t51[7]);
		} else {
			stj_u32(live, t51, |j| t52.add(j) as *mut u8);
		}
	}
}

/// `mix_lanes_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2g_f(l: &Launch, lid0: u32, in_: *mut u32, out: *mut u32, args: &MixArgs) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = args.n;
    let a1: u32 = args.rounds;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x4, mut x5, mut x6] = [Z8; 3];
	let mut live = splat(u32::MAX);
	if ((gid0) as u64 + 31) < ((a0) as u64) {
		let t0 = in_.add(gid0 as usize);
		x4 = R([vld1q_u32(t0.add(0)), vld1q_u32(t0.add(4)), vld1q_u32(t0.add(8)), vld1q_u32(t0.add(12)), vld1q_u32(t0.add(16)), vld1q_u32(t0.add(20)), vld1q_u32(t0.add(24)), vld1q_u32(t0.add(28))]);
		let t1 = splat(1u32);
		let t2 = x4 & t1;
		let t3 = tst_r(t2, t2);
		{
			let t4 = splat(3u32);
			let t5 = x4 * t4;
			let t6 = t5 + t1;
			x5 = bsl_r(t3, t6, x5);
		}
		let t7 = !t3;
		{
			let t8: R<8> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32)))));
			x5 = bsl_r(t7, t8, x5);
		}
		let t9 = splat(4026531840u32);
		let t10 = clt_r(x4, t9);
		if all(&t10) {
			x5 = x5 + x4;
		} else {
			// Lanes part: the chunk's lanes go both ways.
			let t11 = live & t10;
			{
				let t12 = x5 + x4;
				x5 = bsl_r(t11, t12, x5);
			}
		}
		let t13 = Z8;
		let t14 = ceq_r(x4, t13);
		if !any(&t14) {
			let t15 = splat(7u32);
			x5 = x5 ^ t15;
		} else {
			// Lanes part: the chunk's lanes go both ways.
			let t16 = live & t14;
			{
				let t17 = splat(57005u32);
				x5 = bsl_r(t16, t17, x5);
			}
			let t18 = live & !t14;
			{
				let t19 = splat(7u32);
				let t20 = x5 ^ t19;
				x5 = bsl_r(t18, t20, x5);
			}
		}
		x6 = t13;
		x7 = 0u32;
		x8 = 0u32;
		loop {
			// Full rounds: every lane goes on.
			let t21 = splat(15u32);
			let t22 = x4 & t21;
			let t23 = splat(x8);
			let t24 = clt_r(t23, t22);
			if !all(&t24) { break; }
			let t25 = splat(x8);
			let t26 = t25 * x5;
			x6 = x6 + t26;
			let t27 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let mut t28 = live;
		loop {
			// Lanes part: each its own rounds.
			let t29 = splat(15u32);
			let t30 = x4 & t29;
			let t31 = splat(x8);
			let t32 = clt_r(t31, t30);
			t28 = t28 & t32;
			if !any(&t28) { break; }
			let t33 = bits(&t28);
			if t33.count_ones() <= 2 {
				let mut t34 = t33;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = words8(x4);
					let mut x4_j: u32 = t35[j];
					let t36 = words8(x5);
					let mut x5_j: u32 = t36[j];
					let t37 = words8(x6);
					let mut x6_j: u32 = t37[j];
					let mut x8_j: u32 = x8;
					loop {
						if !(x8_j < (x4_j & 15u32)) { break; }
						x6_j = x6_j.wrapping_add(x8_j.wrapping_mul(x5_j));
						let t38 = x8_j;
						x8_j = x8_j.wrapping_add(1u32);
					}
					let mut t39 = words8(x6);
					t39[j] = x6_j as u32;
					x6 = regs8(t39);
				}
				break;
			}
			let t40 = splat(x8);
			let t41 = t40 * x5;
			let t42 = x6 + t41;
			x6 = bsl_r(t28, t42, x6);
			let t43 = t28 & live;
			let t44 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		loop {
			// Rounds of one condition: every lane goes on.
			if !(x7 < a1) { break; }
			let t45 = splat(31u32);
			let t46 = x6 * t45;
			let t47 = splat(x7);
			x6 = t46 + t47;
			let t48 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t49 = x5 + x6;
		let t50 = out.add(gid0 as usize);
		vst1q_u32(t50.add(0), t49[0]);
		vst1q_u32(t50.add(4), t49[1]);
		vst1q_u32(t50.add(8), t49[2]);
		vst1q_u32(t50.add(12), t49[3]);
		vst1q_u32(t50.add(16), t49[4]);
		vst1q_u32(t50.add(20), t49[5]);
		vst1q_u32(t50.add(24), t49[6]);
		vst1q_u32(t50.add(28), t49[7]);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && ((gid0) as u64) >= ((a0) as u64)) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t51 = iota(gid0);
		let t52 = splat(a0);
		let t53 = cge_r(t51, t52);
		let t54 = live & t53;
		{
			live = live & !t54;
		}
		if any(&live) {
			let mut t55: R<8>;
			if all(&live) {
				let t56 = in_.add(gid0 as usize);
				t55 = R([vld1q_u32(t56.add(0)), vld1q_u32(t56.add(4)), vld1q_u32(t56.add(8)), vld1q_u32(t56.add(12)), vld1q_u32(t56.add(16)), vld1q_u32(t56.add(20)), vld1q_u32(t56.add(24)), vld1q_u32(t56.add(28))]);
			} else {
				let t57 = ix_on(live, t51);
				let t58 = in_ as *const u32;
				let mut t59 = Z8;
				let t60 = words8(t57);
				t59 = ldj_u32(|j| t58.add(t60[j] as usize) as *const u8);
				t55 = t59;
			}
			x4 = t55;
			let t61 = splat(1u32);
			let t62 = x4 & t61;
			let t63 = tst_r(t62, t62);
			let t64 = live & t63;
			{
				let t65 = splat(3u32);
				let t66 = x4 * t65;
				let t67 = t66 + t61;
				x5 = bsl_r(t64, t67, x5);
			}
			let t68 = live & !t63;
			{
				let t69: R<8> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32)))));
				x5 = bsl_r(t68, t69, x5);
			}
			let t70 = splat(4026531840u32);
			let t71 = clt_r(x4, t70);
			let t72 = live & t71;
			{
				let t73 = x5 + x4;
				x5 = bsl_r(t72, t73, x5);
			}
			let t74 = Z8;
			let t75 = ceq_r(x4, t74);
			let t76 = live & t75;
			{
				let t77 = splat(57005u32);
				x5 = bsl_r(t76, t77, x5);
			}
			let t78 = live & !t75;
			{
				let t79 = splat(7u32);
				let t80 = x5 ^ t79;
				x5 = bsl_r(t78, t80, x5);
			}
			x6 = t74;
			x7 = 0u32;
			x8 = 0u32;
			let mut t81 = live;
			loop {
				// Lanes part: each its own rounds.
				let t82 = splat(15u32);
				let t83 = x4 & t82;
				let t84 = splat(x8);
				let t85 = clt_r(t84, t83);
				t81 = t81 & t85;
				if !any(&t81) { break; }
				let t86 = bits(&t81);
				if t86.count_ones() <= 2 {
					let mut t87 = t86;
					while t87 != 0 {
						let j = t87.trailing_zeros() as usize;
						t87 &= t87 - 1;
						let t88 = words8(x4);
						let mut x4_j: u32 = t88[j];
						let t89 = words8(x5);
						let mut x5_j: u32 = t89[j];
						let t90 = words8(x6);
						let mut x6_j: u32 = t90[j];
						let mut x8_j: u32 = x8;
						loop {
							if !(x8_j < (x4_j & 15u32)) { break; }
							x6_j = x6_j.wrapping_add(x8_j.wrapping_mul(x5_j));
							let t91 = x8_j;
							x8_j = x8_j.wrapping_add(1u32);
						}
						let mut t92 = words8(x6);
						t92[j] = x6_j as u32;
						x6 = regs8(t92);
					}
					break;
				}
				let t93 = splat(x8);
				let t94 = t93 * x5;
				let t95 = x6 + t94;
				x6 = bsl_r(t81, t95, x6);
				let t96 = t81 & live;
				let t97 = x8;
				x8 = x8.wrapping_add(1u32);
			}
			loop {
				// Rounds of one condition: every lane goes on.
				if !(x7 < a1) { break; }
				let t98 = splat(31u32);
				let t99 = x6 * t98;
				let t100 = splat(x7);
				x6 = t99 + t100;
				let t101 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t102 = x5 + x6;
			let t103 = out.add(gid0 as usize);
			if all(&live) {
				vst1q_u32(t103.add(0), t102[0]);
				vst1q_u32(t103.add(4), t102[1]);
				vst1q_u32(t103.add(8), t102[2]);
				vst1q_u32(t103.add(12), t102[3]);
				vst1q_u32(t103.add(16), t102[4]);
				vst1q_u32(t103.add(20), t102[5]);
				vst1q_u32(t103.add(24), t102[6]);
				vst1q_u32(t103.add(28), t102[7]);
			} else {
				stj_u32(live, t102, |j| t103.add(j) as *mut u8);
			}
		}
	}
}

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn mix_lanes_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	let in_: *mut u32 = (*argv.add(0) as *const *mut u32).read_unaligned();
	let out: *mut u32 = (*argv.add(1) as *const *mut u32).read_unaligned();
	let args: &MixArgs = &(*argv.add(2) as *const MixArgs).read_unaligned();
	let __ukl_groups: *const u32 = (*argv.add(3) as *const *const u32).read_unaligned();
	let __ukl_groups_at: u32 = (*argv.add(4) as *const u32).read_unaligned();
	let mut t183: bool = !__ukl_groups.is_null();
	if t183 {
		let mut t184: bool = l.group[0] >= ((__ukl_groups as *const u8).wrapping_add((__ukl_groups_at as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		if !t184 {
			t184 = l.group[1] >= ((__ukl_groups as *const u8).wrapping_add((__ukl_groups_at.wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		let mut t185: bool = t184;
		if !t185 {
			t185 = l.group[2] >= ((__ukl_groups as *const u8).wrapping_add((__ukl_groups_at.wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		t183 = t185;
	}
	if t183 {
		return;
	}
	let mut lid0 = 0u32;
	while lid0 + 32 <= n {
		let mut live = splat(u32::MAX);
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1r2g_f(l, lid0, in_, out, args);
		}
		lid0 += 32;
	}
	if lid0 < n {
		// Lanes part: the group's last threads, those under `n`.
		let t186: R<8> = R(core::array::from_fn(|r| vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[r].as_ptr())), vdupq_n_u32(n))));
		let mut live = t186;
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1r2g_p(l, lid0, live, in_, out, args);
		}
	}
}

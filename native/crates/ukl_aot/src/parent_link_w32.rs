//! `parent_link` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust `rs.rs` from its vector tape: do
//! not edit; `UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _kernels_rust_is` writes it again.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w32::*;

/// `ParentArgs`, as C lays it out.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParentArgs {
	pub nodes: u32,
	pub pad0: u32,
	pub pad1: u32,
	pub pad2: u32,
}
const _: () = assert!(size_of::<ParentArgs>() == 16 && core::mem::offset_of!(ParentArgs, nodes) == 0 && core::mem::offset_of!(ParentArgs, pad0) == 4 && core::mem::offset_of!(ParentArgs, pad1) == 8 && core::mem::offset_of!(ParentArgs, pad2) == 12);

/// `parent_link_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2g_p(l: &Launch, lid0: u32, k: R<8>, steps: *const u32, out: *mut u32, args: &ParentArgs) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x5: u32 = 0;
	let [mut x4, mut x6] = [Z8; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(gid0);
	let t1 = splat(args.nodes);
	let t2 = cge_r(t0, t1);
	let t3 = live & t2;
	{
		live = live & !t3;
	}
	if any(&live) {
		let mut t4: R<8>;
		if all(&live) {
			let t5 = steps.add(gid0 as usize);
			t4 = R([vld1q_u32(t5.add(0)), vld1q_u32(t5.add(4)), vld1q_u32(t5.add(8)), vld1q_u32(t5.add(12)), vld1q_u32(t5.add(16)), vld1q_u32(t5.add(20)), vld1q_u32(t5.add(24)), vld1q_u32(t5.add(28))]);
		} else {
			let t6 = ix_on(live, t0);
			let t7 = steps as *const u32;
			let mut t8 = Z8;
			let t9 = words8(t6);
			t8 = ldj_u32(|j| t7.add(t9[j] as usize) as *const u8);
			t4 = t8;
		}
		x4 = t4;
		x5 = 0u32;
		let mut t10 = live;
		loop {
			// Lanes part: each its own rounds.
			let t11 = splat(4294967295u32);
			let t12 = cne_r(x4, t11);
			let t13: R<8> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x5 < 7u32 { u32::MAX } else { 0 }), t12[r])));
			let t14 = splat(2147483648u32);
			let t15 = x4 & t14;
			let t16 = Z8;
			let t17 = cne_r(t15, t16);
			let t18 = t13 & t17;
			t10 = t10 & t18;
			if !any(&t10) { break; }
			let t19 = bits(&t10);
			if t19.count_ones() <= 2 {
				let mut t20 = t19;
				while t20 != 0 {
					let j = t20.trailing_zeros() as usize;
					t20 &= t20 - 1;
					let t21 = words8(x4);
					let mut x4_j: u32 = t21[j];
					let mut x5_j: u32 = x5;
					loop {
						let mut t22: bool = x5_j < 7u32;
						if t22 {
							t22 = x4_j != 4294967295u32;
						}
						let mut t23: bool = t22;
						if t23 {
							t23 = (x4_j & 2147483648u32) != 0u32;
						}
						if !t23 { break; }
						x4_j = ((steps as *const u8).wrapping_add(((x4_j & 2147483647u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
						let t24 = x5_j;
						x5_j = x5_j.wrapping_add(1u32);
					}
					let mut t25 = words8(x4);
					t25[j] = x4_j as u32;
					x4 = regs8(t25);
				}
				break;
			}
			let t26 = splat(2147483647u32);
			let t27 = x4 & t26;
			let t28 = ix_on(t10, t27);
			let t29 = steps as *const u32;
			let mut t30 = Z8;
			let t31 = words8(t28);
			t30 = ldj_u32(|j| t29.add(t31[j] as usize) as *const u8);
			x4 = bsl_r(t10, t30, x4);
			let t32 = t10 & live;
			let t33 = x5;
			x5 = x5.wrapping_add(1u32);
		}
		let t34 = splat(4294967295u32);
		let t35 = cne_r(x4, t34);
		let t36 = splat(2147483648u32);
		let t37 = x4 & t36;
		let t38 = Z8;
		let t39 = cne_r(t37, t38);
		x6 = t35 & t39;
		let mut t40 = Z8;
		let t41 = live & x6;
		let t42 = live & !x6;
		{
			t40 = bsl_r(t41, t34, t40);
		}
		{
			t40 = bsl_r(t42, x4, t40);
		}
		let t43 = out.add(gid0 as usize);
		if all(&live) {
			vst1q_u32(t43.add(0), t40[0]);
			vst1q_u32(t43.add(4), t40[1]);
			vst1q_u32(t43.add(8), t40[2]);
			vst1q_u32(t43.add(12), t40[3]);
			vst1q_u32(t43.add(16), t40[4]);
			vst1q_u32(t43.add(20), t40[5]);
			vst1q_u32(t43.add(24), t40[6]);
			vst1q_u32(t43.add(28), t40[7]);
		} else {
			stj_u32(live, t40, |j| t43.add(j) as *mut u8);
		}
		let t44 = live & x6;
		{
			let t45 = iota(gid0.wrapping_add(1u32));
			let t46 = bits(&t44);
			if t46 != 0 {
			    let j = 31 - t46.leading_zeros() as usize;
			    ((out as *const u8).wrapping_add((args.nodes as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t45)[j]);
			}
		}
	}
}

/// `parent_link_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2g_f(l: &Launch, lid0: u32, steps: *const u32, out: *mut u32, args: &ParentArgs) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x5: u32 = 0;
	let [mut x4, mut x6] = [Z8; 2];
	let mut live = splat(u32::MAX);
	if ((gid0) as u64 + 31) < ((args.nodes) as u64) {
		let t0 = steps.add(gid0 as usize);
		x4 = R([vld1q_u32(t0.add(0)), vld1q_u32(t0.add(4)), vld1q_u32(t0.add(8)), vld1q_u32(t0.add(12)), vld1q_u32(t0.add(16)), vld1q_u32(t0.add(20)), vld1q_u32(t0.add(24)), vld1q_u32(t0.add(28))]);
		x5 = 0u32;
		let mut t1 = live;
		loop {
			// Lanes part: each its own rounds.
			let t2 = splat(4294967295u32);
			let t3 = cne_r(x4, t2);
			let t4: R<8> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x5 < 7u32 { u32::MAX } else { 0 }), t3[r])));
			let t5 = splat(2147483648u32);
			let t6 = x4 & t5;
			let t7 = Z8;
			let t8 = cne_r(t6, t7);
			let t9 = t4 & t8;
			t1 = t1 & t9;
			if !any(&t1) { break; }
			let t10 = bits(&t1);
			if t10.count_ones() <= 2 {
				let mut t11 = t10;
				while t11 != 0 {
					let j = t11.trailing_zeros() as usize;
					t11 &= t11 - 1;
					let t12 = words8(x4);
					let mut x4_j: u32 = t12[j];
					let mut x5_j: u32 = x5;
					loop {
						let mut t13: bool = x5_j < 7u32;
						if t13 {
							t13 = x4_j != 4294967295u32;
						}
						let mut t14: bool = t13;
						if t14 {
							t14 = (x4_j & 2147483648u32) != 0u32;
						}
						if !t14 { break; }
						x4_j = ((steps as *const u8).wrapping_add(((x4_j & 2147483647u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
						let t15 = x5_j;
						x5_j = x5_j.wrapping_add(1u32);
					}
					let mut t16 = words8(x4);
					t16[j] = x4_j as u32;
					x4 = regs8(t16);
				}
				break;
			}
			let t17 = splat(2147483647u32);
			let t18 = x4 & t17;
			let t19 = iota(gid0);
			let t20 = bsl_r(t1, t18, t19);
			let t21 = steps as *const u32;
			let mut t22 = Z8;
			let t23 = words8(t20);
			t22 = ldj_u32(|j| t21.add(t23[j] as usize) as *const u8);
			x4 = bsl_r(t1, t22, x4);
			let t24 = t1 & live;
			let t25 = x5;
			x5 = x5.wrapping_add(1u32);
		}
		let t26 = splat(4294967295u32);
		let t27 = cne_r(x4, t26);
		let t28 = splat(2147483648u32);
		let t29 = x4 & t28;
		let t30 = Z8;
		let t31 = cne_r(t29, t30);
		x6 = t27 & t31;
		let mut t32 = Z8;
		let t33 = !x6;
		{
			t32 = bsl_r(x6, t26, t32);
		}
		{
			t32 = bsl_r(t33, x4, t32);
		}
		let t34 = out.add(gid0 as usize);
		vst1q_u32(t34.add(0), t32[0]);
		vst1q_u32(t34.add(4), t32[1]);
		vst1q_u32(t34.add(8), t32[2]);
		vst1q_u32(t34.add(12), t32[3]);
		vst1q_u32(t34.add(16), t32[4]);
		vst1q_u32(t34.add(20), t32[5]);
		vst1q_u32(t34.add(24), t32[6]);
		vst1q_u32(t34.add(28), t32[7]);
		{
			let t35 = iota(gid0.wrapping_add(1u32));
			let t36 = bits(&x6);
			if t36 != 0 {
			    let j = 31 - t36.leading_zeros() as usize;
			    ((out as *const u8).wrapping_add((args.nodes as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t35)[j]);
			}
		}
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && ((gid0) as u64) >= ((args.nodes) as u64)) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t37 = iota(gid0);
		let t38 = splat(args.nodes);
		let t39 = cge_r(t37, t38);
		let t40 = live & t39;
		{
			live = live & !t40;
		}
		if any(&live) {
			let mut t41: R<8>;
			if all(&live) {
				let t42 = steps.add(gid0 as usize);
				t41 = R([vld1q_u32(t42.add(0)), vld1q_u32(t42.add(4)), vld1q_u32(t42.add(8)), vld1q_u32(t42.add(12)), vld1q_u32(t42.add(16)), vld1q_u32(t42.add(20)), vld1q_u32(t42.add(24)), vld1q_u32(t42.add(28))]);
			} else {
				let t43 = ix_on(live, t37);
				let t44 = steps as *const u32;
				let mut t45 = Z8;
				let t46 = words8(t43);
				t45 = ldj_u32(|j| t44.add(t46[j] as usize) as *const u8);
				t41 = t45;
			}
			x4 = t41;
			x5 = 0u32;
			let mut t47 = live;
			loop {
				// Lanes part: each its own rounds.
				let t48 = splat(4294967295u32);
				let t49 = cne_r(x4, t48);
				let t50: R<8> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x5 < 7u32 { u32::MAX } else { 0 }), t49[r])));
				let t51 = splat(2147483648u32);
				let t52 = x4 & t51;
				let t53 = Z8;
				let t54 = cne_r(t52, t53);
				let t55 = t50 & t54;
				t47 = t47 & t55;
				if !any(&t47) { break; }
				let t56 = bits(&t47);
				if t56.count_ones() <= 2 {
					let mut t57 = t56;
					while t57 != 0 {
						let j = t57.trailing_zeros() as usize;
						t57 &= t57 - 1;
						let t58 = words8(x4);
						let mut x4_j: u32 = t58[j];
						let mut x5_j: u32 = x5;
						loop {
							let mut t59: bool = x5_j < 7u32;
							if t59 {
								t59 = x4_j != 4294967295u32;
							}
							let mut t60: bool = t59;
							if t60 {
								t60 = (x4_j & 2147483648u32) != 0u32;
							}
							if !t60 { break; }
							x4_j = ((steps as *const u8).wrapping_add(((x4_j & 2147483647u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t61 = x5_j;
							x5_j = x5_j.wrapping_add(1u32);
						}
						let mut t62 = words8(x4);
						t62[j] = x4_j as u32;
						x4 = regs8(t62);
					}
					break;
				}
				let t63 = splat(2147483647u32);
				let t64 = x4 & t63;
				let t65 = ix_on(t47, t64);
				let t66 = steps as *const u32;
				let mut t67 = Z8;
				let t68 = words8(t65);
				t67 = ldj_u32(|j| t66.add(t68[j] as usize) as *const u8);
				x4 = bsl_r(t47, t67, x4);
				let t69 = t47 & live;
				let t70 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			let t71 = splat(4294967295u32);
			let t72 = cne_r(x4, t71);
			let t73 = splat(2147483648u32);
			let t74 = x4 & t73;
			let t75 = Z8;
			let t76 = cne_r(t74, t75);
			x6 = t72 & t76;
			let mut t77 = Z8;
			let t78 = live & x6;
			let t79 = live & !x6;
			{
				t77 = bsl_r(t78, t71, t77);
			}
			{
				t77 = bsl_r(t79, x4, t77);
			}
			let t80 = out.add(gid0 as usize);
			if all(&live) {
				vst1q_u32(t80.add(0), t77[0]);
				vst1q_u32(t80.add(4), t77[1]);
				vst1q_u32(t80.add(8), t77[2]);
				vst1q_u32(t80.add(12), t77[3]);
				vst1q_u32(t80.add(16), t77[4]);
				vst1q_u32(t80.add(20), t77[5]);
				vst1q_u32(t80.add(24), t77[6]);
				vst1q_u32(t80.add(28), t77[7]);
			} else {
				stj_u32(live, t77, |j| t80.add(j) as *mut u8);
			}
			let t81 = live & x6;
			{
				let t82 = iota(gid0.wrapping_add(1u32));
				let t83 = bits(&t81);
				if t83 != 0 {
				    let j = 31 - t83.leading_zeros() as usize;
				    ((out as *const u8).wrapping_add((args.nodes as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t82)[j]);
				}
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
pub unsafe fn parent_link_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	let steps: *const u32 = (*argv.add(0) as *const *const u32).read_unaligned();
	let out: *mut u32 = (*argv.add(1) as *const *mut u32).read_unaligned();
	let args: &ParentArgs = &(*argv.add(2) as *const ParentArgs).read_unaligned();
	let __ukl_groups: *const u32 = (*argv.add(3) as *const *const u32).read_unaligned();
	let __ukl_groups_at: u32 = (*argv.add(4) as *const u32).read_unaligned();
	let mut t181: bool = !__ukl_groups.is_null();
	if t181 {
		let mut t182: bool = l.group[0] >= ((__ukl_groups as *const u8).wrapping_add((__ukl_groups_at as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		if !t182 {
			t182 = l.group[1] >= ((__ukl_groups as *const u8).wrapping_add((__ukl_groups_at.wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		let mut t183: bool = t182;
		if !t183 {
			t183 = l.group[2] >= ((__ukl_groups as *const u8).wrapping_add((__ukl_groups_at.wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		t181 = t183;
	}
	if t181 {
		return;
	}
	let mut lid0 = 0u32;
	while lid0 + 32 <= n {
		let mut live = splat(u32::MAX);
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1r2g_f(l, lid0, steps, out, args);
		}
		lid0 += 32;
	}
	if lid0 < n {
		// Lanes part: the group's last threads, those under `n`.
		let t184: R<8> = R(core::array::from_fn(|r| vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[r].as_ptr())), vdupq_n_u32(n))));
		let mut live = t184;
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1r2g_p(l, lid0, live, steps, out, args);
		}
	}
}

//! `parent_group` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust `rs.rs` from its vector tape: do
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

/// `parent_group_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2r3r6gi_p_ph0(l: &Launch, lid0: u32, k: R<8>, tape_: *const u8, view: *const u32, out: *mut u32, args: &ParentArgs, shared: *const u8, x6: u32, phase: u32, st: *mut u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = args.nodes;
	let mut x10: u32 = 0;
	let [mut x7, mut x8] = [Z8; 2];
	let mut x9 = Z16;
	let mut live = k;
	{
		'phase: {
			let t0 = iota(gid0);
			let t1 = iota(x6);
			x7 = t0 - t1;
			x8 = splat(4294967295u32);
			let t2 = splat(a0);
			let t3 = clt_r(t0, t2);
			let t4 = live & t3;
			{
				x9 = b1_r0r1sg_p(l, lid0, t4, tape_, view, (tape_ as *const u8));
				let t5 = x9 & splat64(1u64.wrapping_shl(32u64 as u32));
				let t6 = ne64(t5, splat64(0u64));
				let mut t7 = Z8;
				let t8 = t4 & t6;
				let t9 = t4 & !t6;
				{
					let t10: R<8> = lo(x9);
					let t11 = splat(2147483648u32);
					let t12 = t11 | t10;
					t7 = bsl_r(t8, t12, t7);
				}
				{
					let t13: R<8> = lo(x9);
					t7 = bsl_r(t9, t13, t7);
				}
				x8 = bsl_r(t4, t7, x8);
			}
			let t14 = (shared as *mut u32).add(x6 as usize);
			if all(&live) {
				vst1q_u32(t14.add(0), x8[0]);
				vst1q_u32(t14.add(4), x8[1]);
				vst1q_u32(t14.add(8), x8[2]);
				vst1q_u32(t14.add(12), x8[3]);
				vst1q_u32(t14.add(16), x8[4]);
				vst1q_u32(t14.add(20), x8[5]);
				vst1q_u32(t14.add(24), x8[6]);
				vst1q_u32(t14.add(28), x8[7]);
			} else {
				stj_u32(live, x8, |j| t14.add(j) as *mut u8);
			}
		}
		(st as *mut R<8>).write_unaligned(live);
		(st.add(256) as *mut R<8>).write_unaligned(x7);
		(st.add(512) as *mut R<8>).write_unaligned(x8);
		(st.add(1024) as *mut u32).write_unaligned(x10);
	}
}
/// `parent_group_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2r3r6gi_p_ph1(l: &Launch, lid0: u32, k: R<8>, tape_: *const u8, view: *const u32, out: *mut u32, args: &ParentArgs, shared: *const u8, x6: u32, phase: u32, st: *mut u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = args.nodes;
	let mut x10: u32 = 0;
	let [mut x7, mut x8] = [Z8; 2];
	let mut x9 = Z16;
	let mut live = k;
	{
		live = (st as *const R<8>).read_unaligned();
		if !any(&live) { return; }
	}
	{
		x7 = (st.add(256) as *const R<8>).read_unaligned();
		x8 = (st.add(512) as *const R<8>).read_unaligned();
		x10 = (st.add(1024) as *const u32).read_unaligned();
		'phase: {
			let t15 = iota(gid0);
			let t16 = splat(a0);
			let t17 = cge_r(t15, t16);
			let t18 = live & t17;
			{
				live = live & !t18;
			}
			if any(&live) {
				x10 = 0u32;
				let mut t19 = live;
				loop {
					// Lanes part: each its own rounds.
					let t20 = splat(4294967295u32);
					let t21 = cne_r(x8, t20);
					let t22: R<8> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x10 < 7u32 { u32::MAX } else { 0 }), t21[r])));
					let t23 = splat(2147483648u32);
					let t24 = x8 & t23;
					let t25 = Z8;
					let t26 = cne_r(t24, t25);
					let t27 = t22 & t26;
					let t28 = splat(2147483647u32);
					let t29 = x8 & t28;
					let t30 = cge_r(t29, x7);
					let t31 = t27 & t30;
					t19 = t19 & t31;
					if !any(&t19) { break; }
					let t32 = bits(&t19);
					if t32.count_ones() <= 2 {
						let mut t33 = t32;
						while t33 != 0 {
							let j = t33.trailing_zeros() as usize;
							t33 &= t33 - 1;
							let t34 = words8(x7);
							let mut x7_j: u32 = t34[j];
							let t35 = words8(x8);
							let mut x8_j: u32 = t35[j];
							let mut x10_j: u32 = x10;
							loop {
								let mut t36: bool = x10_j < 7u32;
								if t36 {
									t36 = x8_j != 4294967295u32;
								}
								let mut t37: bool = t36;
								if t37 {
									t37 = (x8_j & 2147483648u32) != 0u32;
								}
								let mut t38: bool = t37;
								if t38 {
									t38 = (x8_j & 2147483647u32) >= x7_j;
								}
								if !t38 { break; }
								x8_j = (shared.wrapping_add(((x8_j & 2147483647u32).wrapping_sub(x7_j) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t39 = x10_j;
								x10_j = x10_j.wrapping_add(1u32);
							}
							let mut t40 = words8(x8);
							t40[j] = x8_j as u32;
							x8 = regs8(t40);
						}
						break;
					}
					let t41 = x8 & t28;
					let t42 = t41 - x7;
					let t43 = ix_on(t19, t42);
					let t44 = shared as *const u32;
					let mut t45 = Z8;
					let t46 = words8(t43);
					t45 = ldj_u32(|j| t44.add(t46[j] as usize) as *const u8);
					x8 = bsl_r(t19, t45, x8);
					let t47 = t19 & live;
					let t48 = x10;
					x10 = x10.wrapping_add(1u32);
				}
				let t49 = splat(4294967295u32);
				let t50 = cne_r(x8, t49);
				let t51 = splat(2147483648u32);
				let t52 = x8 & t51;
				let t53 = Z8;
				let t54 = cne_r(t52, t53);
				let t55 = t50 & t54;
				let t56 = live & t55;
				{
					let t57 = splat(2147483647u32);
					let t58 = x8 & t57;
					let t59 = b3_r0r1sl_p(l, lid0, t56, tape_, view, (tape_ as *const u8), t58);
					x8 = bsl_r(t56, t59, x8);
				}
				let t60 = out.add(gid0 as usize);
				if all(&live) {
					vst1q_u32(t60.add(0), x8[0]);
					vst1q_u32(t60.add(4), x8[1]);
					vst1q_u32(t60.add(8), x8[2]);
					vst1q_u32(t60.add(12), x8[3]);
					vst1q_u32(t60.add(16), x8[4]);
					vst1q_u32(t60.add(20), x8[5]);
					vst1q_u32(t60.add(24), x8[6]);
					vst1q_u32(t60.add(28), x8[7]);
				} else {
					stj_u32(live, x8, |j| t60.add(j) as *mut u8);
				}
			}
		}
	}
}

/// `parent_group_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2r3r6gi_f_ph0(l: &Launch, lid0: u32, tape_: *const u8, view: *const u32, out: *mut u32, args: &ParentArgs, shared: *const u8, x6: u32, phase: u32, st: *mut u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = args.nodes;
	let mut x10: u32 = 0;
	let [mut x7, mut x8] = [Z8; 2];
	let mut x9 = Z16;
	let mut live = splat(u32::MAX);
	{
		'phase: {
			let t0 = iota(gid0);
			let t1 = iota(x6);
			x7 = t0 - t1;
			x8 = splat(4294967295u32);
			if (((gid0) as u64 + 31) <= u32::MAX as u64 && ((gid0) as u64) >= ((a0) as u64)) {
			} else if ((gid0) as u64 + 31) < ((a0) as u64) {
				x9 = b1_r0r1sg_f(l, lid0, tape_, view, (tape_ as *const u8));
				let t2 = x9 & splat64(1u64.wrapping_shl(32u64 as u32));
				let t3 = ne64(t2, splat64(0u64));
				let mut t4 = Z8;
				let t5 = !t3;
				{
					let t6: R<8> = lo(x9);
					let t7 = splat(2147483648u32);
					let t8 = t7 | t6;
					t4 = bsl_r(t3, t8, t4);
				}
				{
					let t9: R<8> = lo(x9);
					t4 = bsl_r(t5, t9, t4);
				}
				x8 = t4;
			} else {
				// Lanes part: the chunk's lanes on both sides of the bound.
				let t10 = splat(a0);
				let t11 = clt_r(t0, t10);
				let t12 = live & t11;
				{
					x9 = b1_r0r1sg_p(l, lid0, t12, tape_, view, (tape_ as *const u8));
					let t13 = x9 & splat64(1u64.wrapping_shl(32u64 as u32));
					let t14 = ne64(t13, splat64(0u64));
					let mut t15 = Z8;
					let t16 = t12 & t14;
					let t17 = t12 & !t14;
					{
						let t18: R<8> = lo(x9);
						let t19 = splat(2147483648u32);
						let t20 = t19 | t18;
						t15 = bsl_r(t16, t20, t15);
					}
					{
						let t21: R<8> = lo(x9);
						t15 = bsl_r(t17, t21, t15);
					}
					x8 = bsl_r(t12, t15, x8);
				}
			}
			let t22 = (shared as *mut u32).add(x6 as usize);
			vst1q_u32(t22.add(0), x8[0]);
			vst1q_u32(t22.add(4), x8[1]);
			vst1q_u32(t22.add(8), x8[2]);
			vst1q_u32(t22.add(12), x8[3]);
			vst1q_u32(t22.add(16), x8[4]);
			vst1q_u32(t22.add(20), x8[5]);
			vst1q_u32(t22.add(24), x8[6]);
			vst1q_u32(t22.add(28), x8[7]);
		}
		(st as *mut R<8>).write_unaligned(live);
		(st.add(256) as *mut R<8>).write_unaligned(x7);
		(st.add(512) as *mut R<8>).write_unaligned(x8);
		(st.add(1024) as *mut u32).write_unaligned(x10);
	}
}
/// `parent_group_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2r3r6gi_f_ph1(l: &Launch, lid0: u32, tape_: *const u8, view: *const u32, out: *mut u32, args: &ParentArgs, shared: *const u8, x6: u32, phase: u32, st: *mut u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = args.nodes;
	let mut x10: u32 = 0;
	let [mut x7, mut x8] = [Z8; 2];
	let mut x9 = Z16;
	let mut live = splat(u32::MAX);
	{
		live = (st as *const R<8>).read_unaligned();
		if !any(&live) { return; }
	}
	{
		x7 = (st.add(256) as *const R<8>).read_unaligned();
		x8 = (st.add(512) as *const R<8>).read_unaligned();
		x10 = (st.add(1024) as *const u32).read_unaligned();
		'phase: {
			let t23 = iota(gid0);
			let t24 = splat(a0);
			let t25 = cge_r(t23, t24);
			let t26 = live & t25;
			{
				live = live & !t26;
			}
			if any(&live) {
				x10 = 0u32;
				let mut t27 = live;
				loop {
					// Lanes part: each its own rounds.
					let t28 = splat(4294967295u32);
					let t29 = cne_r(x8, t28);
					let t30: R<8> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x10 < 7u32 { u32::MAX } else { 0 }), t29[r])));
					let t31 = splat(2147483648u32);
					let t32 = x8 & t31;
					let t33 = Z8;
					let t34 = cne_r(t32, t33);
					let t35 = t30 & t34;
					let t36 = splat(2147483647u32);
					let t37 = x8 & t36;
					let t38 = cge_r(t37, x7);
					let t39 = t35 & t38;
					t27 = t27 & t39;
					if !any(&t27) { break; }
					let t40 = bits(&t27);
					if t40.count_ones() <= 2 {
						let mut t41 = t40;
						while t41 != 0 {
							let j = t41.trailing_zeros() as usize;
							t41 &= t41 - 1;
							let t42 = words8(x7);
							let mut x7_j: u32 = t42[j];
							let t43 = words8(x8);
							let mut x8_j: u32 = t43[j];
							let mut x10_j: u32 = x10;
							loop {
								let mut t44: bool = x10_j < 7u32;
								if t44 {
									t44 = x8_j != 4294967295u32;
								}
								let mut t45: bool = t44;
								if t45 {
									t45 = (x8_j & 2147483648u32) != 0u32;
								}
								let mut t46: bool = t45;
								if t46 {
									t46 = (x8_j & 2147483647u32) >= x7_j;
								}
								if !t46 { break; }
								x8_j = (shared.wrapping_add(((x8_j & 2147483647u32).wrapping_sub(x7_j) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t47 = x10_j;
								x10_j = x10_j.wrapping_add(1u32);
							}
							let mut t48 = words8(x8);
							t48[j] = x8_j as u32;
							x8 = regs8(t48);
						}
						break;
					}
					let t49 = x8 & t36;
					let t50 = t49 - x7;
					let t51 = ix_on(t27, t50);
					let t52 = shared as *const u32;
					let mut t53 = Z8;
					let t54 = words8(t51);
					t53 = ldj_u32(|j| t52.add(t54[j] as usize) as *const u8);
					x8 = bsl_r(t27, t53, x8);
					let t55 = t27 & live;
					let t56 = x10;
					x10 = x10.wrapping_add(1u32);
				}
				let t57 = splat(4294967295u32);
				let t58 = cne_r(x8, t57);
				let t59 = splat(2147483648u32);
				let t60 = x8 & t59;
				let t61 = Z8;
				let t62 = cne_r(t60, t61);
				let t63 = t58 & t62;
				let t64 = live & t63;
				{
					let t65 = splat(2147483647u32);
					let t66 = x8 & t65;
					let t67 = b3_r0r1sl_p(l, lid0, t64, tape_, view, (tape_ as *const u8), t66);
					x8 = bsl_r(t64, t67, x8);
				}
				let t68 = out.add(gid0 as usize);
				if all(&live) {
					vst1q_u32(t68.add(0), x8[0]);
					vst1q_u32(t68.add(4), x8[1]);
					vst1q_u32(t68.add(8), x8[2]);
					vst1q_u32(t68.add(12), x8[3]);
					vst1q_u32(t68.add(16), x8[4]);
					vst1q_u32(t68.add(20), x8[5]);
					vst1q_u32(t68.add(24), x8[6]);
					vst1q_u32(t68.add(28), x8[7]);
				} else {
					stj_u32(live, x8, |j| t68.add(j) as *mut u8);
				}
			}
		}
	}
}

/// `clif_f16_parent_step`.
#[inline(always)]
unsafe fn b1_r0r1sg_p(l: &Launch, lid0: u32, k: R<8>, tape_: *const u8, view: *const u32, x2: *const u8) -> R<16> {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x4: u32 = 0;
	let [mut x6, mut x7] = [Z8; 2];
	let mut x5 = Z16;
	let mut live = k;
	let mut res = Z16;
	let t0 = iota(gid0);
	let t1 = Z8;
	let t2 = ceq_r(t0, t1);
	let t3 = live & t2;
	{
		let t4 = splat64(4294967295u64);
		res = bsl_w(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		x4 = gid0.wrapping_sub(1u32);
		x5 = if (x4 & 1023u32) <= 992u32 { b4_r0r1si_p(l, lid0, live, tape_, view, x2, x4) } else { b4_r0r1si_p(l, lid0, live, tape_, view, x2, x4) };
		let t5 = splat(1u32);
		let t6 = lo(x5) & t5;
		let t7 = eq64(cat_w(t6, Z8), splat64(0u64));
		let t8 = live & t7;
		{
			let t9 = iota(x4);
			let t10 = cat_w(lo(t9), Z8);
			res = bsl_w(t8, t10, res);
			live = live & !t8;
		}
		if any(&live) {
			let t11 = shr64(x5, 2u64 as u32);
			x6 = lo(t11);
			let t12 = x6 - t5;
			let t13 = cge_r(t12, t0);
			let t14 = live & t13;
			{
				let t15 = splat64(4294967295u64);
				res = bsl_w(t14, t15, res);
				live = live & !t14;
			}
			if any(&live) {
				x7 = t0 - x6;
				let t16 = splat(2u32);
				let t17 = lo(x5) & t16;
				let t18 = ne64(cat_w(t17, Z8), splat64(0u64));
				let t19 = live & t18;
				{
					let t20 = cat_w(lo(x7), Z8);
					res = bsl_w(t19, t20, res);
					live = live & !t19;
				}
				if any(&live) {
					let t21 = ceq_r(x7, t1);
					let t22 = live & t21;
					{
						let t23 = splat64(4294967295u64);
						res = bsl_w(t22, t23, res);
						live = live & !t22;
					}
					if any(&live) {
						let t24: u64 = 1u64.wrapping_shl(32u64 as u32);
						let t25 = splat(t24 as u32);
						let t26 = splat((t24 >> 32) as u32);
						let t27 = t25 | x7;
						let t28 = cat_w(t27, lo(t26));
						res = bsl_w(live, t28, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `clif_f16_parent_step`.
#[inline(always)]
unsafe fn b1_r0r1sg_f(l: &Launch, lid0: u32, tape_: *const u8, view: *const u32, x2: *const u8) -> R<16> {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x4: u32 = 0;
	let [mut x6, mut x7] = [Z8; 2];
	let mut x5 = Z16;
	let mut live = splat(u32::MAX);
	let mut res = Z16;
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		x4 = gid0.wrapping_sub(1u32);
		x5 = if (x4 & 1023u32) <= 992u32 { b4_r0r1si_f(l, lid0, tape_, view, x2, x4) } else { b4_r0r1si_f(l, lid0, tape_, view, x2, x4) };
		let t0 = splat(1u32);
		let t1 = lo(x5) & t0;
		let t2 = eq64(cat_w(t1, Z8), splat64(0u64));
		{
			let t3 = iota(x4);
			let t4 = cat_w(lo(t3), Z8);
			res = bsl_w(t2, t4, res);
			live = live & !t2;
		}
		if any(&live) {
			let t5 = shr64(x5, 2u64 as u32);
			x6 = lo(t5);
			let t6 = x6 - t0;
			let t7 = iota(gid0);
			let t8 = cge_r(t6, t7);
			let t9 = live & t8;
			{
				let t10 = splat64(4294967295u64);
				res = bsl_w(t9, t10, res);
				live = live & !t9;
			}
			if any(&live) {
				x7 = t7 - x6;
				let t11 = splat(2u32);
				let t12 = lo(x5) & t11;
				let t13 = ne64(cat_w(t12, Z8), splat64(0u64));
				let t14 = live & t13;
				{
					let t15 = cat_w(lo(x7), Z8);
					res = bsl_w(t14, t15, res);
					live = live & !t14;
				}
				if any(&live) {
					let t16 = Z8;
					let t17 = ceq_r(x7, t16);
					let t18 = live & t17;
					{
						let t19 = splat64(4294967295u64);
						res = bsl_w(t18, t19, res);
						live = live & !t18;
					}
					if any(&live) {
						let t20: u64 = 1u64.wrapping_shl(32u64 as u32);
						let t21 = splat(t20 as u32);
						let t22 = splat((t20 >> 32) as u32);
						let t23 = t21 | x7;
						let t24 = cat_w(t23, lo(t22));
						res = bsl_w(live, t24, res);
						live = live & !live;
					}
				}
			}
		}
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t25 = iota(gid0);
		let t26 = Z8;
		let t27 = ceq_r(t25, t26);
		let t28 = live & t27;
		{
			let t29 = splat64(4294967295u64);
			res = bsl_w(t28, t29, res);
			live = live & !t28;
		}
		if any(&live) {
			x4 = gid0.wrapping_sub(1u32);
			x5 = if (x4 & 1023u32) <= 992u32 { b4_r0r1si_p(l, lid0, live, tape_, view, x2, x4) } else { b4_r0r1si_p(l, lid0, live, tape_, view, x2, x4) };
			let t30 = splat(1u32);
			let t31 = lo(x5) & t30;
			let t32 = eq64(cat_w(t31, Z8), splat64(0u64));
			let t33 = live & t32;
			{
				let t34 = iota(x4);
				let t35 = cat_w(lo(t34), Z8);
				res = bsl_w(t33, t35, res);
				live = live & !t33;
			}
			if any(&live) {
				let t36 = shr64(x5, 2u64 as u32);
				x6 = lo(t36);
				let t37 = x6 - t30;
				let t38 = cge_r(t37, t25);
				let t39 = live & t38;
				{
					let t40 = splat64(4294967295u64);
					res = bsl_w(t39, t40, res);
					live = live & !t39;
				}
				if any(&live) {
					x7 = t25 - x6;
					let t41 = splat(2u32);
					let t42 = lo(x5) & t41;
					let t43 = ne64(cat_w(t42, Z8), splat64(0u64));
					let t44 = live & t43;
					{
						let t45 = cat_w(lo(x7), Z8);
						res = bsl_w(t44, t45, res);
						live = live & !t44;
					}
					if any(&live) {
						let t46 = ceq_r(x7, t26);
						let t47 = live & t46;
						{
							let t48 = splat64(4294967295u64);
							res = bsl_w(t47, t48, res);
							live = live & !t47;
						}
						if any(&live) {
							let t49: u64 = 1u64.wrapping_shl(32u64 as u32);
							let t50 = splat(t49 as u32);
							let t51 = splat((t49 >> 32) as u32);
							let t52 = t50 | x7;
							let t53 = cat_w(t52, lo(t51));
							res = bsl_w(live, t53, res);
							live = live & !live;
						}
					}
				}
			}
		}
	}
	res
}

/// `clif_f16_parent_step`.
#[inline(always)]
unsafe fn b1_r0r1sl_p(l: &Launch, lid0: u32, k: R<8>, tape_: *const u8, view: *const u32, x2: *const u8, x3: R<8>) -> R<16> {
	let [mut x4, mut x6, mut x7] = [Z8; 3];
	let mut x5 = Z16;
	let mut live = k;
	let mut res = Z16;
	let t0 = Z8;
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat64(4294967295u64);
		res = bsl_w(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = splat(1u32);
		x4 = x3 - t4;
		x5 = b4_r0r1sl_p(l, lid0, live, tape_, view, x2, x4);
		let t5 = lo(x5) & t4;
		let t6 = eq64(cat_w(t5, Z8), splat64(0u64));
		let t7 = live & t6;
		{
			let t8 = cat_w(lo(x4), Z8);
			res = bsl_w(t7, t8, res);
			live = live & !t7;
		}
		if any(&live) {
			let t9 = shr64(x5, 2u64 as u32);
			x6 = lo(t9);
			let t10 = x6 - t4;
			let t11 = cge_r(t10, x3);
			let t12 = live & t11;
			{
				let t13 = splat64(4294967295u64);
				res = bsl_w(t12, t13, res);
				live = live & !t12;
			}
			if any(&live) {
				x7 = x3 - x6;
				let t14 = splat(2u32);
				let t15 = lo(x5) & t14;
				let t16 = ne64(cat_w(t15, Z8), splat64(0u64));
				let t17 = live & t16;
				{
					let t18 = cat_w(lo(x7), Z8);
					res = bsl_w(t17, t18, res);
					live = live & !t17;
				}
				if any(&live) {
					let t19 = ceq_r(x7, t0);
					let t20 = live & t19;
					{
						let t21 = splat64(4294967295u64);
						res = bsl_w(t20, t21, res);
						live = live & !t20;
					}
					if any(&live) {
						let t22: u64 = 1u64.wrapping_shl(32u64 as u32);
						let t23 = splat(t22 as u32);
						let t24 = splat((t22 >> 32) as u32);
						let t25 = t23 | x7;
						let t26 = cat_w(t25, lo(t24));
						res = bsl_w(live, t26, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `clif_f16_parent`.
#[inline(always)]
unsafe fn b3_r0r1sl_p(l: &Launch, lid0: u32, k: R<8>, tape_: *const u8, view: *const u32, x2: *const u8, x3: R<8>) -> R<8> {
	let mut x4 = Z16;
	let mut live = k;
	let mut res = Z8;
	x4 = b1_r0r1sl_p(l, lid0, live, tape_, view, x2, x3);
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = x4 & splat64(1u64.wrapping_shl(32u64 as u32));
		let t2 = ne64(t1, splat64(0u64));
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<8> = lo(x4);
		let t4 = b1_r0r1sl_p(l, lid0, t0, tape_, view, x2, t3);
		x4 = bsl_w(t0, t4, x4);
	}
	res = lo(x4);
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b4_r0r1si_p(l: &Launch, lid0: u32, k: R<8>, tape_: *const u8, view: *const u32, x2: *const u8, x3: u32) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	let t0 = iota(x3);
	res = b5_r0r1ssl_p(l, lid0, live, tape_, view, x2, 0u32, t0);
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b4_r0r1si_f(l: &Launch, lid0: u32, tape_: *const u8, view: *const u32, x2: *const u8, x3: u32) -> R<16> {
	let mut live = splat(u32::MAX);
	let mut res = Z16;
	let t0 = iota(x3);
	res = b5_r0r1ssl_p(l, lid0, splat(u32::MAX), tape_, view, x2, 0u32, t0);
	return res;
}



/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b4_r0r1sl_p(l: &Launch, lid0: u32, k: R<8>, tape_: *const u8, view: *const u32, x2: *const u8, x3: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	res = b5_r0r1ssl_p(l, lid0, live, tape_, view, x2, 0u32, x3);
	return res;
}

/// `clif_f16_get`.
#[inline(always)]
unsafe fn b5_r0r1ssl_p(l: &Launch, lid0: u32, k: R<8>, tape_: *const u8, view: *const u32, x2: *const u8, x3: u32, x4: R<8>) -> R<16> {
	let mut x5: u32 = 0;
	let mut x7: u64 = 0;
	let mut x6 = Z8;
	let mut x8 = Z16;
	let mut live = k;
	let mut res = Z16;
	x5 = b6_r0r1ss_p(l, lid0, live, tape_, view, x2, x3);
	let t0: R<8> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	x6 = b7_r0r1ssl_p(l, lid0, live, tape_, view, x2, 1u32.wrapping_add(x3), t0);
	x7 = ::rerail_reads::lanes::clif_t_mask(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5)).0;
	let t1 = splat(1023u32);
	let t2 = x4 & t1;
	let t3 = splat(x5);
	let t4 = t2 * t3;
	let t5 = core::mem::transmute::<[[u32; 32]; 2], R<16>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(tape_ as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(view as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::of32::<u32, 32>(words8(x6)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t4)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(8u32))));
	x8 = t5 & splat64(x7);
	let t6 = eq64(x8, splat64(x7));
	let mut t7 = Z16;
	let t8 = live & t6;
	let t9 = live & !t6;
	if any(&t8) {
		let t10: R<16>;
		let t11 = bits(&t8);
		if t11.count_ones() <= 2 {
			let t12 = words8(x4);
			let mut t13 = [0u32; 64];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = b10_r0r1sss_p(l, lid0, splat(u32::MAX), tape_, view, x2, x3.wrapping_add(1u32), t12[j]);
				let t16: u64 = t15;
				t13[j] = t16 as u32;
				t13[32 + j] = (t16 >> 32) as u32;
			}
			t10 = regs16(t13);
		} else {
			t10 = b10_r0r1ssl_p(l, lid0, t8, tape_, view, x2, x3.wrapping_add(1u32), x4);
		}
		t7 = bsl_w(t8, t10, t7);
	}
	{
		t7 = bsl_w(t9, x8, t7);
	}
	res = t7;
	return res;
}

/// `clif_f16_width`.
#[inline(always)]
unsafe fn b6_r0r1ss_p(l: &Launch, lid0: u32, k: R<8>, tape_: *const u8, view: *const u32, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = b11_r0r1ss_p(l, lid0, live, tape_, view, x2, 16u32);
	res = t0.wrapping_shr(4u32.wrapping_mul(x3) as u32) & 15u32;
	return res;
}

/// `clif_f16_column`.
#[inline(always)]
unsafe fn b7_r0r1ssl_p(l: &Launch, lid0: u32, k: R<8>, tape_: *const u8, view: *const u32, x2: *const u8, x3: u32, x4: R<8>) -> R<8> {
	let [mut x5, mut x6] = [Z8; 2];
	let mut live = k;
	let mut res = Z8;
	let t0 = b11_r0r1ss_p(l, lid0, live, tape_, view, x2, 40u32);
	let t1 = splat(t0);
	let t2 = x4 * t1;
	let t3 = b12_r0r1ss_p(l, lid0, live, tape_, view, x2, 0u32);
	let t4 = splat(t3);
	x5 = t2 + t4;
	if ((x3) == (0u32)) {
		res = x5;
		return res;
	}
	let t5 = b11_r0r1ss_p(l, lid0, live, tape_, view, x2, 4u32);
	let t6: R<8> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vdupq_n_s32((10u32 & 31) as i32))));
	let t7 = splat(t5);
	let t8 = t7 - t6;
	x6 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t8)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(1024u32))));
	let t9 = b12_r0r1ss_p(l, lid0, live, tape_, view, x2, x3);
	let t10 = splat(t9);
	let t11 = x6 * t10;
	res = x5 + t11;
	return res;
}

/// `clif_f16_side`.
#[inline(always)]
unsafe fn b10_r0r1sss_p(l: &Launch, lid0: u32, k: R<8>, tape_: *const u8, view: *const u32, x2: *const u8, x3: u32, x4: u32) -> u64 {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u64 = 0;
	let mut x18: u64 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u64 = 0;
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x5 = b11_r0r1ss_p(l, lid0, live, tape_, view, x2, 44u32.wrapping_add(4u32.wrapping_mul(x3)));
	x6 = b11_r0r1ss_p(l, lid0, live, tape_, view, x2, 60u32.wrapping_add(4u32.wrapping_mul(x3)));
	x7 = x4.wrapping_shr(10u32 as u32);
	let t0 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(tape_ as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(view as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x6), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x7.wrapping_mul(4u32)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(4u32)).0;
	x8 = t0 as u32;
	let t1 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(tape_ as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(view as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x6), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x7.wrapping_mul(4u32).wrapping_add(4u32)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(4u32)).0;
	x9 = t1 as u32;
	let t2 = b11_r0r1ss_p(l, lid0, live, tape_, view, x2, 4u32);
	x10 = t2.wrapping_add(255u32).wrapping_shr(8u32 as u32);
	x11 = ::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(4u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x10.wrapping_sub(x7.wrapping_mul(4u32)))).0;
	x12 = x4.wrapping_shr(8u32 as u32) & 3u32;
	let t3: u32;
	if ((x12) == (0u32)) {
		t3 = 0u32;
	} else {
		let t4 = ::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x8.wrapping_add(2u32.wrapping_mul(x12.wrapping_sub(1u32)))), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x9)).0;
		let t5 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(tape_ as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(view as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(t4), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(2u32)).0;
		t3 = t5 as u32;
	}
	x13 = t3;
	let t6 = ::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x8.wrapping_add(2u32.wrapping_mul(x12))), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x9)).0;
	let t7 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(tape_ as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(view as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(t6), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(2u32)).0;
	x14 = t7 as u32;
	x15 = x8.wrapping_add(2u32.wrapping_mul(x11));
	x16 = x4 & 255u32;
	x17 = 9259542123273814144u64;
	x18 = (x16 as u64).wrapping_mul(72340172838076673u64);
	x19 = x13;
	x20 = x13;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(x20 < x14) { break; }
		let t8 = ::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x15.wrapping_add(x20)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x9)).0;
		x21 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(tape_ as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(view as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(t8), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(8u32)).0;
		x22 = (x21 | x17).wrapping_sub(x18 & (!x17));
		x23 = x17 & (((!x21) & x18) | ((!(x21 ^ x18)) & (!x22)));
		x24 = x14.wrapping_sub(x20);
		let t9: u64;
		if ((x24) >= (8u32)) {
			t9 = x23;
		} else {
			t9 = x23 & 1u64.wrapping_shl((8u32.wrapping_mul(x24) as u64) as u32).wrapping_sub(1u64);
		}
		let t10 = ::rerail_ukl_lanes::lib_ukl::ukl_popcount64(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u64, ::rerail_ukl_lanes::U, 32>(t9)).0;
		x19 = x19.wrapping_add(t10);
		x20 = x20.wrapping_add(8u32);
	}
	x13 = x19;
	let t11 = b11_r0r1ss_p(l, lid0, live, tape_, view, x2, 16u32);
	x25 = t11.wrapping_shr((4u32.wrapping_mul(x3).wrapping_add(16u32) & 31u32) as u32) & 15u32;
	let t12 = ::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x8.wrapping_add(2u32.wrapping_mul(x11.wrapping_sub(1u32)))), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x9)).0;
	let t13 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(tape_ as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(view as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(t12), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(2u32)).0;
	x26 = t13 as u32;
	x27 = ::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x15.wrapping_add(x26).wrapping_add(x13.wrapping_mul(x25))), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x9)).0;
	let t14 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(tape_ as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(view as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x27), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(8u32)).0;
	let t15 = ::rerail_reads::lanes::clif_t_mask(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x25)).0;
	res = t14 & t15;
	return res;
}

/// `clif_f16_side`.
#[inline(always)]
unsafe fn b10_r0r1ssl_p(l: &Launch, lid0: u32, k: R<8>, tape_: *const u8, view: *const u32, x2: *const u8, x3: u32, x4: R<8>) -> R<16> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x10: u32 = 0;
	let mut x17: u64 = 0;
	let mut x25: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x19, mut x20, mut x24, mut x26, mut x27] = [Z8; 14];
	let [mut x18, mut x21, mut x22, mut x23] = [Z16; 4];
	let mut live = k;
	let mut res = Z16;
	x5 = b11_r0r1ss_p(l, lid0, live, tape_, view, x2, 44u32.wrapping_add(4u32.wrapping_mul(x3)));
	x6 = b11_r0r1ss_p(l, lid0, live, tape_, view, x2, 60u32.wrapping_add(4u32.wrapping_mul(x3)));
	x7 = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t0 = splat(4u32);
	let t1 = x7 * t0;
	let t2 = core::mem::transmute::<[[u32; 32]; 2], R<16>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(tape_ as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(view as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x6), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t1)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(4u32))));
	x8 = lo(t2);
	let t3 = x7 * t0;
	let t4 = t3 + t0;
	let t5 = core::mem::transmute::<[[u32; 32]; 2], R<16>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(tape_ as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(view as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x6), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t4)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(4u32))));
	x9 = lo(t5);
	let t6 = b11_r0r1ss_p(l, lid0, live, tape_, view, x2, 4u32);
	x10 = t6.wrapping_add(255u32).wrapping_shr(8u32 as u32);
	let t7 = x7 * t0;
	let t8 = splat(x10);
	let t9 = t8 - t7;
	x11 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(4u32), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t9)))));
	let t10: R<8> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t11 = splat(3u32);
	x12 = t10 & t11;
	let t12 = Z8;
	let t13 = ceq_r(x12, t12);
	let mut t14 = Z8;
	let t15 = live & t13;
	let t16 = live & !t13;
	{
		t14 = bsl_r(t15, t12, t14);
	}
	if any(&t16) {
		let t17 = splat(1u32);
		let t18 = x12 - t17;
		let t19 = splat(2u32);
		let t20 = t19 * t18;
		let t21 = x8 + t20;
		let t22 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(t16)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t21)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(x9)))));
		let t23 = core::mem::transmute::<[[u32; 32]; 2], R<16>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(t16)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(tape_ as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(view as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t22)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(2u32))));
		let t24: R<8> = lo(t23);
		t14 = bsl_r(t16, t24, t14);
	}
	x13 = t14;
	let t25 = splat(2u32);
	let t26 = t25 * x12;
	let t27 = x8 + t26;
	let t28 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t27)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(x9)))));
	let t29 = core::mem::transmute::<[[u32; 32]; 2], R<16>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(tape_ as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(view as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t28)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(2u32))));
	x14 = lo(t29);
	let t30 = t25 * x11;
	x15 = x8 + t30;
	let t31 = splat(255u32);
	x16 = x4 & t31;
	x17 = 9259542123273814144u64;
	let t32: R<8> = lo(x16);
	x18 = cat_w(t32, Z8) * splat64(72340172838076673u64);
	x19 = x13;
	x20 = x13;
	let mut t33 = live;
	loop {
		// Lanes part: each its own rounds.
		let t34 = clt_r(x20, x14);
		t33 = t33 & t34;
		if !any(&t33) { break; }
		let t35 = x15 + x20;
		let t36 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(t33)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t35)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(x9)))));
		x21 = core::mem::transmute::<[[u32; 32]; 2], R<16>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(t33)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(tape_ as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(view as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t36)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(8u32))));
		let t37 = x21 | splat64(x17);
		let t38 = x18 & splat64(!x17);
		x22 = t37 - t38;
		let t39: R<16> = R(core::array::from_fn(|r| vmvnq_u32(x21[r])));
		let t40 = t39 & x18;
		let t41 = x21 ^ x18;
		let t42 = !t41;
		let t43 = !x22;
		let t44 = t42 & t43;
		let t45 = t40 | t44;
		x23 = splat64(x17) & t45;
		x24 = x14 - x20;
		let t46 = splat(8u32);
		let t47 = cge_r(x24, t46);
		let mut t48 = Z16;
		let t49 = t33 & t47;
		let t50 = t33 & !t47;
		{
			t48 = bsl_w(t49, x23, t48);
		}
		{
			let t51 = t46 * x24;
			let t52: R<8> = lo(t51);
			let t53 = shlv64(splat64(1u64), t52);
			let t54 = t53 - splat64(1u64);
			let t55 = x23 & t54;
			t48 = bsl_w(t50, t55, t48);
		}
		let t56 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_popcount64(::rerail_ukl_lanes::of_mask::<32>(words8(t33)), ::rerail_ukl_lanes::of64::<u64, 32>(core::mem::transmute::<R<16>, [[u32; 32]; 2]>(t48)))));
		let t57 = x19 + t56;
		x19 = bsl_r(t33, t57, x19);
		let t58 = t33 & live;
		x20 = x20 + t46;
	}
	x13 = x19;
	let t59 = b11_r0r1ss_p(l, lid0, live, tape_, view, x2, 16u32);
	x25 = t59.wrapping_shr((4u32.wrapping_mul(x3).wrapping_add(16u32) & 31u32) as u32) & 15u32;
	let t60 = splat(1u32);
	let t61 = x11 - t60;
	let t62 = t25 * t61;
	let t63 = x8 + t62;
	let t64 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t63)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(x9)))));
	let t65 = core::mem::transmute::<[[u32; 32]; 2], R<16>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(tape_ as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(view as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t64)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(2u32))));
	x26 = lo(t65);
	let t66 = x15 + x26;
	let t67 = splat(x25);
	let t68 = x13 * t67;
	let t69 = t66 + t68;
	x27 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t69)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(x9)))));
	let t70 = core::mem::transmute::<[[u32; 32]; 2], R<16>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(tape_ as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(view as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5), ::rerail_ukl_lanes::of32::<u32, 32>(words8(x27)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(8u32))));
	let t71 = ::rerail_reads::lanes::clif_t_mask(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x25)).0;
	res = t70 & splat64(t71);
	return res;
}

/// `clif_f16_view`.
#[inline(always)]
unsafe fn b11_r0r1ss_p(l: &Launch, lid0: u32, k: R<8>, tape_: *const u8, view: *const u32, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((view as *const u8).wrapping_add((x3.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `clif_f16_columns`.
#[inline(always)]
unsafe fn b12_r0r1ss_p(l: &Launch, lid0: u32, k: R<8>, tape_: *const u8, view: *const u32, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = b11_r0r1ss_p(l, lid0, live, tape_, view, x2, 20u32.wrapping_add(4u32.wrapping_mul(x3)));
	return res;
}

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn parent_group_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	let tape_: *const u8 = (*argv.add(0) as *const *const u8).read_unaligned();
	let view: *const u32 = (*argv.add(1) as *const *const u32).read_unaligned();
	let out: *mut u32 = (*argv.add(2) as *const *mut u32).read_unaligned();
	let args: &ParentArgs = &(*argv.add(3) as *const ParentArgs).read_unaligned();
	let __ukl_groups: *const u32 = (*argv.add(4) as *const *const u32).read_unaligned();
	let __ukl_groups_at: u32 = (*argv.add(5) as *const u32).read_unaligned();
	let mut tg = [0u64; 128];
	let shared: *const u8 = tg.as_mut_ptr() as *const u8;
	let mut t467: bool = !__ukl_groups.is_null();
	if t467 {
		let mut t468: bool = l.group[0] >= ((__ukl_groups as *const u8).wrapping_add((__ukl_groups_at as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		if !t468 {
			t468 = l.group[1] >= ((__ukl_groups as *const u8).wrapping_add((__ukl_groups_at.wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		let mut t469: bool = t468;
		if !t469 {
			t469 = l.group[2] >= ((__ukl_groups as *const u8).wrapping_add((__ukl_groups_at.wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		t467 = t469;
	}
	if t467 {
		return;
	}
	// Phases: each chunk's, then the next phase's (its barriers).
	let mut state: Vec<u8> = Vec::with_capacity(n.div_ceil(32) as usize * 1280);
	let st: *mut u8 = state.as_mut_ptr();
	{
		let phase = 0u32;
		let mut lid0 = 0u32;
		while lid0 + 32 <= n {
			let mut live = splat(u32::MAX);
			let gid0 = l.group[0] * l.block[0] + lid0;
			'chunk: {
				b0_r0r1r2r3r6gi_f_ph0(l, lid0, tape_, view, out, args, shared, lid0, phase, st.add((lid0 / 32) as usize * 1280));
			}
			lid0 += 32;
		}
		if lid0 < n {
			// Lanes part: the group's last threads, those under `n`.
			let t470: R<8> = R(core::array::from_fn(|r| vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[r].as_ptr())), vdupq_n_u32(n))));
			let mut live = t470;
			let gid0 = l.group[0] * l.block[0] + lid0;
			'chunk: {
				b0_r0r1r2r3r6gi_p_ph0(l, lid0, live, tape_, view, out, args, shared, lid0, phase, st.add((lid0 / 32) as usize * 1280));
			}
		}
	}
	{
		let phase = 1u32;
		let mut lid0 = 0u32;
		while lid0 + 32 <= n {
			let mut live = splat(u32::MAX);
			let gid0 = l.group[0] * l.block[0] + lid0;
			'chunk: {
				b0_r0r1r2r3r6gi_f_ph1(l, lid0, tape_, view, out, args, shared, lid0, phase, st.add((lid0 / 32) as usize * 1280));
			}
			lid0 += 32;
		}
		if lid0 < n {
			// Lanes part: the group's last threads, those under `n`.
			let t471: R<8> = R(core::array::from_fn(|r| vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[r].as_ptr())), vdupq_n_u32(n))));
			let mut live = t471;
			let gid0 = l.group[0] * l.block[0] + lid0;
			'chunk: {
				b0_r0r1r2r3r6gi_p_ph1(l, lid0, live, tape_, view, out, args, shared, lid0, phase, st.add((lid0 / 32) as usize * 1280));
			}
		}
	}
}

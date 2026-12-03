//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `consolidate_passes_again_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0622a0f8db64161(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			x29 = 0u32;
			't5: loop {
				if !(x29 < ph.w) { break; }
				't6: {
					x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if !((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
						let t8: R<1>;
						let t9 = bits(&live);
						let mut t10 = [0u32; 16];
						let mut t11 = t9;
						while t11 != 0 {
							let j = t11.trailing_zeros() as usize;
							t11 &= t11 - 1;
							let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
							t10[j] = if t12 { u32::MAX } else { 0 };
						}
						t8 = core::mem::transmute::<[u32; 16], R<1>>(t10);
						t7 = t8;
					}
					let t13: R<1> = R([vandq_u32(t7[0], live[0])]);
					if any(&t13) {
						let t14 = bits(&live);
						let mut t15 = t14;
						while t15 != 0 {
							let j = t15.trailing_zeros() as usize;
							t15 &= t15 - 1;
							idc2664276807d1d5(l, lid0, x30, ph, 0u32);
						}
						break 't6;
					}
					let t16: R<1>;
					let t17 = bits(&live);
					let mut t18 = [0u32; 16];
					let mut t19 = t17;
					while t19 != 0 {
						let j = t19.trailing_zeros() as usize;
						t19 &= t19 - 1;
						let t20: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t21: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t22: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t24 = i123c849db9f4af71(l, lid0, t0.as_ptr(), t20, t21, ph, t22, t23);
						t18[j] = if t24 { u32::MAX } else { 0 };
					}
					t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					x32 = t16;
					let mut t25 = Z1;
					let t26: R<1> = R([vandq_u32(live[0], x32[0])]);
					let t27: R<1> = R([vbicq_u32(live[0], x32[0])]);
					{
						let t28 = splat(1u32);
						t25 = R([vbslq_u32(t26[0], t28[0], t25[0])]);
					}
					{
						t25 = R([vbslq_u32(t27[0], t2[0], t25[0])]);
					}
					let t29 = bits(&live);
					if t29 != 0 {
					    let j = 31 - t29.leading_zeros() as usize;
					    (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t25)[j]);
					}
					let t30: R<1> = R([vandq_u32(x32[0], live[0])]);
					if any(&t30) {
						(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t31 = Z1;
					let t32: R<1> = R([vandq_u32(live[0], x32[0])]);
					let t33: R<1> = R([vbicq_u32(live[0], x32[0])]);
					if any(&t32) {
						let t34: R<1>;
						let t35 = bits(&t32);
						if t35.count_ones() <= 2 {
							let mut t36 = [0u32; 16];
							let mut t37 = t35;
							while t37 != 0 {
								let j = t37.trailing_zeros() as usize;
								t37 &= t37 - 1;
								let t38: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
								let t39: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
								let t40: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t42 = ic97ed698ed669903(l, lid0, splat(u32::MAX), t0.as_ptr(), t38, t39, ph, t40, t41);
								t36[j] = t42;
							}
							t34 = core::mem::transmute::<[u32; 16], R<1>>(t36);
						} else {
							let t43: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t44: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t45: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t47 = ic97ed698ed669903(l, lid0, t32, t0.as_ptr(), t43, t44, ph, t45, t46);
							t34 = splat(t47);
						}
						t31 = R([vbslq_u32(t32[0], t34[0], t31[0])]);
					}
					{
						t31 = R([vbslq_u32(t33[0], t2[0], t31[0])]);
					}
					let t48 = bits(&live);
					let t49 = core::mem::transmute::<R<1>, [u32; 16]>(t31);
					let mut t50 = t48;
					while t50 != 0 {
						let j = t50.trailing_zeros() as usize;
						t50 &= t50 - 1;
						idc2664276807d1d5(l, lid0, x30, ph, t49[j]);
					}
				}
				let t51 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t52 = bits(&live);
			let mut t53 = t52;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `phase_ranges`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if06b8ef10f4b7d90(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: i64 = 0;
	let mut x8: i64 = 0;
	let mut x9: u32 = 0;
	let mut x10: i64 = 0;
	let mut x11: i64 = 0;
	let mut x12: u32 = 0;
	let mut live = splat(u32::MAX);
	x4 = 0u32;
	x5 = x3;
	x6 = 0u32;
	loop {
		if !(x5 >= (x2.wrapping_add(12usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) { break; }
		x6 = x6.wrapping_add((x2.wrapping_add(12usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_mul((x2.wrapping_add(24usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		x5 = x5.wrapping_sub((x2.wrapping_add(12usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	x6 = x6.wrapping_add(x5.wrapping_mul((x2.wrapping_add(24usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
	x7 = 9223372036854775807i64;
	x8 = (-9223372036854775807i64).wrapping_sub(1i64);
	x9 = 0u32;
	loop {
		if !(x9 < (x2.wrapping_add(24usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) { break; }
		x10 = (a0.wrapping_add((a1.wrapping_add(16u32.wrapping_mul(x6.wrapping_add(x9))) as u64) as usize) as *const i64).read_unaligned();
		x11 = (a0.wrapping_add((a1.wrapping_add(16u32.wrapping_mul(x6.wrapping_add(x9))).wrapping_add(8u32) as u64) as usize) as *const i64).read_unaligned();
		let t1: i64;
		if ((x10) < (x7)) {
			t1 = x10;
		} else {
			t1 = x7;
		}
		x7 = t1;
		let t2: i64;
		if ((x11) > (x8)) {
			t2 = x11;
		} else {
			t2 = x8;
		}
		x8 = t2;
		let t3 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t4: u32 = (x2.wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(120u32);
	x12 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, t4, 8u32);
	(x0.wrapping_add((x12.wrapping_add(16u32.wrapping_mul(x5)) as u64) as usize) as *mut i64).write_unaligned(x7);
	(x0.wrapping_add((x12.wrapping_add(16u32.wrapping_mul(x5)).wrapping_add(8u32) as u64) as usize) as *mut i64).write_unaligned(x8);
}

/// `refs_header_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if07981240d3fd78c(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<1>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 16];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 16], R<1>>(t10);
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 16];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = i68b20ff2edf0268e(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 16], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i68b20ff2edf0268e(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					idc2664276807d1d5(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `clif_f16_parent`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0a36856a99ece9a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x4 = ic7956eb5b967544b(l, lid0, live, x0, x1, x2, x3);
	loop {
		if !((x4 & 1u64.wrapping_shl(32u64 as u32)) != 0u64) { break; }
		x4 = ic7956eb5b967544b(l, lid0, live, x0, x1, x2, x4 as u32);
	}
	res = x4 as u32;
	return res;
}

/// `text_len`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0cad793ce9031bb(l: &Launch, lid0: u32, x0: *const u8) -> R<1> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let [mut x1, mut x2, mut x3, mut x4] = [Z1; 4];
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	x1 = splat(a0);
	let t0 = Z1;
	x4 = t0;
	let mut t1 = live;
	loop {
		let t2 = i6d70ed077075e1f2(l, lid0, t1, x0, &mut x1, &mut x2);
		x3 = t2;
		let t3: R<1> = R([vcneq_u32(t2[0], t0[0])]);
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vcneq_u32(x3[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(t3[0], t5[0])]);
		t1 = R([vandq_u32(t1[0], t6[0])]);
		if !any(&t1) { break; }
		let t7: R<1> = R([vaddq_u32(x4[0], x3[0])]);
		x4 = R([vbslq_u32(t1[0], t7[0], x4[0])]);
	}
	res = x4;
	return res;
}

/// `st_counted`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0ed75b927b07bcc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() & 16777216u32) != 0u32;
	return res;
}

/// `wv_list`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0fc942ef121545b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(((x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `probe_open`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if15800d1ee332c39(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) {
	let mut x2: u32 = 0;
	let mut x6: u32 = 0;
	let mut x9: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x4, mut x5, mut x10, mut x12, mut x13, mut x14, mut x19, mut x20, mut x21, mut x8_0, mut x8_4] = [Z1; 11];
	let [mut x3, mut x7, mut x11, mut x16, mut x18] = [Z2; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i606275970e6b92e0(l, lid0, live, x0b, x0i, x1);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), (x0b.wrapping_add(184u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352)) as *mut u8, 80); } }
	let t2 = iota(x0i);
	let t3 = words1(t2);
	stj_u32(live, x1, |j| (x0b.wrapping_add(308u64 as usize) as *mut u8).add(t3[j] as usize * 352));
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t5, 80);
	let t7 = words1(t2);
	stj_u32(live, t6, |j| (x0b.wrapping_add(312u64 as usize) as *mut u8).add(t7[j] as usize * 352));
	let t8 = ix_on(live, t4);
	let t9 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t8, 80);
	let t10 = words1(t2);
	stj_u32(live, t9, |j| (x0b.wrapping_add(324u64 as usize) as *mut u8).add(t10[j] as usize * 352));
	let t11 = ix_on(live, t4);
	let t12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t11, 80);
	let t13 = words1(t2);
	stj_u32(live, t12, |j| (x0b.wrapping_add(328u64 as usize) as *mut u8).add(t13[j] as usize * 352));
	let t14 = splat(2u32);
	let t15 = words1(t2);
	stj_u32(live, t14, |j| (x0b.wrapping_add(316u64 as usize) as *mut u8).add(t15[j] as usize * 352));
	let t16 = ix_on(live, t4);
	let t17 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t16, 80);
	let t18 = ix_on(live, t4);
	let t19 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t18, 80);
	let t20: R<1> = R([vceqq_u32(t17[0], t19[0])]);
	let t21 = ix_on(live, t2);
	let t22 = ld_u32(x0b.wrapping_add(300u64 as usize) as *const u8, t21, 352);
	let t23 = Z1;
	let t24: R<1> = R([vceqq_u32(t22[0], t23[0])]);
	let t25: R<1> = R([vorrq_u32(t20[0], t24[0])]);
	let t26: R<1> = R([vandq_u32(live[0], t25[0])]);
	{
		live = R([vbicq_u32(live[0], t26[0])]);
	}
	if any(&live) {
		let t27 = ix_on(live, t4);
		let t28 = ld_u8((t0.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t27, 80);
		let t29: R<1> = R([vtstq_u32(t28[0], t28[0])]);
		let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
		if any(&t30) {
			let t31: R<1>;
			let t32 = bits(&t30);
			if t32.count_ones() <= 2 {
				let mut t33 = [0u32; 16];
				let mut t34 = t32;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = i6cf357adfb835b57(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352)), 0u32);
					t33[j] = t35;
				}
				t31 = core::mem::transmute::<[u32; 16], R<1>>(t33);
			} else {
				let t36: R<1> = R([vmulq_u32(t2[0], vdupq_n_u32(352))]);
				let t37: R<1> = R([vmulhiq_u32(t2[0], vdupq_n_u32(352))]);
				let t38 = cat_w(lo(t36), lo(t37));
				let t39 = splat64(x0b as usize as u64) + t38;
				let t40 = cat_w(lo(t39), hi(t39));
				t31 = i365feb83d7ee1fe2(l, lid0, t30, t40, t23);
			}
			let t41 = splat(16u32);
			let t42: R<1> = R([vcltq_u32(t31[0], t41[0])]);
			let mut t43 = Z2;
			let t44: R<1> = R([vandq_u32(t30[0], t42[0])]);
			let t45: R<1> = R([vbicq_u32(t30[0], t42[0])]);
			if any(&t44) {
				let t46 = ix_on(t44, t4);
				let t47 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t46, 80);
				let t48: R<1>;
				let t49 = bits(&t44);
				if t49.count_ones() <= 2 {
					let mut t50 = [0u32; 16];
					let mut t51 = t49;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52 = i6cf357adfb835b57(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352)), 0u32);
						t50[j] = t52;
					}
					t48 = core::mem::transmute::<[u32; 16], R<1>>(t50);
				} else {
					let t53: R<1> = R([vmulq_u32(t2[0], vdupq_n_u32(352))]);
					let t54: R<1> = R([vmulhiq_u32(t2[0], vdupq_n_u32(352))]);
					let t55 = cat_w(lo(t53), lo(t54));
					let t56 = splat64(x0b as usize as u64) + t55;
					let t57 = cat_w(lo(t56), hi(t56));
					t48 = i365feb83d7ee1fe2(l, lid0, t44, t57, t23);
				}
				let t58 = splat(8u32);
				let t59: R<1> = R([vmulq_u32(t58[0], t48[0])]);
				let t60 = splat(648u32);
				let t61: R<1> = R([vaddq_u32(t60[0], t59[0])]);
				let t62: R<1> = R([t61[0]]);
				let t63 = t47 + cat_w(t62, Z1);
				let t64 = lda_u64(t63, t44);
				t43 = R(core::array::from_fn(|r| vbslq_u32(t44[0], t64[r], t43[r])));
			}
			{
				let t65 = splat64(0u64);
				t43 = R(core::array::from_fn(|r| vbslq_u32(t45[0], t65[r], t43[r])));
			}
			x3 = t43;
			let t66 = eq64(x3, splat64(0u64));
			let t67: R<1> = R([vandq_u32(t30[0], t66[0])]);
			{
				live = R([vbicq_u32(live[0], t67[0])]);
			}
			let t68: R<1> = R([vandq_u32(t30[0], live[0])]);
			if any(&t68) {
				let t69 = ix_on(t68, t4);
				let t70 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t69, 80);
				let t71 = t70 + splat64(632u64);
				x4 = lda_u32(t71, t68);
				let t72 = splat(3u32);
				let t73 = words1(t2);
				stj_u32(t68, t72, |j| (x0b.wrapping_add(316u64 as usize) as *mut u8).add(t73[j] as usize * 352));
				let t74: R<2>;
				let t75 = bits(&t68);
				if t75.count_ones() <= 2 {
					let t76 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
					let t77 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut t78 = [0u32; 32];
					let mut t79 = t75;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i76770aa9d4fe605b(l, lid0, splat(u32::MAX), (t76[16 + j] as u64) << 32 | t76[j] as u64, t77[j]);
						let t81: u64 = t80;
						t78[j] = t81 as u32;
						t78[16 + j] = (t81 >> 32) as u32;
					}
					t74 = core::mem::transmute::<[u32; 32], R<2>>(t78);
				} else {
					t74 = ib078bf246a262a09(l, lid0, t68, x3, x4);
				}
				let t82 = words1(t2);
				stj_u64(t68, t74, |j| (x0b.wrapping_add(344u64 as usize) as *mut u8).add(t82[j] as usize * 352));
				let t83 = ix_on(t68, t4);
				let t84 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t83, 80);
				let t85: R<2>;
				let t86 = bits(&t68);
				if t86.count_ones() <= 2 {
					let mut t87 = [0u32; 32];
					let mut t88 = t86;
					while t88 != 0 {
						let j = t88.trailing_zeros() as usize;
						t88 &= t88 - 1;
						let t89 = ieb272e1d7911abcf(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352)), 0u32);
						let t90: u64 = t89 as u64;
						t87[j] = t90 as u32;
						t87[16 + j] = (t90 >> 32) as u32;
					}
					t85 = core::mem::transmute::<[u32; 32], R<2>>(t87);
				} else {
					let t91: R<1> = R([vmulq_u32(t2[0], vdupq_n_u32(352))]);
					let t92: R<1> = R([vmulhiq_u32(t2[0], vdupq_n_u32(352))]);
					let t93 = cat_w(lo(t91), lo(t92));
					let t94 = splat64(x0b as usize as u64) + t93;
					let t95 = cat_w(lo(t94), hi(t94));
					t85 = i3d4c7d75747b51e4(l, lid0, t68, t95, 0u32);
				}
				let t96: R<1>;
				let t97 = bits(&t68);
				if t97.count_ones() <= 2 {
					let t98 = core::mem::transmute::<R<2>, [u32; 32]>(t85);
					let t99 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut t100 = [0u32; 16];
					let mut t101 = t97;
					while t101 != 0 {
						let j = t101.trailing_zeros() as usize;
						t101 &= t101 - 1;
						let t102 = i87318ad3e22927be(l, lid0, splat(u32::MAX), ((t98[16 + j] as u64) << 32 | t98[j] as u64) as i64, t99[j]);
						t100[j] = t102;
					}
					t96 = core::mem::transmute::<[u32; 16], R<1>>(t100);
				} else {
					t96 = i3e5aa0d5c66006d2(l, lid0, t68, t85, x4);
				}
				let t103 = splat(4u32);
				let t104: R<1> = R([vmulq_u32(t103[0], t96[0])]);
				let t105: R<1> = R([t104[0]]);
				let t106 = x3 + cat_w(t105, Z1);
				let t107 = t84 + t106;
				let t108 = lda_u32(t107, t68);
				let t109 = words1(t2);
				stj_u32(t68, t108, |j| (x0b.wrapping_add(324u64 as usize) as *mut u8).add(t109[j] as usize * 352));
				let t110 = words1(t2);
				stj_u32(t68, t23, |j| (x0b.wrapping_add(328u64 as usize) as *mut u8).add(t110[j] as usize * 352));
				live = R([vbicq_u32(live[0], t68[0])]);
			}
		}
		if any(&live) {
			let t111 = i0830c3e1806ee49c(l, lid0, live, x0b, x0i, x1);
			let t112: R<1> = R([vmvnq_u32(t111[0])]);
			let t113: R<1> = R([vandq_u32(live[0], t112[0])]);
			if any(&t113) {
				let t114 = ix_on(t113, t2);
				let t115 = ld_u32(x0b.wrapping_add(324u64 as usize) as *const u8, t114, 352);
				let t116 = words1(t2);
				stj_u32(t113, t115, |j| (x0b.wrapping_add(328u64 as usize) as *mut u8).add(t116[j] as usize * 352));
				live = R([vbicq_u32(live[0], t113[0])]);
			}
			if any(&live) {
				x5 = t23;
				let mut t117 = live;
				loop {
					let t118 = ix_on(t117, t2);
					let t119 = ld_u32(x0b.wrapping_add(300u64 as usize) as *const u8, t118, 352);
					let t120: R<1> = R([vcltq_u32(x5[0], t119[0])]);
					let t121 = ix_on(t117, t4);
					let t122 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t121, 80);
					let t123: R<1> = R([vcltq_u32(x5[0], t122[0])]);
					let t124: R<1> = R([vandq_u32(t120[0], t123[0])]);
					let t125: R<1> = R([vandq_u32(t117[0], t124[0])]);
					let mut t126: R<1> = t124;
					if any(&t125) {
						let t127 = ix_on(t125, t4);
						let t128 = ld_u64((t0.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t127, 80);
						let t129: R<1> = R([x5[0]]);
						let t130 = t128 + cat_w(t129, Z1);
						let t131 = lda_u8(t130, t125);
						let t132: R<1>;
						let t133 = bits(&t125);
						if t133.count_ones() <= 2 {
							let t134 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
							let mut t135 = [0u32; 16];
							let mut t136 = t133;
							while t136 != 0 {
								let j = t136.trailing_zeros() as usize;
								t136 &= t136 - 1;
								let t137 = i6cf357adfb835b57(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352)), t134[j]);
								t135[j] = t137;
							}
							t132 = core::mem::transmute::<[u32; 16], R<1>>(t135);
						} else {
							let t138: R<1> = R([vmulq_u32(t2[0], vdupq_n_u32(352))]);
							let t139: R<1> = R([vmulhiq_u32(t2[0], vdupq_n_u32(352))]);
							let t140 = cat_w(lo(t138), lo(t139));
							let t141 = splat64(x0b as usize as u64) + t140;
							let t142 = cat_w(lo(t141), hi(t141));
							t132 = i365feb83d7ee1fe2(l, lid0, t125, t142, x5);
						}
						let t143: R<1> = R([vceqq_u32(t131[0], t132[0])]);
						t126 = R([vbslq_u32(t125[0], t143[0], t126[0])]);
					}
					t117 = R([vandq_u32(t117[0], t126[0])]);
					if !any(&t117) { break; }
					let t144 = x5;
					x5 = R([vsubq_u32(x5[0], t117[0])]);
				}
				x6 = 0u32;
				let mut t145 = live;
				loop {
					let mut t146 = splat(if x6 < 2u32 { u32::MAX } else { 0 });
					if (((x6) < (2u32))) {
						let t147 = ix_on(t145, t2);
						let t148 = ld_u32(x0b.wrapping_add(300u64 as usize) as *const u8, t147, 352);
						t146 = R([vcltq_u32(x5[0], t148[0])]);
					}
					t145 = R([vandq_u32(t145[0], t146[0])]);
					if !any(&t145) { break; }
					let mut t149 = Z1;
					let mut t150 = splat(if x6 == 1u32 { u32::MAX } else { 0 });
					if (((x6) == (1u32))) {
						let t151 = ix_on(t145, t2);
						let t152 = ld_u32(x0b.wrapping_add(300u64 as usize) as *const u8, t151, 352);
						let t153 = splat(1u32);
						t150 = R([vceqq_u32(t152[0], t153[0])]);
					}
					let t154 = ix_on(t145, t4);
					let t155 = ld_u64((t0.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t154, 80);
					let t156 = ne64(t155, splat64(0u64));
					let t157: R<1> = R([vandq_u32(t150[0], t156[0])]);
					let t158 = ix_on(t145, t4);
					let t159 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t158, 80);
					let t160: R<1> = R([vcneq_u32(t159[0], t14[0])]);
					let t161: R<1> = R([vandq_u32(t157[0], t160[0])]);
					let t162: R<1> = R([vandq_u32(t145[0], t161[0])]);
					if any(&t162) {
						let t163 = ix_on(t162, t4);
						let t164 = ld_u64((t0.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t163, 80);
						let t165: R<1>;
						let t166 = bits(&t162);
						if t166.count_ones() <= 2 {
							let mut t167 = [0u32; 16];
							let mut t168 = t166;
							while t168 != 0 {
								let j = t168.trailing_zeros() as usize;
								t168 &= t168 - 1;
								let t169 = i6cf357adfb835b57(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352)), 0u32);
								t167[j] = t169;
							}
							t165 = core::mem::transmute::<[u32; 16], R<1>>(t167);
						} else {
							let t170: R<1> = R([vmulq_u32(t2[0], vdupq_n_u32(352))]);
							let t171: R<1> = R([vmulhiq_u32(t2[0], vdupq_n_u32(352))]);
							let t172 = cat_w(lo(t170), lo(t171));
							let t173 = splat64(x0b as usize as u64) + t172;
							let t174 = cat_w(lo(t173), hi(t173));
							t165 = i365feb83d7ee1fe2(l, lid0, t162, t174, t23);
						}
						let t175: R<2>;
						let t176 = bits(&t162);
						if t176.count_ones() <= 2 {
							let t177 = core::mem::transmute::<R<2>, [u32; 32]>(t164);
							let t178 = core::mem::transmute::<R<1>, [u32; 16]>(t165);
							let mut t179 = [0u32; 32];
							let mut t180 = t176;
							while t180 != 0 {
								let j = t180.trailing_zeros() as usize;
								t180 &= t180 - 1;
								let t181 = i82c196956b6d4d35(l, lid0, splat(u32::MAX), ((t177[16 + j] as u64) << 32 | t177[j] as u64) as usize as *const u8, t178[j]);
								let t182: u64 = t181 as usize as u64;
								t179[j] = t182 as u32;
								t179[16 + j] = (t182 >> 32) as u32;
							}
							t175 = core::mem::transmute::<[u32; 32], R<2>>(t179);
						} else {
							t175 = i227c51ba3514b5aa(l, lid0, t162, t164, t165);
						}
						x7 = t175;
						let t183 = addrs_w(x7, t162);
						let t184 = ne64(x7, splat64(0u64));
						let t185: R<1> = R([vandq_u32(t162[0], t184[0])]);
						if any(&t185) {
							let t186: R<2>;
							let t187 = bits(&t185);
							if t187.count_ones() <= 2 {
								let mut t188 = [0u32; 32];
								let mut t189 = t187;
								while t189 != 0 {
									let j = t189.trailing_zeros() as usize;
									t189 &= t189 - 1;
									let t190 = ieb272e1d7911abcf(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352)), 0u32);
									let t191: u64 = t190 as u64;
									t188[j] = t191 as u32;
									t188[16 + j] = (t191 >> 32) as u32;
								}
								t186 = core::mem::transmute::<[u32; 32], R<2>>(t188);
							} else {
								let t192: R<1> = R([vmulq_u32(t2[0], vdupq_n_u32(352))]);
								let t193: R<1> = R([vmulhiq_u32(t2[0], vdupq_n_u32(352))]);
								let t194 = cat_w(lo(t192), lo(t193));
								let t195 = splat64(x0b as usize as u64) + t194;
								let t196 = cat_w(lo(t195), hi(t195));
								t186 = i3d4c7d75747b51e4(l, lid0, t185, t196, 0u32);
							}
							let t197 = icba029c2629288b7(l, lid0, t185, x7, t186);
							let t198 = ix_on(t185, t4);
							let t199 = ld_u32((t197.as_ptr() as *const u8) as *const u8, t198, 8);
							x8_0 = R([vbslq_u32(t185[0], t199[0], x8_0[0])]);
							let t200 = ix_on(t185, t4);
							let t201 = ld_u32((t197.as_ptr() as *const u8).wrapping_add(4) as *const u8, t200, 8);
							x8_4 = R([vbslq_u32(t185[0], t201[0], x8_4[0])]);
							let t202 = splat(5u32);
							let t203 = words1(t2);
							stj_u32(t185, t202, |j| (x0b.wrapping_add(316u64 as usize) as *mut u8).add(t203[j] as usize * 352));
							let t204 = x7 + splat64(136u64);
							let t205: [usize; 16] = core::array::from_fn(|j| t183[j].wrapping_add(136u64 as u64 as usize));
							let t206 = ix_on(t185, t4);
							let t207 = ld_u64((t0.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t206, 80);
							let t208 = t204 - t207;
							let t209: u64 = 1i64 as u64;
							let t210 = splat(t209 as u32);
							let t211 = splat((t209 >> 32) as u32);
							let (mut t212xl, mut t212xh, mut t212yl, mut t212yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
							vst1q_u32(t212xl.as_mut_ptr().add(0), t208[0]); vst1q_u32(t212xh.as_mut_ptr().add(0), t208[1]); vst1q_u32(t212yl.as_mut_ptr().add(0), t210[0]); vst1q_u32(t212yh.as_mut_ptr().add(0), t211[0]);
							for j in 0..16 { let q = (((t212xh[j] as u64) << 32 | t212xl[j] as u64) as i64).checked_div(((t212yh[j] as u64) << 32 | t212yl[j] as u64) as i64).unwrap_or(0) as u64; t212xl[j] = q as u32; t212xh[j] = (q >> 32) as u32; }
							let t213: R<1> = R([vld1q_u32(t212xl.as_ptr().add(0))]);
							let t214: R<1> = R([vld1q_u32(t212xh.as_ptr().add(0))]);
							let t215 = cat_w(t213, t214);
							let t216: R<1> = R([t215[0]]);
							let t217 = words1(t2);
							stj_u32(t185, t216, |j| (x0b.wrapping_add(336u64 as usize) as *mut u8).add(t217[j] as usize * 352));
							let t218 = words1(t2);
							stj_u32(t185, x8_0, |j| (x0b.wrapping_add(324u64 as usize) as *mut u8).add(t218[j] as usize * 352));
							let t219 = words1(t2);
							stj_u32(t185, x8_4, |j| (x0b.wrapping_add(328u64 as usize) as *mut u8).add(t219[j] as usize * 352));
							live = R([vbicq_u32(live[0], t185[0])]);
						}
					}
					let t220: R<1> = R([vbicq_u32(vandq_u32(t145[0], live[0]), t149[0])]);
					if any(&t220) {
						x9 = 0u32;
						let t221: R<1>;
						let t222 = bits(&t220);
						if t222.count_ones() <= 2 {
							let mut t223 = [0u32; 16];
							let mut t224 = t222;
							while t224 != 0 {
								let j = t224.trailing_zeros() as usize;
								t224 &= t224 - 1;
								let t225: *const u8 = ((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
								let t226 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t225);
								t223[j] = t226;
							}
							t221 = core::mem::transmute::<[u32; 16], R<1>>(t223);
						} else {
							t221 = i1d154bedb7f4de09(l, lid0, t220, t0.as_ptr() as *const u8, 0u32);
						}
						x10 = t221;
						let mut t227 = t220;
						loop {
							let t228 = splat(x9);
							let t229: R<1> = R([vcltq_u32(t228[0], x10[0])]);
							t227 = R([vandq_u32(t227[0], t229[0])]);
							if !any(&t227) { break; }
							let mut t230 = Z1;
							let t231: R<2>;
							let t232 = bits(&t227);
							if t232.count_ones() <= 2 {
								let mut t233 = [0u32; 32];
								let mut t234 = t232;
								while t234 != 0 {
									let j = t234.trailing_zeros() as usize;
									t234 &= t234 - 1;
									let t235: *const u8 = ((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
									let t236 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t235, x9);
									let t237: u64 = t236 as usize as u64;
									t233[j] = t237 as u32;
									t233[16 + j] = (t237 >> 32) as u32;
								}
								t231 = core::mem::transmute::<[u32; 32], R<2>>(t233);
							} else {
								t231 = i8c672693af5a6bcf(l, lid0, t227, t0.as_ptr() as *const u8, 0u32, x9);
							}
							x11 = t231;
							let t238 = addrs_w(x11, t227);
							let t239 = x11 + splat64(0u64);
							let t240: [usize; 16] = core::array::from_fn(|j| t238[j].wrapping_add(0u64 as u64 as usize));
							x12 = ldj_u32(|j| (t240[j] as *const u8) as *const u8);
							let t241 = x11 + splat64(4u64);
							let t242: [usize; 16] = core::array::from_fn(|j| t238[j].wrapping_add(4u64 as u64 as usize));
							x13 = ldj_u32(|j| (t242[j] as *const u8) as *const u8);
							let t243: R<1>;
							if ((x6) == (0u32)) {
								let t244: R<1> = R([vceqq_u32(x13[0], t14[0])]);
								let t245 = ix_on(t227, t2);
								let t246 = ld_u32(x0b.wrapping_add(300u64 as usize) as *const u8, t245, 352);
								let t247: R<1> = R([vcgeq_u32(x12[0], t246[0])]);
								let t248: R<1> = R([vandq_u32(t244[0], t247[0])]);
								t243 = R([vshrq_n_u32::<31>(t248[0])]);
							} else {
								let t249: R<1> = R([vceqq_u32(x13[0], t23[0])]);
								let t250 = ix_on(t227, t2);
								let t251 = ld_u32(x0b.wrapping_add(300u64 as usize) as *const u8, t250, 352);
								let t252: R<1> = R([vceqq_u32(x12[0], t251[0])]);
								let t253: R<1> = R([vandq_u32(t249[0], t252[0])]);
								t243 = R([vshrq_n_u32::<31>(t253[0])]);
							}
							x14 = R([vtstq_u32(t243[0], t243[0])]);
							x15 = 0u32;
							let mut t254 = t227;
							loop {
								let t255 = ix_on(t254, t2);
								let t256 = ld_u32(x0b.wrapping_add(300u64 as usize) as *const u8, t255, 352);
								let t257 = splat(x15);
								let t258: R<1> = R([vcltq_u32(t257[0], t256[0])]);
								let t259: R<1> = R([vandq_u32(t258[0], x14[0])]);
								t254 = R([vandq_u32(t254[0], t259[0])]);
								if !any(&t254) { break; }
								let t260: R<1>;
								let t261 = bits(&t254);
								if t261.count_ones() <= 2 {
									let t262 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
									let mut t263 = [0u32; 16];
									let mut t264 = t261;
									while t264 != 0 {
										let j = t264.trailing_zeros() as usize;
										t264 &= t264 - 1;
										let t265 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t262[16 + j] as u64) << 32 | t262[j] as u64) as usize as *const u8, x15);
										t263[j] = t265;
									}
									t260 = core::mem::transmute::<[u32; 16], R<1>>(t263);
								} else {
									t260 = i9004e70e911332b5(l, lid0, t254, x11, x15);
								}
								let t266: R<1>;
								let t267 = bits(&t254);
								if t267.count_ones() <= 2 {
									let mut t268 = [0u32; 16];
									let mut t269 = t267;
									while t269 != 0 {
										let j = t269.trailing_zeros() as usize;
										t269 &= t269 - 1;
										let t270 = i6cf357adfb835b57(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352)), x15);
										t268[j] = t270;
									}
									t266 = core::mem::transmute::<[u32; 16], R<1>>(t268);
								} else {
									let t271: R<1> = R([vmulq_u32(t2[0], vdupq_n_u32(352))]);
									let t272: R<1> = R([vmulhiq_u32(t2[0], vdupq_n_u32(352))]);
									let t273 = cat_w(lo(t271), lo(t272));
									let t274 = splat64(x0b as usize as u64) + t273;
									let t275 = cat_w(lo(t274), hi(t274));
									let t276 = splat(x15);
									t266 = i365feb83d7ee1fe2(l, lid0, t254, t275, t276);
								}
								let t277: R<1> = R([vceqq_u32(t260[0], t266[0])]);
								x14 = R([vbslq_u32(t254[0], t277[0], x14[0])]);
								let t278: R<1> = R([vandq_u32(t254[0], live[0])]);
								let t279 = x15;
								x15 = x15.wrapping_add(1u32);
							}
							let t280: R<1> = R([vmvnq_u32(x14[0])]);
							let t281: R<1> = R([vandq_u32(t227[0], t280[0])]);
							if any(&t281) {
								t230 = R([vorrq_u32(t230[0], t281[0])]);
							}
							let t282: R<1> = R([vbicq_u32(vandq_u32(t227[0], live[0]), t230[0])]);
							if any(&t282) {
								if ((x6) == (0u32)) {
									let t283 = splat(4u32);
									let t284 = words1(t2);
									stj_u32(t282, t283, |j| (x0b.wrapping_add(316u64 as usize) as *mut u8).add(t284[j] as usize * 352));
									let t285: R<1> = R([vmulq_u32(t2[0], vdupq_n_u32(352))]);
									let t286: R<1> = R([vmulhiq_u32(t2[0], vdupq_n_u32(352))]);
									let t287 = cat_w(lo(t285), lo(t286));
									let t288 = splat64(x0b as usize as u64) + t287;
									let t289 = cat_w(lo(t288), hi(t288));
									ib5b8856010a447a5(l, lid0, t282, t289, x11);
									live = R([vbicq_u32(live[0], t282[0])]);
								}
								let t290: R<1> = R([vbicq_u32(vandq_u32(t282[0], live[0]), t230[0])]);
								if any(&t290) {
									x16 = splat64(2611923443488327891u64);
									x17 = 0u32;
									let mut t291 = t290;
									loop {
										let t292 = ix_on(t291, t2);
										let t293 = ld_u32(x0b.wrapping_add(300u64 as usize) as *const u8, t292, 352);
										let t294 = splat(x17);
										let t295: R<1> = R([vcltq_u32(t294[0], t293[0])]);
										t291 = R([vandq_u32(t291[0], t295[0])]);
										if !any(&t291) { break; }
										let t296 = ix_on(t291, t4);
										let t297 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t296, 80);
										let t298: R<2>;
										let t299 = bits(&t291);
										if t299.count_ones() <= 2 {
											let mut t300 = [0u32; 32];
											let mut t301 = t299;
											while t301 != 0 {
												let j = t301.trailing_zeros() as usize;
												t301 &= t301 - 1;
												let t302 = ieb272e1d7911abcf(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352)), x17);
												let t303: u64 = t302 as u64;
												t300[j] = t303 as u32;
												t300[16 + j] = (t303 >> 32) as u32;
											}
											t298 = core::mem::transmute::<[u32; 32], R<2>>(t300);
										} else {
											let t304: R<1> = R([vmulq_u32(t2[0], vdupq_n_u32(352))]);
											let t305: R<1> = R([vmulhiq_u32(t2[0], vdupq_n_u32(352))]);
											let t306 = cat_w(lo(t304), lo(t305));
											let t307 = splat64(x0b as usize as u64) + t306;
											let t308 = cat_w(lo(t307), hi(t307));
											t298 = i3d4c7d75747b51e4(l, lid0, t291, t308, x17);
										}
										let t309 = core::mem::transmute::<[[u32; 16]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rel_key_mix(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t291)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t297)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(0u32), ::rerail_ukl_lanes::of64::<u64, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(x16)), ::rerail_ukl_lanes::of64::<u64, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t298)))));
										x16 = R(core::array::from_fn(|r| vbslq_u32(t291[0], t309[r], x16[r])));
										let t310: R<1> = R([vandq_u32(t291[0], live[0])]);
										let t311 = x17;
										x17 = x17.wrapping_add(1u32);
									}
									let t312 = ix_on(t290, t4);
									let t313 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t312, 80);
									x18 = core::mem::transmute::<[[u32; 16]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rel_group(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t290)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t313)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(0u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(x9), ::rerail_ukl_lanes::of64::<u64, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(x16)))));
									let t314 = splat(1u32);
									let t315 = words1(t2);
									stj_u32(t290, t314, |j| (x0b.wrapping_add(316u64 as usize) as *mut u8).add(t315[j] as usize * 352));
									let t316 = splat(x9);
									let t317 = words1(t2);
									stj_u32(t290, t316, |j| (x0b.wrapping_add(320u64 as usize) as *mut u8).add(t317[j] as usize * 352));
									let t318 = shr64(x18, 32u64 as u32);
									let t319: R<1> = R([t318[0]]);
									let t320 = words1(t2);
									stj_u32(t290, t319, |j| (x0b.wrapping_add(324u64 as usize) as *mut u8).add(t320[j] as usize * 352));
									let t321 = ix_on(t290, t2);
									let t322 = ld_u32(x0b.wrapping_add(324u64 as usize) as *const u8, t321, 352);
									let t323: R<1> = R([x18[0]]);
									let t324: R<1> = R([vaddq_u32(t322[0], t323[0])]);
									let t325 = words1(t2);
									stj_u32(t290, t324, |j| (x0b.wrapping_add(328u64 as usize) as *mut u8).add(t325[j] as usize * 352));
									live = R([vbicq_u32(live[0], t290[0])]);
								}
							}
							let t326: R<1> = R([vandq_u32(t227[0], live[0])]);
							let t327 = x9;
							x9 = x9.wrapping_add(1u32);
							t227 = R([vandq_u32(t227[0], live[0])]);
						}
					}
					let t328: R<1> = R([vandq_u32(t145[0], live[0])]);
					let t329 = x6;
					x6 = x6.wrapping_add(1u32);
					t145 = R([vandq_u32(t145[0], live[0])]);
				}
				if any(&live) {
					let t330: R<1> = R([vceqq_u32(x5[0], t23[0])]);
					let t331: R<1> = R([vandq_u32(live[0], t330[0])]);
					{
						live = R([vbicq_u32(live[0], t331[0])]);
					}
					if any(&live) {
						let t332 = ix_on(live, t4);
						x19 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t332, 80);
						let t333 = ix_on(live, t4);
						x20 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t333, 80);
						let mut t334 = live;
						loop {
							let t335: R<1> = R([vcltq_u32(x19[0], x20[0])]);
							t334 = R([vandq_u32(t334[0], t335[0])]);
							if !any(&t334) { break; }
							let t336: R<1> = R([vaddq_u32(x19[0], x20[0])]);
							x21 = R([vshlq_u32(t336[0], vdupq_n_s32(-1))]);
							let t337: R<1> = R([vmulq_u32(t2[0], vdupq_n_u32(352))]);
							let t338: R<1> = R([vmulhiq_u32(t2[0], vdupq_n_u32(352))]);
							let t339 = cat_w(lo(t337), lo(t338));
							let t340 = splat64(x0b as usize as u64) + t339;
							let t341 = cat_w(lo(t340), hi(t340));
							let t342 = i5ab8c25cd040f986(l, lid0, t334, t341, t0.as_ptr() as *const u8, 0u32, x21, x5);
							let t343 = splat(0i32 as u32);
							let t344: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t342[0]), vreinterpretq_s32_u32(t343[0]))]);
							let t345: R<1> = R([vandq_u32(t334[0], t344[0])]);
							{
								let t346 = splat(1u32);
								let t347: R<1> = R([vaddq_u32(x21[0], t346[0])]);
								x19 = R([vbslq_u32(t345[0], t347[0], x19[0])]);
							}
							let t348: R<1> = R([vbicq_u32(t334[0], t344[0])]);
							{
								x20 = R([vbslq_u32(t348[0], x21[0], x20[0])]);
							}
						}
						let t349 = words1(t2);
						stj_u32(live, t23, |j| (x0b.wrapping_add(316u64 as usize) as *mut u8).add(t349[j] as usize * 352));
						let t350 = words1(t2);
						stj_u32(live, x5, |j| (x0b.wrapping_add(332u64 as usize) as *mut u8).add(t350[j] as usize * 352));
						let t351 = words1(t2);
						stj_u32(live, x19, |j| (x0b.wrapping_add(324u64 as usize) as *mut u8).add(t351[j] as usize * 352));
					}
				}
			}
		}
	}
}

/// `clif_tape_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if16bb96a2ec02c5d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x1 + splat64((12u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t1 = lda_u32(t0, live);
	let t2 = splat(17u32);
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5: R<1>;
		let t6 = bits(&t4);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t8 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t9 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t11 = [0u32; 16];
			let mut t12 = t6;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ib66761701bb718d7(l, lid0, splat(u32::MAX), ((t7[16 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, ((t8[16 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, ((t9[16 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
				t11[j] = vgetq_lane_u32::<0>(t13[0]);
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t11);
		} else {
			t5 = i39ebe0d756f7c315(l, lid0, t4, x0, x1, x2, x3);
		}
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t14: R<1>;
		let t15 = bits(&live);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t17 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t18 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let t19 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t20 = [0u32; 16];
			let mut t21 = t15;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i961df2a4ad0b8e54(l, lid0, splat(u32::MAX), ((t16[16 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8, ((t17[16 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, ((t18[16 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j]);
				t20[j] = t22;
			}
			t14 = core::mem::transmute::<[u32; 16], R<1>>(t20);
		} else {
			t14 = i10a280181f51362b(l, lid0, live, x0, x1, x2, x3);
		}
		res = R([vbslq_u32(live[0], t14[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `consolidate_pscan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if18fe083fef00ebb(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<1>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 16];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 16], R<1>>(t10);
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 16];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = ifd8ab1bf4360a74c(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 16], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = ifd8ab1bf4360a74c(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					idc2664276807d1d5(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `clif_t_hop`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if19b921e7ba2c3e0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: R<1>, x4: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1> = R([vaddq_u32(x3[0], x4[0])]);
	let t1 = splat(1u32);
	let t2: R<1> = R([vaddq_u32(x3[0], t1[0])]);
	let t3 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_max::<u32, _, _, _, 16>(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t0)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t2)))));
	let t4 = (4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	let t5 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 16>(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t3)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(*((*x1)[t4 / 8].as_mut_ptr().add((t4 % 8 / 4) * 1) as *mut R<1>))))));
	let t6: R<1> = R([vaddq_u32(x3[0], t1[0])]);
	res = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_max::<u32, _, _, _, 16>(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t5)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t6)))));
	return res;
}

/// `phase_stats`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if1a0e3be0b745bcd(l: &Launch, lid0: u32, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: u32, x4: u32, x5: u32, shared_x6: *const u8) {
	let [mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x15] = [Z1; 7];
	let [mut x13, mut x14, mut x16] = [Z2; 3];
	let mut live = splat(u32::MAX);
	let t0 = Z1;
	x7 = t0;
	x8 = splat(x3);
	let mut t1 = live;
	loop {
		let t2 = iota(x2i);
		let t3: R<1> = R([vmulq_u32(t2[0], vdupq_n_u32(280))]);
		let t4: R<1> = R([vmulhiq_u32(t2[0], vdupq_n_u32(280))]);
		let t5 = cat_w(lo(t3), lo(t4));
		let t6 = splat64(x2b.wrapping_add(12u64 as usize) as usize as u64) + t5;
		let t7 = cat_w(lo(t6), hi(t6));
		let t8: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t9: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t10 = cat_w(t8, t9);
		let t11 = t7 + t10;
		let t12 = lda_u32(t11, t1);
		let t13: R<1> = R([vmulq_u32(t2[0], vdupq_n_u32(280))]);
		let t14: R<1> = R([vmulhiq_u32(t2[0], vdupq_n_u32(280))]);
		let t15 = cat_w(lo(t13), lo(t14));
		let t16 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t15;
		let t17 = cat_w(lo(t16), hi(t16));
		let t18: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t19: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t20 = cat_w(t18, t19);
		let t21 = t17 + t20;
		let t22 = lda_u32(t21, t1);
		let t23: R<1> = R([vmulq_u32(t12[0], t22[0])]);
		let t24: R<1> = R([vcgeq_u32(x8[0], t23[0])]);
		t1 = R([vandq_u32(t1[0], t24[0])]);
		if !any(&t1) { break; }
		let t25 = bits(&t1);
		if t25.count_ones() <= 2 {
			let mut t26 = t25;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut x7_j: u32 = t27[j];
				let t28 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
				let mut x8_j: u32 = t28[j];
				loop {
					if !(x8_j >= ((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(280)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x7_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned().wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(280)) as usize as u64) as u64).wrapping_add(24u64).wrapping_add((x7_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned())) { break; }
					x8_j = x8_j.wrapping_sub(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(280)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x7_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned().wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(280)) as usize as u64) as u64).wrapping_add(24u64).wrapping_add((x7_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned()));
					let t29 = x7_j;
					x7_j = x7_j.wrapping_add(1u32);
				}
				let mut t30 = words1(x7);
				t30[j] = x7_j as u32;
				x7 = regs1(t30);
				let mut t31 = words1(x8);
				t31[j] = x8_j as u32;
				x8 = regs1(t31);
			}
			break;
		}
		let t32: R<1> = R([vmulq_u32(t2[0], vdupq_n_u32(280))]);
		let t33: R<1> = R([vmulhiq_u32(t2[0], vdupq_n_u32(280))]);
		let t34 = cat_w(lo(t32), lo(t33));
		let t35 = splat64(x2b.wrapping_add(12u64 as usize) as usize as u64) + t34;
		let t36 = cat_w(lo(t35), hi(t35));
		let t37: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t38: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t39 = cat_w(t37, t38);
		let t40 = t36 + t39;
		let t41 = lda_u32(t40, t1);
		let t42: R<1> = R([vmulq_u32(t2[0], vdupq_n_u32(280))]);
		let t43: R<1> = R([vmulhiq_u32(t2[0], vdupq_n_u32(280))]);
		let t44 = cat_w(lo(t42), lo(t43));
		let t45 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t44;
		let t46 = cat_w(lo(t45), hi(t45));
		let t47: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t48: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t49 = cat_w(t47, t48);
		let t50 = t46 + t49;
		let t51 = lda_u32(t50, t1);
		let t52: R<1> = R([vmulq_u32(t41[0], t51[0])]);
		let t53: R<1> = R([vsubq_u32(x8[0], t52[0])]);
		x8 = R([vbslq_u32(t1[0], t53[0], x8[0])]);
		let t54 = x7;
		x7 = R([vsubq_u32(x7[0], t1[0])]);
	}
	let t55 = iota(x2i);
	let t56: R<1> = R([vmulq_u32(t55[0], vdupq_n_u32(280))]);
	let t57: R<1> = R([vmulhiq_u32(t55[0], vdupq_n_u32(280))]);
	let t58 = cat_w(lo(t56), lo(t57));
	let t59 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t58;
	let t60 = cat_w(lo(t59), hi(t59));
	let t61: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
	let t62: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
	let t63 = cat_w(t61, t62);
	let t64 = t60 + t63;
	let t65 = lda_u32(t64, splat(u32::MAX));
	let mut t66x = [0u32; 16];
	let mut t66y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t66x.as_mut_ptr().add(16 * r), x8[r]); vst1q_u32(t66y.as_mut_ptr().add(16 * r), t65[r]); }
	for j in 0..16 { t66x[j] = (t66x[j] as u32).checked_div(t66y[j] as u32).unwrap_or(0) as u32; }
	x9 = R([vld1q_u32(t66x.as_ptr().add(0))]);
	let t67: R<1> = R([vmulq_u32(t55[0], vdupq_n_u32(280))]);
	let t68: R<1> = R([vmulhiq_u32(t55[0], vdupq_n_u32(280))]);
	let t69 = cat_w(lo(t67), lo(t68));
	let t70 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t69;
	let t71 = cat_w(lo(t70), hi(t70));
	let t72: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
	let t73: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
	let t74 = cat_w(t72, t73);
	let t75 = t71 + t74;
	let t76 = lda_u32(t75, splat(u32::MAX));
	let mut t77x = [0u32; 16];
	let mut t77y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t77x.as_mut_ptr().add(16 * r), x8[r]); vst1q_u32(t77y.as_mut_ptr().add(16 * r), t76[r]); }
	for j in 0..16 { t77x[j] = (t77x[j] as u32).checked_rem(t77y[j] as u32).unwrap_or(0) as u32; }
	x10 = R([vld1q_u32(t77x.as_ptr().add(0))]);
	let t78: R<1> = R([vceqq_u32(x7[0], t0[0])]);
	let mut t79 = Z1;
	let t80: R<1> = R([vmvnq_u32(t78[0])]);
	if any(&t78) {
		let t81: R<1>;
		let t82 = bits(&t78);
		if t82.count_ones() <= 2 {
			let mut t83 = [0u32; 16];
			let mut t84 = t82;
			while t84 != 0 {
				let j = t84.trailing_zeros() as usize;
				t84 &= t84 - 1;
				let t85: *const u8 = (x2b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(280));
				let t86 = i089732c819d78a5d(l, lid0, splat(u32::MAX), t85);
				t83[j] = t86;
			}
			t81 = core::mem::transmute::<[u32; 16], R<1>>(t83);
		} else {
			t81 = iec287e6057f6b5eb(l, lid0, t78, x2b.wrapping_add(40u64 as usize), x2i);
		}
		t79 = R([vbslq_u32(t78[0], t81[0], t79[0])]);
	}
	if any(&t80) {
		let t87: R<1> = R([vmulq_u32(t55[0], vdupq_n_u32(280))]);
		let t88: R<1> = R([vmulhiq_u32(t55[0], vdupq_n_u32(280))]);
		let t89 = cat_w(lo(t87), lo(t88));
		let t90 = splat64(x2b as usize as u64) + t89;
		let t91 = cat_w(lo(t90), hi(t90));
		let t92: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t93: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t94 = cat_w(t92, t93);
		let t95 = t91 + t94;
		let t96 = lda_u32(t95, t80);
		let t97: R<1>;
		let t98 = bits(&t80);
		if t98.count_ones() <= 2 {
			let t99 = core::mem::transmute::<R<1>, [u32; 16]>(t96);
			let mut t100 = [0u32; 16];
			let mut t101 = t98;
			while t101 != 0 {
				let j = t101.trailing_zeros() as usize;
				t101 &= t101 - 1;
				let t102 = iae1f517d99912b43(l, lid0, splat(u32::MAX), x0, t99[j]);
				t100[j] = t102;
			}
			t97 = core::mem::transmute::<[u32; 16], R<1>>(t100);
		} else {
			let t103 = splat64(x0 as usize as u64);
			t97 = i3f17f166ad8bc938(l, lid0, t80, t103, t96);
		}
		t79 = R([vbslq_u32(t80[0], t97[0], t79[0])]);
	}
	x11 = t79;
	let t104 = splat(1u32);
	let t105: R<1> = R([vaddq_u32(x10[0], t104[0])]);
	let t106 = splat(1024u32);
	let t107: R<1> = R([vmulq_u32(t105[0], t106[0])]);
	let t108: R<1> = R([vcltq_u32(t107[0], x11[0])]);
	let mut t109 = Z1;
	let t110: R<1> = R([vmvnq_u32(t108[0])]);
	{
		let t111: R<1> = R([vaddq_u32(x10[0], t104[0])]);
		let t112: R<1> = R([vmulq_u32(t111[0], t106[0])]);
		t109 = R([vbslq_u32(t108[0], t112[0], t109[0])]);
	}
	{
		t109 = R([vbslq_u32(t110[0], x11[0], t109[0])]);
	}
	x12 = t109;
	x13 = splat64(9223372036854775807i64 as u64);
	x14 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
	let t113: R<1> = R([vmulq_u32(x10[0], t106[0])]);
	let t114 = iota(x4);
	x15 = R([vaddq_u32(t113[0], t114[0])]);
	let mut t115 = live;
	loop {
		let t116: R<1> = R([vcltq_u32(x15[0], x12[0])]);
		t115 = R([vandq_u32(t115[0], t116[0])]);
		if !any(&t115) { break; }
		let t117: R<1> = R([vceqq_u32(x7[0], t0[0])]);
		let mut t118 = Z2;
		let t119: R<1> = R([vandq_u32(t115[0], t117[0])]);
		let t120: R<1> = R([vbicq_u32(t115[0], t117[0])]);
		if any(&t119) {
			let t121 = i2779350b1e93ebc4(l, lid0, t119, x2b.wrapping_add(40u64 as usize), x2i, x15, x9);
			t118 = R(core::array::from_fn(|r| vbslq_u32(t119[0], t121[r], t118[r])));
		}
		if any(&t120) {
			let t122: R<1> = R([vmulq_u32(t55[0], vdupq_n_u32(280))]);
			let t123: R<1> = R([vmulhiq_u32(t55[0], vdupq_n_u32(280))]);
			let t124 = cat_w(lo(t122), lo(t123));
			let t125 = splat64(x2b as usize as u64) + t124;
			let t126 = cat_w(lo(t125), hi(t125));
			let t127: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
			let t128: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
			let t129 = cat_w(t127, t128);
			let t130 = t126 + t129;
			let t131 = lda_u32(t130, t120);
			let t132: R<2>;
			let t133 = bits(&t120);
			if t133.count_ones() <= 2 {
				let t134 = core::mem::transmute::<R<1>, [u32; 16]>(t131);
				let t135 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
				let t136 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
				let mut t137 = [0u32; 32];
				let mut t138 = t133;
				while t138 != 0 {
					let j = t138.trailing_zeros() as usize;
					t138 &= t138 - 1;
					let t139 = i7f8593abc9257b6d(l, lid0, splat(u32::MAX), x0, t134[j], t135[j], t136[j]);
					let t140: u64 = t139 as u64;
					t137[j] = t140 as u32;
					t137[16 + j] = (t140 >> 32) as u32;
				}
				t132 = core::mem::transmute::<[u32; 32], R<2>>(t137);
			} else {
				let t141 = splat64(x0 as usize as u64);
				t132 = iacd2cfeffb139967(l, lid0, t120, t141, t131, x15, x9);
			}
			t118 = R(core::array::from_fn(|r| vbslq_u32(t120[0], t132[r], t118[r])));
		}
		x16 = t118;
		let t142 = lt64s(x16, x13);
		let mut t143 = Z2;
		let t144: R<1> = R([vandq_u32(t115[0], t142[0])]);
		let t145: R<1> = R([vbicq_u32(t115[0], t142[0])]);
		{
			t143 = R(core::array::from_fn(|r| vbslq_u32(t144[0], x16[r], t143[r])));
		}
		{
			t143 = R(core::array::from_fn(|r| vbslq_u32(t145[0], x13[r], t143[r])));
		}
		x13 = R(core::array::from_fn(|r| vbslq_u32(t115[0], t143[r], x13[r])));
		let t146 = lt64s(x14, x16);
		let mut t147 = Z2;
		let t148: R<1> = R([vandq_u32(t115[0], t146[0])]);
		let t149: R<1> = R([vbicq_u32(t115[0], t146[0])]);
		{
			t147 = R(core::array::from_fn(|r| vbslq_u32(t148[0], x16[r], t147[r])));
		}
		{
			t147 = R(core::array::from_fn(|r| vbslq_u32(t149[0], x14[r], t147[r])));
		}
		x14 = R(core::array::from_fn(|r| vbslq_u32(t115[0], t147[r], x14[r])));
		let t150: R<1> = R([vandq_u32(t115[0], live[0])]);
		let t151 = splat(x5);
		x15 = R([vaddq_u32(x15[0], t151[0])]);
	}
	x13 = i9a892617d46a491e(l, lid0, 1u32, x13, x4, x5, shared_x6);
	x14 = i9a892617d46a491e(l, lid0, 2u32, x14, x4, x5, shared_x6);
	if (((x4) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 15))) {
		return;
	} else {
		let t152: R<1> = R([vcneq_u32(t114[0], t0[0])]);
		let t153: R<1> = R([vandq_u32(live[0], t152[0])]);
		{
			live = R([vbicq_u32(live[0], t153[0])]);
		}
		if any(&live) {
			let t154 = iota(x1i);
			let t155 = ix_on(live, t154);
			let t156 = ld_u64(x1b as *const u8, t155, 104);
			let t157 = ix_on(live, t154);
			let t158 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t157, 104);
			let t159 = splat(16u32.wrapping_mul(x3));
			let t160: R<1> = R([vaddq_u32(t158[0], t159[0])]);
			let t161: R<1> = R([t160[0]]);
			let t162 = t156 + cat_w(t161, Z1);
			sta_u64(t162, live, x13);
			let t163 = ix_on(live, t154);
			let t164 = ld_u64(x1b as *const u8, t163, 104);
			let t165 = ix_on(live, t154);
			let t166 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t165, 104);
			let t167 = splat(16u32.wrapping_mul(x3));
			let t168: R<1> = R([vaddq_u32(t166[0], t167[0])]);
			let t169 = splat(8u32);
			let t170: R<1> = R([vaddq_u32(t168[0], t169[0])]);
			let t171: R<1> = R([t170[0]]);
			let t172 = t164 + cat_w(t171, Z1);
			sta_u64(t172, live, x14);
		}
	}
}

/// `rr_kind`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if20f9304bf78b2ad(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = id1782c886322f0ba(l, lid0, live, x0, x1);
	let t1 = splat(65535u32);
	res = R([vandq_u32(t0[0], t1[0])]);
	return res;
}

/// `text_hex`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if26bc68000b767d6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, mut x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x4, mut x5] = [Z1; 2];
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1> = R([vcltq_u32(x1[0], x2[0])]);
	let t1: R<1> = R([x1[0]]);
	let t2 = x0 + cat_w(t1, Z1);
	let t3 = lda_u8(t2, live);
	let t4 = splat(43i32 as u32);
	let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(t6[0], live[0])]);
	if any(&t7) {
		let t8 = splat(1u32);
		let t9: R<1> = R([vaddq_u32(x1[0], t8[0])]);
		let t10 = x1;
		x1 = t9;
	}
	let t11: R<1> = R([vceqq_u32(x1[0], x2[0])]);
	let t12: R<1> = R([vandq_u32(t11[0], live[0])]);
	if any(&t12) {
		res = splat(4294967295u32);
		return res;
	}
	x3 = splat64(0u64);
	let mut t13 = live;
	loop {
		let t14: R<1> = R([vcltq_u32(x1[0], x2[0])]);
		t13 = R([vandq_u32(t13[0], t14[0])]);
		if !any(&t13) { break; }
		let t15: R<1> = R([x1[0]]);
		let t16 = x0 + cat_w(t15, Z1);
		x4 = lda_u8(t16, t13);
		let t17 = splat(48u32);
		let t18: R<1> = R([vsubq_u32(x4[0], t17[0])]);
		let t19 = splat(10u32);
		let t20: R<1> = R([vcltq_u32(t18[0], t19[0])]);
		let mut t21 = Z1;
		let t22: R<1> = R([vandq_u32(t13[0], t20[0])]);
		let t23: R<1> = R([vbicq_u32(t13[0], t20[0])]);
		{
			let t24: R<1> = R([vsubq_u32(x4[0], t17[0])]);
			t21 = R([vbslq_u32(t22[0], t24[0], t21[0])]);
		}
		{
			let t25 = splat(32u32);
			let t26: R<1> = R([vorrq_u32(x4[0], t25[0])]);
			let t27 = splat(97u32);
			let t28: R<1> = R([vsubq_u32(t26[0], t27[0])]);
			let t29 = splat(6u32);
			let t30: R<1> = R([vcltq_u32(t28[0], t29[0])]);
			let mut t31 = Z1;
			let t32: R<1> = R([vandq_u32(t23[0], t30[0])]);
			let t33: R<1> = R([vbicq_u32(t23[0], t30[0])]);
			{
				let t34: R<1> = R([vorrq_u32(x4[0], t25[0])]);
				let t35: R<1> = R([vsubq_u32(t34[0], t27[0])]);
				let t36: R<1> = R([vaddq_u32(t35[0], t19[0])]);
				t31 = R([vbslq_u32(t32[0], t36[0], t31[0])]);
			}
			{
				let t37 = splat(16u32);
				t31 = R([vbslq_u32(t33[0], t37[0], t31[0])]);
			}
			t21 = R([vbslq_u32(t23[0], t31[0], t21[0])]);
		}
		x5 = t21;
		let t38 = splat(16u32);
		let t39: R<1> = R([vceqq_u32(x5[0], t38[0])]);
		let t40: R<1> = R([vandq_u32(t39[0], t13[0])]);
		if any(&t40) {
			let t41 = splat(4294967295u32);
			res = R([vbslq_u32(t13[0], t41[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		let t42: R<1> = R([vandq_u32(t13[0], live[0])]);
		if any(&t42) {
			let t43 = x3 * splat64(16u64);
			let t44: R<1> = R([x5[0]]);
			let t45 = t43 + cat_w(t44, Z1);
			x3 = R(core::array::from_fn(|r| vbslq_u32(t13[0], t45[r], x3[r])));
			let t46 = lt64(splat64(4294967295u64), x3);
			let t47: R<1> = R([vandq_u32(t46[0], t13[0])]);
			if any(&t47) {
				let t48 = splat(4294967295u32);
				res = R([vbslq_u32(t13[0], t48[0], res[0])]);
				live = R([vbicq_u32(live[0], t13[0])]);
			}
		}
		let t49: R<1> = R([vandq_u32(t13[0], live[0])]);
		let t50 = splat(1u32);
		let t51: R<1> = R([vaddq_u32(x1[0], t50[0])]);
		let t52 = x1;
		x1 = t51;
		t13 = R([vandq_u32(t13[0], live[0])]);
	}
	if any(&live) {
		let t53: R<1> = R([x3[0]]);
		res = R([vbslq_u32(live[0], t53[0], res[0])]);
		return res;
	}
	res
}

/// `stats_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if26c65e4595e8240(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> [u8; 280] {
	let mut x2 = [0u8; 280];
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 280] = [0u8; 280];
	if !any(&live) { return res; }
	x3 = if564251c6af5ebfb(l, lid0, live, x0);
	let t0 = i5078e54ba99591d7(l, lid0, live, x0, x1);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x2.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u8, 240); }
	let t1 = i5d1e6755a9f85b05(l, lid0, live, x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t1);
	let t2 = ib8f6ffb1bfcd4b89(l, lid0, live, x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t2);
	let t3 = i5f24ed675e925d7d(l, lid0, live, x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t3);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(6u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2u32);
	x4 = 0u32;
	loop {
		if !(x4 < 3u32) { break; }
		let t4: u32;
		if ((x4) == (0u32)) {
			t4 = i089732c819d78a5d(l, lid0, live, (x2.as_mut_ptr() as *const u8).wrapping_add(40usize));
		} else {
			let t5: u32 = ((x2.as_mut_ptr() as *const u8).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			t4 = iae1f517d99912b43(l, lid0, live, x1, t5);
		}
		((x2.as_mut_ptr() as *const u8).wrapping_add(24usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t4.wrapping_add(1024u32).wrapping_sub(1u32).checked_div(1024u32).unwrap_or(0));
		let t6 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 280]).read_unaligned();
	return res;
}

/// `enc_min`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2bb1c37882e3a77(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) < (x1)) {
		t0 = x0;
	} else {
		t0 = x1;
	}
	res = t0;
	return res;
}

/// `sk_cell`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if322c36acae7367f(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(32u32);
	let t1: R<1> = R([vmulq_u32(x0[0], t0[0])]);
	let t2: R<1> = R([vcltq_u32(x1[0], t0[0])]);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		t3 = R([vbslq_u32(t4[0], x1[0], t3[0])]);
	}
	{
		t3 = R([vbslq_u32(t5[0], t0[0], t3[0])]);
	}
	let t6: R<1> = R([vaddq_u32(t1[0], t3[0])]);
	let t7 = splat(1u32);
	res = R([vsubq_u32(t6[0], t7[0])]);
	return res;
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3298d81a1094bde(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ic94d28780f57c279(l, lid0, live, x0b, x0i, x1, x2);
	let t1 = i740f697df271c840(l, lid0, live, x0b, x0i, t0);
	res = i6f65989250b28feb(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `rel_seal`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if34c62a603e7e2dc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0: u32;
	if ((x2) == (4294967295u32)) {
		t0 = 0u32;
	} else {
		t0 = x2;
	}
	(x0.wrapping_add((x1 as u64) as usize).wrapping_add(16usize) as *mut u16).write_unaligned(t0 as u16);
	let t1: u32;
	if ((x2) == (4294967295u32)) {
		t1 = 0u32;
	} else {
		t1 = 1u32;
	}
	(x0.wrapping_add((x1.wrapping_add(32u32) as u64) as usize) as *mut u32).write_unaligned(t1);
	(x0.wrapping_add((x1.wrapping_add(36u32) as u64) as usize) as *mut u32).write_unaligned(x3);
	let t2 = iae1f517d99912b43(l, lid0, live, x0, x1);
	(x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(t2);
	(x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() | 1u32);
}

/// `semi_group`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if354f187d8b4c91b(l: &Launch, lid0: u32, x0: *const u8, arg2: *const u8, x2: bool, x3: *const u8, x4: *const u8, x5: *const u8, x6: u32, x7: u32, shared: *const u8, shared_x9: *const u8) {
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: bool = false;
	let mut x13: bool = false;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x19: u32 = 0;
	let mut x22: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x17, mut x18, mut x20, mut x21, mut x23, mut x24, mut x25, mut x27, mut x30, mut x31, mut x32, mut x35, mut x36, mut x37, mut x43, mut x44, mut x45, mut x38_0, mut x39_0, mut x46_0, mut x47_0, mut x48_0, mut x38_4, mut x39_4, mut x46_4, mut x47_4, mut x48_4] = [Z1; 27];
	let [mut x26, mut x42] = [Z2; 2];
	let mut live = splat(u32::MAX);
	let t0 = iba981afb3b278e7a(l, lid0, splat(u32::MAX), arg2);
	let t1 = i4ecaf2ebb6448d25(l, lid0, splat(u32::MAX), arg2);
	let mut t2: bool = (t0.as_ptr().wrapping_add(4usize) as *const u32).read_unaligned() != 4294967295u32;
	if t2 {
		let mut t3: bool = !x2;
		if !t3 {
			t3 = (t1.as_ptr().wrapping_add(4usize) as *const u32).read_unaligned() != 4294967295u32;
		}
		t2 = t3;
	}
	x12 = t2;
	let mut t4: bool = x5 != (0u64 as u64 as usize as *const u8);
	if t4 {
		t4 = (t1.as_ptr().wrapping_add(4usize) as *const u32).read_unaligned() != 4294967295u32;
	}
	x13 = t4;
	let t5 = ic4a317e659b8c503(l, lid0, x0, t0.as_ptr());
	let t6 = ic4a317e659b8c503(l, lid0, x0, t1.as_ptr());
	let t7: u32;
	if x12 {
		let t8 = iota(0u32);
		let t9 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t8, 24);
		let t10 = core::mem::transmute::<R<1>, [u32; 16]>(t9);
		t7 = { let j = 0usize; t10[j] };
	} else {
		t7 = 0u32;
	}
	x16 = t7;
	let mut t11 = splat(if x2 { u32::MAX } else { 0 });
	if (x2) {
		let mut t12 = splat(if x13 { u32::MAX } else { 0 });
		if !(x13) {
			let mut t13 = splat(if x12 { u32::MAX } else { 0 });
			if (x12) {
				let t14 = iota(0u32);
				let t15 = ld_u8((t5.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t14, 24);
				t13 = R([vceqzq_u32(t15[0])]);
			}
			t12 = t13;
		}
		t11 = t12;
	}
	let mut t16 = Z1;
	let t17: R<1> = R([vmvnq_u32(t11[0])]);
	if any(&t11) {
		let t18 = iota(0u32);
		let t19 = ix_on(t11, t18);
		let t20 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t19, 24);
		t16 = R([vbslq_u32(t11[0], t20[0], t16[0])]);
	}
	{
		let t21 = Z1;
		t16 = R([vbslq_u32(t17[0], t21[0], t16[0])]);
	}
	x17 = t16;
	let mut t22: bool = x12;
	if t22 {
		t22 = x2;
	}
	let mut t23 = splat(if t22 { u32::MAX } else { 0 });
	if (t22) {
		let t24 = iota(0u32);
		let t25 = ld_u8((t5.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t24, 24);
		t23 = R([vceqzq_u32(t25[0])]);
	}
	x18 = t23;
	x19 = (arg2.wrapping_add(52usize) as *const i32).read_unaligned() as u32;
	let t26 = Z1;
	x20 = t26;
	x21 = t26;
	x22 = x6;
	loop {
		let t27 = iota(x22);
		let t28 = splat(x16);
		let t29: R<1> = R([vcltq_u32(t27[0], t28[0])]);
		if !all(&t29) { break; }
		x24 = i95efd111a754557e(l, lid0, splat(u32::MAX), x0, t5.as_ptr() as *const u8, 0u32, t27);
		let t30 = splat(4294967295u32);
		let t31: R<1> = R([vcneq_u32(x24[0], t30[0])]);
		let mut t32: R<1> = t31;
		if any(&t31) {
			let t33 = idb8f9d23191a7549(l, lid0, t31, x0, arg2, x2, x24, &mut x23);
			let t34 = splat(0i32 as u32);
			let t35: R<1> = R([vcneq_u32(t33[0], t34[0])]);
			t32 = R([vbslq_u32(t31[0], t35[0], t32[0])]);
		}
		let mut t36 = Z1;
		let t37: R<1> = R([vmvnq_u32(t32[0])]);
		{
			let t38 = splat(1u32);
			t36 = R([vbslq_u32(t32[0], t38[0], t36[0])]);
		}
		{
			t36 = R([vbslq_u32(t37[0], t26[0], t36[0])]);
		}
		x20 = R([vaddq_u32(x20[0], t36[0])]);
		x22 = x22.wrapping_add(x7);
	}
	let mut t39 = live;
	loop {
		let t40 = iota(x22);
		let t41 = splat(x16);
		let t42: R<1> = R([vcltq_u32(t40[0], t41[0])]);
		t39 = R([vandq_u32(t39[0], t42[0])]);
		if !any(&t39) { break; }
		x24 = i95efd111a754557e(l, lid0, t39, x0, t5.as_ptr() as *const u8, 0u32, t40);
		let t43 = splat(4294967295u32);
		let t44: R<1> = R([vcneq_u32(x24[0], t43[0])]);
		let t45: R<1> = R([vandq_u32(t39[0], t44[0])]);
		let mut t46: R<1> = t44;
		if any(&t45) {
			let t47 = idb8f9d23191a7549(l, lid0, t45, x0, arg2, x2, x24, &mut x23);
			let t48 = splat(0i32 as u32);
			let t49: R<1> = R([vcneq_u32(t47[0], t48[0])]);
			t46 = R([vbslq_u32(t45[0], t49[0], t46[0])]);
		}
		let mut t50 = Z1;
		let t51: R<1> = R([vandq_u32(t39[0], t46[0])]);
		let t52: R<1> = R([vbicq_u32(t39[0], t46[0])]);
		{
			let t53 = splat(1u32);
			t50 = R([vbslq_u32(t51[0], t53[0], t50[0])]);
		}
		{
			t50 = R([vbslq_u32(t52[0], t26[0], t50[0])]);
		}
		let t54: R<1> = R([vaddq_u32(x20[0], t50[0])]);
		x20 = R([vbslq_u32(t39[0], t54[0], x20[0])]);
		let t55: R<1> = R([vandq_u32(t39[0], live[0])]);
		x22 = x22.wrapping_add(x7);
	}
	let t56 = iota(x6);
	x25 = t56;
	let mut t57 = live;
	loop {
		let t58: R<1> = R([vcltq_u32(x25[0], x17[0])]);
		t57 = R([vandq_u32(t57[0], t58[0])]);
		if !any(&t57) { break; }
		let mut t59 = Z1;
		let t60 = t6.as_ptr() as *const u8;
		let t61 = t1.as_ptr();
		let t62 = (arg2.wrapping_add(44usize) as *const u32).read_unaligned();
		x27 = i0b25c65d255cc6ef(l, lid0, t57, x0, t60, 0u32, t61, t62, x25, &mut x26);
		let t63 = splat(0i32 as u32);
		let t64: R<1> = R([vceqq_u32(x27[0], t63[0])]);
		let t65: R<1> = R([vandq_u32(t57[0], t64[0])]);
		if any(&t65) {
			t59 = R([vorrq_u32(t59[0], t65[0])]);
		}
		let t66: R<1> = R([vbicq_u32(vandq_u32(t57[0], live[0]), t59[0])]);
		if any(&t66) {
			let t67: u32;
			if x13 {
				t67 = 1u32;
			} else {
				t67 = 0u32;
			}
			let t68 = splat(t67);
			let t69: R<1> = R([vaddq_u32(x21[0], t68[0])]);
			x21 = R([vbslq_u32(t66[0], t69[0], x21[0])]);
			let t70: R<1> = R([vandq_u32(x18[0], t66[0])]);
			if any(&t70) {
				let t71 = i287cdd50d9c746ff(l, lid0, t66, x0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x26, t63, 0u64 as u64 as usize as *const u8, t26, 0u64 as u64 as usize as *const u8, t26, x19);
				let t72: R<1> = R([vaddq_u32(x20[0], t71[0])]);
				x20 = R([vbslq_u32(t66[0], t72[0], x20[0])]);
			}
		}
		let t73: R<1> = R([vandq_u32(t57[0], live[0])]);
		let t74 = splat(x7);
		let t75: R<1> = R([vaddq_u32(x25[0], t74[0])]);
		x25 = R([vbslq_u32(t73[0], t75[0], x25[0])]);
	}
	let t76 = i7c10261a91c95018(l, lid0, splat(u32::MAX), x20, x6, x7, shared);
	x20 = splat(t76);
	let t77 = i7c10261a91c95018(l, lid0, splat(u32::MAX), x21, x6, x7, shared);
	x21 = splat(t77);
	if (((x6) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 15))) {
	} else {
		let t78: R<1> = R([vceqq_u32(t56[0], t26[0])]);
		let t79: R<1> = R([vandq_u32(live[0], t78[0])]);
		{
			let t80: R<1>;
			if x12 {
				let t81 = splat64(x3 as usize as u64);
				t80 = i315b9df1566aeb43(l, lid0, t79, t81, x20);
			} else {
				t80 = splat(4294967295u32);
			}
			let t82 = bits(&t79);
			if t82 != 0 {
			    let j = 31 - t82.leading_zeros() as usize;
			    (shared_x9.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t80)[j]);
			}
			let t83: R<1>;
			if x13 {
				let t84 = splat64(x5 as usize as u64);
				t83 = i315b9df1566aeb43(l, lid0, t79, t84, x21);
			} else {
				t83 = splat(4294967295u32);
			}
			let t85 = bits(&t79);
			if t85 != 0 {
			    let j = 31 - t85.leading_zeros() as usize;
			    (shared_x9.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t83)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x28 = (shared_x9.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x29 = (shared_x9.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x30 = t26;
	x31 = t26;
	x32 = t26;
	x33 = 0u32;
	loop {
		if !(x33 < x16) { break; }
		x34 = x6.wrapping_add(x33);
		let t86 = splat(4294967295u32);
		x35 = t86;
		let t87 = iota(x34);
		let t88 = splat(x16);
		let t89: R<1> = R([vcltq_u32(t87[0], t88[0])]);
		let mut t90 = Z1;
		let t91: R<1> = R([vmvnq_u32(t89[0])]);
		if any(&t89) {
			let t92 = i95efd111a754557e(l, lid0, t89, x0, t5.as_ptr() as *const u8, 0u32, t87);
			t90 = R([vbslq_u32(t89[0], t92[0], t90[0])]);
		}
		{
			t90 = R([vbslq_u32(t91[0], t86[0], t90[0])]);
		}
		x36 = t90;
		let t93: R<1> = R([vcneq_u32(x36[0], t86[0])]);
		let mut t94 = Z1;
		let t95: R<1> = R([vmvnq_u32(t93[0])]);
		if any(&t93) {
			let t96 = idb8f9d23191a7549(l, lid0, t93, x0, arg2, x2, x36, &mut x35);
			t94 = R([vbslq_u32(t93[0], t96[0], t94[0])]);
		}
		{
			let t97 = splat(0i32 as u32);
			t94 = R([vbslq_u32(t95[0], t97[0], t94[0])]);
		}
		x37 = t94;
		let t98 = splat(0i32 as u32);
		let t99: R<1> = R([vcneq_u32(x37[0], t98[0])]);
		let mut t100 = Z1;
		let t101: R<1> = R([vmvnq_u32(t99[0])]);
		{
			let t102 = splat(1u32);
			t100 = R([vbslq_u32(t99[0], t102[0], t100[0])]);
		}
		{
			t100 = R([vbslq_u32(t101[0], t26[0], t100[0])]);
		}
		let t103 = id8f6ecd9da71ea73(l, lid0, splat(u32::MAX), t100, x6, x7, shared);
		let t104 = iota(0u32);
		x38_0 = ld_u32((t103.as_ptr() as *const u8) as *const u8, t104, 8);
		x38_4 = ld_u32((t103.as_ptr() as *const u8).wrapping_add(4) as *const u8, t104, 8);
		let t105: R<1> = R([vcneq_u32(x37[0], t98[0])]);
		let t106 = splat(x19);
		let t107: R<1> = R([vceqq_u32(x37[0], t106[0])]);
		let t108: R<1> = R([vandq_u32(t105[0], t107[0])]);
		let mut t109 = Z1;
		let t110: R<1> = R([vmvnq_u32(t108[0])]);
		{
			let t111 = splat(1u32);
			t109 = R([vbslq_u32(t108[0], t111[0], t109[0])]);
		}
		{
			t109 = R([vbslq_u32(t110[0], t26[0], t109[0])]);
		}
		let t112 = id8f6ecd9da71ea73(l, lid0, splat(u32::MAX), t109, x6, x7, shared);
		x39_0 = ld_u32((t112.as_ptr() as *const u8) as *const u8, t104, 8);
		x39_4 = ld_u32((t112.as_ptr() as *const u8).wrapping_add(4) as *const u8, t104, 8);
		let t113: R<1> = R([vcneq_u32(x37[0], t98[0])]);
		let t114 = splat(if x28 != 4294967295u32 { u32::MAX } else { 0 });
		let t115: R<1> = R([vandq_u32(t113[0], t114[0])]);
		if any(&t115) {
			x40 = 0u32;
			loop {
				if !(x40 < (arg2.wrapping_add(32usize) as *const u32).read_unaligned()) { break; }
				let t116 = splat(x28);
				let t117: R<1> = R([vaddq_u32(t116[0], x30[0])]);
				let t118: R<1> = R([vaddq_u32(t117[0], x38_0[0])]);
				let t119 = splat(x40);
				let t120 = i1c165f4b51a4f777(l, lid0, t115, x0, x35, x36, t119);
				let t121 = bits(&t115);
				if t121.count_ones() <= 2 {
					let t122 = core::mem::transmute::<R<1>, [u32; 16]>(t118);
					let t123 = core::mem::transmute::<R<2>, [u32; 32]>(t120);
					let mut t124 = t121;
					while t124 != 0 {
						let j = t124.trailing_zeros() as usize;
						t124 &= t124 - 1;
						ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x3, t122[j], x40, ((t123[16 + j] as u64) << 32 | t123[j] as u64) as i64);
					}
				} else {
					let t125 = splat64(x3 as usize as u64);
					let t126 = splat(x40);
					ib268247b768f5e80(l, lid0, t115, t125, t118, t126, t120);
				}
				let t127 = x40;
				x40 = x40.wrapping_add(1u32);
			}
			let t128 = splat(x28);
			let t129: R<1> = R([vaddq_u32(t128[0], x30[0])]);
			let t130: R<1> = R([vaddq_u32(t129[0], x38_0[0])]);
			let t131 = splat64(x3 as usize as u64);
			i5615f9c80185bcfb(l, lid0, t115, t131, t130, x37);
		}
		let t132: R<1> = R([vcneq_u32(x37[0], t98[0])]);
		let t133 = splat(x19);
		let t134: R<1> = R([vceqq_u32(x37[0], t133[0])]);
		let t135: R<1> = R([vandq_u32(t132[0], t134[0])]);
		if any(&t135) {
			let t136: R<1> = R([vaddq_u32(x31[0], x39_0[0])]);
			let t137 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
			let t138 = i1c165f4b51a4f777(l, lid0, t135, x0, x35, x36, t137);
			let t139 = bits(&t135);
			if t139.count_ones() <= 2 {
				let t140 = core::mem::transmute::<R<1>, [u32; 16]>(t136);
				let t141 = core::mem::transmute::<R<2>, [u32; 32]>(t138);
				let mut t142 = t139;
				while t142 != 0 {
					let j = t142.trailing_zeros() as usize;
					t142 &= t142 - 1;
					i80ebbc824f838156(l, lid0, splat(u32::MAX), x4, t140[j], ((t141[16 + j] as u64) << 32 | t141[j] as u64) as i64);
				}
			} else {
				idd78f41517331159(l, lid0, t135, x4, t136, t138);
			}
		}
		x30 = R([vaddq_u32(x30[0], x38_4[0])]);
		x31 = R([vaddq_u32(x31[0], x39_4[0])]);
		x33 = x33.wrapping_add(x7);
	}
	x41 = 0u32;
	loop {
		let t143 = splat(x41);
		let t144: R<1> = R([vcltq_u32(t143[0], x17[0])]);
		if !any(&t144) { break; }
		x42 = splat64(0i64 as u64);
		let t145 = iota(x6.wrapping_add(x41));
		let t146 = splat(u32::MAX);
		let t147 = t6.as_ptr() as *const u8;
		let t148 = t1.as_ptr();
		let t149 = (arg2.wrapping_add(44usize) as *const u32).read_unaligned();
		x43 = i0b25c65d255cc6ef(l, lid0, t146, x0, t147, 0u32, t148, t149, t145, &mut x42);
		let t150 = splat(1i32 as u32);
		let t151: R<1> = R([vceqq_u32(x43[0], t150[0])]);
		let t152: R<1> = R([vshrq_n_u32::<31>(t151[0])]);
		let t153 = splat(if (arg2.wrapping_add(48usize) as *const u32).read_unaligned() != 0u32 { 1 } else { 0 });
		let t154: R<1> = R([vcneq_u32(t152[0], t153[0])]);
		let mut t155 = Z1;
		let t156: R<1> = R([vmvnq_u32(t154[0])]);
		{
			t155 = R([vbslq_u32(t154[0], t150[0], t155[0])]);
		}
		{
			let t157 = splat((-1i32) as u32);
			t155 = R([vbslq_u32(t156[0], t157[0], t155[0])]);
		}
		x44 = t155;
		let t158 = splat(0i32 as u32);
		let t159: R<1> = R([vcneq_u32(x43[0], t158[0])]);
		let t160: R<1> = R([vandq_u32(x18[0], t159[0])]);
		let mut t161 = Z1;
		let t162: R<1> = R([vmvnq_u32(t160[0])]);
		if any(&t160) {
			let t163 = iade9b8cc243c6994(l, lid0, t160, x0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x42, x44, 0u64 as u64 as usize as *const u8, t26, 0u64 as u64 as usize as *const u8, t26, x19);
			t161 = R([vbslq_u32(t160[0], t163[0], t161[0])]);
		}
		{
			t161 = R([vbslq_u32(t162[0], t26[0], t161[0])]);
		}
		x45 = t161;
		let t164: R<1> = R([vcneq_u32(x43[0], t158[0])]);
		let t165: R<1> = R([vandq_u32(vdupq_n_u32(if x13 { u32::MAX } else { 0 }), t164[0])]);
		let mut t166 = Z1;
		let t167: R<1> = R([vmvnq_u32(t165[0])]);
		{
			let t168 = splat(1u32);
			t166 = R([vbslq_u32(t165[0], t168[0], t166[0])]);
		}
		{
			t166 = R([vbslq_u32(t167[0], t26[0], t166[0])]);
		}
		let t169 = id8f6ecd9da71ea73(l, lid0, splat(u32::MAX), t166, x6, x7, shared);
		let t170 = iota(0u32);
		x46_0 = ld_u32((t169.as_ptr() as *const u8) as *const u8, t170, 8);
		x46_4 = ld_u32((t169.as_ptr() as *const u8).wrapping_add(4) as *const u8, t170, 8);
		let t171 = id8f6ecd9da71ea73(l, lid0, splat(u32::MAX), x45, x6, x7, shared);
		x47_0 = ld_u32((t171.as_ptr() as *const u8) as *const u8, t170, 8);
		x47_4 = ld_u32((t171.as_ptr() as *const u8).wrapping_add(4) as *const u8, t170, 8);
		let t172 = splat(x19);
		let t173: R<1> = R([vceqq_u32(x44[0], t172[0])]);
		let mut t174 = Z1;
		let t175: R<1> = R([vmvnq_u32(t173[0])]);
		{
			t174 = R([vbslq_u32(t173[0], x45[0], t174[0])]);
		}
		{
			t174 = R([vbslq_u32(t175[0], t26[0], t174[0])]);
		}
		let t176 = id8f6ecd9da71ea73(l, lid0, splat(u32::MAX), t174, x6, x7, shared);
		x48_0 = ld_u32((t176.as_ptr() as *const u8) as *const u8, t170, 8);
		x48_4 = ld_u32((t176.as_ptr() as *const u8).wrapping_add(4) as *const u8, t170, 8);
		let t177: R<1> = R([vcneq_u32(x43[0], t158[0])]);
		let t178: R<1> = R([vandq_u32(vdupq_n_u32(if x13 { u32::MAX } else { 0 }), t177[0])]);
		let t179 = splat(if x29 != 4294967295u32 { u32::MAX } else { 0 });
		let t180: R<1> = R([vandq_u32(t178[0], t179[0])]);
		{
			let t181 = splat(x29);
			let t182: R<1> = R([vaddq_u32(t181[0], x32[0])]);
			let t183: R<1> = R([vaddq_u32(t182[0], x46_0[0])]);
			let t184 = bits(&t180);
			if t184.count_ones() <= 2 {
				let t185 = core::mem::transmute::<R<1>, [u32; 16]>(t183);
				let t186 = core::mem::transmute::<R<2>, [u32; 32]>(x42);
				let mut t187 = t184;
				while t187 != 0 {
					let j = t187.trailing_zeros() as usize;
					t187 &= t187 - 1;
					ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x5, t185[j], 0u32, ((t186[16 + j] as u64) << 32 | t186[j] as u64) as i64);
				}
			} else {
				let t188 = splat64(x5 as usize as u64);
				ib268247b768f5e80(l, lid0, t180, t188, t183, t26, x42);
			}
			let t189 = splat(x29);
			let t190: R<1> = R([vaddq_u32(t189[0], x32[0])]);
			let t191: R<1> = R([vaddq_u32(t190[0], x46_0[0])]);
			let t192 = splat64(x5 as usize as u64);
			i5615f9c80185bcfb(l, lid0, t180, t192, t191, x43);
		}
		let t193: R<1> = R([vcneq_u32(x45[0], t26[0])]);
		if any(&t193) {
			let t194: *const u8;
			if ((x28) != (4294967295u32)) {
				t194 = x3;
			} else {
				t194 = 0u64 as u64 as usize as *const u8;
			}
			let t195 = splat(x28);
			let t196: R<1> = R([vaddq_u32(t195[0], x30[0])]);
			let t197: R<1> = R([vaddq_u32(t196[0], x47_0[0])]);
			let t198: R<1> = R([vaddq_u32(x31[0], x48_0[0])]);
			let t199 = iade9b8cc243c6994(l, lid0, t193, x0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x42, x44, t194, t197, x4, t198, x19);
		}
		x32 = R([vaddq_u32(x32[0], x46_4[0])]);
		x30 = R([vaddq_u32(x30[0], x47_4[0])]);
		x31 = R([vaddq_u32(x31[0], x48_4[0])]);
		x41 = x41.wrapping_add(x7);
	}
	i1524a186ede64168(l, lid0, splat(u32::MAX));
	let t200 = i8558cafff7a07375(l, lid0, x4, x31, x6, x7, shared);
}

/// `refuse`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if37d6aa02f582256(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let t0 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_cas(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 16>(a0.wrapping_add(8usize) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(0u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(x1))));
}

/// `clif_f17_start`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if37f01246f466fe8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i46ec08937a6ad735(l, lid0, live, x0, &mut (*x1), x2, x3);
	let t1 = (92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 16>(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t0)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(*((*x1)[t1 / 8].as_mut_ptr().add((t1 % 8 / 4) * 1) as *mut R<1>))))));
	return res;
}

/// `runs_nets`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3dd915c981a8c52(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(624u64);
	let t1 = lda_u64(t0, live);
	res = x0 + t1;
	return res;
}

/// `clif_tape_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if43811799c28c85f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if (((x1.wrapping_add(((((12u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (17u32)) {
		res = ib66761701bb718d7(l, lid0, live, x0, x1, x2, x3);
		return res;
	}
	let t0 = i961df2a4ad0b8e54(l, lid0, live, x0, x1, x2, x3);
	res = splat(t0);
	return res;
}

/// `change_rows_change_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4733fba12cac46a(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x33 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i4c2ae06c35142095(l, lid0, arg5, ph, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x35 = x29.wrapping_sub(x34);
	if (((x30) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 15))) {
	} else {
		let t1 = iota(x30);
		let t2 = Z1;
		let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			let mut t5 = splat(if x35 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x35) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t6: R<1>;
				let t7 = bits(&t4);
				let mut t8 = [0u32; 16];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
				t5 = t6;
			}
			let mut t11 = Z1;
			let t12: R<1> = R([vandq_u32(t4[0], t5[0])]);
			let t13: R<1> = R([vbicq_u32(t4[0], t5[0])]);
			{
				let t14 = splat(1u32);
				t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
			}
			{
				t11 = R([vbslq_u32(t13[0], t2[0], t11[0])]);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t11)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x36 = (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	let t16 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if354f187d8b4c91b(l, lid0, t0.as_ptr(), arg2, 0i32 != 0, t16, t17, 0u64 as u64 as usize as *const u8, x30, x31, shared, shared_x28);
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4789732e2c5d00e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = idc958b54fb389b62(l, lid0, live, x0, x1, x2);
	let t1 = i87cf572f39f39ab4(l, lid0, live, x0, t0);
	res = i6f65989250b28feb(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `text_utf8`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4a548d2324559dc(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: &mut R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1: R<1> = R([vcltq_u32(x0[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(t1[0], live[0])]);
	if any(&t2) {
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x0[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		res = 1u32;
		return res;
	}
	let t3 = splat(2048u32);
	let t4: R<1> = R([vcltq_u32(x0[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(t4[0], live[0])]);
	if any(&t5) {
		let t6: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
		let t7 = splat(192u32);
		let t8: R<1> = R([vorrq_u32(t7[0], t6[0])]);
		let t9 = splat(63u32);
		let t10: R<1> = R([vandq_u32(x0[0], t9[0])]);
		let t11: R<1> = R([vorrq_u32(t0[0], t10[0])]);
		let t12: R<1> = R([vshlq_u32(t11[0], vdupq_n_s32((8u32 & 31) as i32))]);
		let t13: R<1> = R([vorrq_u32(t8[0], t12[0])]);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t13[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		res = 2u32;
		return res;
	}
	let t14 = splat(65536u32);
	let t15: R<1> = R([vcltq_u32(x0[0], t14[0])]);
	let t16: R<1> = R([vandq_u32(t15[0], live[0])]);
	if any(&t16) {
		let t17: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
		let t18 = splat(224u32);
		let t19: R<1> = R([vorrq_u32(t18[0], t17[0])]);
		let t20: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
		let t21 = splat(63u32);
		let t22: R<1> = R([vandq_u32(t20[0], t21[0])]);
		let t23: R<1> = R([vorrq_u32(t0[0], t22[0])]);
		let t24: R<1> = R([vshlq_u32(t23[0], vdupq_n_s32((8u32 & 31) as i32))]);
		let t25: R<1> = R([vorrq_u32(t19[0], t24[0])]);
		let t26: R<1> = R([vandq_u32(x0[0], t21[0])]);
		let t27: R<1> = R([vorrq_u32(t0[0], t26[0])]);
		let t28: R<1> = R([vshlq_u32(t27[0], vdupq_n_s32((16u32 & 31) as i32))]);
		let t29: R<1> = R([vorrq_u32(t25[0], t28[0])]);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t29[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		res = 3u32;
		return res;
	}
	let t30: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32)))]);
	let t31 = splat(240u32);
	let t32: R<1> = R([vorrq_u32(t31[0], t30[0])]);
	let t33: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
	let t34 = splat(63u32);
	let t35: R<1> = R([vandq_u32(t33[0], t34[0])]);
	let t36: R<1> = R([vorrq_u32(t0[0], t35[0])]);
	let t37: R<1> = R([vshlq_u32(t36[0], vdupq_n_s32((8u32 & 31) as i32))]);
	let t38: R<1> = R([vorrq_u32(t32[0], t37[0])]);
	let t39: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
	let t40: R<1> = R([vandq_u32(t39[0], t34[0])]);
	let t41: R<1> = R([vorrq_u32(t0[0], t40[0])]);
	let t42: R<1> = R([vshlq_u32(t41[0], vdupq_n_s32((16u32 & 31) as i32))]);
	let t43: R<1> = R([vorrq_u32(t38[0], t42[0])]);
	let t44: R<1> = R([vandq_u32(x0[0], t34[0])]);
	let t45: R<1> = R([vorrq_u32(t0[0], t44[0])]);
	let t46: R<1> = R([vshlq_u32(t45[0], vdupq_n_s32((24u32 & 31) as i32))]);
	let t47: R<1> = R([vorrq_u32(t43[0], t46[0])]);
	(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t47[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
	res = 4u32;
	return res;
}

/// `k0_free_count`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4a789fdf7d52a3e(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x2 = 0u32;
	x3 = (x0.wrapping_add(376usize) as *const u64).read_unaligned() as u32;
	loop {
		let mut t0: bool = x3 != 0u32;
		if t0 {
			t0 = x2 < x1;
		}
		let mut t1: bool = t0;
		if t1 {
			t1 = (x0.wrapping_add((x3.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned() == 8u32;
		}
		if !t1 { break; }
		let t2 = x2;
		x2 = x2.wrapping_add(1u32);
		x3 = (x0.wrapping_add((x3.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	}
	res = x2;
	return res;
}

/// `row_is`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4d8394a124448a5(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x5 = Z1;
	let mut live = k;
	let mut res = Z1;
	x4 = 0u32;
	x5 = ieca28be3e006d6f7(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2: R<1> = R([vcltq_u32(t1[0], x5[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = splat(x4);
		let t4 = i6f65989250b28feb(l, lid0, t0, x1b, x1i, x2, t3);
		let t5 = splat(x4);
		let t6 = ifa9277999591ae87(l, lid0, t0, x0b, x0i, x3, t5);
		let t7 = ne64(t4, t6);
		let t8: R<1> = R([vandq_u32(t0[0], t7[0])]);
		{
			let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t8[0], t9[0], res[0])]);
			live = R([vbicq_u32(live[0], t8[0])]);
		}
		let t10: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t11 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t12 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t12[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `chains_place_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4e87122c3aa8bc6(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<1>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 16];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 16], R<1>>(t10);
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 16];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = ib634db12f839ae38(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 16], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = ib634db12f839ae38(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					idc2664276807d1d5(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `atoms_span`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4f8b1f886891105(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = a0.wrapping_add(x1);
	res = ((x3 & (!x2.wrapping_sub(1u32))) as i32).wrapping_add((a1.wrapping_add((x3 as u64) as usize) as *const i32).read_unaligned().wrapping_mul(x2 as i32)) as u32;
	return res;
}

/// `sk_few_remove`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4ff76c662f2ffb5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: i64) -> R<2> {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if (x3 as u64) < (x0.wrapping_add(16usize) as *const u64).read_unaligned() { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let mut t2 = Z1;
		let t3 = ne64(splat64((x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64), x1);
		let t4: R<1> = R([vandq_u32(t0[0], t3[0])]);
		if any(&t4) {
			t2 = R([vorrq_u32(t2[0], t4[0])]);
		}
		let t5: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t2[0])]);
		if any(&t5) {
			if (((x0.wrapping_add(1360usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) <= (0i64)) {
				let t6 = splat64(((-1i32) as i64) as u64);
				res = R(core::array::from_fn(|r| vbslq_u32(t5[0], t6[r], res[r])));
				live = R([vbicq_u32(live[0], t5[0])]);
			}
			let t7: R<1> = R([vbicq_u32(vandq_u32(t5[0], live[0]), t2[0])]);
			if any(&t7) {
				let t8: i64;
				if ((((x0.wrapping_add(1360usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()).wrapping_sub(x2)) > (0i64)) {
					t8 = (x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_sub(x2);
				} else {
					t8 = 0i64;
				}
				if any(&t7) { (x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(t8); }
				let t9 = splat64((x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64);
				res = R(core::array::from_fn(|r| vbslq_u32(t7[0], t9[r], res[r])));
				live = R([vbicq_u32(live[0], t7[0])]);
			}
		}
		let t10: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t11 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t12 = splat64(((-1i32) as i64) as u64);
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t12[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}


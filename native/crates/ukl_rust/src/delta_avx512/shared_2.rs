//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_fn_word`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0497aa5f31fe3e14(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x1)).wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `rr_sym_at`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i04a88bdd8e62069d(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 34], x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(328u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	res = cat_w(lo(t3), Z1);
	return res;
}

/// `digest_before`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i04dc1a215280acfd(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = iafa774092d0910a3(l, lid0, live, x0b, x0i);
	let t0: R<1> = R([vceqq_u32(x2[0], x3[0])]);
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	if any(&t1) {
		let t2 = iota(x1i);
		let t3 = ix_on(t1, t2);
		let t4 = ld_u64(x1b as *const u8, t3, 104);
		let t5 = ix_on(t1, t2);
		let t6 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t5, 104);
		let t7 = splat(64u32);
		let t8: R<1> = R([vaddq_u32(x3[0], t7[0])]);
		let t9 = splat(1u32);
		let t10: R<1> = R([vsubq_u32(t8[0], t9[0])]);
		let t11: R<1> = R([vshlq_u32(t10[0], vdupq_n_s32(-6))]);
		let t12 = splat(8u32);
		let t13: R<1> = R([vmulq_u32(t12[0], t11[0])]);
		let t14: R<1> = R([vaddq_u32(t6[0], t13[0])]);
		let t15: R<1> = R([t14[0]]);
		let t16 = t4 + cat_w(t15, Z1);
		let t17 = lda_u64(t16, t1);
		res = R(core::array::from_fn(|r| vbslq_u32(t1[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], t1[0])]);
	}
	if any(&live) {
		let t18 = iota(x1i);
		let t19 = ix_on(live, t18);
		let t20 = ld_u64(x1b as *const u8, t19, 104);
		let t21 = ix_on(live, t18);
		let t22 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t21, 104);
		let t23: R<1> = R([vshlq_u32(x2[0], vdupq_n_s32(-6))]);
		let t24 = splat(8u32);
		let t25: R<1> = R([vmulq_u32(t24[0], t23[0])]);
		let t26: R<1> = R([vaddq_u32(t22[0], t25[0])]);
		let t27: R<1> = R([t26[0]]);
		let t28 = t20 + cat_w(t27, Z1);
		let t29 = lda_u64(t28, live);
		let t30 = ix_on(live, t18);
		let t31 = ld_u64(x1b as *const u8, t30, 104);
		let t32 = ix_on(live, t18);
		let t33 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t32, 104);
		let t34: R<1> = R([vmulq_u32(t24[0], x2[0])]);
		let t35: R<1> = R([vaddq_u32(t33[0], t34[0])]);
		let t36: R<1> = R([t35[0]]);
		let t37 = t31 + cat_w(t36, Z1);
		let t38 = lda_u64(t37, live);
		let t39 = t29 + t38;
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t39[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `i128_pick`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i04fd684fac7dfa1c(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32) -> [[u8; 16]; 16] {
	let [mut x3_0, mut x3_8] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 16]; 16] = [[0u8; 16]; 16];
	if !any(&live) { return res; }
	let mut t0 = Z2;
	let t1: R<1> = R([vandq_u32(live[0], x0[0])]);
	let t2: R<1> = R([vbicq_u32(live[0], x0[0])]);
	if any(&t1) {
		let t3 = iota(x1i);
		let t4 = ix_on(t1, t3);
		let t5 = ld_u64(x1b as *const u8, t4, 16);
		t0 = R(core::array::from_fn(|r| vbslq_u32(t1[0], t5[r], t0[r])));
	}
	if any(&t2) {
		let t6 = iota(x2i);
		let t7 = ix_on(t2, t6);
		let t8 = ld_u64(x2b as *const u8, t7, 88);
		t0 = R(core::array::from_fn(|r| vbslq_u32(t2[0], t8[r], t0[r])));
	}
	x3_0 = t0;
	let mut t9 = Z2;
	let t10: R<1> = R([vandq_u32(live[0], x0[0])]);
	let t11: R<1> = R([vbicq_u32(live[0], x0[0])]);
	if any(&t10) {
		let t12 = iota(x1i);
		let t13 = ix_on(t10, t12);
		let t14 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t13, 16);
		t9 = R(core::array::from_fn(|r| vbslq_u32(t10[0], t14[r], t9[r])));
	}
	if any(&t11) {
		let t15 = iota(x2i);
		let t16 = ix_on(t11, t15);
		let t17 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t16, 88);
		t9 = R(core::array::from_fn(|r| vbslq_u32(t11[0], t17[r], t9[r])));
	}
	x3_8 = t9;
	let mut t18 = [[0u8; 16]; 16];
	let t19 = core::mem::transmute::<R<2>, [u32; 32]>(x3_0);
	let t20 = core::mem::transmute::<R<2>, [u32; 32]>(x3_8);
	for j in 0..16 { (t18[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t19[16 + j] as u64) << 32 | t19[j] as u64); (t18[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t20[16 + j] as u64) << 32 | t20[j] as u64) as i64); }
	for j in 0..16 { { res[j] = (((t18.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `key_cols`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i051c5544fdb829b0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut x3: u32 = 0;
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = splat64(0u64);
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let mut x0_j: *const u8 = ((t3[16 + j] as u64) << 32 | t3[j] as u64) as usize as *const u8;
				let t4 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut x1_j: u32 = t4[j];
				let t5 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
				let mut x2_j: u64 = (t5[16 + j] as u64) << 32 | t5[j] as u64;
				let mut x3_j: u32 = x3;
				loop {
					if !(x3_j < x1_j) { break; }
					x2_j = x2_j | ((x0_j.wrapping_add((48u32.wrapping_add(x3_j) as u64) as usize) as *const u8).read_unaligned() as u64).wrapping_shl((4u32.wrapping_mul(x3_j) as u64) as u32);
					let t6 = x3_j;
					x3_j = x3_j.wrapping_add(1u32);
				}
				let mut t7 = words2(x2);
				t7[j] = x2_j as u32;
				t7[16 + j] = (x2_j as u64 >> 32) as u32;
				x2 = regs2(t7);
			}
			break;
		}
		let t8 = splat(x3);
		let t9: R<1> = R([vcltq_u32(t8[0], x1[0])]);
		t0 = R([vandq_u32(t0[0], t9[0])]);
		if !any(&t0) { break; }
		let t10 = x0 + splat64(48u32.wrapping_add(x3) as u64);
		let t11 = lda_u8(t10, t0);
		let t12: R<1> = R([t11[0]]);
		let t13 = shl64(cat_w(t12, Z1), (4u32.wrapping_mul(x3) as u64) as u32);
		let t14 = x2 | t13;
		x2 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t14[r], x2[r])));
		let t15: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t16 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = x2;
	return res;
}

/// `house_header_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i052973647f574a32(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i07c9c1b771c1a842(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<1>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 16];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
					t6 = R([vmvnq_u32(t7[0])]);
				}
				x10 = t6;
				let t12: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z1;
				let t14: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t15: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t14) {
					let t16: R<1>;
					let t17 = bits(&t14);
					if t17.count_ones() <= 2 {
						let mut t18 = [0u32; 16];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = if4d426973962cfca(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = if4d426973962cfca(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					i64171258a33c2bed(l, lid0, x8, x3, t31[j]);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t34 = bits(&live);
			let mut t35 = t34;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `probe_none`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0533ed96cd310afb(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> [[u8; 200]; 16] {
	let mut x2 = [[0u8; 200]; 16];
	let mut live = k;
	let mut res: [[u8; 200]; 16] = [[0u8; 200]; 16];
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1 = words1(t0);
	stj_u64(live, x0, |j| ((x2.as_mut_ptr() as *const u8) as *mut u8).add(t1[j] as usize * 200));
	let t2 = words1(t0);
	stj_u32(live, x1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(140u64 as usize) as *mut u8).add(t2[j] as usize * 200));
	let t3 = splat(4294967295u32);
	let t4 = words1(t0);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(144u64 as usize) as *mut u8).add(t4[j] as usize * 200));
	let t5 = words1(t0);
	stj_u32(live, x1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(148u64 as usize) as *mut u8).add(t5[j] as usize * 200));
	let t6 = Z1;
	let t7 = words1(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t7[j] as usize * 200));
	let t8 = splat(2u32);
	let t9 = words1(t0);
	stj_u32(live, t8, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(152u64 as usize) as *mut u8).add(t9[j] as usize * 200));
	let t10 = words1(t0);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(156u64 as usize) as *mut u8).add(t10[j] as usize * 200));
	let t11 = words1(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(160u64 as usize) as *mut u8).add(t11[j] as usize * 200));
	let t12 = words1(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(164u64 as usize) as *mut u8).add(t12[j] as usize * 200));
	let t13 = words1(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(168u64 as usize) as *mut u8).add(t13[j] as usize * 200));
	let t14 = words1(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(172u64 as usize) as *mut u8).add(t14[j] as usize * 200));
	let t15 = splat64(0u64);
	let t16 = words1(t0);
	stj_u64(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(176u64 as usize) as *mut u8).add(t16[j] as usize * 200));
	let t17 = words1(t0);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *mut u8).add(t17[j] as usize * 200));
	let t18 = splat64(0i64 as u64);
	let t19 = words1(t0);
	stj_u64(live, t18, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(192u64 as usize) as *mut u8).add(t19[j] as usize * 200));
	let t20 = words1(t0);
	stj_u64(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t20[j] as usize * 200));
	let t21 = words1(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(128u64 as usize) as *mut u8).add(t21[j] as usize * 200));
	let t22 = words1(t0);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(132u64 as usize) as *mut u8).add(t22[j] as usize * 200));
	let t23 = words1(t0);
	stj_u64(live, t18, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t23[j] as usize * 200));
	let t24 = words1(t0);
	stj_u64(live, t18, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t24[j] as usize * 200));
	let t25 = words1(t0);
	stj_u64(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t25[j] as usize * 200));
	let t26 = words1(t0);
	stj_u64(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(120u64 as usize) as *mut u8).add(t26[j] as usize * 200));
	for j in 0..16 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `member_kills`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i053493da2f9885b8(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = i8a6b9dccd7edd325(l, lid0, t5, x0b, x0i, x1b, x1i, x3);
		let t8 = splat(0i32 as u32);
		let t9: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t7[0]), vreinterpretq_s32_u32(t8[0]))]);
		let t10: R<1> = R([vshrq_n_u32::<31>(t9[0])]);
		t4 = R([vbslq_u32(t5[0], t10[0], t4[0])]);
	}
	if any(&t6) {
		let t11 = idbd867a245bca7d3(l, lid0, t6, x0b, x0i, x2, x3);
		let t12: R<1> = R([vshrq_n_u32::<31>(t11[0])]);
		t4 = R([vbslq_u32(t6[0], t12[0], t4[0])]);
	}
	res = R([vtstq_u32(t4[0], t4[0])]);
	return res;
}

/// `chunks_hold`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0574360066bd113d(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u64 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x2 = x0.checked_div(4u32).unwrap_or(0);
	let t0 = ib4bfce1b1ede9047(l, lid0, live, x0, x1);
	res = 1u64.wrapping_shl((x2 as u64) as u32).wrapping_sub(1u64).wrapping_shl((x1 as u64) as u32).wrapping_add((x0.checked_rem(4u32).unwrap_or(0) as u64).wrapping_mul(t0));
	return res;
}

/// `probe_of_words`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i05c227ecb452104f(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: R<1>, x2: *const u8, x3: R<1>, x4: R<1>) -> [[u8; 200]; 16] {
	let mut x5 = [[0u8; 200]; 16];
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 200]; 16] = [[0u8; 200]; 16];
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = i0533ed96cd310afb(l, lid0, live, t0, x1);
	let t2 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t2[j] != 0 { core::ptr::copy(((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
	let t3 = iota(0u32);
	let t4 = words1(t3);
	stj_u32(live, x4, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t4[j] as usize * 200));
	let t5 = splat64(x2 as usize as u64);
	let t6 = words1(t3);
	stj_u64(live, t5, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t6[j] as usize * 200));
	let t7 = words1(t3);
	stj_u32(live, x3, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(132u64 as usize) as *mut u8).add(t7[j] as usize * 200));
	x6 = 0u32;
	let mut t8 = live;
	loop {
		let t9 = splat(x6);
		let t10: R<1> = R([vcltq_u32(t9[0], x4[0])]);
		t8 = R([vandq_u32(t8[0], t10[0])]);
		if !any(&t8) { break; }
		let t11 = ix_on(t8, t3);
		let t12 = ld_u64((x5.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *const u8, t11, 200);
		let t13 = t12 | splat64((x6 as u64).wrapping_shl((4u32.wrapping_mul(x6) as u64) as u32));
		let t14 = words1(t3);
		stj_u64(t8, t13, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t14[j] as usize * 200));
		let t15: R<1> = R([vandq_u32(t8[0], live[0])]);
		let t16 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	for j in 0..16 { { res[j] = (((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `square_map_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i05c4c0f8f1915e02(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = (t0.wrapping_add(328usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `bloom_words`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i05d2dbd38ed457a9(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = x0.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
	x2 = 1u32;
	loop {
		if !(x2 < x1) { break; }
		x2 = x2.wrapping_mul(2u32);
	}
	res = x2;
	return res;
}

/// `clif_f16_get`.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i05d971dbe78ad06f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u64 = 0;
	let mut x7: u64 = 0;
	let mut live = k;
	let mut res = Z2;
	x4 = i1949ce74b563d1ed(l, lid0, live, x0, x1, x2);
	x5 = i232915115eac4db6(l, lid0, live, x0, x1, 1u32.wrapping_add(x2), x3.wrapping_shr(10u32 as u32));
	x6 = i23d466352d98c3fc(l, lid0, live, x4);
	let t0 = ifdf990ae77f4e02b(l, lid0, live, x0, x1, x5, (x3 & 1023u32).wrapping_mul(x4), 8u32);
	x7 = t0 & x6;
	let t1: R<2>;
	if ((x7) == (x6)) {
		let t2: R<2>;
		let t3 = bits(&live);
		let mut t4 = [0u32; 32];
		let mut t5 = t3;
		while t5 != 0 {
			let j = t5.trailing_zeros() as usize;
			t5 &= t5 - 1;
			let t6 = ibda2be0d5585d43e(l, lid0, x0, x1, x2.wrapping_add(1u32), x3);
			let t7: u64 = t6;
			t4[j] = t7 as u32;
			t4[16 + j] = (t7 >> 32) as u32;
		}
		t2 = core::mem::transmute::<[u32; 32], R<2>>(t4);
		t1 = t2;
	} else {
		t1 = splat64(x7);
	}
	res = t1;
	return res;
}

/// `k0_index_one`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i05da7e2a2e2a47e3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) {
	let mut x4 = [0u8; 16];
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x5 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	x2 = icdebbcf750390b4c(l, lid0, live, x0);
	x3 = i6a300a9cb5326aca(l, lid0, live, x0);
	if any(&live) { core::ptr::write_bytes((x4.as_mut_ptr() as *const u8) as *mut u8, 0, 16); }
	((x4.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(0u32);
	((x4.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(0u32);
	((x4.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(0u32);
	((x4.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(0u32);
	let t0 = ix_on(live, x1);
	let t1 = ld_u32(x0 as *const u8, t0, 1);
	let t2 = i20fdf11b68c7cc01(l, lid0, live, t1, 0u32, x4.as_mut_ptr() as *const u8);
	let t3 = splat(x2.wrapping_sub(1u32));
	x5 = R([vandq_u32(t2[0], t3[0])]);
	let mut t4 = live;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t4 = R([vandq_u32(t4[0], t5[0])]);
		if !any(&t4) { break; }
		let t6 = splat(4u32);
		let t7: R<1> = R([vmulq_u32(t6[0], x5[0])]);
		let t8: R<1> = R([t7[0]]);
		let t9 = splat64(x0.wrapping_add((x3 as u64) as usize) as usize as u64) + cat_w(t8, Z1);
		let t10 = cat_w(lo(t9), hi(t9));
		let t11 = Z1;
		let t12 = i7de927e637aaac8c(l, lid0, t4, t10, t11, x1);
		let t13: R<1> = R([vceqq_u32(t12[0], t11[0])]);
		let t14: R<1> = R([vandq_u32(t4[0], t13[0])]);
		{
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		let t15: R<1> = R([vandq_u32(t4[0], live[0])]);
		let t16 = splat(1u32);
		let t17: R<1> = R([vaddq_u32(x5[0], t16[0])]);
		let t18 = splat(x2.wrapping_sub(1u32));
		x5 = R([vandq_u32(t17[0], t18[0])]);
		t4 = R([vandq_u32(t4[0], live[0])]);
	}
}

/// `k0_pass_scan_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i061bd83fd2f3be87(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `desc_row`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i063dfadfd87d1465(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> *const u8 {
	let mut x2: u32 = 0;
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	x2 = (x0 as *const u32).read_unaligned();
	x3 = x0.wrapping_add(8usize);
	x4 = 0u32;
	x5 = x2;
	loop {
		if !(x4 < x5) { break; }
		x6 = x4.wrapping_add(x5).checked_div(2u32).unwrap_or(0);
		if (((x3.wrapping_add((((x6) as u64)).wrapping_mul(32u64) as usize) as *const u32).read_unaligned()) < (x1)) {
			x4 = x6.wrapping_add(1u32);
		} else {
			x5 = x6;
		}
	}
	let mut t0: bool = x4 < x2;
	if t0 {
		t0 = (x3.wrapping_add((x4 as u64).wrapping_mul(32u64) as usize) as *const u32).read_unaligned() == x1;
	}
	let t1: *const u8;
	if t0 {
		t1 = x3.wrapping_add((x4 as u64).wrapping_mul(32u64) as usize);
	} else {
		t1 = 0u64 as u64 as usize as *const u8;
	}
	res = t1;
	return res;
}

/// `wv_down`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i066d6fc16acea1fd(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	res = x0 != 6u32;
	return res;
}

/// `phase_seal`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0695b21d57337786(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8) {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x4 = (a0.wrapping_add(8usize) as *const u32).read_unaligned();
	x5 = 0u32;
	x6 = 0u32;
	if ((x4) == (0u32)) {
		let t0 = ide03f4a4ce2de1df(l, lid0, live, x0, x2);
		x5 = i089732c819d78a5d(l, lid0, live, t0.as_ptr());
		let t1 = i5f24ed675e925d7d(l, lid0, live, x2);
		x6 = iae1f517d99912b43(l, lid0, live, x2, t1);
		(x2.wrapping_add(360usize) as *mut u32).write_unaligned(x5);
		(x2.wrapping_add(364usize) as *mut u32).write_unaligned(x6);
		let t2 = ib8f6ffb1bfcd4b89(l, lid0, live, x2);
		let t3 = iae1f517d99912b43(l, lid0, live, x2, t2);
		(x2.wrapping_add(368usize) as *mut u32).write_unaligned(t3);
		(x2.wrapping_add(376usize) as *mut u64).write_unaligned((a0.wrapping_add(40usize) as *const u64).read_unaligned());
		let t4: u64;
		if ((a1) != (4294967295u32)) {
			let t5 = i23fa898e87babca6(l, lid0, live, a2, a1);
			t4 = (t5.wrapping_add(384usize) as *const u64).read_unaligned();
		} else {
			t4 = 0u64;
		}
		(x2.wrapping_add(384usize) as *mut u64).write_unaligned((a0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(t4));
		(x2.wrapping_add(332usize) as *mut u32).write_unaligned(2u32);
	}
	if ((x3) == (((0u64) as u64 as usize as *const u8))) {
		return;
	}
	(x3.wrapping_add(320usize) as *mut u64).write_unaligned(56u64);
	(x3.wrapping_add(328usize) as *mut u64).write_unaligned(x4 as u64);
	let t6 = i31094903b6b44f74(l, lid0, live, x1);
	(x3.wrapping_add(336usize) as *mut u64).write_unaligned(t6 as u64);
	(x3.wrapping_add(344usize) as *mut u64).write_unaligned(x5 as u64);
	(x3.wrapping_add(352usize) as *mut u64).write_unaligned(x6 as u64);
	let t7: u32;
	if ((x4) == (0u32)) {
		t7 = ie1516f91b8819a19(l, lid0, live, a2, a1, x5.wrapping_add(x6));
	} else {
		t7 = 0u32;
	}
	(x3.wrapping_add(360usize) as *mut u64).write_unaligned(t7 as u64);
	let t8 = idb16c44b2d552bb4(l, lid0, live, a3);
	(x3.wrapping_add(368usize) as *mut u64).write_unaligned(t8 as u64);
}

/// `i128_sub`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06f9887af9339b8b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> [u8; 16] {
    let a0: u64 = (x0 as *const u64).read_unaligned();
    let a1: u64 = (x1 as *const u64).read_unaligned();
    let a2: i64 = (x0.wrapping_add(8usize) as *const i64).read_unaligned();
    let a3: i64 = (x1.wrapping_add(8usize) as *const i64).read_unaligned();
	let mut x2_0: u64 = 0;
	let mut x2_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x2_0 = a0.wrapping_sub(a1);
	let t0: u32;
	if ((a0) < (a1)) {
		t0 = 1u32;
	} else {
		t0 = 0u32;
	}
	x2_8 = (a2 as u64).wrapping_sub(a3 as u64).wrapping_sub(t0 as u64) as i64;
	let mut t1 = [0u8; 16];
	(t1.as_mut_ptr().add(0) as *mut u64).write_unaligned(x2_0);
	(t1.as_mut_ptr().add(8) as *mut i64).write_unaligned(x2_8);
	res = (t1.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `ukl_fence_device`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i072aa7279677628a(l: &Launch, lid0: u32, k: R<1>) {
	let mut live = k;
	core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
}

/// `chains_names_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0747111b4d381840(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x23: u32 = 0;
	let [mut x16, mut x18, mut x22] = [Z1; 3];
	let mut live = splat(u32::MAX);
	x8 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i3582eea3a10c77e6(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(16u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 16];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
		} else {
			let t10 = i43961c6d73e6846f(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = R([vbslq_u32(t3[0], t5[0], t4[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = i2854445ffed4a333(l, lid0, live, t11);
		x14 = 0u32;
		loop {
			if !(x14 < 28u32) { break; }
			let t13 = ic639b04a99bb38ef(l, lid0, live, x12);
			let t14 = i7a65648a5ac5d0ec(l, lid0, live, x12, t13.wrapping_sub(28u32).wrapping_add(x14));
			let t15 = id904b0eabc6f9da6(l, lid0, live, t14.as_ptr());
			x16 = ie42dc137d1351151(l, lid0, live, t12.as_ptr(), t14.as_ptr(), t15);
			let t16 = splat(4294967295u32);
			let t17: R<1> = R([vceqq_u32(x16[0], t16[0])]);
			let mut t18 = Z1;
			let t19: R<1> = R([vandq_u32(live[0], t17[0])]);
			let t20: R<1> = R([vbicq_u32(live[0], t17[0])]);
			{
				let t21 = Z1;
				t18 = R([vbslq_u32(t19[0], t21[0], t18[0])]);
			}
			{
				t18 = R([vbslq_u32(t20[0], x16[0], t18[0])]);
			}
			let t22 = bits(&live);
			if t22 != 0 {
			    let j = 31 - t22.leading_zeros() as usize;
			    (x11.wrapping_add((320u32.wrapping_add(4u32.wrapping_mul(x14)) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t18)[j]);
			}
			let t23 = x14;
			x14 = x14.wrapping_add(1u32);
		}
		x17 = 0u32;
		loop {
			if !(x17 < 156u32) { break; }
			let t24 = splat(4294967295u32);
			x18 = t24;
			let mut t25: bool = x17 != 0u32;
			if t25 {
				t25 = x17 != 111u32;
			}
			if t25 {
				let t26: u32;
				if ((x17) < (111u32)) {
					t26 = x17.wrapping_sub(1u32);
				} else {
					t26 = x17.wrapping_sub(2u32);
				}
				let t27 = i7a65648a5ac5d0ec(l, lid0, live, x12, t26);
				let t28 = id904b0eabc6f9da6(l, lid0, live, t27.as_ptr());
				x18 = ie42dc137d1351151(l, lid0, live, t12.as_ptr(), t27.as_ptr(), t28);
			}
			let t29: R<1> = R([vceqq_u32(x18[0], t24[0])]);
			let mut t30 = Z1;
			let t31: R<1> = R([vandq_u32(live[0], t29[0])]);
			let t32: R<1> = R([vbicq_u32(live[0], t29[0])]);
			{
				let t33 = Z1;
				t30 = R([vbslq_u32(t31[0], t33[0], t30[0])]);
			}
			{
				t30 = R([vbslq_u32(t32[0], x18[0], t30[0])]);
			}
			let t34 = bits(&live);
			if t34 != 0 {
			    let j = 31 - t34.leading_zeros() as usize;
			    (x11.wrapping_add((576u32.wrapping_add(4u32.wrapping_mul(x17)) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t30)[j]);
			}
			let t35 = x17;
			x17 = x17.wrapping_add(1u32);
		}
		x20 = 0u32;
		loop {
			if !(x20 < 85u32) { break; }
			let t36 = ic639b04a99bb38ef(l, lid0, live, x12);
			let t37 = i7a65648a5ac5d0ec(l, lid0, live, x12, t36.wrapping_sub(28u32).wrapping_sub(85u32).wrapping_add(x20));
			let t38 = id904b0eabc6f9da6(l, lid0, live, t37.as_ptr());
			x22 = ie42dc137d1351151(l, lid0, live, t12.as_ptr(), t37.as_ptr(), t38);
			let t39 = splat(4294967295u32);
			let t40: R<1> = R([vceqq_u32(x22[0], t39[0])]);
			let mut t41 = Z1;
			let t42: R<1> = R([vandq_u32(live[0], t40[0])]);
			let t43: R<1> = R([vbicq_u32(live[0], t40[0])]);
			{
				let t44 = Z1;
				t41 = R([vbslq_u32(t42[0], t44[0], t41[0])]);
			}
			{
				t41 = R([vbslq_u32(t43[0], x22[0], t41[0])]);
			}
			let t45 = bits(&live);
			if t45 != 0 {
			    let j = 31 - t45.leading_zeros() as usize;
			    (x11.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x20)) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t41)[j]);
			}
			x23 = 0u32;
			loop {
				if !(x23 < 3u32) { break; }
				let t46 = ic23796f2525c91f5(l, lid0, live, x12);
				(x11.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x20)).wrapping_add(4u32).wrapping_add(4u32.wrapping_mul(x23)) as u64) as usize) as *mut u32).write_unaligned((x12.wrapping_add((t46.wrapping_add(4u32.wrapping_mul(3u32.wrapping_mul(x20).wrapping_add(x23))) as u64) as usize) as *const u32).read_unaligned());
				let t47 = x23;
				x23 = x23.wrapping_add(1u32);
			}
			let t48 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		(x11.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(472usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(476usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(480usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(496usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(500usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(508usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(512usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(520usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(528usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(536usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(540usize) as *mut u32).write_unaligned(0u32);
	}
}

/// `atoms_find`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0753fb3ec8eec136(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u64) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = ib4824771414547f4(l, lid0, live, x0, 0u32);
	let t0 = ib4824771414547f4(l, lid0, live, x0, 32u32);
	x4 = x3.wrapping_add(t0);
	x5 = ib4824771414547f4(l, lid0, live, x0, 48u32);
	x6 = if4f8b1f886891105(l, lid0, live, x0, 80u32, 8u32);
	x7 = x2.wrapping_shr(32u64 as u32) as u32;
	x8 = (x2 as u32) & x5;
	let mut t1 = live;
	loop {
		let t2 = splat(if true { u32::MAX } else { 0 });
		t1 = R([vandq_u32(t1[0], t2[0])]);
		if !any(&t1) { break; }
		x9 = (a0.wrapping_add((x6.wrapping_add(8u32.wrapping_mul(x8)) as u64) as usize) as *const u32).read_unaligned();
		if ((x9) == (0u32)) {
			let t3 = splat(4294967295u32);
			res = R([vbslq_u32(t1[0], t3[0], res[0])]);
			live = R([vbicq_u32(live[0], t1[0])]);
		}
		let t4: R<1> = R([vandq_u32(t1[0], live[0])]);
		if any(&t4) {
			x10 = x9.wrapping_sub(1u32);
			let mut t5: bool = (a0.wrapping_add((x6.wrapping_add(8u32.wrapping_mul(x8)).wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() == x7;
			if t5 {
				t5 = x10 >= x3;
			}
			let mut t6: bool = t5;
			if t6 {
				t6 = x10 < x4;
			}
			let mut t7 = splat(if t6 { u32::MAX } else { 0 });
			if (t6) {
				let t8: R<1>;
				let t9 = bits(&t4);
				if t9.count_ones() <= 2 {
					let mut t10 = [0u32; 16];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i6b99e02ee02ffd4b(l, lid0, splat(u32::MAX), x0, x10.wrapping_sub(x3), x1);
						t10[j] = vgetq_lane_u32::<0>(t12[0]);
					}
					t8 = core::mem::transmute::<[u32; 16], R<1>>(t10);
				} else {
					t8 = i6b99e02ee02ffd4b(l, lid0, t4, x0, x10.wrapping_sub(x3), x1);
				}
				t7 = t8;
			}
			let t13: R<1> = R([vandq_u32(t4[0], t7[0])]);
			{
				let t14 = splat(x10);
				res = R([vbslq_u32(t13[0], t14[0], res[0])]);
				live = R([vbicq_u32(live[0], t13[0])]);
			}
		}
		let t15: R<1> = R([vandq_u32(t1[0], live[0])]);
		x8 = x8.wrapping_add(1u32) & x5;
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	res
}

/// `consolidate_rowsout_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i078400201b850ad1(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let mut live = splat(u32::MAX);
	x8 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i3582eea3a10c77e6(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(16u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 16];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
		} else {
			let t10 = i43961c6d73e6846f(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = R([vbslq_u32(t3[0], t5[0], t4[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t11 = id6527c2488aacb83(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = i9f1df5d194b99a0f(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ib27b4457c0149f1e(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = iafa774092d0910a3(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t21: R<1> = R([vcltq_u32(t0[0], t20[0])]);
		let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
		if any(&t22) {
			i3e93f71084c39c72(l, lid0, t22, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
			i81b393a1e23a1b1a(l, lid0, t22, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
		}
		let t23 = i73380b2fb1bbd127(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t24 = ix_on(live, t13);
		let t25 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t24, 216);
		let t26 = i73380b2fb1bbd127(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t13);
		let t28 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t27, 216);
		let t29: R<1> = R([vaddq_u32(t25[0], t28[0])]);
		let t30 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t31: R<1> = R([vmulq_u32(t29[0], t30[0])]);
		let t32: R<1> = R([vcltq_u32(t0[0], t31[0])]);
		let t33: R<1> = R([vandq_u32(live[0], t32[0])]);
		if any(&t33) {
			let t34 = i99f166f8ee1450ae(l, lid0, t33, t11.as_ptr() as *const u8, 0u32, x13);
			if4352c63d71c10da(l, lid0, t33, x13, t19.as_ptr() as *const u8, 0u32, t34.as_ptr() as *const u8, 0u32, x10);
		}
		let t35 = ix_on(live, t13);
		let t36 = ld_u64((t11.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t35, 48);
		let t37 = i74984a7de449e320(l, lid0, live, t36);
		let t38 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t39 = i385733f61a2e9b05(l, lid0, live, t38);
		let t40: R<1> = R([vmulq_u32(t37[0], t39[0])]);
		let t41: R<1> = R([vcltq_u32(t0[0], t40[0])]);
		let t42: R<1> = R([vandq_u32(live[0], t41[0])]);
		if any(&t42) {
			let t43 = i99f166f8ee1450ae(l, lid0, t42, t11.as_ptr() as *const u8, 0u32, x13);
			let t44 = bits(&t42);
			if t44.count_ones() <= 2 {
				let mut t45 = t44;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46: *const u8 = ((t11.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
					let t47: *const u8 = ((t43.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(312));
					ib772f7f6ddff1bdd(l, lid0, t46, x13, t47, x10.wrapping_add(j as u32));
				}
			} else {
				i791a63b696bb1918(l, lid0, t42, t11.as_ptr() as *const u8, 0u32, x13, t43.as_ptr() as *const u8, 0u32, x10);
			}
		}
	}
}

/// `delta_work_reset`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i07c9c1b771c1a842(l: &Launch, lid0: u32, arg0: *const u8) {
	let mut x1: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	x1 = i3190d2aeec91e013(l, lid0, splat(u32::MAX), arg0);
	if ((x1) != (((0u64) as u64 as usize as *const u8))) {
		(x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
		(x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
		(x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
	}
}

/// `wv_proposed`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i07d5767124b4c918(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<2>, x4: R<1>) -> R<1> {
	let mut x13 = [[0u8; 200]; 16];
	let mut x8: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x11, mut x12, mut x14] = [Z1; 8];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 120);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x2);
	x5 = id498eff907f92423(l, lid0, live, t2, t5);
	let t6 = ix_on(live, t0);
	let t7 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t6, 120);
	x6 = i4e7f85ed6c92bde8(l, lid0, live, t7, x2);
	let t8 = Z1;
	x7 = t8;
	let t9 = ix_on(live, t0);
	let t10 = ld_u64(x0b as *const u8, t9, 120);
	let t11 = ix_on(live, t0);
	let t12 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t11, 120);
	let t13 = ix_on(live, t0);
	let t14 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 120);
	let t15 = ix_on(live, t0);
	let t16 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t15, 120);
	let t17 = ix_on(live, t0);
	let t18 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t17, 120);
	let t19 = ix_on(live, t0);
	let t20 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t19, 120);
	let t21 = iad5df55d7c5124bd(l, lid0, live, t20, x1);
	let t22 = splat(4294967295u32);
	let t23 = i801c678f97a6cd5d(l, lid0, live, t10, t12, t14, t16, t18, x0b.wrapping_add(40u64 as usize), x0i, t21, t22, t8, t8, t8, t22);
	let t24 = ix_on(live, t0);
	let t25 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t24, 120);
	let t26 = ix_on(live, t0);
	let t27 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t26, 120);
	let t28 = ix_on(live, t0);
	let t29 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t28, 120);
	let t30 = splat(2u32);
	let t31 = i5eb6b67aede8ef98(l, lid0, live, t27, t29, t30);
	let t32: R<1> = R([t31[0]]);
	let t33 = t25 + cat_w(t32, Z1);
	let t34 = lda_u32(t33, live);
	x9 = i8a70d4d3166e613b(l, lid0, live, t23.as_ptr() as *const u8, 0u32, x5, x6, t34);
	let t35: R<1> = R([vceqq_u32(x9[0], t22[0])]);
	let t36: R<1> = R([vandq_u32(live[0], t35[0])]);
	{
		res = R([vbslq_u32(t36[0], t8[0], res[0])]);
		live = R([vbicq_u32(live[0], t36[0])]);
	}
	if any(&live) {
		let t37 = splat(4u32);
		x10 = R([vceqq_u32(x6[0], t37[0])]);
		let t38 = ix_on(live, t0);
		let t39 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t38, 120);
		let t40: R<1>;
		let t41 = bits(&live);
		if t41.count_ones() <= 2 {
			let t42 = core::mem::transmute::<R<2>, [u32; 32]>(t39);
			let t43 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
			let mut t44 = [0u32; 16];
			let mut t45 = t41;
			while t45 != 0 {
				let j = t45.trailing_zeros() as usize;
				t45 &= t45 - 1;
				let t46 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t42[16 + j] as u64) << 32 | t42[j] as u64) as usize as *const u8, t43[j], 2u32);
				t44[j] = t46;
			}
			t40 = core::mem::transmute::<[u32; 16], R<1>>(t44);
		} else {
			t40 = i5fc9e3d704c246fd(l, lid0, live, t39, x5, 2u32);
		}
		x11 = t40;
		let t47: R<1> = R([vceqq_u32(x11[0], t22[0])]);
		let t48: R<1> = R([vandq_u32(x10[0], t47[0])]);
		let t49: R<1> = R([vandq_u32(live[0], t48[0])]);
		{
			res = R([vbslq_u32(t49[0], t8[0], res[0])]);
			live = R([vbicq_u32(live[0], t49[0])]);
		}
		if any(&live) {
			let mut t50 = Z1;
			let t51: R<1> = R([vandq_u32(live[0], x10[0])]);
			let t52: R<1> = R([vbicq_u32(live[0], x10[0])]);
			if any(&t51) {
				let t53 = ix_on(t51, t0);
				let t54 = ld_u64(x0b as *const u8, t53, 120);
				let t55: R<1>;
				let t56 = bits(&t51);
				if t56.count_ones() <= 2 {
					let t57 = core::mem::transmute::<R<2>, [u32; 32]>(t54);
					let t58 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
					let mut t59 = [0u32; 16];
					let mut t60 = t56;
					while t60 != 0 {
						let j = t60.trailing_zeros() as usize;
						t60 &= t60 - 1;
						let t61 = ia7bc528bb6d1a2df(l, lid0, splat(u32::MAX), ((t57[16 + j] as u64) << 32 | t57[j] as u64) as usize as *const u8, t58[j]);
						t59[j] = vgetq_lane_u32::<0>(t61[0]);
					}
					t55 = core::mem::transmute::<[u32; 16], R<1>>(t59);
				} else {
					t55 = idd596da06f27e3b6(l, lid0, t51, t54, x11);
				}
				t50 = R([vbslq_u32(t51[0], t55[0], t50[0])]);
			}
			{
				t50 = R([vbslq_u32(t52[0], t8[0], t50[0])]);
			}
			x12 = t50;
			let t62 = i861f67044e2d94cb(l, lid0, live, t23.as_ptr() as *const u8, 0u32, x2, x5, x9);
			let t63 = core::mem::transmute::<R<1>, [u32; 16]>(live);
			for j in 0..16 { if t63[j] != 0 { core::ptr::copy(((t62.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
			x14 = i22b83cefbc4407b8(l, lid0, live, x13.as_mut_ptr() as *const u8, 0u32);
			let mut t64 = live;
			loop {
				let t65: R<1> = R([vcneq_u32(x14[0], t22[0])]);
				t64 = R([vandq_u32(t64[0], t65[0])]);
				if !any(&t64) { break; }
				let mut t66 = Z1;
				let t67: R<1> = R([vandq_u32(t64[0], x10[0])]);
				let mut t68: R<1> = x10;
				if any(&t67) {
					let t69: R<1> = R([vcgeq_u32(x14[0], x12[0])]);
					let t70: R<1> = R([vbicq_u32(t67[0], t69[0])]);
					let mut t71: R<1> = t69;
					if any(&t70) {
						let t72 = ix_on(t70, t0);
						let t73 = ld_u64(x0b as *const u8, t72, 120);
						let t74 = idc6e3863b9722f4b(l, lid0, t70, t73, x11, x14);
						let t75: R<1> = R([vmvnq_u32(t74[0])]);
						t71 = R([vbslq_u32(t70[0], t75[0], t71[0])]);
					}
					t68 = R([vbslq_u32(t67[0], t71[0], t68[0])]);
				}
				let t76: R<1> = R([vandq_u32(t64[0], t68[0])]);
				if any(&t76) {
					t66 = R([vorrq_u32(t66[0], t76[0])]);
				}
				let t77: R<1> = R([vbicq_u32(vandq_u32(t64[0], live[0]), t66[0])]);
				if any(&t77) {
					let t78 = if8bdebeead5bcd2f(l, lid0, t77, t23.as_ptr() as *const u8, 0u32, x2, x5, x9, x14);
					let t79: R<1> = R([vmvnq_u32(t78[0])]);
					let t80: R<1> = R([vandq_u32(t77[0], t79[0])]);
					if any(&t80) {
						t66 = R([vorrq_u32(t66[0], t80[0])]);
					}
					let t81: R<1> = R([vbicq_u32(vandq_u32(t77[0], live[0]), t66[0])]);
					if any(&t81) {
						let t82 = ix_on(t81, t0);
						let t83 = ld_u64(x0b as *const u8, t82, 120);
						let t84 = ix_on(t81, t0);
						let t85 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t84, 120);
						let t86 = ix_on(t81, t0);
						let t87 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t86, 120);
						let t88 = ix_on(t81, t0);
						let t89 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t88, 120);
						let t90 = ix_on(t81, t0);
						let t91 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t90, 120);
						let t92 = ix_on(t81, t0);
						let t93 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t92, 120);
						let t94: R<1>;
						let t95 = bits(&t81);
						if t95.count_ones() <= 2 {
							let t96 = core::mem::transmute::<R<2>, [u32; 32]>(t93);
							let t97 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
							let mut t98 = [0u32; 16];
							let mut t99 = t95;
							while t99 != 0 {
								let j = t99.trailing_zeros() as usize;
								t99 &= t99 - 1;
								let t100 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), ((t96[16 + j] as u64) << 32 | t96[j] as u64) as usize as *const u8, t97[j]);
								t98[j] = t100;
							}
							t94 = core::mem::transmute::<[u32; 16], R<1>>(t98);
						} else {
							t94 = iad5df55d7c5124bd(l, lid0, t81, t93, x1);
						}
						let t101 = i801c678f97a6cd5d(l, lid0, t81, t83, t85, t87, t89, t91, x0b.wrapping_add(40u64 as usize), x0i, t22, x2, x5, x9, x14, t94);
						let t102: R<1> = R([vaddq_u32(x4[0], x7[0])]);
						let t103 = i56343fcb91acea6c(l, lid0, t81, t101.as_ptr() as *const u8, 0u32, x1, 0i32 != 0, x3, t102);
						let t104: R<1> = R([vaddq_u32(x7[0], t103[0])]);
						x7 = R([vbslq_u32(t81[0], t104[0], x7[0])]);
					}
				}
				let t105: R<1> = R([vandq_u32(t64[0], live[0])]);
				let t106 = i22b83cefbc4407b8(l, lid0, t105, x13.as_mut_ptr() as *const u8, 0u32);
				x14 = R([vbslq_u32(t105[0], t106[0], x14[0])]);
			}
			res = R([vbslq_u32(live[0], x7[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `rr_tape_u32`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0802e85d949ee57f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u64) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(x1);
	res = lda_u32(t0, live);
	return res;
}

/// `clif_rel_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08049516ad3b5730(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<1>, x3: R<1>, x4: u64) -> R<2> {
	let mut x5: u32 = 0;
	let mut x8: u32 = 0;
	let mut x16: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x6, mut x7, mut x10, mut x11, mut x12, mut x15, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36, mut x39, mut x40] = [Z1; 27];
	let [mut x9, mut x13, mut x14, mut x25, mut x37, mut x38, mut x42, mut x43] = [Z2; 8];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x5 = 0u32;
	let t0 = Z1;
	x6 = t0;
	x7 = t0;
	x8 = 0u32;
	let t1 = splat64(0u64);
	x9 = t1;
	x10 = t0;
	x11 = t0;
	x12 = t0;
	x13 = t1;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4 as u32;
	let t2 = x0 + splat64(x5.wrapping_add(144u32) as u64);
	x14 = lda_u64(t2, live);
	let t3 = ne64(x14, splat64(0u64));
	x15 = R([vshrq_n_u32::<31>(t3[0])]);
	let t4 = splat(0i32 as u32);
	let t5: R<1> = R([vcneq_u32(x15[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t6) {
		x16 = x5;
		x10 = splat(x16);
		let mut t7 = t6;
		let mut t8 = Z1;
		loop {
			let t9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			t7 = R([vandq_u32(vbicq_u32(t7[0], t8[0]), t9[0])]);
			if !any(&t7) { break; }
			let mut t10 = Z1;
			let t11 = splat(8u32);
			let t12: R<1> = R([vaddq_u32(x10[0], t11[0])]);
			let t13: R<1> = R([t12[0]]);
			let t14 = x0 + cat_w(t13, Z1);
			x17 = lda_u32(t14, t7);
			let t15 = splat(144u32);
			let t16: R<1> = R([vaddq_u32(x10[0], t15[0])]);
			let t17: R<1> = R([t16[0]]);
			let t18 = x0 + cat_w(t17, Z1);
			x13 = lda_u64(t18, t7);
			let t19: R<1> = R([vcltq_u32(x6[0], x17[0])]);
			x18 = R([vshrq_n_u32::<31>(t19[0])]);
			let t20 = ne64(x13, splat64(0u64));
			x19 = R([vshrq_n_u32::<31>(t20[0])]);
			let t21: R<1> = R([vandq_u32(x18[0], x19[0])]);
			x20 = R([vandq_u32(t21[0], vdupq_n_u32(255))]);
			let t22: R<1> = R([vcneq_u32(x20[0], t4[0])]);
			let t23: R<1> = R([vandq_u32(t7[0], t22[0])]);
			if any(&t23) {
				let t24 = splat(4u32);
				let t25: R<1> = R([vaddq_u32(x10[0], t24[0])]);
				let t26: R<1> = R([t25[0]]);
				let t27 = x0 + cat_w(t26, Z1);
				x21 = lda_u32(t27, t23);
				let t28 = splat(64u32);
				x22 = R([vandq_u32(x21[0], t28[0])]);
				let t29: R<1> = R([vcneq_u32(x22[0], t0[0])]);
				let mut t30 = Z1;
				let t31: R<1> = R([vandq_u32(t23[0], t29[0])]);
				let t32: R<1> = R([vbicq_u32(t23[0], t29[0])]);
				{
					let t33 = splat(x8);
					t30 = R([vbslq_u32(t31[0], t33[0], t30[0])]);
				}
				{
					t30 = R([vbslq_u32(t32[0], x10[0], t30[0])]);
				}
				x23 = t30;
				let t34: R<1> = R([x13[0]]);
				x24 = R([vaddq_u32(x23[0], t34[0])]);
				let t35 = splat(152u32);
				let t36: R<1> = R([vaddq_u32(x10[0], t35[0])]);
				let t37: R<1> = R([t36[0]]);
				let t38 = x0 + cat_w(t37, Z1);
				x25 = lda_u64(t38, t23);
				let t39 = splat(160u32);
				let t40: R<1> = R([vaddq_u32(x10[0], t39[0])]);
				let t41: R<1> = R([t40[0]]);
				let t42 = x0 + cat_w(t41, Z1);
				x26 = lda_u32(t42, t23);
				let t43 = ne64(x25, splat64(0u64));
				x27 = R([vshrq_n_u32::<31>(t43[0])]);
				let t44: R<1> = R([vcltq_u32(x6[0], x26[0])]);
				x28 = R([vshrq_n_u32::<31>(t44[0])]);
				let t45: R<1> = R([vandq_u32(x27[0], x28[0])]);
				x29 = R([vandq_u32(t45[0], vdupq_n_u32(255))]);
				let t46: R<1> = R([x25[0]]);
				x30 = R([vaddq_u32(x10[0], t46[0])]);
				let t47: R<1> = R([vcneq_u32(x29[0], t4[0])]);
				let mut t48 = Z1;
				let t49: R<1> = R([vandq_u32(t23[0], t47[0])]);
				let t50: R<1> = R([vbicq_u32(t23[0], t47[0])]);
				{
					t48 = R([vbslq_u32(t49[0], x30[0], t48[0])]);
				}
				{
					t48 = R([vbslq_u32(t50[0], x24[0], t48[0])]);
				}
				x31 = t48;
				x32 = x31;
				x10 = R([vbslq_u32(t23[0], x32[0], x10[0])]);
				t10 = R([vorrq_u32(t10[0], t23[0])]);
			}
			let t51: R<1> = R([vbicq_u32(t7[0], t22[0])]);
			if any(&t51) {
				x33 = x10;
				x34 = x17;
				x11 = R([vbslq_u32(t51[0], x33[0], x11[0])]);
				x12 = R([vbslq_u32(t51[0], x34[0], x12[0])]);
				t8 = R([vorrq_u32(t8[0], t51[0])]);
			}
		}
		x35 = R([vsubq_u32(x6[0], x12[0])]);
		let t52 = splat(40u32);
		x36 = R([vaddq_u32(x11[0], t52[0])]);
		let t53: R<2>;
		let t54 = bits(&t6);
		if t54.count_ones() <= 2 {
			let t55 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t56 = core::mem::transmute::<R<1>, [u32; 16]>(x36);
			let t57 = core::mem::transmute::<R<1>, [u32; 16]>(x35);
			let t58 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
			let mut t59 = [0u32; 32];
			let mut t60 = t54;
			while t60 != 0 {
				let j = t60.trailing_zeros() as usize;
				t60 &= t60 - 1;
				let t61 = i5dc4dbab765c1694(l, lid0, splat(u32::MAX), ((t55[16 + j] as u64) << 32 | t55[j] as u64) as usize as *const u8, t56[j], t57[j], t58[j]);
				t59[j] = vgetq_lane_u32::<0>(t61[0]);
				t59[16 + j] = vgetq_lane_u32::<0>(t61[1]);
			}
			t53 = core::mem::transmute::<[u32; 32], R<2>>(t59);
		} else {
			t53 = if8d8ed746820873a(l, lid0, t6, x0, x36, x35, x7);
		}
		x37 = t53;
		x38 = x37;
		x9 = R(core::array::from_fn(|r| vbslq_u32(t6[0], x38[r], x9[r])));
	}
	let t62: R<1> = R([vbicq_u32(live[0], t5[0])]);
	if any(&t62) {
		let t63 = x0 + splat64(x5.wrapping_add(8u32) as u64);
		x39 = lda_u32(t63, t62);
		x40 = R([vsubq_u32(x6[0], x39[0])]);
		x41 = x5.wrapping_add(40u32);
		let t64: R<2>;
		let t65 = bits(&t62);
		if t65.count_ones() <= 2 {
			let t66 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t67 = core::mem::transmute::<R<1>, [u32; 16]>(x40);
			let t68 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
			let mut t69 = [0u32; 32];
			let mut t70 = t65;
			while t70 != 0 {
				let j = t70.trailing_zeros() as usize;
				t70 &= t70 - 1;
				let t71 = i5dc4dbab765c1694(l, lid0, splat(u32::MAX), ((t66[16 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, x41, t67[j], t68[j]);
				t69[j] = vgetq_lane_u32::<0>(t71[0]);
				t69[16 + j] = vgetq_lane_u32::<0>(t71[1]);
			}
			t64 = core::mem::transmute::<[u32; 32], R<2>>(t69);
		} else {
			let t72 = splat(x41);
			t64 = if8d8ed746820873a(l, lid0, t62, x0, t72, x40, x7);
		}
		x42 = t64;
		x43 = x42;
		x9 = R(core::array::from_fn(|r| vbslq_u32(t62[0], x43[r], x9[r])));
	}
	res = x9;
	return res;
}

/// `sk_labelled`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0811a12302195364(l: &Launch, lid0: u32, k: R<1>, x0: i64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 >= 0i64;
	if t0 {
		t0 = (x0 as u64) < 4294967296u64;
	}
	res = t0;
	return res;
}

/// `consolidate_count_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0826ebece4b979a7(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x16_0: *const u8 = core::ptr::null();
	let mut x16_24: u32 = 0;
	let mut x16_28: u32 = 0;
	let mut x16_32: u32 = 0;
	let mut x15_44: u32 = 0;
	let mut x22 = Z1;
	let mut live = splat(u32::MAX);
	x11 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x8);
	if ((x11) == (4294967295u32)) {
		return;
	}
	x12 = i3582eea3a10c77e6(l, lid0, arg5, x3, x11);
	arg1 = arg1.wrapping_add(((x11.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x11.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x13 = x8.wrapping_sub(x12);
	if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z1;
		let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<1>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 16];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
				t4 = t5;
			}
			let mut t10 = Z1;
			let t11: R<1> = R([vandq_u32(t3[0], t4[0])]);
			let t12: R<1> = R([vbicq_u32(t3[0], t4[0])]);
			{
				let t13 = splat(1u32);
				t10 = R([vbslq_u32(t11[0], t13[0], t10[0])]);
			}
			{
				t10 = R([vbslq_u32(t12[0], t1[0], t10[0])]);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = i25387e31e9d877d6(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	x15_44 = (t15.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t16, x15_44);
	x16_0 = (t17.as_ptr() as *const *const u8).read_unaligned();
	x16_24 = (t17.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
	x16_28 = (t17.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
	x16_32 = (t17.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = 0u32;
	x19 = 0u32;
	x20 = 0u32;
	loop {
		if !(x20 < 64u32) { break; }
		x21 = x9.wrapping_add(x13.wrapping_mul(64u32).wrapping_add(x20));
		let t18 = iota(x9.wrapping_add(x20));
		let t19 = splat(64u32);
		let t20: R<1> = R([vcltq_u32(t18[0], t19[0])]);
		let mut t21: R<1> = t20;
		if any(&t20) {
			let t22 = iota(x21);
			let t23 = splat(x15_44);
			let t24: R<1> = R([vcltq_u32(t22[0], t23[0])]);
			t21 = R([vbslq_u32(t20[0], t24[0], t21[0])]);
		}
		let mut t25 = Z1;
		let t26: R<1> = R([vmvnq_u32(t21[0])]);
		if any(&t21) {
			let t27: R<1>;
			if (4u32) == 4u32 && ((x21.wrapping_mul(4u32).wrapping_add(x16_24)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t21) {
				let t28 = (x16_0 as *const u8).add((x21.wrapping_mul(4u32).wrapping_add(x16_24) as usize) * 1);
				t27 = R(core::array::from_fn(|r| vld1q_u32((t28 as *const u32).add(16 * r))));
			} else {
				let mut t29 = Z1;
				if ((x21.wrapping_mul(4u32).wrapping_add(x16_24)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t21) {
					let t30 = (x16_0 as *const u8).add((x21.wrapping_mul(4u32).wrapping_add(x16_24) as usize) * 1);
					let t31 = (4u32 as usize) * 1;
					t29 = ldj_u32(|j| t30.add(j * t31) as *const u8);
				} else {
					let t32: R<1> = R([vmlaq_u32(vdupq_n_u32(x21.wrapping_mul(4u32).wrapping_add(x16_24)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
					let t33 = ix_on(t21, t32);
					t29 = ld_u32(x16_0 as *const u8, t33, 1);
				}
				t27 = t29;
			}
			t25 = R([vbslq_u32(t21[0], t27[0], t25[0])]);
		}
		{
			let t34 = splat(0i32 as u32);
			t25 = R([vbslq_u32(t26[0], t34[0], t25[0])]);
		}
		x22 = t25;
		let t35 = splat(0i32 as u32);
		let t36: R<1> = R([vcneq_u32(x22[0], t35[0])]);
		let mut t37 = Z1;
		let t38: R<1> = R([vmvnq_u32(t36[0])]);
		{
			let t39 = splat(1u32);
			t37 = R([vbslq_u32(t36[0], t39[0], t37[0])]);
		}
		{
			let t40 = Z1;
			t37 = R([vbslq_u32(t38[0], t40[0], t37[0])]);
		}
		let t41 = i1900aeba042390b3(l, lid0, splat(u32::MAX), t37, x9, x10, arg8);
		x18 = x18.wrapping_add(t41);
		let t42: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x22[0]), vreinterpretq_s32_u32(t35[0]))]);
		let mut t43 = Z1;
		let t44: R<1> = R([vmvnq_u32(t42[0])]);
		{
			let t45 = splat(1u32);
			t43 = R([vbslq_u32(t42[0], t45[0], t43[0])]);
		}
		{
			let t46 = Z1;
			t43 = R([vbslq_u32(t44[0], t46[0], t43[0])]);
		}
		let t47 = i1900aeba042390b3(l, lid0, splat(u32::MAX), t43, x9, x10, arg8);
		x19 = x19.wrapping_add(t47);
		x20 = x20.wrapping_add(x10);
	}
	if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
	} else {
		let t48 = iota(x9);
		let t49 = Z1;
		let t50: R<1> = R([vceqq_u32(t48[0], t49[0])]);
		let t51: R<1> = R([vandq_u32(live[0], t50[0])]);
		{
			if any(&t51) { (x16_0.wrapping_add((x16_28.wrapping_add(4u32.wrapping_mul(x13)) as u64) as usize) as *mut u32).write_unaligned(x18); }
			if any(&t51) { (x16_0.wrapping_add((x16_32.wrapping_add(4u32.wrapping_mul(x13)) as u64) as usize) as *mut u32).write_unaligned(x19); }
		}
	}
}

/// `wv_rfits`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08494b310ba62f4e(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x5 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x0i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 120);
		let t4: R<1>;
		let t5 = bits(&t0);
		if t5.count_ones() <= 2 {
			let t6 = core::mem::transmute::<R<2>, [u32; 32]>(t3);
			let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t8 = [0u32; 16];
			let mut t9 = t5;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t6[16 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, t7[j]);
				t8[j] = t10;
			}
			t4 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			t4 = i6b371e870e33c626(l, lid0, t0, t3, x1);
		}
		let t11 = splat(x4);
		let t12: R<1> = R([vcltq_u32(t11[0], t4[0])]);
		t0 = R([vandq_u32(t0[0], t12[0])]);
		if !any(&t0) { break; }
		let t13: R<1>;
		let t14 = bits(&t0);
		if t14.count_ones() <= 2 {
			let t15 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t16 = [0u32; 16];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t15[j], x4);
				t16[j] = t18;
			}
			t13 = core::mem::transmute::<[u32; 16], R<1>>(t16);
		} else {
			let t19 = splat(x4);
			t13 = i76407ef7fb0397e1(l, lid0, t0, x1, t19);
		}
		x5 = t13;
		let t20 = ix_on(t0, t1);
		let t21 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t20, 120);
		let t22: R<1> = R([x5[0]]);
		let t23 = t21 + cat_w(t22, Z1);
		let t24 = lda_u32(t23, t0);
		let t25 = splat(3u32);
		let t26: R<1> = R([vceqq_u32(t24[0], t25[0])]);
		let t27: R<1> = R([vandq_u32(t0[0], t26[0])]);
		if any(&t27) {
			let t28: R<2>;
			let t29 = bits(&t27);
			if t29.count_ones() <= 2 {
				let t30 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut t32 = [0u32; 32];
				let mut t33 = t29;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t30[16 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j], x4);
					let t35: u64 = t34 as u64;
					t32[j] = t35 as u32;
					t32[16 + j] = (t35 >> 32) as u32;
				}
				t28 = core::mem::transmute::<[u32; 32], R<2>>(t32);
			} else {
				let t36 = splat(x4);
				t28 = ida10d64194e4ab8c(l, lid0, t27, x2, x3, t36);
			}
			let t37 = ix_on(t27, t1);
			let t38 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t37, 120);
			let t39 = splat(4u32);
			let t40: R<1> = R([vaddq_u32(x5[0], t39[0])]);
			let t41: R<1> = R([t40[0]]);
			let t42 = t38 + cat_w(t41, Z1);
			let t43 = lda_u32(t42, t27);
			let t44: R<1> = R([vshlq_u32(t43[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
			let t45 = splat(255u32);
			let t46: R<1> = R([vandq_u32(t44[0], t45[0])]);
			let t47: R<2>;
			let t48 = bits(&t27);
			if t48.count_ones() <= 2 {
				let t49 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
				let t50 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let t51 = core::mem::transmute::<R<1>, [u32; 16]>(t46);
				let mut t52 = [0u32; 32];
				let mut t53 = t48;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t49[16 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j]);
					let t55: u64 = t54 as u64;
					t52[j] = t55 as u32;
					t52[16 + j] = (t55 >> 32) as u32;
				}
				t47 = core::mem::transmute::<[u32; 32], R<2>>(t52);
			} else {
				t47 = ida10d64194e4ab8c(l, lid0, t27, x2, x3, t46);
			}
			let t56 = ne64(t28, t47);
			let t57: R<1> = R([vandq_u32(t27[0], t56[0])]);
			{
				let t58 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t57[0], t58[0], res[0])]);
				live = R([vbicq_u32(live[0], t57[0])]);
			}
		}
		let t59: R<1> = R([vbicq_u32(t0[0], t26[0])]);
		if any(&t59) {
			let t60 = ix_on(t59, t1);
			let t61 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t60, 120);
			let t62: R<1>;
			let t63 = bits(&t59);
			if t63.count_ones() <= 2 {
				let t64 = core::mem::transmute::<R<2>, [u32; 32]>(t61);
				let t65 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t66 = [0u32; 16];
				let mut t67 = t63;
				while t67 != 0 {
					let j = t67.trailing_zeros() as usize;
					t67 &= t67 - 1;
					let t68 = id042711a209e12bd(l, lid0, splat(u32::MAX), ((t64[16 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t65[j]);
					t66[j] = if t68 { u32::MAX } else { 0 };
				}
				t62 = core::mem::transmute::<[u32; 16], R<1>>(t66);
			} else {
				t62 = i8923314ba697ade8(l, lid0, t59, t61, x5);
			}
			let t69: R<1> = R([vandq_u32(t59[0], t62[0])]);
			let mut t70: R<1> = t62;
			if any(&t69) {
				let t71: R<2>;
				let t72 = bits(&t69);
				if t72.count_ones() <= 2 {
					let t73 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
					let t74 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
					let mut t75 = [0u32; 32];
					let mut t76 = t72;
					while t76 != 0 {
						let j = t76.trailing_zeros() as usize;
						t76 &= t76 - 1;
						let t77 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t73[16 + j] as u64) << 32 | t73[j] as u64) as usize as *const u8, t74[j], x4);
						let t78: u64 = t77 as u64;
						t75[j] = t78 as u32;
						t75[16 + j] = (t78 >> 32) as u32;
					}
					t71 = core::mem::transmute::<[u32; 32], R<2>>(t75);
				} else {
					let t79 = splat(x4);
					t71 = ida10d64194e4ab8c(l, lid0, t69, x2, x3, t79);
				}
				let t80 = iff56646093b86a59(l, lid0, t69, x0b, x0i, x5);
				let t81 = ne64(t71, t80);
				t70 = R([vbslq_u32(t69[0], t81[0], t70[0])]);
			}
			let t82: R<1> = R([vandq_u32(t59[0], t70[0])]);
			{
				let t83 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t82[0], t83[0], res[0])]);
				live = R([vbicq_u32(live[0], t82[0])]);
			}
		}
		let t84: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t85 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t86 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t86[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `text_in`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i085f0e582c3bc668(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> [[u8; 24]; 16] {
	let mut x3_0: *const u8 = core::ptr::null();
	let mut x3_16: bool = false;
	let mut x3_17: u8 = 0;
	let mut x3_18: u16 = 0;
	let mut x3_20: u32 = 0;
	let [mut x3_8, mut x3_12] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 24]; 16] = [[0u8; 24]; 16];
	x3_0 = 0usize as *const u8;
	let t0 = Z1;
	x3_8 = t0;
	x3_12 = t0;
	x3_16 = false;
	x3_17 = 0u8;
	x3_18 = 0u16;
	x3_20 = 0u32;
	x3_0 = x0;
	x3_8 = x1;
	x3_12 = x2;
	x3_16 = 0i32 != 0;
	let mut t1 = [[0u8; 24]; 16];
	let t2 = core::mem::transmute::<R<1>, [u32; 16]>(x3_8);
	let t3 = core::mem::transmute::<R<1>, [u32; 16]>(x3_12);
	for j in 0..16 { (t1[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x3_0); (t1[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t2[j]); (t1[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t3[j]); (t1[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x3_16); (t1[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x3_17); (t1[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x3_18); (t1[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x3_20); }
	for j in 0..16 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `wv_parent`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i087a041398aa1958(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(40u64);
	x2 = i110fa4169e3edb82(l, lid0, live, t1, t2, x1);
	let t3 = splat(4294967295u32);
	let t4: R<1> = R([vceqq_u32(x2[0], t3[0])]);
	let mut t5 = Z1;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		t5 = R([vbslq_u32(t6[0], t3[0], t5[0])]);
	}
	{
		t5 = R([vbslq_u32(t7[0], x2[0], t5[0])]);
	}
	res = t5;
	return res;
}

/// `merge_pscan_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08818d2f910c9924(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut live = splat(u32::MAX);
	x11 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x8);
	if ((x11) == (4294967295u32)) {
		return;
	}
	x12 = i3582eea3a10c77e6(l, lid0, arg5, x3, x11);
	arg1 = arg1.wrapping_add(((x11.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x11.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x13 = x8.wrapping_sub(x12);
	if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z1;
		let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<1>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 16];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
				t4 = t5;
			}
			let mut t10 = Z1;
			let t11: R<1> = R([vandq_u32(t3[0], t4[0])]);
			let t12: R<1> = R([vbicq_u32(t3[0], t4[0])]);
			{
				let t13 = splat(1u32);
				t10 = R([vbslq_u32(t11[0], t13[0], t10[0])]);
			}
			{
				t10 = R([vbslq_u32(t12[0], t1[0], t10[0])]);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = i25387e31e9d877d6(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = ibb398414e703c345(l, lid0, splat(u32::MAX), t17.as_ptr());
	let t20 = ice8caa1ae42aa2e5(l, lid0, splat(u32::MAX), t18, t15.as_ptr(), t19);
	if382b2afcdb58f9f(l, lid0, t17.as_ptr(), x17, x9, x10, arg8, arg5);
	icf8b5fb81314175e(l, lid0, t17.as_ptr(), t20.as_ptr(), x9, x10, arg8_x7);
}

/// `runs_first`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08907385b38ebd81(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let t0 = i7c3f3de696de4968(l, lid0, live, x0);
	let t1 = i21437ad219764e5f(l, lid0, live, x0, x1);
	let t2 = ic6a60a85d1b7b2a5(l, lid0, live, t0.wrapping_add((t1 as u64).wrapping_mul(4u64) as usize));
	res = t2 == x1.wrapping_add(1u32);
	return res;
}

/// `own_len`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i089732c819d78a5d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: bool = (x0.wrapping_add(24usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if a0 {
		t0 = (a1.wrapping_add(4usize) as *const u32).read_unaligned();
	} else {
		t0 = iae1f517d99912b43(l, lid0, live, a2, a3);
	}
	res = t0;
	return res;
}

/// `wv_same`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08db4797812e0f94(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: R<1>, x10: R<1>, x11: u32, x12: u32) -> R<1> {
	let mut x15: u32 = 0;
	let [mut x13, mut x14] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x6 as usize as u64);
	let t1 = Z1;
	let t2 = i5eb6b67aede8ef98(l, lid0, live, t0, x10, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x6 as *const u8, t3, 1);
	let t5 = splat64(x1 as usize as u64);
	let t6 = splat(x11);
	x13 = iec8b658c75863f83(l, lid0, live, t5, t4, t6);
	let t7 = i89467fc391a1afe0(l, lid0, live, x1, x4, x6, x10, x11, x12);
	let t8: R<1> = R([vceqq_u32(t7[0], x9[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	let mut t10: R<1> = t8;
	if any(&t9) {
		let t11: R<1>;
		let t12 = bits(&t9);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
			let mut t14 = [0u32; 16];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x1, t13[j]);
				t14[j] = t16;
			}
			t11 = core::mem::transmute::<[u32; 16], R<1>>(t14);
		} else {
			let t17 = splat64(x1 as usize as u64);
			t11 = i6b371e870e33c626(l, lid0, t9, t17, x13);
		}
		let t18: R<1>;
		let t19 = bits(&t9);
		if t19.count_ones() <= 2 {
			let t20 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t21 = [0u32; 16];
			let mut t22 = t19;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x1, t20[j]);
				t21[j] = t23;
			}
			t18 = core::mem::transmute::<[u32; 16], R<1>>(t21);
		} else {
			let t24 = splat64(x1 as usize as u64);
			t18 = i6b371e870e33c626(l, lid0, t9, t24, x8);
		}
		let t25: R<1> = R([vceqq_u32(t11[0], t18[0])]);
		t10 = R([vbslq_u32(t9[0], t25[0], t10[0])]);
	}
	x14 = t10;
	x15 = 0u32;
	let mut t26 = live;
	loop {
		let t27: R<1>;
		let t28 = bits(&t26);
		if t28.count_ones() <= 2 {
			let t29 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t30 = [0u32; 16];
			let mut t31 = t28;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x1, t29[j]);
				t30[j] = t32;
			}
			t27 = core::mem::transmute::<[u32; 16], R<1>>(t30);
		} else {
			let t33 = splat64(x1 as usize as u64);
			t27 = i6b371e870e33c626(l, lid0, t26, t33, x8);
		}
		let t34 = splat(x15);
		let t35: R<1> = R([vcltq_u32(t34[0], t27[0])]);
		let t36: R<1> = R([vandq_u32(t35[0], x14[0])]);
		t26 = R([vandq_u32(t26[0], t36[0])]);
		if !any(&t26) { break; }
		let t37 = i3c51eba8232b85c8(l, lid0, t26, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x15);
		let t38 = i3c51eba8232b85c8(l, lid0, t26, arg0, x1, x2, x3, x4, x5, x6, x10, x13, x15);
		let t39 = eq64(t37, t38);
		x14 = R([vbslq_u32(t26[0], t39[0], x14[0])]);
		let t40: R<1> = R([vandq_u32(t26[0], live[0])]);
		let t41 = x15;
		x15 = x15.wrapping_add(1u32);
	}
	res = x14;
	return res;
}

/// `delta_touch`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08f10f040bc01b3c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = splat(x1);
		let t3 = i0ea53484ad1218db(l, lid0, t1, x0, t2);
	}
}

/// `runs_diff`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08f29643d6b14a44(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(600u64);
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3: R<1> = R([vmulq_u32(t2[0], x1[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = t1 + cat_w(t4, Z1);
	let t6 = x0 + t5;
	sta_u32(t6, live, x2);
	i7fa3c6c48fa6423a(l, lid0, live, x0, x1, x2);
}

/// `ic_words`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0923fb02808295b1(l: &Launch, lid0: u32, k: R<1>, x0: u64, x1: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = x0.wrapping_mul(x1 as u64).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
	return res;
}

/// `wave_head_write_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i094386b317b486d1(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x39 = [[0u8; 128]; 16];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x25: u32 = 0;
	let mut x31: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x43: u32 = 0;
	let [mut x17, mut x20, mut x21, mut x22, mut x23, mut x24, mut x26, mut x27, mut x32, mut x36, mut x37, mut x38, mut x41] = [Z1; 13];
	let [mut x28, mut x29, mut x30, mut x33, mut x40, mut x42] = [Z2; 6];
	let mut live = splat(u32::MAX);
	x8 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i3582eea3a10c77e6(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(16u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 16];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
		} else {
			let t10 = i43961c6d73e6846f(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = R([vbslq_u32(t3[0], t5[0], t4[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = splat64(x15 as usize as u64);
		let t12 = splat(3u32);
		let t13 = i5eb6b67aede8ef98(l, lid0, live, t11, t0, t12);
		let t14 = ix_on(live, t13);
		x17 = ld_u32(x15 as *const u8, t14, 1);
		let t15: R<1> = R([vshlq_u32(x17[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
		let t16 = splat(6u32);
		let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
		{
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		if any(&live) {
			x18 = (arg2 as *const u32).read_unaligned();
			x19 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
			x20 = i047f81433028186d(l, lid0, live, x11, x14, x15, t0, x18);
			x21 = id715e510f5acaaa3(l, lid0, live, x11, x14, x15, t0, x18, x19);
			let t19 = ic1ed42fd1b467e8a(l, lid0, live, x21);
			let t20: R<1> = R([vmvnq_u32(t19[0])]);
			let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
			{
				live = R([vbicq_u32(live[0], t21[0])]);
			}
			if any(&live) {
				let t22 = splat64(x15 as usize as u64);
				let t23 = Z1;
				let t24 = i5eb6b67aede8ef98(l, lid0, live, t22, t0, t23);
				let t25 = ix_on(live, t24);
				let t26 = ld_u32(x15 as *const u8, t25, 1);
				let t27 = splat64(x11 as usize as u64);
				let t28 = splat(x18);
				x22 = iec8b658c75863f83(l, lid0, live, t27, t26, t28);
				let t29 = splat(268435455u32);
				x23 = R([vandq_u32(x17[0], t29[0])]);
				let t30 = splat64(x11 as usize as u64);
				x24 = i6b371e870e33c626(l, lid0, live, t30, x22);
				let t31 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t32 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t33 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t34 = ie9b6294900e29a40(l, lid0, live, arg1, t31, t32, 5u32, x19, 2u32, t33);
				let t35 = splat(x19.wrapping_mul(8u32));
				let t36: R<1> = R([vaddq_u32(t35[0], x21[0])]);
				let t37 = splat64(x14 as usize as u64);
				x26 = i34384edc517d1117(l, lid0, live, t37, t36);
				let t38 = i5edbeee4f68fe844(l, lid0, live, x11, x14, x15, t0, x18);
				let t39 = splat(4294967295u32);
				let t40: R<1> = R([vcneq_u32(t38[0], t39[0])]);
				let t41: R<1> = R([vandq_u32(live[0], t40[0])]);
				if any(&t41) {
					x27 = i7965db3841c9a534(l, lid0, t41, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, x16, x10, x18, x19);
					let t42: R<1> = R([vceqq_u32(x27[0], t39[0])]);
					let t43: R<1> = R([vandq_u32(t41[0], t42[0])]);
					{
						live = R([vbicq_u32(live[0], t43[0])]);
					}
					let t44: R<1> = R([vandq_u32(t41[0], live[0])]);
					if any(&t44) {
						let t45 = splat(4u32);
						let t46: R<1> = R([vmulq_u32(t45[0], x27[0])]);
						let t47 = splat(2u32);
						let t48: R<1> = R([vaddq_u32(t46[0], t47[0])]);
						let t49: R<1> = R([vmulq_u32(t45[0], t48[0])]);
						let t50 = splat(384u32);
						let t51: R<1> = R([vaddq_u32(t50[0], t49[0])]);
						let t52 = ix_on(t44, t51);
						let t53 = ld_u32(x16 as *const u8, t52, 1);
						x28 = cat_w(lo(t53), Z1);
						let t54: R<1> = R([vmulq_u32(t45[0], x27[0])]);
						let t55 = splat(1u32);
						let t56: R<1> = R([vaddq_u32(t54[0], t55[0])]);
						let t57: R<1> = R([vmulq_u32(t45[0], t56[0])]);
						let t58: R<1> = R([vaddq_u32(t50[0], t57[0])]);
						let t59 = ix_on(t44, t58);
						let t60 = ld_u32(x16 as *const u8, t59, 1);
						let t61 = sx64(t60);
						x29 = x28 + t61;
						let t62: R<1> = R([vcneq_u32(x23[0], t29[0])]);
						let t63 = splat(268435454u32);
						let t64: R<1> = R([vcneq_u32(x23[0], t63[0])]);
						let t65: R<1> = R([vandq_u32(t62[0], t64[0])]);
						let t66: R<1> = R([vandq_u32(t44[0], t65[0])]);
						if any(&t66) {
							let t67 = splat(5u32);
							let t68: R<1> = R([vaddq_u32(t67[0], x21[0])]);
							let t69 = ix_on(t66, t68);
							let t70 = arg1 as *const u32;
							let mut t71 = Z1;
							let t72 = words1(t69);
							t71 = ldj_u32(|j| t70.add(t72[j] as usize) as *const u8);
							let t73: R<2>;
							let t74 = bits(&t66);
							if t74.count_ones() <= 2 {
								let t75 = core::mem::transmute::<R<1>, [u32; 16]>(t71);
								let mut t76 = [0u32; 32];
								let mut t77 = t74;
								while t77 != 0 {
									let j = t77.trailing_zeros() as usize;
									t77 &= t77 - 1;
									let t78 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t75[j]);
									let t79: u64 = t78 as usize as u64;
									t76[j] = t79 as u32;
									t76[16 + j] = (t79 >> 32) as u32;
								}
								t73 = core::mem::transmute::<[u32; 32], R<2>>(t76);
							} else {
								let t80 = splat64(arg0 as usize as u64);
								t73 = i9323889c22cc6d2a(l, lid0, t66, t80, t71);
							}
							x30 = t73;
							let t81 = addrs_w(x30, t66);
							x31 = 0u32;
							let mut t82 = t66;
							loop {
								let t83 = splat(x31);
								let t84: R<1> = R([vcltq_u32(t83[0], x24[0])]);
								t82 = R([vandq_u32(t82[0], t84[0])]);
								if !any(&t82) { break; }
								let t85 = i5a7e119ffee1786d(l, lid0, t82, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, x31);
								let t86 = bits(&t82);
								if t86.count_ones() <= 2 {
									let t87 = core::mem::transmute::<R<2>, [u32; 32]>(x30);
									let t88 = core::mem::transmute::<R<1>, [u32; 16]>(x23);
									let t89 = core::mem::transmute::<R<2>, [u32; 32]>(t85);
									let mut t90 = t86;
									while t90 != 0 {
										let j = t90.trailing_zeros() as usize;
										t90 &= t90 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t87[16 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, t88[j], x31, ((t89[16 + j] as u64) << 32 | t89[j] as u64) as i64);
									}
								} else {
									let t91 = splat(x31);
									ieada0311f9031904(l, lid0, t82, x30, x23, t91, t85);
								}
								let t92: R<1> = R([vandq_u32(t82[0], live[0])]);
								let t93 = x31;
								x31 = x31.wrapping_add(1u32);
							}
							let t94: R<1> = R([vandq_u32(t66[0], x26[0])]);
							if any(&t94) {
								let t95 = ibc6e8e66713a89b0(l, lid0, t94, arg0, x11, x14, t34.as_ptr(), x15, x10);
								let t96 = bits(&t94);
								if t96.count_ones() <= 2 {
									let t97 = core::mem::transmute::<R<2>, [u32; 32]>(x30);
									let t98 = core::mem::transmute::<R<1>, [u32; 16]>(x23);
									let t99 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
									let t100 = core::mem::transmute::<R<2>, [u32; 32]>(t95);
									let mut t101 = t96;
									while t101 != 0 {
										let j = t101.trailing_zeros() as usize;
										t101 &= t101 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t97[16 + j] as u64) << 32 | t97[j] as u64) as usize as *const u8, t98[j], t99[j], ((t100[16 + j] as u64) << 32 | t100[j] as u64) as i64);
									}
								} else {
									ieada0311f9031904(l, lid0, t94, x30, x23, x24, t95);
								}
							}
							let t102 = eq64(x28, splat64(0i64 as u64));
							let mut t103 = Z1;
							let t104: R<1> = R([vandq_u32(t66[0], t102[0])]);
							let t105: R<1> = R([vbicq_u32(t66[0], t102[0])]);
							{
								let t106 = splat(1i32 as u32);
								t103 = R([vbslq_u32(t104[0], t106[0], t103[0])]);
							}
							{
								let t107 = splat((-1i32) as u32);
								t103 = R([vbslq_u32(t105[0], t107[0], t103[0])]);
							}
							i71ad8730d9fcc6f8(l, lid0, t66, x30, x23, t103);
						}
						let t108: R<1> = R([vmulq_u32(t45[0], x27[0])]);
						let t109: R<1> = R([vaddq_u32(t108[0], t12[0])]);
						let t110: R<1> = R([vmulq_u32(t45[0], t109[0])]);
						let t111: R<1> = R([vaddq_u32(t50[0], t110[0])]);
						let t112 = ix_on(t44, t111);
						x32 = ld_u32(x16 as *const u8, t112, 1);
						let t113 = eq64(x28, x29);
						let t114: R<1> = R([vceqq_u32(x32[0], t29[0])]);
						let t115: R<1> = R([vorrq_u32(t113[0], t114[0])]);
						let t116: R<1> = R([vandq_u32(t44[0], t115[0])]);
						{
							live = R([vbicq_u32(live[0], t116[0])]);
						}
						let t117: R<1> = R([vandq_u32(t44[0], live[0])]);
						if any(&t117) {
							let t118: R<1>;
							let t119 = bits(&t117);
							if t119.count_ones() <= 2 {
								let mut t120 = [0u32; 16];
								let mut t121 = t119;
								while t121 != 0 {
									let j = t121.trailing_zeros() as usize;
									t121 &= t121 - 1;
									let t122 = i0af45443a29043b6(l, lid0, splat(u32::MAX), x11, x14, x15, x10.wrapping_add(j as u32), x18);
									t120[j] = vgetq_lane_u32::<0>(t122[0]);
								}
								t118 = core::mem::transmute::<[u32; 16], R<1>>(t120);
							} else {
								t118 = ie15dbfa514386c4e(l, lid0, t117, x11, x14, x15, x10, x18);
							}
							let t123 = splat(5u32);
							let t124: R<1> = R([vaddq_u32(t123[0], t118[0])]);
							let t125 = ix_on(t117, t124);
							let t126 = arg1 as *const u32;
							let mut t127 = Z1;
							let t128 = words1(t125);
							t127 = ldj_u32(|j| t126.add(t128[j] as usize) as *const u8);
							let t129: R<2>;
							let t130 = bits(&t117);
							if t130.count_ones() <= 2 {
								let t131 = core::mem::transmute::<R<1>, [u32; 16]>(t127);
								let mut t132 = [0u32; 32];
								let mut t133 = t130;
								while t133 != 0 {
									let j = t133.trailing_zeros() as usize;
									t133 &= t133 - 1;
									let t134 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t131[j]);
									let t135: u64 = t134 as usize as u64;
									t132[j] = t135 as u32;
									t132[16 + j] = (t135 >> 32) as u32;
								}
								t129 = core::mem::transmute::<[u32; 32], R<2>>(t132);
							} else {
								let t136 = splat64(arg0 as usize as u64);
								t129 = i9323889c22cc6d2a(l, lid0, t117, t136, t127);
							}
							x33 = t129;
							let t137 = addrs_w(x33, t117);
							let t138 = lt64s(splat64(0i64 as u64), x28);
							let t139: R<1> = R([vandq_u32(t117[0], t138[0])]);
							if any(&t139) {
								x34 = 0u32;
								let mut t140 = t139;
								loop {
									let t141 = splat(x34);
									let t142: R<1> = R([vcltq_u32(t141[0], x24[0])]);
									t140 = R([vandq_u32(t140[0], t142[0])]);
									if !any(&t140) { break; }
									let t143 = i5a7e119ffee1786d(l, lid0, t140, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, x34);
									let t144 = bits(&t140);
									if t144.count_ones() <= 2 {
										let t145 = core::mem::transmute::<R<2>, [u32; 32]>(x33);
										let t146 = core::mem::transmute::<R<1>, [u32; 16]>(x32);
										let t147 = core::mem::transmute::<R<2>, [u32; 32]>(t143);
										let mut t148 = t144;
										while t148 != 0 {
											let j = t148.trailing_zeros() as usize;
											t148 &= t148 - 1;
											ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t145[16 + j] as u64) << 32 | t145[j] as u64) as usize as *const u8, t146[j], x34, ((t147[16 + j] as u64) << 32 | t147[j] as u64) as i64);
										}
									} else {
										let t149 = splat(x34);
										ieada0311f9031904(l, lid0, t140, x33, x32, t149, t143);
									}
									let t150: R<1> = R([vandq_u32(t140[0], live[0])]);
									let t151 = x34;
									x34 = x34.wrapping_add(1u32);
								}
								let t152 = bits(&t139);
								if t152.count_ones() <= 2 {
									let t153 = core::mem::transmute::<R<2>, [u32; 32]>(x33);
									let t154 = core::mem::transmute::<R<1>, [u32; 16]>(x32);
									let t155 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
									let t156 = core::mem::transmute::<R<2>, [u32; 32]>(x28);
									let mut t157 = t152;
									while t157 != 0 {
										let j = t157.trailing_zeros() as usize;
										t157 &= t157 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t153[16 + j] as u64) << 32 | t153[j] as u64) as usize as *const u8, t154[j], t155[j], ((t156[16 + j] as u64) << 32 | t156[j] as u64) as i64);
									}
								} else {
									ieada0311f9031904(l, lid0, t139, x33, x32, x24, x28);
								}
								let t158 = splat((-1i32) as u32);
								i71ad8730d9fcc6f8(l, lid0, t139, x33, x32, t158);
								let t159 = x32;
								x32 = R([vsubq_u32(x32[0], t139[0])]);
							}
							let t160 = lt64s(splat64(0i64 as u64), x29);
							let t161: R<1> = R([vandq_u32(t117[0], t160[0])]);
							if any(&t161) {
								x35 = 0u32;
								let mut t162 = t161;
								loop {
									let t163 = splat(x35);
									let t164: R<1> = R([vcltq_u32(t163[0], x24[0])]);
									t162 = R([vandq_u32(t162[0], t164[0])]);
									if !any(&t162) { break; }
									let t165 = i5a7e119ffee1786d(l, lid0, t162, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, x35);
									let t166 = bits(&t162);
									if t166.count_ones() <= 2 {
										let t167 = core::mem::transmute::<R<2>, [u32; 32]>(x33);
										let t168 = core::mem::transmute::<R<1>, [u32; 16]>(x32);
										let t169 = core::mem::transmute::<R<2>, [u32; 32]>(t165);
										let mut t170 = t166;
										while t170 != 0 {
											let j = t170.trailing_zeros() as usize;
											t170 &= t170 - 1;
											ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t167[16 + j] as u64) << 32 | t167[j] as u64) as usize as *const u8, t168[j], x35, ((t169[16 + j] as u64) << 32 | t169[j] as u64) as i64);
										}
									} else {
										let t171 = splat(x35);
										ieada0311f9031904(l, lid0, t162, x33, x32, t171, t165);
									}
									let t172: R<1> = R([vandq_u32(t162[0], live[0])]);
									let t173 = x35;
									x35 = x35.wrapping_add(1u32);
								}
								let t174 = bits(&t161);
								if t174.count_ones() <= 2 {
									let t175 = core::mem::transmute::<R<2>, [u32; 32]>(x33);
									let t176 = core::mem::transmute::<R<1>, [u32; 16]>(x32);
									let t177 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
									let t178 = core::mem::transmute::<R<2>, [u32; 32]>(x29);
									let mut t179 = t174;
									while t179 != 0 {
										let j = t179.trailing_zeros() as usize;
										t179 &= t179 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t175[16 + j] as u64) << 32 | t175[j] as u64) as usize as *const u8, t176[j], t177[j], ((t178[16 + j] as u64) << 32 | t178[j] as u64) as i64);
									}
								} else {
									ieada0311f9031904(l, lid0, t161, x33, x32, x24, x29);
								}
								let t180 = splat(1i32 as u32);
								i71ad8730d9fcc6f8(l, lid0, t161, x33, x32, t180);
							}
							live = R([vbicq_u32(live[0], t117[0])]);
						}
					}
				}
				if any(&live) {
					let t181: R<1> = R([vceqq_u32(x23[0], t29[0])]);
					let t182: R<1> = R([vandq_u32(live[0], t181[0])]);
					{
						live = R([vbicq_u32(live[0], t182[0])]);
					}
					if any(&live) {
						let t183 = splat64(x15 as usize as u64);
						let t184 = splat(2u32);
						let t185 = i5eb6b67aede8ef98(l, lid0, live, t183, t0, t184);
						let t186 = ix_on(live, t185);
						x36 = ld_u32(x15 as *const u8, t186, 1);
						let t187 = i89467fc391a1afe0(l, lid0, live, x11, x14, x15, t0, x18, x19);
						x37 = ib6b56dfc3e2b1d27(l, lid0, live, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, x16, t0, x22, t187, x18, x19);
						let t188: R<1> = R([vandq_u32(live[0], x26[0])]);
						let mut t189: R<1> = x26;
						if any(&t188) {
							let t190 = splat(if (t34.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
							t189 = R([vbslq_u32(t188[0], t190[0], t189[0])]);
						}
						x38 = t189;
						let t191: R<1> = R([vandq_u32(live[0], x38[0])]);
						if any(&t191) {
							let t192 = i29972c385fdfab0a(l, lid0, t191, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, x39.as_mut_ptr() as *const u8, 0u32);
						}
						let t193 = splat(0i32 as u32);
						let t194: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x36[0]), vreinterpretq_s32_u32(t193[0]))]);
						let t195: R<1> = R([vandq_u32(live[0], t194[0])]);
						if any(&t195) {
							let t196: R<2>;
							let t197 = bits(&t195);
							if t197.count_ones() <= 2 {
								let mut t198 = [0u32; 32];
								let mut t199 = t197;
								while t199 != 0 {
									let j = t199.trailing_zeros() as usize;
									t199 &= t199 - 1;
									let t200 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t201: u64 = t200 as usize as u64;
									t198[j] = t201 as u32;
									t198[16 + j] = (t201 >> 32) as u32;
								}
								t196 = core::mem::transmute::<[u32; 32], R<2>>(t198);
							} else {
								let t202 = i23fa898e87babca6(l, lid0, t195, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
								t196 = splat64(t202 as usize as u64);
							}
							x40 = t196;
							let t203 = addrs_w(x40, t195);
							x41 = i63c25491410759ad(l, lid0, t195, arg0, x14, x16, x37, x24, x20);
							let t204 = splat(8u32);
							let t205: R<1> = R([vmulq_u32(t204[0], x23[0])]);
							let t206: R<1> = R([vaddq_u32(t205[0], t23[0])]);
							let t207 = splat(4u32);
							let t208: R<1> = R([vmulq_u32(t207[0], t206[0])]);
							let t209 = splat(480u32);
							let t210: R<1> = R([vaddq_u32(t209[0], t208[0])]);
							let t211: R<1> = R([t210[0]]);
							let t212 = x40 + cat_w(t211, Z1);
							sta_u32(t212, t195, x20);
							let t213: R<1> = R([vmulq_u32(t204[0], x23[0])]);
							let t214 = splat(1u32);
							let t215: R<1> = R([vaddq_u32(t213[0], t214[0])]);
							let t216: R<1> = R([vmulq_u32(t207[0], t215[0])]);
							let t217: R<1> = R([vaddq_u32(t209[0], t216[0])]);
							let t218: R<1> = R([t217[0]]);
							let t219 = x40 + cat_w(t218, Z1);
							sta_u32(t219, t195, x41);
							let t220: R<1> = R([vmulq_u32(t204[0], x23[0])]);
							let t221: R<1> = R([vaddq_u32(t220[0], t184[0])]);
							let t222: R<1> = R([vmulq_u32(t207[0], t221[0])]);
							let t223: R<1> = R([vaddq_u32(t209[0], t222[0])]);
							let t224: R<1> = R([t223[0]]);
							let t225 = x40 + cat_w(t224, Z1);
							sta_u32(t225, t195, t23);
							let t226: R<1> = R([vmulq_u32(t204[0], x23[0])]);
							let t227: R<1> = R([vaddq_u32(t226[0], t12[0])]);
							let t228: R<1> = R([vmulq_u32(t207[0], t227[0])]);
							let t229: R<1> = R([vaddq_u32(t209[0], t228[0])]);
							let t230: R<1> = R([t229[0]]);
							let t231 = x40 + cat_w(t230, Z1);
							sta_u32(t231, t195, t29);
							let mut t232 = Z1;
							let t233: R<1> = R([vandq_u32(t195[0], x38[0])]);
							let t234: R<1> = R([vbicq_u32(t195[0], x38[0])]);
							if any(&t233) {
								let t235: R<1>;
								let t236 = bits(&t233);
								if t236.count_ones() <= 2 {
									let t237 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
									let mut t238 = [0u32; 16];
									let mut t239 = t236;
									while t239 != 0 {
										let j = t239.trailing_zeros() as usize;
										t239 &= t239 - 1;
										let t240 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, t237[j], 2u32);
										t238[j] = t240;
									}
									t235 = core::mem::transmute::<[u32; 16], R<1>>(t238);
								} else {
									let t241 = splat64(x14 as usize as u64);
									t235 = i5fc9e3d704c246fd(l, lid0, t233, t241, x20, 2u32);
								}
								let t242: R<1>;
								let t243 = bits(&t233);
								if t243.count_ones() <= 2 {
									let t244 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
									let mut t245 = [0u32; 16];
									let mut t246 = t243;
									while t246 != 0 {
										let j = t246.trailing_zeros() as usize;
										t246 &= t246 - 1;
										let t247 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, t244[j], 1u32);
										t245[j] = t247;
									}
									t242 = core::mem::transmute::<[u32; 16], R<1>>(t245);
								} else {
									let t248 = splat64(x14 as usize as u64);
									t242 = i5fc9e3d704c246fd(l, lid0, t233, t248, x20, 1u32);
								}
								let t249: R<1> = R([vsubq_u32(t242[0], t214[0])]);
								let t250 = splat64(arg0 as usize as u64);
								let t251 = i0f2cd3b1e331355e(l, lid0, t233, t250, t235, x41, t249);
								let t252: R<1> = R([t251[0]]);
								t232 = R([vbslq_u32(t233[0], t252[0], t232[0])]);
							}
							{
								t232 = R([vbslq_u32(t234[0], t23[0], t232[0])]);
							}
							let t253: R<1> = R([vmulq_u32(t204[0], x23[0])]);
							let t254: R<1> = R([vaddq_u32(t253[0], t207[0])]);
							let t255: R<1> = R([vmulq_u32(t207[0], t254[0])]);
							let t256: R<1> = R([vaddq_u32(t209[0], t255[0])]);
							let t257: R<1> = R([t256[0]]);
							let t258 = x40 + cat_w(t257, Z1);
							sta_u32(t258, t195, t232);
							let mut t259 = Z1;
							let t260: R<1> = R([vandq_u32(t195[0], x38[0])]);
							let t261: R<1> = R([vbicq_u32(t195[0], x38[0])]);
							{
								t259 = R([vbslq_u32(t260[0], t214[0], t259[0])]);
							}
							{
								t259 = R([vbslq_u32(t261[0], t23[0], t259[0])]);
							}
							let t262: R<1> = R([vmulq_u32(t204[0], x23[0])]);
							let t263 = splat(5u32);
							let t264: R<1> = R([vaddq_u32(t262[0], t263[0])]);
							let t265: R<1> = R([vmulq_u32(t207[0], t264[0])]);
							let t266: R<1> = R([vaddq_u32(t209[0], t265[0])]);
							let t267: R<1> = R([t266[0]]);
							let t268 = x40 + cat_w(t267, Z1);
							sta_u32(t268, t195, t259);
							let t269: R<1> = R([vmulq_u32(t204[0], x23[0])]);
							let t270: R<1> = R([vaddq_u32(t269[0], t16[0])]);
							let t271: R<1> = R([vmulq_u32(t207[0], t270[0])]);
							let t272: R<1> = R([vaddq_u32(t209[0], t271[0])]);
							let t273: R<1> = R([t272[0]]);
							let t274 = x40 + cat_w(t273, Z1);
							sta_u32(t274, t195, t23);
							let t275: R<1> = R([vmulq_u32(t204[0], x23[0])]);
							let t276 = splat(7u32);
							let t277: R<1> = R([vaddq_u32(t275[0], t276[0])]);
							let t278: R<1> = R([vmulq_u32(t207[0], t277[0])]);
							let t279: R<1> = R([vaddq_u32(t209[0], t278[0])]);
							let t280: R<1> = R([t279[0]]);
							let t281 = x40 + cat_w(t280, Z1);
							sta_u32(t281, t195, t23);
							let t282: R<1> = R([vandq_u32(t195[0], x38[0])]);
							if any(&t282) {
								let t283: R<2>;
								let t284 = bits(&t282);
								if t284.count_ones() <= 2 {
									let mut t285 = [0u32; 32];
									let mut t286 = t284;
									while t286 != 0 {
										let j = t286.trailing_zeros() as usize;
										t286 &= t286 - 1;
										let t287 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t288: u64 = t287 as usize as u64;
										t285[j] = t288 as u32;
										t285[16 + j] = (t288 >> 32) as u32;
									}
									t283 = core::mem::transmute::<[u32; 32], R<2>>(t285);
								} else {
									let t289 = i23fa898e87babca6(l, lid0, t282, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t283 = splat64(t289 as usize as u64);
								}
								let t290: R<1> = R([vshlq_u32(x21[0], vdupq_n_s32((28u32 & 31) as i32))]);
								let t291 = splat(2147483648u32);
								let t292: R<1> = R([vorrq_u32(t291[0], t290[0])]);
								let t293: R<1> = R([vaddq_u32(x23[0], t214[0])]);
								let t294: R<1> = R([vorrq_u32(t292[0], t293[0])]);
								let t295 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								i3652cdcc47ff5467(l, lid0, t282, arg0, x14, t34.as_ptr(), t283, x21, x39.as_mut_ptr() as *const u8, 0u32, x24, t295, t294);
							}
							live = R([vbicq_u32(live[0], t195[0])]);
						}
						if any(&live) {
							let t296 = splat(5u32);
							let t297: R<1> = R([vaddq_u32(t296[0], x21[0])]);
							let t298 = ix_on(live, t297);
							let t299 = arg1 as *const u32;
							let mut t300 = Z1;
							let t301 = words1(t298);
							t300 = ldj_u32(|j| t299.add(t301[j] as usize) as *const u8);
							let t302 = splat64(arg0 as usize as u64);
							x42 = i9323889c22cc6d2a(l, lid0, live, t302, t300);
							let t303 = addrs_w(x42, live);
							x43 = 0u32;
							let mut t304 = live;
							loop {
								let t305 = splat(x43);
								let t306: R<1> = R([vcltq_u32(t305[0], x24[0])]);
								t304 = R([vandq_u32(t304[0], t306[0])]);
								if !any(&t304) { break; }
								let t307 = i5a7e119ffee1786d(l, lid0, t304, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, x43);
								let t308 = bits(&t304);
								if t308.count_ones() <= 2 {
									let t309 = core::mem::transmute::<R<2>, [u32; 32]>(x42);
									let t310 = core::mem::transmute::<R<1>, [u32; 16]>(x23);
									let t311 = core::mem::transmute::<R<2>, [u32; 32]>(t307);
									let mut t312 = t308;
									while t312 != 0 {
										let j = t312.trailing_zeros() as usize;
										t312 &= t312 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t309[16 + j] as u64) << 32 | t309[j] as u64) as usize as *const u8, t310[j], x43, ((t311[16 + j] as u64) << 32 | t311[j] as u64) as i64);
									}
								} else {
									let t313 = splat(x43);
									ieada0311f9031904(l, lid0, t304, x42, x23, t313, t307);
								}
								let t314: R<1> = R([vandq_u32(t304[0], live[0])]);
								let t315 = x43;
								x43 = x43.wrapping_add(1u32);
							}
							let t316: R<1> = R([vandq_u32(live[0], x26[0])]);
							if any(&t316) {
								let t317 = splat(4u32);
								let t318: R<1> = R([vmulq_u32(t317[0], x37[0])]);
								let t319: R<1> = R([vaddq_u32(t318[0], t184[0])]);
								let t320: R<1> = R([vmulq_u32(t317[0], t319[0])]);
								let t321 = splat(384u32);
								let t322: R<1> = R([vaddq_u32(t321[0], t320[0])]);
								let t323 = ix_on(t316, t322);
								let t324 = ld_u32(x16 as *const u8, t323, 1);
								let t325: R<1> = R([vsubq_u32(t39[0], t324[0])]);
								let t326 = bits(&t316);
								if t326.count_ones() <= 2 {
									let t327 = core::mem::transmute::<R<2>, [u32; 32]>(x42);
									let t328 = core::mem::transmute::<R<1>, [u32; 16]>(x23);
									let t329 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
									let t330 = core::mem::transmute::<R<1>, [u32; 16]>(t325);
									let mut t331 = t326;
									while t331 != 0 {
										let j = t331.trailing_zeros() as usize;
										t331 &= t331 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t327[16 + j] as u64) << 32 | t327[j] as u64) as usize as *const u8, t328[j], t329[j], ((t330[j] as usize).wrapping_mul(1) as u64) as i64);
									}
								} else {
									let t332 = cat_w(lo(t325), Z1);
									ieada0311f9031904(l, lid0, t316, x42, x23, x24, t332);
								}
							}
							i71ad8730d9fcc6f8(l, lid0, live, x42, x23, x36);
							let t333: R<1> = R([vandq_u32(live[0], x38[0])]);
							if any(&t333) {
								let t334: R<2>;
								let t335 = bits(&t333);
								if t335.count_ones() <= 2 {
									let mut t336 = [0u32; 32];
									let mut t337 = t335;
									while t337 != 0 {
										let j = t337.trailing_zeros() as usize;
										t337 &= t337 - 1;
										let t338 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t339: u64 = t338 as usize as u64;
										t336[j] = t339 as u32;
										t336[16 + j] = (t339 >> 32) as u32;
									}
									t334 = core::mem::transmute::<[u32; 32], R<2>>(t336);
								} else {
									let t340 = i23fa898e87babca6(l, lid0, t333, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t334 = splat64(t340 as usize as u64);
								}
								let t341 = i63c25491410759ad(l, lid0, t333, arg0, x14, x16, x37, x24, x20);
								let t342: R<1> = R([vcneq_u32(t341[0], t39[0])]);
								let t343: R<1> = R([vshlq_u32(x21[0], vdupq_n_s32((28u32 & 31) as i32))]);
								let t344 = splat(1u32);
								let t345: R<1> = R([vaddq_u32(x23[0], t344[0])]);
								let t346: R<1> = R([vorrq_u32(t343[0], t345[0])]);
								i3652cdcc47ff5467(l, lid0, t333, arg0, x14, t34.as_ptr(), t334, x21, x39.as_mut_ptr() as *const u8, 0u32, x24, t342, t346);
							}
							let t347: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x36[0]), vreinterpretq_s32_u32(t193[0]))]);
							let t348: R<1> = R([vandq_u32(x38[0], t347[0])]);
							let t349: R<1> = R([vandq_u32(live[0], t348[0])]);
							{
								let t350: R<2>;
								let t351 = bits(&t349);
								if t351.count_ones() <= 2 {
									let mut t352 = [0u32; 32];
									let mut t353 = t351;
									while t353 != 0 {
										let j = t353.trailing_zeros() as usize;
										t353 &= t353 - 1;
										let t354 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t355: u64 = t354 as usize as u64;
										t352[j] = t355 as u32;
										t352[16 + j] = (t355 >> 32) as u32;
									}
									t350 = core::mem::transmute::<[u32; 32], R<2>>(t352);
								} else {
									let t356 = i23fa898e87babca6(l, lid0, t349, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t350 = splat64(t356 as usize as u64);
								}
								let t357: R<2>;
								let t358 = bits(&t349);
								if t358.count_ones() <= 2 {
									let mut t359 = [0u32; 32];
									let mut t360 = t358;
									while t360 != 0 {
										let j = t360.trailing_zeros() as usize;
										t360 &= t360 - 1;
										let t361 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t362: u64 = t361 as usize as u64;
										t359[j] = t362 as u32;
										t359[16 + j] = (t362 >> 32) as u32;
									}
									t357 = core::mem::transmute::<[u32; 32], R<2>>(t359);
								} else {
									let t363 = i23fa898e87babca6(l, lid0, t349, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t357 = splat64(t363 as usize as u64);
								}
								let t364 = t357 + splat64(360u64);
								let t365 = lda_u32(t364, t349);
								i09ea9922e79d706e(l, lid0, t349, t350, t365, x21, x42, x23);
							}
						}
					}
				}
			}
		}
	}
}

/// `same_key`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i094c124070c1aa32(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>, x3: R<1>, x4: R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let mut x6 = Z1;
	let mut live = k;
	let mut res = Z1;
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x5);
		let t2: R<1> = R([vcltq_u32(t1[0], x2[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = shr64(x1, (4u32.wrapping_mul(x5) as u64) as u32);
		let t4: R<1> = R([t3[0]]);
		let t5 = splat(15u32);
		x6 = R([vandq_u32(t4[0], t5[0])]);
		let t6 = i6573ee1fbea3ba0b(l, lid0, t0, x0b, x0i, x3, x6);
		let t7 = i6573ee1fbea3ba0b(l, lid0, t0, x0b, x0i, x4, x6);
		let t8 = ne64(t6, t7);
		let t9: R<1> = R([vandq_u32(t0[0], t8[0])]);
		{
			let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t9[0], t10[0], res[0])]);
			live = R([vbicq_u32(live[0], t9[0])]);
		}
		let t11: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t12 = x5;
		x5 = x5.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t13 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t13[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_is_end`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i094ffa6fb960e195(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 == 6u32;
	if !t0 {
		t0 = x0 == 8u32;
	}
	res = t0;
	return res;
}


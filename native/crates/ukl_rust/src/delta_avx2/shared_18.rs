//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `consolidate_xpasses_again_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i515f8fbceea46963(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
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
						let mut t10 = [0u32; 8];
						let mut t11 = t9;
						while t11 != 0 {
							let j = t11.trailing_zeros() as usize;
							t11 &= t11 - 1;
							let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
							t10[j] = if t12 { u32::MAX } else { 0 };
						}
						t8 = core::mem::transmute::<[u32; 8], R<1>>(t10);
						t7 = t8;
					}
					let t13: R<1> = R([vandq_u32(t7[0], live[0])]);
					if any(&t13) {
						let t14 = bits(&live);
						let mut t15 = t14;
						while t15 != 0 {
							let j = t15.trailing_zeros() as usize;
							t15 &= t15 - 1;
							i1f8468974e8540cf(l, lid0, x30, ph, 0u32);
						}
						break 't6;
					}
					let t16: R<1>;
					let t17 = bits(&live);
					let mut t18 = [0u32; 8];
					let mut t19 = t17;
					while t19 != 0 {
						let j = t19.trailing_zeros() as usize;
						t19 &= t19 - 1;
						let t20: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t21: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t22: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t24 = i905015204d4eb2ec(l, lid0, t0.as_ptr(), t20, t21, ph, t22, t23);
						t18[j] = if t24 { u32::MAX } else { 0 };
					}
					t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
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
					    (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t25)[j]);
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
							let mut t36 = [0u32; 8];
							let mut t37 = t35;
							while t37 != 0 {
								let j = t37.trailing_zeros() as usize;
								t37 &= t37 - 1;
								let t38: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
								let t39: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
								let t40: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t42 = i64bec85f128e4db9(l, lid0, splat(u32::MAX), t0.as_ptr(), t38, t39, ph, t40, t41);
								t36[j] = t42;
							}
							t34 = core::mem::transmute::<[u32; 8], R<1>>(t36);
						} else {
							let t43: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t44: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t45: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t47 = i64bec85f128e4db9(l, lid0, t32, t0.as_ptr(), t43, t44, ph, t45, t46);
							t34 = splat(t47);
						}
						t31 = R([vbslq_u32(t32[0], t34[0], t31[0])]);
					}
					{
						t31 = R([vbslq_u32(t33[0], t2[0], t31[0])]);
					}
					let t48 = bits(&live);
					let t49 = core::mem::transmute::<R<1>, [u32; 8]>(t31);
					let mut t50 = t48;
					while t50 != 0 {
						let j = t50.trailing_zeros() as usize;
						t50 &= t50 - 1;
						i1f8468974e8540cf(l, lid0, x30, ph, t49[j]);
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

/// `clif_tape_end`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51a4ff1fc7990920(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x1 + splat64((12u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t1 = lda_u32(t0, live);
	let t2 = splat(17u32);
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(t3[0], live[0])]);
	if any(&t4) {
		res = i4b17756640ebb13e(l, lid0, live, x0, x1, x2, x3);
		return res;
	}
	res = i21d2dc4891583041(l, lid0, live, x0, x1, x2, x3);
	return res;
}

/// `delta_start`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51ecf05e70658470(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let [mut x2, mut x3] = [Z1; 2];
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z1;
	x2 = Z1;
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t6 = [0u32; 16];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), x0, t5[j]);
				let t9: u64 = t8 as usize as u64;
				t6[j] = t9 as u32;
				t6[8 + j] = (t9 >> 32) as u32;
			}
			t3 = core::mem::transmute::<[u32; 16], R<2>>(t6);
		} else {
			t3 = iddf9ca741f902454(l, lid0, t0, x0, x3);
		}
		x4 = t3;
		let t10 = addrs_w(x4, t0);
		let t11: R<1>;
		let t12 = bits(&t0);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8);
				t14[j] = if t16 { u32::MAX } else { 0 };
			}
			t11 = core::mem::transmute::<[u32; 8], R<1>>(t14);
		} else {
			t11 = i4b7806d9e7fd4f05(l, lid0, t0, x4);
		}
		let t17: R<1> = R([vmvnq_u32(t11[0])]);
		let t18: R<1> = R([vandq_u32(t17[0], t0[0])]);
		if any(&t18) {
			let t19: R<1>;
			let t20 = bits(&t0);
			if t20.count_ones() <= 2 {
				let t21 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
				let mut t22 = [0u32; 8];
				let mut t23 = t20;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = i49d7f23fe7ab4cee(l, lid0, splat(u32::MAX), ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8);
					t22[j] = t24;
				}
				t19 = core::mem::transmute::<[u32; 8], R<1>>(t22);
			} else {
				t19 = i97e67a82281a670c(l, lid0, t0, x4);
			}
			let t25: R<1> = R([vaddq_u32(x2[0], t19[0])]);
			res = R([vbslq_u32(t0[0], t25[0], res[0])]);
			live = R([vbicq_u32(live[0], t0[0])]);
		}
		let t26: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t26) {
			let t27: R<1>;
			let t28 = bits(&t0);
			if t28.count_ones() <= 2 {
				let t29 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
				let mut t30 = [0u32; 8];
				let mut t31 = t28;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8);
					t30[j] = t32;
				}
				t27 = core::mem::transmute::<[u32; 8], R<1>>(t30);
			} else {
				t27 = ifffd04008e69d207(l, lid0, t0, x4);
			}
			let t33: R<1> = R([vaddq_u32(x2[0], t27[0])]);
			x2 = R([vbslq_u32(t0[0], t33[0], x2[0])]);
			let t34: R<1>;
			let t35 = bits(&t0);
			if t35.count_ones() <= 2 {
				let t36 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
				let mut t37 = [0u32; 8];
				let mut t38 = t35;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = i62d8bbccd25488cd(l, lid0, splat(u32::MAX), ((t36[8 + j] as u64) << 32 | t36[j] as u64) as usize as *const u8);
					t37[j] = t39;
				}
				t34 = core::mem::transmute::<[u32; 8], R<1>>(t37);
			} else {
				t34 = i096028717b329210(l, lid0, t0, x4);
			}
			x3 = t34;
		}
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		res = R([vbslq_u32(live[0], x2[0], res[0])]);
		return res;
	}
	res
}

/// `text_ok`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51f0db7d01b7c948(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let [mut x1, mut x2, mut x3] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 24);
	let mut t2 = live;
	loop {
		let t3 = i2c473966dc57ad45(l, lid0, t2, x0b, x0i, &mut x1, &mut x2);
		x3 = t3;
		let t4 = Z1;
		let t5: R<1> = R([vcneq_u32(t3[0], t4[0])]);
		t2 = R([vandq_u32(t2[0], t5[0])]);
		if !any(&t2) { break; }
		let t6 = splat(4294967295u32);
		let t7: R<1> = R([vceqq_u32(x3[0], t6[0])]);
		let t8: R<1> = R([vandq_u32(t2[0], t7[0])]);
		{
			let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t8[0], t9[0], res[0])]);
			live = R([vbicq_u32(live[0], t8[0])]);
		}
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		let t10 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t10[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `i128_lt`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51f172e069326144(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> bool {
    let a0: i64 = (x0.wrapping_add(8usize) as *const i64).read_unaligned();
    let a1: i64 = (x1.wrapping_add(8usize) as *const i64).read_unaligned();
    let a2: u64 = (x0 as *const u64).read_unaligned();
    let a3: u64 = (x1 as *const u64).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = a0 < a1;
	if !t0 {
		let mut t1: bool = a0 == a1;
		if t1 {
			t1 = a2 < a3;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `probe_cmp_at`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i520ca0db4675175e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = x0 + splat64(184u64);
	let t1 = ib6d0a4613eea13f2(l, lid0, live, x0, x1);
	res = ic37d0f68b8080f39(l, lid0, live, x0, t0, t1, x2);
	return res;
}

/// `wv_known_mask`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i520f3b4e29864296(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut x3: u32 = 0;
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	x2 = Z1;
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1: R<1>;
		let t2 = bits(&t0);
		if t2.count_ones() <= 2 {
			let t3 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t4 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t5 = [0u32; 8];
			let mut t6 = t2;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t3[8 + j] as u64) << 32 | t3[j] as u64) as usize as *const u8, t4[j]);
				t5[j] = t7;
			}
			t1 = core::mem::transmute::<[u32; 8], R<1>>(t5);
		} else {
			t1 = i6b371e870e33c626(l, lid0, t0, x0, x1);
		}
		let t8 = splat(x3);
		let t9: R<1> = R([vcltq_u32(t8[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t9[0])]);
		if !any(&t0) { break; }
		let t10: R<1>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t12[j], x3);
				t13[j] = t15;
			}
			t10 = core::mem::transmute::<[u32; 8], R<1>>(t13);
		} else {
			let t16 = splat(x3);
			t10 = i76407ef7fb0397e1(l, lid0, t0, x1, t16);
		}
		let t17: R<1>;
		let t18 = bits(&t0);
		if t18.count_ones() <= 2 {
			let t19 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t20 = core::mem::transmute::<R<1>, [u32; 8]>(t10);
			let mut t21 = [0u32; 8];
			let mut t22 = t18;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = id042711a209e12bd(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t20[j]);
				t21[j] = if t23 { u32::MAX } else { 0 };
			}
			t17 = core::mem::transmute::<[u32; 8], R<1>>(t21);
		} else {
			t17 = i8923314ba697ade8(l, lid0, t0, x0, t10);
		}
		let t24: R<1> = R([vandq_u32(t0[0], t17[0])]);
		{
			let t25 = splat(1u32.wrapping_shl(x3 as u32));
			let t26: R<1> = R([vorrq_u32(x2[0], t25[0])]);
			x2 = R([vbslq_u32(t24[0], t26[0], x2[0])]);
		}
		let t27: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t28 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = x2;
	return res;
}

/// `ord_a1`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5251d5b53e91f8ab(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(108usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(132usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(120usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = iedb8ce0982f937db(l, lid0, live, a0);
	let t1: u32;
	if (((t0).checked_rem(2u32).unwrap_or(0)) == (0u32)) {
		t1 = a1;
	} else {
		t1 = a2;
	}
	res = t1;
	return res;
}

/// `wv_present`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5261c9d5510b8e51(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2b: *const u8, x2i: u32, x3: R<1>, x4: R<1>, x5: R<1>, x6: R<1>, x7: R<1>) -> R<1> {
	let mut x9: [R<2>; 16] = [Z2; 16];
	let mut x10: u32 = 0;
	let [mut x8, mut x11, mut x12] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i5fc9e3d704c246fd(l, lid0, live, x1, x3, 1u32);
	let t1 = splat(1u32);
	x8 = R([vsubq_u32(t0[0], t1[0])]);
	let t2 = i6c98676ea913e5a0(l, lid0, live, x2b, x2i);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5 = i87b34815b3e2b351(l, lid0, t3, x0b, x0i, x1, x3, x5, x6, x8);
		let t6 = iota(x2i);
		let t7 = ix_on(t3, t6);
		let t8 = ld_u32(x2b.wrapping_add(40u64 as usize) as *const u8, t7, 256);
		let t9: R<1> = R([t8[0]]);
		let t10 = ge64s(t5, cat_w(t9, Z1));
		t4 = R([vbslq_u32(t3[0], t10[0], t4[0])]);
	}
	let t11: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		let t12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t11[0], t12[0], res[0])]);
		live = R([vbicq_u32(live[0], t11[0])]);
	}
	if any(&live) {
		x10 = 0u32;
		let mut t13 = live;
		loop {
			let t14 = splat(x10);
			let t15: R<1> = R([vcltq_u32(t14[0], x8[0])]);
			t13 = R([vandq_u32(t13[0], t15[0])]);
			if !any(&t13) { break; }
			let t16 = splat(x10);
			let t17 = i87b34815b3e2b351(l, lid0, t13, x0b, x0i, x1, x3, x5, x6, t16);
			let t18 = (x10 as u64).wrapping_mul(8u64) as usize / 8;
			x9[t18] = R(core::array::from_fn(|r| vbslq_u32(t13[0], t17[r], x9[t18][r])));
			let t19: R<1> = R([vandq_u32(t13[0], live[0])]);
			let t20 = x10;
			x10 = x10.wrapping_add(1u32);
		}
		x11 = i42ba3bd5bcedb8db(l, lid0, live, x0b, x0i, x1, x2b, x2i, x4, &mut x9, x8);
		let t21 = Z1;
		let t22: R<1> = R([vceqq_u32(x11[0], t21[0])]);
		let t23 = splat(2147483648u32);
		let t24: R<1> = R([vandq_u32(x11[0], t23[0])]);
		let t25: R<1> = R([vcneq_u32(t24[0], t21[0])]);
		let t26: R<1> = R([vorrq_u32(t22[0], t25[0])]);
		let t27: R<1> = R([vandq_u32(live[0], t26[0])]);
		{
			let t28 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t27[0], t28[0], res[0])]);
			live = R([vbicq_u32(live[0], t27[0])]);
		}
		if any(&live) {
			let t29 = splat(268435455u32);
			let t30: R<1> = R([vandq_u32(x11[0], t29[0])]);
			x12 = R([vsubq_u32(t30[0], t1[0])]);
			let t31: R<1> = R([vandq_u32(live[0], x7[0])]);
			let mut t32: R<1> = x7;
			if any(&t31) {
				let t33: R<1>;
				let t34 = bits(&t31);
				if t34.count_ones() <= 2 {
					let t35 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut t36 = [0u32; 8];
					let mut t37 = t34;
					while t37 != 0 {
						let j = t37.trailing_zeros() as usize;
						t37 &= t37 - 1;
						let t38 = i652e6620f433241a(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t35[j]);
						t36[j] = t38;
					}
					t33 = core::mem::transmute::<[u32; 8], R<1>>(t36);
				} else {
					t33 = i9a59188e17211526(l, lid0, t31, x2b, x2i, x4);
				}
				let t39: R<1> = R([vcgeq_u32(x12[0], t33[0])]);
				t32 = R([vbslq_u32(t31[0], t39[0], t32[0])]);
			}
			let t40: R<1> = R([vandq_u32(live[0], t32[0])]);
			let mut t41: R<1> = t32;
			if any(&t40) {
				let t42: R<1>;
				let t43 = bits(&t40);
				if t43.count_ones() <= 2 {
					let t44 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut t45 = [0u32; 8];
					let mut t46 = t43;
					while t46 != 0 {
						let j = t46.trailing_zeros() as usize;
						t46 &= t46 - 1;
						let t47 = i3e0b48153e3edc2e(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t44[j]);
						t45[j] = t47;
					}
					t42 = core::mem::transmute::<[u32; 8], R<1>>(t45);
				} else {
					t42 = iac484e3e92c7f526(l, lid0, t40, x2b, x2i, x4);
				}
				let t48: R<1> = R([vcltq_u32(x12[0], t42[0])]);
				t41 = R([vbslq_u32(t40[0], t48[0], t41[0])]);
			}
			let t49: R<1> = R([vandq_u32(live[0], t41[0])]);
			let mut t50: R<1> = t41;
			if any(&t49) {
				let t51: R<2>;
				let t52 = bits(&t49);
				if t52.count_ones() <= 2 {
					let t53 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut t54 = [0u32; 16];
					let mut t55 = t52;
					while t55 != 0 {
						let j = t55.trailing_zeros() as usize;
						t55 &= t55 - 1;
						let t56 = i2c7db2cdd5a0dede(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t53[j]);
						let t57: u64 = t56 as usize as u64;
						t54[j] = t57 as u32;
						t54[8 + j] = (t57 >> 32) as u32;
					}
					t51 = core::mem::transmute::<[u32; 16], R<2>>(t54);
				} else {
					t51 = i6e0352c6bf79f6ca(l, lid0, t49, x0b, x0i, x2b, x2i, x4);
				}
				let t58: R<1>;
				let t59 = bits(&t49);
				if t59.count_ones() <= 2 {
					let t60 = core::mem::transmute::<R<2>, [u32; 16]>(t51);
					let t61 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
					let mut t62 = [0u32; 8];
					let mut t63 = t59;
					while t63 != 0 {
						let j = t63.trailing_zeros() as usize;
						t63 &= t63 - 1;
						let t64 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t60[8 + j] as u64) << 32 | t60[j] as u64) as usize as *const u8, t61[j]);
						t62[j] = t64 as u32;
					}
					t58 = core::mem::transmute::<[u32; 8], R<1>>(t62);
				} else {
					t58 = i1c16358baa90b734(l, lid0, t49, t51, x12);
				}
				let t65 = splat(0i32 as u32);
				let t66: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t58[0]), vreinterpretq_s32_u32(t65[0]))]);
				t50 = R([vbslq_u32(t49[0], t66[0], t50[0])]);
			}
			res = R([vbslq_u32(live[0], t50[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `rr_field`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52a229a605005420(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = icb971b331acb4e16(l, lid0, live, x0, x1);
	let t1 = splat(!2147483648u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	res = R([vshlq_u32(t2[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	return res;
}

/// `seq_val`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52c02f2bd3c5fa42(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i04601883ceb9c1e3(l, lid0, live, x0b, x0i, x1b, x1i, x2);
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b as *const u8, t1, 32);
	let t3 = Z1;
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let mut t5 = Z2;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	if any(&t6) {
		let t8 = ix_on(t6, t0);
		let t9 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t8, 32);
		let t10 = ix_on(t6, t0);
		let t11 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t10, 32);
		let t12 = splat(3u32);
		let t13: R<1> = R([vcgeq_u32(t11[0], t12[0])]);
		let t14 = i3bbfba42b82c8d52(l, lid0, t6, x0b, x0i, x1b, x1i, x2, t13);
		let t15: R<2>;
		let t16 = bits(&t6);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<1>, [u32; 8]>(t9);
			let t18 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
			let t19 = core::mem::transmute::<R<2>, [u32; 16]>(t14);
			let mut t20 = [0u32; 16];
			let mut t21 = t16;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = iefb0112ff9c6b25b(l, lid0, splat(u32::MAX), t17[j], ((t18[8 + j] as u64) << 32 | t18[j] as u64) as i64, ((t19[8 + j] as u64) << 32 | t19[j] as u64) as i64);
				let t23: u64 = t22 as u64;
				t20[j] = t23 as u32;
				t20[8 + j] = (t23 >> 32) as u32;
			}
			t15 = core::mem::transmute::<[u32; 16], R<2>>(t20);
		} else {
			t15 = ie95de5869cc4d87b(l, lid0, t6, t9, x3, t14);
		}
		t5 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t15[r], t5[r])));
	}
	{
		t5 = R(core::array::from_fn(|r| vbslq_u32(t7[0], x3[r], t5[r])));
	}
	res = t5;
	return res;
}

/// `clif_f16_end`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53523699e40dc2b1(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = ie76245fb995fac5d(l, lid0, live, x0, x1, x2, x3);
	let t0 = ie59432a2b06fe4fd(l, lid0, live, x0, x1, x2, x3);
	let t1 = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_max::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t0)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x4)))));
	let t2 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t3 = lda_u32(t2, live);
	res = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t1)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t3)))));
	return res;
}

/// `ic_lower_bound`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5383e6322176828e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>) -> R<1> {
	let [mut x2, mut x3, mut x4] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	x2 = Z1;
	x3 = i2e9b44fd035b876b(l, lid0, live, x0);
	let mut t0 = live;
	loop {
		let t1: R<1> = R([vcltq_u32(x2[0], x3[0])]);
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2: R<1> = R([vaddq_u32(x2[0], x3[0])]);
		x4 = R([vshlq_u32(t2[0], vdupq_n_s32(-1))]);
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t6 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t7 = [0u32; 16];
			let mut t8 = t4;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, t6[j]);
				let t10: u64 = t9 as u64;
				t7[j] = t10 as u32;
				t7[8 + j] = (t10 >> 32) as u32;
			}
			t3 = core::mem::transmute::<[u32; 16], R<2>>(t7);
		} else {
			t3 = i2cab3e7538638aa3(l, lid0, t0, x0, x4);
		}
		let t11 = lt64s(t3, x1);
		let t12: R<1> = R([vandq_u32(t0[0], t11[0])]);
		{
			let t13 = splat(1u32);
			let t14: R<1> = R([vaddq_u32(x4[0], t13[0])]);
			x2 = R([vbslq_u32(t12[0], t14[0], x2[0])]);
		}
		let t15: R<1> = R([vbicq_u32(t0[0], t11[0])]);
		{
			x3 = R([vbslq_u32(t15[0], x4[0], x3[0])]);
		}
	}
	res = x2;
	return res;
}

/// `wave_source_scan_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5389896f49a6855e(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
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
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 8], R<1>>(t10);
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
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = ie5bce1b2a2bf2b13(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 8], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = ie5bce1b2a2bf2b13(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 8]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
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

/// `claim`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i538fece04b082df1(l: &Launch, lid0: u32, k: R<1>, arg5: *const u8, x1: u32, x2: u32, x3: u32) -> R<1> {
	let mut x4: *const u8 = core::ptr::null();
	let [mut x5, mut x6, mut x7] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = arg5.wrapping_add((60u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize);
	x5 = splat((x4 as *const u32).read_unaligned());
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2 = splat(x3);
		let t3: R<1> = R([vaddq_u32(x5[0], t2[0])]);
		let t4 = splat(1u32);
		let t5: R<1> = R([vsubq_u32(t3[0], t4[0])]);
		let t6 = splat(!x3.wrapping_sub(1u32));
		x6 = R([vandq_u32(t5[0], t6[0])]);
		let t7: R<1> = R([x6[0]]);
		let t8 = splat64(((x2 as u64) as usize as *const u8) as usize as u64) + cat_w(t7, Z1);
		let t9 = cat_w(lo(t8), hi(t8));
		let t10 = ib9c0127b0d67ad33(l, lid0, t0, arg5, x1, t9);
		let t11: R<1> = R([vmvnq_u32(t10[0])]);
		let t12: R<1> = R([vandq_u32(t0[0], t11[0])]);
		{
			let t13 = splat(4294967295u32);
			res = R([vbslq_u32(t12[0], t13[0], res[0])]);
			live = R([vbicq_u32(live[0], t12[0])]);
		}
		let t14: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t14) {
			let t15 = splat(x2);
			let t16: R<1> = R([vaddq_u32(x6[0], t15[0])]);
			x7 = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_cas(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(t14)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x4 as usize), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x5)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t16)))));
			let t17: R<1> = R([vceqq_u32(x7[0], x5[0])]);
			let t18: R<1> = R([vandq_u32(t14[0], t17[0])]);
			{
				res = R([vbslq_u32(t18[0], x6[0], res[0])]);
				live = R([vbicq_u32(live[0], t18[0])]);
			}
			let t19: R<1> = R([vandq_u32(t14[0], live[0])]);
			if any(&t19) {
				x5 = x7;
			}
		}
		let t20: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	res
}

/// `semi_change_semi_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53dc412348fb6c39(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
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
	if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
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
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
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
			    (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t11)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x36 = (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	let t16 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i20549924eea465bf(l, lid0, t0.as_ptr(), arg2, 1i32 != 0, t16, t17, t18, x30, x31, shared, shared_x28);
}

/// `delta_work`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53e5e8a0897535f6(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<2> {
	let [mut x1, mut x2] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 352);
	x1 = lda_u64(t2, live);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 352);
	let t5 = t4 + splat64(8u64);
	let t6 = x1 - splat64(1u64);
	let t7 = t6 * splat64(32u64);
	x2 = t5 + t7;
	let t8 = addrs_w(x2, live);
	let t9 = eq64(x1, splat64(0u64));
	let t10 = ldj_u32(|j| (t8[j] as *const u8) as *const u8);
	let t11 = splat(4294967295u32);
	let t12: R<1> = R([vcneq_u32(t10[0], t11[0])]);
	let t13: R<1> = R([vorrq_u32(t9[0], t12[0])]);
	let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
	{
		let t15 = splat64(0u64);
		res = R(core::array::from_fn(|r| vbslq_u32(t14[0], t15[r], res[r])));
		live = R([vbicq_u32(live[0], t14[0])]);
	}
	if any(&live) {
		let t16 = ix_on(live, t0);
		let t17 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t16, 352);
		let t18 = t17 + splat64(0u64.wrapping_mul(4u64));
		let t19 = lda_u32(t18, live);
		let t20 = x2 + splat64(16u64);
		let t21: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
		let t22 = ldj_u64(|j| (t21[j] as *const u8) as *const u8);
		let t23 = shr64(t22, 32u64 as u32);
		let t24: R<1> = R([t23[0]]);
		let t25: R<1> = R([vceqq_u32(t19[0], t24[0])]);
		let mut t26 = Z2;
		let t27: R<1> = R([vandq_u32(live[0], t25[0])]);
		let t28: R<1> = R([vbicq_u32(live[0], t25[0])]);
		if any(&t27) {
			let t29 = ix_on(t27, t0);
			let t30 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t29, 352);
			let t31 = ix_on(t27, t0);
			let t32 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t31, 352);
			let t33 = t32 + splat64(1u64.wrapping_mul(4u64));
			let t34 = lda_u32(t33, t27);
			let t35: R<1> = R([t34[0]]);
			let t36 = t30 - cat_w(t35, Z1);
			t26 = R(core::array::from_fn(|r| vbslq_u32(t27[0], t36[r], t26[r])));
		}
		if any(&t28) {
			let t37 = ix_on(t28, t0);
			let t38 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t37, 352);
			let t39 = t38 + splat64(0u64.wrapping_mul(4u64));
			let t40 = lda_u32(t39, t28);
			let t41 = Z1;
			let t42: R<1> = R([vceqq_u32(t40[0], t41[0])]);
			let mut t43 = Z2;
			let t44: R<1> = R([vandq_u32(t28[0], t42[0])]);
			let t45: R<1> = R([vbicq_u32(t28[0], t42[0])]);
			{
				let t46 = splat64(0u64);
				t43 = R(core::array::from_fn(|r| vbslq_u32(t44[0], t46[r], t43[r])));
			}
			if any(&t45) {
				let t47 = ix_on(t45, t0);
				let t48 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t47, 352);
				let t49 = t48 + splat64(2u64.wrapping_mul(4u64));
				let t50 = lda_u32(t49, t45);
				let t51 = x2 + splat64(16u64);
				let t52: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
				let t53 = ldj_u64(|j| (t52[j] as *const u8) as *const u8);
				let t54 = shr64(t53, 32u64 as u32);
				let t55: R<1> = R([t54[0]]);
				let t56: R<1> = R([vceqq_u32(t50[0], t55[0])]);
				let mut t57 = Z2;
				let t58: R<1> = R([vandq_u32(t45[0], t56[0])]);
				let t59: R<1> = R([vbicq_u32(t45[0], t56[0])]);
				if any(&t58) {
					let t60 = ix_on(t58, t0);
					let t61 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(8u64 as usize) as *const u8, t60, 352);
					let t62 = ix_on(t58, t0);
					let t63 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t62, 352);
					let t64 = t63 + splat64(3u64.wrapping_mul(4u64));
					let t65 = lda_u32(t64, t58);
					let t66: R<1> = R([t65[0]]);
					let t67 = t61 - cat_w(t66, Z1);
					t57 = R(core::array::from_fn(|r| vbslq_u32(t58[0], t67[r], t57[r])));
				}
				if any(&t59) {
					let t68 = ix_on(t59, t0);
					let t69 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t68, 352);
					let t70 = t69 + splat64(2u64.wrapping_mul(4u64));
					let t71 = lda_u32(t70, t59);
					let t72: R<1> = R([vceqq_u32(t71[0], t41[0])]);
					let mut t73 = Z2;
					let t74: R<1> = R([vandq_u32(t59[0], t72[0])]);
					let t75: R<1> = R([vbicq_u32(t59[0], t72[0])]);
					{
						let t76 = splat64(0u64);
						t73 = R(core::array::from_fn(|r| vbslq_u32(t74[0], t76[r], t73[r])));
					}
					if any(&t75) {
						let t77 = ix_on(t75, t0);
						let t78 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t77, 352);
						let t79 = t78 + splat64(4u64.wrapping_mul(4u64));
						let t80 = lda_u32(t79, t75);
						let t81 = x2 + splat64(16u64);
						let t82: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
						let t83 = ldj_u64(|j| (t82[j] as *const u8) as *const u8);
						let t84 = shr64(t83, 32u64 as u32);
						let t85: R<1> = R([t84[0]]);
						let t86: R<1> = R([vceqq_u32(t80[0], t85[0])]);
						let mut t87 = Z2;
						let t88: R<1> = R([vandq_u32(t75[0], t86[0])]);
						let t89: R<1> = R([vbicq_u32(t75[0], t86[0])]);
						if any(&t88) {
							let t90 = ix_on(t88, t0);
							let t91 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(16u64 as usize) as *const u8, t90, 352);
							let t92 = ix_on(t88, t0);
							let t93 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t92, 352);
							let t94 = t93 + splat64(5u64.wrapping_mul(4u64));
							let t95 = lda_u32(t94, t88);
							let t96: R<1> = R([t95[0]]);
							let t97 = t91 - cat_w(t96, Z1);
							t87 = R(core::array::from_fn(|r| vbslq_u32(t88[0], t97[r], t87[r])));
						}
						if any(&t89) {
							let t98 = ix_on(t89, t0);
							let t99 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t98, 352);
							let t100 = t99 + splat64(4u64.wrapping_mul(4u64));
							let t101 = lda_u32(t100, t89);
							let t102: R<1> = R([vceqq_u32(t101[0], t41[0])]);
							let mut t103 = Z2;
							let t104: R<1> = R([vandq_u32(t89[0], t102[0])]);
							let t105: R<1> = R([vbicq_u32(t89[0], t102[0])]);
							{
								let t106 = splat64(0u64);
								t103 = R(core::array::from_fn(|r| vbslq_u32(t104[0], t106[r], t103[r])));
							}
							if any(&t105) {
								let t107 = ix_on(t105, t0);
								let t108 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t107, 352);
								let t109 = t108 + splat64(6u64.wrapping_mul(4u64));
								let t110 = lda_u32(t109, t105);
								let t111 = x2 + splat64(16u64);
								let t112: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
								let t113 = ldj_u64(|j| (t112[j] as *const u8) as *const u8);
								let t114 = shr64(t113, 32u64 as u32);
								let t115: R<1> = R([t114[0]]);
								let t116: R<1> = R([vceqq_u32(t110[0], t115[0])]);
								let mut t117 = Z2;
								let t118: R<1> = R([vandq_u32(t105[0], t116[0])]);
								let t119: R<1> = R([vbicq_u32(t105[0], t116[0])]);
								if any(&t118) {
									let t120 = ix_on(t118, t0);
									let t121 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(24u64 as usize) as *const u8, t120, 352);
									let t122 = ix_on(t118, t0);
									let t123 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t122, 352);
									let t124 = t123 + splat64(7u64.wrapping_mul(4u64));
									let t125 = lda_u32(t124, t118);
									let t126: R<1> = R([t125[0]]);
									let t127 = t121 - cat_w(t126, Z1);
									t117 = R(core::array::from_fn(|r| vbslq_u32(t118[0], t127[r], t117[r])));
								}
								if any(&t119) {
									let t128 = ix_on(t119, t0);
									let t129 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t128, 352);
									let t130 = t129 + splat64(6u64.wrapping_mul(4u64));
									let t131 = lda_u32(t130, t119);
									let t132: R<1> = R([vceqq_u32(t131[0], t41[0])]);
									let mut t133 = Z2;
									let t134: R<1> = R([vandq_u32(t119[0], t132[0])]);
									let t135: R<1> = R([vbicq_u32(t119[0], t132[0])]);
									{
										let t136 = splat64(0u64);
										t133 = R(core::array::from_fn(|r| vbslq_u32(t134[0], t136[r], t133[r])));
									}
									if any(&t135) {
										let t137 = ix_on(t135, t0);
										let t138 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t137, 352);
										let t139 = t138 + splat64(8u64.wrapping_mul(4u64));
										let t140 = lda_u32(t139, t135);
										let t141 = x2 + splat64(16u64);
										let t142: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
										let t143 = ldj_u64(|j| (t142[j] as *const u8) as *const u8);
										let t144 = shr64(t143, 32u64 as u32);
										let t145: R<1> = R([t144[0]]);
										let t146: R<1> = R([vceqq_u32(t140[0], t145[0])]);
										let mut t147 = Z2;
										let t148: R<1> = R([vandq_u32(t135[0], t146[0])]);
										let t149: R<1> = R([vbicq_u32(t135[0], t146[0])]);
										if any(&t148) {
											let t150 = ix_on(t148, t0);
											let t151 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(32u64 as usize) as *const u8, t150, 352);
											let t152 = ix_on(t148, t0);
											let t153 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t152, 352);
											let t154 = t153 + splat64(9u64.wrapping_mul(4u64));
											let t155 = lda_u32(t154, t148);
											let t156: R<1> = R([t155[0]]);
											let t157 = t151 - cat_w(t156, Z1);
											t147 = R(core::array::from_fn(|r| vbslq_u32(t148[0], t157[r], t147[r])));
										}
										if any(&t149) {
											let t158 = ix_on(t149, t0);
											let t159 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t158, 352);
											let t160 = t159 + splat64(8u64.wrapping_mul(4u64));
											let t161 = lda_u32(t160, t149);
											let t162: R<1> = R([vceqq_u32(t161[0], t41[0])]);
											let mut t163 = Z2;
											let t164: R<1> = R([vandq_u32(t149[0], t162[0])]);
											let t165: R<1> = R([vbicq_u32(t149[0], t162[0])]);
											{
												let t166 = splat64(0u64);
												t163 = R(core::array::from_fn(|r| vbslq_u32(t164[0], t166[r], t163[r])));
											}
											if any(&t165) {
												let t167 = ix_on(t165, t0);
												let t168 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t167, 352);
												let t169 = t168 + splat64(10u64.wrapping_mul(4u64));
												let t170 = lda_u32(t169, t165);
												let t171 = x2 + splat64(16u64);
												let t172: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
												let t173 = ldj_u64(|j| (t172[j] as *const u8) as *const u8);
												let t174 = shr64(t173, 32u64 as u32);
												let t175: R<1> = R([t174[0]]);
												let t176: R<1> = R([vceqq_u32(t170[0], t175[0])]);
												let mut t177 = Z2;
												let t178: R<1> = R([vandq_u32(t165[0], t176[0])]);
												let t179: R<1> = R([vbicq_u32(t165[0], t176[0])]);
												if any(&t178) {
													let t180 = ix_on(t178, t0);
													let t181 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(40u64 as usize) as *const u8, t180, 352);
													let t182 = ix_on(t178, t0);
													let t183 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t182, 352);
													let t184 = t183 + splat64(11u64.wrapping_mul(4u64));
													let t185 = lda_u32(t184, t178);
													let t186: R<1> = R([t185[0]]);
													let t187 = t181 - cat_w(t186, Z1);
													t177 = R(core::array::from_fn(|r| vbslq_u32(t178[0], t187[r], t177[r])));
												}
												if any(&t179) {
													let t188 = ix_on(t179, t0);
													let t189 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t188, 352);
													let t190 = t189 + splat64(10u64.wrapping_mul(4u64));
													let t191 = lda_u32(t190, t179);
													let t192: R<1> = R([vceqq_u32(t191[0], t41[0])]);
													let mut t193 = Z2;
													let t194: R<1> = R([vandq_u32(t179[0], t192[0])]);
													let t195: R<1> = R([vbicq_u32(t179[0], t192[0])]);
													{
														let t196 = splat64(0u64);
														t193 = R(core::array::from_fn(|r| vbslq_u32(t194[0], t196[r], t193[r])));
													}
													if any(&t195) {
														let t197 = ix_on(t195, t0);
														let t198 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t197, 352);
														let t199 = t198 + splat64(12u64.wrapping_mul(4u64));
														let t200 = lda_u32(t199, t195);
														let t201 = x2 + splat64(16u64);
														let t202: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
														let t203 = ldj_u64(|j| (t202[j] as *const u8) as *const u8);
														let t204 = shr64(t203, 32u64 as u32);
														let t205: R<1> = R([t204[0]]);
														let t206: R<1> = R([vceqq_u32(t200[0], t205[0])]);
														let mut t207 = Z2;
														let t208: R<1> = R([vandq_u32(t195[0], t206[0])]);
														let t209: R<1> = R([vbicq_u32(t195[0], t206[0])]);
														if any(&t208) {
															let t210 = ix_on(t208, t0);
															let t211 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(48u64 as usize) as *const u8, t210, 352);
															let t212 = ix_on(t208, t0);
															let t213 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t212, 352);
															let t214 = t213 + splat64(13u64.wrapping_mul(4u64));
															let t215 = lda_u32(t214, t208);
															let t216: R<1> = R([t215[0]]);
															let t217 = t211 - cat_w(t216, Z1);
															t207 = R(core::array::from_fn(|r| vbslq_u32(t208[0], t217[r], t207[r])));
														}
														if any(&t209) {
															let t218 = ix_on(t209, t0);
															let t219 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t218, 352);
															let t220 = t219 + splat64(12u64.wrapping_mul(4u64));
															let t221 = lda_u32(t220, t209);
															let t222: R<1> = R([vceqq_u32(t221[0], t41[0])]);
															let mut t223 = Z2;
															let t224: R<1> = R([vandq_u32(t209[0], t222[0])]);
															let t225: R<1> = R([vbicq_u32(t209[0], t222[0])]);
															{
																let t226 = splat64(0u64);
																t223 = R(core::array::from_fn(|r| vbslq_u32(t224[0], t226[r], t223[r])));
															}
															if any(&t225) {
																let t227 = ix_on(t225, t0);
																let t228 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t227, 352);
																let t229 = t228 + splat64(14u64.wrapping_mul(4u64));
																let t230 = lda_u32(t229, t225);
																let t231 = x2 + splat64(16u64);
																let t232: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																let t233 = ldj_u64(|j| (t232[j] as *const u8) as *const u8);
																let t234 = shr64(t233, 32u64 as u32);
																let t235: R<1> = R([t234[0]]);
																let t236: R<1> = R([vceqq_u32(t230[0], t235[0])]);
																let mut t237 = Z2;
																let t238: R<1> = R([vandq_u32(t225[0], t236[0])]);
																let t239: R<1> = R([vbicq_u32(t225[0], t236[0])]);
																if any(&t238) {
																	let t240 = ix_on(t238, t0);
																	let t241 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(56u64 as usize) as *const u8, t240, 352);
																	let t242 = ix_on(t238, t0);
																	let t243 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t242, 352);
																	let t244 = t243 + splat64(15u64.wrapping_mul(4u64));
																	let t245 = lda_u32(t244, t238);
																	let t246: R<1> = R([t245[0]]);
																	let t247 = t241 - cat_w(t246, Z1);
																	t237 = R(core::array::from_fn(|r| vbslq_u32(t238[0], t247[r], t237[r])));
																}
																if any(&t239) {
																	let t248 = ix_on(t239, t0);
																	let t249 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t248, 352);
																	let t250 = t249 + splat64(14u64.wrapping_mul(4u64));
																	let t251 = lda_u32(t250, t239);
																	let t252: R<1> = R([vceqq_u32(t251[0], t41[0])]);
																	let mut t253 = Z2;
																	let t254: R<1> = R([vandq_u32(t239[0], t252[0])]);
																	let t255: R<1> = R([vbicq_u32(t239[0], t252[0])]);
																	{
																		let t256 = splat64(0u64);
																		t253 = R(core::array::from_fn(|r| vbslq_u32(t254[0], t256[r], t253[r])));
																	}
																	if any(&t255) {
																		let t257 = ix_on(t255, t0);
																		let t258 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t257, 352);
																		let t259 = t258 + splat64(16u64.wrapping_mul(4u64));
																		let t260 = lda_u32(t259, t255);
																		let t261 = x2 + splat64(16u64);
																		let t262: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																		let t263 = ldj_u64(|j| (t262[j] as *const u8) as *const u8);
																		let t264 = shr64(t263, 32u64 as u32);
																		let t265: R<1> = R([t264[0]]);
																		let t266: R<1> = R([vceqq_u32(t260[0], t265[0])]);
																		let mut t267 = Z2;
																		let t268: R<1> = R([vandq_u32(t255[0], t266[0])]);
																		let t269: R<1> = R([vbicq_u32(t255[0], t266[0])]);
																		if any(&t268) {
																			let t270 = ix_on(t268, t0);
																			let t271 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(64u64 as usize) as *const u8, t270, 352);
																			let t272 = ix_on(t268, t0);
																			let t273 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t272, 352);
																			let t274 = t273 + splat64(17u64.wrapping_mul(4u64));
																			let t275 = lda_u32(t274, t268);
																			let t276: R<1> = R([t275[0]]);
																			let t277 = t271 - cat_w(t276, Z1);
																			t267 = R(core::array::from_fn(|r| vbslq_u32(t268[0], t277[r], t267[r])));
																		}
																		if any(&t269) {
																			let t278 = ix_on(t269, t0);
																			let t279 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t278, 352);
																			let t280 = t279 + splat64(16u64.wrapping_mul(4u64));
																			let t281 = lda_u32(t280, t269);
																			let t282: R<1> = R([vceqq_u32(t281[0], t41[0])]);
																			let mut t283 = Z2;
																			let t284: R<1> = R([vandq_u32(t269[0], t282[0])]);
																			let t285: R<1> = R([vbicq_u32(t269[0], t282[0])]);
																			{
																				let t286 = splat64(0u64);
																				t283 = R(core::array::from_fn(|r| vbslq_u32(t284[0], t286[r], t283[r])));
																			}
																			if any(&t285) {
																				let t287 = ix_on(t285, t0);
																				let t288 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t287, 352);
																				let t289 = t288 + splat64(18u64.wrapping_mul(4u64));
																				let t290 = lda_u32(t289, t285);
																				let t291 = x2 + splat64(16u64);
																				let t292: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																				let t293 = ldj_u64(|j| (t292[j] as *const u8) as *const u8);
																				let t294 = shr64(t293, 32u64 as u32);
																				let t295: R<1> = R([t294[0]]);
																				let t296: R<1> = R([vceqq_u32(t290[0], t295[0])]);
																				let mut t297 = Z2;
																				let t298: R<1> = R([vandq_u32(t285[0], t296[0])]);
																				let t299: R<1> = R([vbicq_u32(t285[0], t296[0])]);
																				if any(&t298) {
																					let t300 = ix_on(t298, t0);
																					let t301 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(72u64 as usize) as *const u8, t300, 352);
																					let t302 = ix_on(t298, t0);
																					let t303 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t302, 352);
																					let t304 = t303 + splat64(19u64.wrapping_mul(4u64));
																					let t305 = lda_u32(t304, t298);
																					let t306: R<1> = R([t305[0]]);
																					let t307 = t301 - cat_w(t306, Z1);
																					t297 = R(core::array::from_fn(|r| vbslq_u32(t298[0], t307[r], t297[r])));
																				}
																				if any(&t299) {
																					let t308 = ix_on(t299, t0);
																					let t309 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t308, 352);
																					let t310 = t309 + splat64(18u64.wrapping_mul(4u64));
																					let t311 = lda_u32(t310, t299);
																					let t312: R<1> = R([vceqq_u32(t311[0], t41[0])]);
																					let mut t313 = Z2;
																					let t314: R<1> = R([vandq_u32(t299[0], t312[0])]);
																					let t315: R<1> = R([vbicq_u32(t299[0], t312[0])]);
																					{
																						let t316 = splat64(0u64);
																						t313 = R(core::array::from_fn(|r| vbslq_u32(t314[0], t316[r], t313[r])));
																					}
																					if any(&t315) {
																						let t317 = ix_on(t315, t0);
																						let t318 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t317, 352);
																						let t319 = t318 + splat64(20u64.wrapping_mul(4u64));
																						let t320 = lda_u32(t319, t315);
																						let t321 = x2 + splat64(16u64);
																						let t322: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																						let t323 = ldj_u64(|j| (t322[j] as *const u8) as *const u8);
																						let t324 = shr64(t323, 32u64 as u32);
																						let t325: R<1> = R([t324[0]]);
																						let t326: R<1> = R([vceqq_u32(t320[0], t325[0])]);
																						let mut t327 = Z2;
																						let t328: R<1> = R([vandq_u32(t315[0], t326[0])]);
																						let t329: R<1> = R([vbicq_u32(t315[0], t326[0])]);
																						if any(&t328) {
																							let t330 = ix_on(t328, t0);
																							let t331 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(80u64 as usize) as *const u8, t330, 352);
																							let t332 = ix_on(t328, t0);
																							let t333 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t332, 352);
																							let t334 = t333 + splat64(21u64.wrapping_mul(4u64));
																							let t335 = lda_u32(t334, t328);
																							let t336: R<1> = R([t335[0]]);
																							let t337 = t331 - cat_w(t336, Z1);
																							t327 = R(core::array::from_fn(|r| vbslq_u32(t328[0], t337[r], t327[r])));
																						}
																						if any(&t329) {
																							let t338 = ix_on(t329, t0);
																							let t339 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t338, 352);
																							let t340 = t339 + splat64(20u64.wrapping_mul(4u64));
																							let t341 = lda_u32(t340, t329);
																							let t342: R<1> = R([vceqq_u32(t341[0], t41[0])]);
																							let mut t343 = Z2;
																							let t344: R<1> = R([vandq_u32(t329[0], t342[0])]);
																							let t345: R<1> = R([vbicq_u32(t329[0], t342[0])]);
																							{
																								let t346 = splat64(0u64);
																								t343 = R(core::array::from_fn(|r| vbslq_u32(t344[0], t346[r], t343[r])));
																							}
																							if any(&t345) {
																								let t347 = ix_on(t345, t0);
																								let t348 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t347, 352);
																								let t349 = t348 + splat64(22u64.wrapping_mul(4u64));
																								let t350 = lda_u32(t349, t345);
																								let t351 = x2 + splat64(16u64);
																								let t352: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																								let t353 = ldj_u64(|j| (t352[j] as *const u8) as *const u8);
																								let t354 = shr64(t353, 32u64 as u32);
																								let t355: R<1> = R([t354[0]]);
																								let t356: R<1> = R([vceqq_u32(t350[0], t355[0])]);
																								let mut t357 = Z2;
																								let t358: R<1> = R([vandq_u32(t345[0], t356[0])]);
																								let t359: R<1> = R([vbicq_u32(t345[0], t356[0])]);
																								if any(&t358) {
																									let t360 = ix_on(t358, t0);
																									let t361 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(88u64 as usize) as *const u8, t360, 352);
																									let t362 = ix_on(t358, t0);
																									let t363 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t362, 352);
																									let t364 = t363 + splat64(23u64.wrapping_mul(4u64));
																									let t365 = lda_u32(t364, t358);
																									let t366: R<1> = R([t365[0]]);
																									let t367 = t361 - cat_w(t366, Z1);
																									t357 = R(core::array::from_fn(|r| vbslq_u32(t358[0], t367[r], t357[r])));
																								}
																								if any(&t359) {
																									let t368 = ix_on(t359, t0);
																									let t369 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t368, 352);
																									let t370 = t369 + splat64(22u64.wrapping_mul(4u64));
																									let t371 = lda_u32(t370, t359);
																									let t372: R<1> = R([vceqq_u32(t371[0], t41[0])]);
																									let mut t373 = Z2;
																									let t374: R<1> = R([vandq_u32(t359[0], t372[0])]);
																									let t375: R<1> = R([vbicq_u32(t359[0], t372[0])]);
																									{
																										let t376 = splat64(0u64);
																										t373 = R(core::array::from_fn(|r| vbslq_u32(t374[0], t376[r], t373[r])));
																									}
																									if any(&t375) {
																										let t377 = ix_on(t375, t0);
																										let t378 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t377, 352);
																										let t379 = t378 + splat64(24u64.wrapping_mul(4u64));
																										let t380 = lda_u32(t379, t375);
																										let t381 = x2 + splat64(16u64);
																										let t382: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																										let t383 = ldj_u64(|j| (t382[j] as *const u8) as *const u8);
																										let t384 = shr64(t383, 32u64 as u32);
																										let t385: R<1> = R([t384[0]]);
																										let t386: R<1> = R([vceqq_u32(t380[0], t385[0])]);
																										let mut t387 = Z2;
																										let t388: R<1> = R([vandq_u32(t375[0], t386[0])]);
																										let t389: R<1> = R([vbicq_u32(t375[0], t386[0])]);
																										if any(&t388) {
																											let t390 = ix_on(t388, t0);
																											let t391 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(96u64 as usize) as *const u8, t390, 352);
																											let t392 = ix_on(t388, t0);
																											let t393 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t392, 352);
																											let t394 = t393 + splat64(25u64.wrapping_mul(4u64));
																											let t395 = lda_u32(t394, t388);
																											let t396: R<1> = R([t395[0]]);
																											let t397 = t391 - cat_w(t396, Z1);
																											t387 = R(core::array::from_fn(|r| vbslq_u32(t388[0], t397[r], t387[r])));
																										}
																										if any(&t389) {
																											let t398 = ix_on(t389, t0);
																											let t399 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t398, 352);
																											let t400 = t399 + splat64(24u64.wrapping_mul(4u64));
																											let t401 = lda_u32(t400, t389);
																											let t402: R<1> = R([vceqq_u32(t401[0], t41[0])]);
																											let mut t403 = Z2;
																											let t404: R<1> = R([vandq_u32(t389[0], t402[0])]);
																											let t405: R<1> = R([vbicq_u32(t389[0], t402[0])]);
																											{
																												let t406 = splat64(0u64);
																												t403 = R(core::array::from_fn(|r| vbslq_u32(t404[0], t406[r], t403[r])));
																											}
																											if any(&t405) {
																												let t407 = ix_on(t405, t0);
																												let t408 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t407, 352);
																												let t409 = t408 + splat64(26u64.wrapping_mul(4u64));
																												let t410 = lda_u32(t409, t405);
																												let t411 = x2 + splat64(16u64);
																												let t412: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																												let t413 = ldj_u64(|j| (t412[j] as *const u8) as *const u8);
																												let t414 = shr64(t413, 32u64 as u32);
																												let t415: R<1> = R([t414[0]]);
																												let t416: R<1> = R([vceqq_u32(t410[0], t415[0])]);
																												let mut t417 = Z2;
																												let t418: R<1> = R([vandq_u32(t405[0], t416[0])]);
																												let t419: R<1> = R([vbicq_u32(t405[0], t416[0])]);
																												if any(&t418) {
																													let t420 = ix_on(t418, t0);
																													let t421 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(104u64 as usize) as *const u8, t420, 352);
																													let t422 = ix_on(t418, t0);
																													let t423 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t422, 352);
																													let t424 = t423 + splat64(27u64.wrapping_mul(4u64));
																													let t425 = lda_u32(t424, t418);
																													let t426: R<1> = R([t425[0]]);
																													let t427 = t421 - cat_w(t426, Z1);
																													t417 = R(core::array::from_fn(|r| vbslq_u32(t418[0], t427[r], t417[r])));
																												}
																												if any(&t419) {
																													let t428 = ix_on(t419, t0);
																													let t429 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t428, 352);
																													let t430 = t429 + splat64(26u64.wrapping_mul(4u64));
																													let t431 = lda_u32(t430, t419);
																													let t432: R<1> = R([vceqq_u32(t431[0], t41[0])]);
																													let mut t433 = Z2;
																													let t434: R<1> = R([vandq_u32(t419[0], t432[0])]);
																													let t435: R<1> = R([vbicq_u32(t419[0], t432[0])]);
																													{
																														let t436 = splat64(0u64);
																														t433 = R(core::array::from_fn(|r| vbslq_u32(t434[0], t436[r], t433[r])));
																													}
																													if any(&t435) {
																														let t437 = ix_on(t435, t0);
																														let t438 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t437, 352);
																														let t439 = t438 + splat64(28u64.wrapping_mul(4u64));
																														let t440 = lda_u32(t439, t435);
																														let t441 = x2 + splat64(16u64);
																														let t442: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																														let t443 = ldj_u64(|j| (t442[j] as *const u8) as *const u8);
																														let t444 = shr64(t443, 32u64 as u32);
																														let t445: R<1> = R([t444[0]]);
																														let t446: R<1> = R([vceqq_u32(t440[0], t445[0])]);
																														let mut t447 = Z2;
																														let t448: R<1> = R([vandq_u32(t435[0], t446[0])]);
																														let t449: R<1> = R([vbicq_u32(t435[0], t446[0])]);
																														if any(&t448) {
																															let t450 = ix_on(t448, t0);
																															let t451 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(112u64 as usize) as *const u8, t450, 352);
																															let t452 = ix_on(t448, t0);
																															let t453 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t452, 352);
																															let t454 = t453 + splat64(29u64.wrapping_mul(4u64));
																															let t455 = lda_u32(t454, t448);
																															let t456: R<1> = R([t455[0]]);
																															let t457 = t451 - cat_w(t456, Z1);
																															t447 = R(core::array::from_fn(|r| vbslq_u32(t448[0], t457[r], t447[r])));
																														}
																														if any(&t449) {
																															let t458 = ix_on(t449, t0);
																															let t459 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t458, 352);
																															let t460 = t459 + splat64(28u64.wrapping_mul(4u64));
																															let t461 = lda_u32(t460, t449);
																															let t462: R<1> = R([vceqq_u32(t461[0], t41[0])]);
																															let mut t463 = Z2;
																															let t464: R<1> = R([vandq_u32(t449[0], t462[0])]);
																															let t465: R<1> = R([vbicq_u32(t449[0], t462[0])]);
																															{
																																let t466 = splat64(0u64);
																																t463 = R(core::array::from_fn(|r| vbslq_u32(t464[0], t466[r], t463[r])));
																															}
																															if any(&t465) {
																																let t467 = ix_on(t465, t0);
																																let t468 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t467, 352);
																																let t469 = t468 + splat64(30u64.wrapping_mul(4u64));
																																let t470 = lda_u32(t469, t465);
																																let t471 = x2 + splat64(16u64);
																																let t472: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																let t473 = ldj_u64(|j| (t472[j] as *const u8) as *const u8);
																																let t474 = shr64(t473, 32u64 as u32);
																																let t475: R<1> = R([t474[0]]);
																																let t476: R<1> = R([vceqq_u32(t470[0], t475[0])]);
																																let mut t477 = Z2;
																																let t478: R<1> = R([vandq_u32(t465[0], t476[0])]);
																																let t479: R<1> = R([vbicq_u32(t465[0], t476[0])]);
																																if any(&t478) {
																																	let t480 = ix_on(t478, t0);
																																	let t481 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(120u64 as usize) as *const u8, t480, 352);
																																	let t482 = ix_on(t478, t0);
																																	let t483 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t482, 352);
																																	let t484 = t483 + splat64(31u64.wrapping_mul(4u64));
																																	let t485 = lda_u32(t484, t478);
																																	let t486: R<1> = R([t485[0]]);
																																	let t487 = t481 - cat_w(t486, Z1);
																																	t477 = R(core::array::from_fn(|r| vbslq_u32(t478[0], t487[r], t477[r])));
																																}
																																if any(&t479) {
																																	let t488 = ix_on(t479, t0);
																																	let t489 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t488, 352);
																																	let t490 = t489 + splat64(30u64.wrapping_mul(4u64));
																																	let t491 = lda_u32(t490, t479);
																																	let t492: R<1> = R([vceqq_u32(t491[0], t41[0])]);
																																	let mut t493 = Z2;
																																	let t494: R<1> = R([vandq_u32(t479[0], t492[0])]);
																																	let t495: R<1> = R([vbicq_u32(t479[0], t492[0])]);
																																	{
																																		let t496 = splat64(0u64);
																																		t493 = R(core::array::from_fn(|r| vbslq_u32(t494[0], t496[r], t493[r])));
																																	}
																																	if any(&t495) {
																																		let t497 = ix_on(t495, t0);
																																		let t498 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t497, 352);
																																		let t499 = t498 + splat64(32u64.wrapping_mul(4u64));
																																		let t500 = lda_u32(t499, t495);
																																		let t501 = x2 + splat64(16u64);
																																		let t502: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																		let t503 = ldj_u64(|j| (t502[j] as *const u8) as *const u8);
																																		let t504 = shr64(t503, 32u64 as u32);
																																		let t505: R<1> = R([t504[0]]);
																																		let t506: R<1> = R([vceqq_u32(t500[0], t505[0])]);
																																		let mut t507 = Z2;
																																		let t508: R<1> = R([vandq_u32(t495[0], t506[0])]);
																																		let t509: R<1> = R([vbicq_u32(t495[0], t506[0])]);
																																		if any(&t508) {
																																			let t510 = ix_on(t508, t0);
																																			let t511 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(128u64 as usize) as *const u8, t510, 352);
																																			let t512 = ix_on(t508, t0);
																																			let t513 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t512, 352);
																																			let t514 = t513 + splat64(33u64.wrapping_mul(4u64));
																																			let t515 = lda_u32(t514, t508);
																																			let t516: R<1> = R([t515[0]]);
																																			let t517 = t511 - cat_w(t516, Z1);
																																			t507 = R(core::array::from_fn(|r| vbslq_u32(t508[0], t517[r], t507[r])));
																																		}
																																		if any(&t509) {
																																			let t518 = ix_on(t509, t0);
																																			let t519 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t518, 352);
																																			let t520 = t519 + splat64(32u64.wrapping_mul(4u64));
																																			let t521 = lda_u32(t520, t509);
																																			let t522: R<1> = R([vceqq_u32(t521[0], t41[0])]);
																																			let mut t523 = Z2;
																																			let t524: R<1> = R([vandq_u32(t509[0], t522[0])]);
																																			let t525: R<1> = R([vbicq_u32(t509[0], t522[0])]);
																																			{
																																				let t526 = splat64(0u64);
																																				t523 = R(core::array::from_fn(|r| vbslq_u32(t524[0], t526[r], t523[r])));
																																			}
																																			if any(&t525) {
																																				let t527 = ix_on(t525, t0);
																																				let t528 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t527, 352);
																																				let t529 = t528 + splat64(34u64.wrapping_mul(4u64));
																																				let t530 = lda_u32(t529, t525);
																																				let t531 = x2 + splat64(16u64);
																																				let t532: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																				let t533 = ldj_u64(|j| (t532[j] as *const u8) as *const u8);
																																				let t534 = shr64(t533, 32u64 as u32);
																																				let t535: R<1> = R([t534[0]]);
																																				let t536: R<1> = R([vceqq_u32(t530[0], t535[0])]);
																																				let mut t537 = Z2;
																																				let t538: R<1> = R([vandq_u32(t525[0], t536[0])]);
																																				let t539: R<1> = R([vbicq_u32(t525[0], t536[0])]);
																																				if any(&t538) {
																																					let t540 = ix_on(t538, t0);
																																					let t541 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(136u64 as usize) as *const u8, t540, 352);
																																					let t542 = ix_on(t538, t0);
																																					let t543 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t542, 352);
																																					let t544 = t543 + splat64(35u64.wrapping_mul(4u64));
																																					let t545 = lda_u32(t544, t538);
																																					let t546: R<1> = R([t545[0]]);
																																					let t547 = t541 - cat_w(t546, Z1);
																																					t537 = R(core::array::from_fn(|r| vbslq_u32(t538[0], t547[r], t537[r])));
																																				}
																																				if any(&t539) {
																																					let t548 = ix_on(t539, t0);
																																					let t549 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t548, 352);
																																					let t550 = t549 + splat64(34u64.wrapping_mul(4u64));
																																					let t551 = lda_u32(t550, t539);
																																					let t552: R<1> = R([vceqq_u32(t551[0], t41[0])]);
																																					let mut t553 = Z2;
																																					let t554: R<1> = R([vandq_u32(t539[0], t552[0])]);
																																					let t555: R<1> = R([vbicq_u32(t539[0], t552[0])]);
																																					{
																																						let t556 = splat64(0u64);
																																						t553 = R(core::array::from_fn(|r| vbslq_u32(t554[0], t556[r], t553[r])));
																																					}
																																					if any(&t555) {
																																						let t557 = ix_on(t555, t0);
																																						let t558 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t557, 352);
																																						let t559 = t558 + splat64(36u64.wrapping_mul(4u64));
																																						let t560 = lda_u32(t559, t555);
																																						let t561 = x2 + splat64(16u64);
																																						let t562: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																						let t563 = ldj_u64(|j| (t562[j] as *const u8) as *const u8);
																																						let t564 = shr64(t563, 32u64 as u32);
																																						let t565: R<1> = R([t564[0]]);
																																						let t566: R<1> = R([vceqq_u32(t560[0], t565[0])]);
																																						let mut t567 = Z2;
																																						let t568: R<1> = R([vandq_u32(t555[0], t566[0])]);
																																						let t569: R<1> = R([vbicq_u32(t555[0], t566[0])]);
																																						if any(&t568) {
																																							let t570 = ix_on(t568, t0);
																																							let t571 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(144u64 as usize) as *const u8, t570, 352);
																																							let t572 = ix_on(t568, t0);
																																							let t573 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t572, 352);
																																							let t574 = t573 + splat64(37u64.wrapping_mul(4u64));
																																							let t575 = lda_u32(t574, t568);
																																							let t576: R<1> = R([t575[0]]);
																																							let t577 = t571 - cat_w(t576, Z1);
																																							t567 = R(core::array::from_fn(|r| vbslq_u32(t568[0], t577[r], t567[r])));
																																						}
																																						if any(&t569) {
																																							let t578 = ix_on(t569, t0);
																																							let t579 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t578, 352);
																																							let t580 = t579 + splat64(36u64.wrapping_mul(4u64));
																																							let t581 = lda_u32(t580, t569);
																																							let t582: R<1> = R([vceqq_u32(t581[0], t41[0])]);
																																							let mut t583 = Z2;
																																							let t584: R<1> = R([vandq_u32(t569[0], t582[0])]);
																																							let t585: R<1> = R([vbicq_u32(t569[0], t582[0])]);
																																							{
																																								let t586 = splat64(0u64);
																																								t583 = R(core::array::from_fn(|r| vbslq_u32(t584[0], t586[r], t583[r])));
																																							}
																																							if any(&t585) {
																																								let t587 = ix_on(t585, t0);
																																								let t588 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t587, 352);
																																								let t589 = t588 + splat64(38u64.wrapping_mul(4u64));
																																								let t590 = lda_u32(t589, t585);
																																								let t591 = x2 + splat64(16u64);
																																								let t592: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																								let t593 = ldj_u64(|j| (t592[j] as *const u8) as *const u8);
																																								let t594 = shr64(t593, 32u64 as u32);
																																								let t595: R<1> = R([t594[0]]);
																																								let t596: R<1> = R([vceqq_u32(t590[0], t595[0])]);
																																								let mut t597 = Z2;
																																								let t598: R<1> = R([vandq_u32(t585[0], t596[0])]);
																																								let t599: R<1> = R([vbicq_u32(t585[0], t596[0])]);
																																								if any(&t598) {
																																									let t600 = ix_on(t598, t0);
																																									let t601 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(152u64 as usize) as *const u8, t600, 352);
																																									let t602 = ix_on(t598, t0);
																																									let t603 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t602, 352);
																																									let t604 = t603 + splat64(39u64.wrapping_mul(4u64));
																																									let t605 = lda_u32(t604, t598);
																																									let t606: R<1> = R([t605[0]]);
																																									let t607 = t601 - cat_w(t606, Z1);
																																									t597 = R(core::array::from_fn(|r| vbslq_u32(t598[0], t607[r], t597[r])));
																																								}
																																								if any(&t599) {
																																									let t608 = ix_on(t599, t0);
																																									let t609 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t608, 352);
																																									let t610 = t609 + splat64(38u64.wrapping_mul(4u64));
																																									let t611 = lda_u32(t610, t599);
																																									let t612: R<1> = R([vceqq_u32(t611[0], t41[0])]);
																																									let mut t613 = Z2;
																																									let t614: R<1> = R([vandq_u32(t599[0], t612[0])]);
																																									let t615: R<1> = R([vbicq_u32(t599[0], t612[0])]);
																																									{
																																										let t616 = splat64(0u64);
																																										t613 = R(core::array::from_fn(|r| vbslq_u32(t614[0], t616[r], t613[r])));
																																									}
																																									{
																																										let t617 = splat64(0u64);
																																										t613 = R(core::array::from_fn(|r| vbslq_u32(t615[0], t617[r], t613[r])));
																																									}
																																									t597 = R(core::array::from_fn(|r| vbslq_u32(t599[0], t613[r], t597[r])));
																																								}
																																								t583 = R(core::array::from_fn(|r| vbslq_u32(t585[0], t597[r], t583[r])));
																																							}
																																							t567 = R(core::array::from_fn(|r| vbslq_u32(t569[0], t583[r], t567[r])));
																																						}
																																						t553 = R(core::array::from_fn(|r| vbslq_u32(t555[0], t567[r], t553[r])));
																																					}
																																					t537 = R(core::array::from_fn(|r| vbslq_u32(t539[0], t553[r], t537[r])));
																																				}
																																				t523 = R(core::array::from_fn(|r| vbslq_u32(t525[0], t537[r], t523[r])));
																																			}
																																			t507 = R(core::array::from_fn(|r| vbslq_u32(t509[0], t523[r], t507[r])));
																																		}
																																		t493 = R(core::array::from_fn(|r| vbslq_u32(t495[0], t507[r], t493[r])));
																																	}
																																	t477 = R(core::array::from_fn(|r| vbslq_u32(t479[0], t493[r], t477[r])));
																																}
																																t463 = R(core::array::from_fn(|r| vbslq_u32(t465[0], t477[r], t463[r])));
																															}
																															t447 = R(core::array::from_fn(|r| vbslq_u32(t449[0], t463[r], t447[r])));
																														}
																														t433 = R(core::array::from_fn(|r| vbslq_u32(t435[0], t447[r], t433[r])));
																													}
																													t417 = R(core::array::from_fn(|r| vbslq_u32(t419[0], t433[r], t417[r])));
																												}
																												t403 = R(core::array::from_fn(|r| vbslq_u32(t405[0], t417[r], t403[r])));
																											}
																											t387 = R(core::array::from_fn(|r| vbslq_u32(t389[0], t403[r], t387[r])));
																										}
																										t373 = R(core::array::from_fn(|r| vbslq_u32(t375[0], t387[r], t373[r])));
																									}
																									t357 = R(core::array::from_fn(|r| vbslq_u32(t359[0], t373[r], t357[r])));
																								}
																								t343 = R(core::array::from_fn(|r| vbslq_u32(t345[0], t357[r], t343[r])));
																							}
																							t327 = R(core::array::from_fn(|r| vbslq_u32(t329[0], t343[r], t327[r])));
																						}
																						t313 = R(core::array::from_fn(|r| vbslq_u32(t315[0], t327[r], t313[r])));
																					}
																					t297 = R(core::array::from_fn(|r| vbslq_u32(t299[0], t313[r], t297[r])));
																				}
																				t283 = R(core::array::from_fn(|r| vbslq_u32(t285[0], t297[r], t283[r])));
																			}
																			t267 = R(core::array::from_fn(|r| vbslq_u32(t269[0], t283[r], t267[r])));
																		}
																		t253 = R(core::array::from_fn(|r| vbslq_u32(t255[0], t267[r], t253[r])));
																	}
																	t237 = R(core::array::from_fn(|r| vbslq_u32(t239[0], t253[r], t237[r])));
																}
																t223 = R(core::array::from_fn(|r| vbslq_u32(t225[0], t237[r], t223[r])));
															}
															t207 = R(core::array::from_fn(|r| vbslq_u32(t209[0], t223[r], t207[r])));
														}
														t193 = R(core::array::from_fn(|r| vbslq_u32(t195[0], t207[r], t193[r])));
													}
													t177 = R(core::array::from_fn(|r| vbslq_u32(t179[0], t193[r], t177[r])));
												}
												t163 = R(core::array::from_fn(|r| vbslq_u32(t165[0], t177[r], t163[r])));
											}
											t147 = R(core::array::from_fn(|r| vbslq_u32(t149[0], t163[r], t147[r])));
										}
										t133 = R(core::array::from_fn(|r| vbslq_u32(t135[0], t147[r], t133[r])));
									}
									t117 = R(core::array::from_fn(|r| vbslq_u32(t119[0], t133[r], t117[r])));
								}
								t103 = R(core::array::from_fn(|r| vbslq_u32(t105[0], t117[r], t103[r])));
							}
							t87 = R(core::array::from_fn(|r| vbslq_u32(t89[0], t103[r], t87[r])));
						}
						t73 = R(core::array::from_fn(|r| vbslq_u32(t75[0], t87[r], t73[r])));
					}
					t57 = R(core::array::from_fn(|r| vbslq_u32(t59[0], t73[r], t57[r])));
				}
				t43 = R(core::array::from_fn(|r| vbslq_u32(t45[0], t57[r], t43[r])));
			}
			t26 = R(core::array::from_fn(|r| vbslq_u32(t28[0], t43[r], t26[r])));
		}
		let t618 = x2 + splat64(16u64);
		let t619: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
		let t620 = ldj_u64(|j| (t619[j] as *const u8) as *const u8);
		let t621: R<1> = R([t620[0]]);
		let t622: R<1> = R([t621[0]]);
		let t623 = t26 + cat_w(t622, Z1);
		let t624 = t623 + splat64(320u64);
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t624[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `xt_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i54093a01cf59b100(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: R<1>, x5: *const u8) -> [u8; 256] {
	let mut x6 = [0u8; 256];
	let mut live = k;
	let mut res: [u8; 256] = [0u8; 256];
	if !any(&live) { return res; }
	if any(&live) { core::ptr::copy(x0, (x6.as_mut_ptr() as *const u8) as *mut u8, 176); }
	((x6.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut *const u8).write_unaligned(x1);
	((x6.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut *const u8).write_unaligned(x2);
	((x6.as_mut_ptr() as *const u8).wrapping_add(192usize) as *mut *const u8).write_unaligned(x3);
	let t0 = bits(&live);
	if t0 != 0 {
	    let j = 31 - t0.leading_zeros() as usize;
	    ((x6.as_mut_ptr() as *const u8).wrapping_add(200usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x4)[j]);
	}
	if any(&live) { core::ptr::copy(x5, (x6.as_mut_ptr() as *const u8).wrapping_add(208usize) as *mut u8, 48); }
	res = ((x6.as_mut_ptr() as *const u8) as *const [u8; 256]).read_unaligned();
	return res;
}

/// `text_unicode`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5536b52cbd28c1c4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x1 as *const u32).read_unaligned();
	let mut t0: bool = x2 < a0;
	if t0 {
		t0 = ((a1.wrapping_add((x2 as u64) as usize) as *const u8).read_unaligned() as i32) == 123i32;
	}
	if t0 {
		x3 = x2.wrapping_add(1u32);
		x4 = x3;
		loop {
			let mut t1: bool = x4 < a0;
			if t1 {
				t1 = ((a1.wrapping_add((x4 as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
			}
			if !t1 { break; }
			let t2 = x4;
			x4 = x4.wrapping_add(1u32);
		}
		let t3: u32;
		if ((x4) < (a0)) {
			t3 = x4.wrapping_add(1u32);
		} else {
			t3 = x4;
		}
		x5 = t3;
	} else {
		x3 = x2;
		let t4 = i46bc823a217b297b(l, lid0, live, a1, x2, a0, 4u32);
		x5 = t4;
		x4 = t4;
		if ((x4) == (4294967295u32)) {
			res = 4294967295u32;
			return res;
		}
	}
	x6 = ie82998d9b2da8f8a(l, lid0, live, a1, x3, x4);
	(x1 as *mut u32).write_unaligned(x5);
	if ((x6) == (4294967295u32)) {
		res = 4294967295u32;
		return res;
	}
	let mut t5: bool = x6 >= 55296u32;
	if t5 {
		t5 = x6 < 56320u32;
	}
	let mut t6: bool = t5;
	if t6 {
		t6 = x5.wrapping_add(1u32) < a0;
	}
	let mut t7: bool = t6;
	if t7 {
		t7 = ((a1.wrapping_add((x5 as u64) as usize) as *const u8).read_unaligned() as i32) == 92i32;
	}
	let mut t8: bool = t7;
	if t8 {
		t8 = ((a1.wrapping_add((x5.wrapping_add(1u32) as u64) as usize) as *const u8).read_unaligned() as i32) == 117i32;
	}
	if t8 {
		x7 = i46bc823a217b297b(l, lid0, live, a1, x5.wrapping_add(2u32), a0, 4u32);
		let t9: u32;
		if ((x7) == (4294967295u32)) {
			t9 = 4294967295u32;
		} else {
			t9 = ie82998d9b2da8f8a(l, lid0, live, a1, x5.wrapping_add(2u32), x7);
		}
		x8 = t9;
		let mut t10: bool = x8 >= 56320u32;
		if t10 {
			t10 = x8 < 57344u32;
		}
		if t10 {
			(x1 as *mut u32).write_unaligned(x7);
			res = 65536u32.wrapping_add(x6.wrapping_sub(55296u32).wrapping_shl(10u32 as u32)).wrapping_add(x8.wrapping_sub(56320u32));
			return res;
		}
	}
	let t11 = i79dee5d0bcb56b80(l, lid0, live, x6);
	let t12: u32;
	if t11 {
		t12 = x6;
	} else {
		t12 = 4294967295u32;
	}
	res = t12;
	return res;
}

/// `probe_cmp`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5561ceb9853b0c5c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2: R<1> = R([vcltq_u32(t1[0], x3[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<1>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i6cf357adfb835b57(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = core::mem::transmute::<[u32; 8], R<1>>(t6);
		} else {
			let t9 = splat(x4);
			t3 = i365feb83d7ee1fe2(l, lid0, t0, x0, t9);
		}
		x5 = i2d4d1bab780a93b3(l, lid0, t0, x1b, x1i, x2, t3);
		let t10: R<2>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ieb272e1d7911abcf(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 16], R<2>>(t13);
		} else {
			t10 = i01d0765df0b07b90(l, lid0, t0, x0, x4);
		}
		x6 = t10;
		let t17 = ne64(x5, x6);
		let t18: R<1> = R([vandq_u32(t0[0], t17[0])]);
		{
			let t19 = lt64s(x5, x6);
			let mut t20 = Z1;
			let t21: R<1> = R([vandq_u32(t18[0], t19[0])]);
			let t22: R<1> = R([vbicq_u32(t18[0], t19[0])]);
			{
				let t23 = splat((-1i32) as u32);
				t20 = R([vbslq_u32(t21[0], t23[0], t20[0])]);
			}
			{
				let t24 = splat(1i32 as u32);
				t20 = R([vbslq_u32(t22[0], t24[0], t20[0])]);
			}
			res = R([vbslq_u32(t18[0], t20[0], res[0])]);
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		let t25: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t27 = splat(0i32 as u32);
		res = R([vbslq_u32(live[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `fx_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i556270d6317fc0ac(l: &Launch, lid0: u32, k: R<1>, arg1: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> [u8; 48] {
	let mut x6_0: *const u8 = core::ptr::null();
	let mut x6_8: *const u8 = core::ptr::null();
	let mut x6_16: *const u8 = core::ptr::null();
	let mut x6_24: u32 = 0;
	let mut x6_28: u32 = 0;
	let mut x6_32: u32 = 0;
	let mut x6_36: u32 = 0;
	let mut x6_40: u32 = 0;
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: [u8; 48] = [0u8; 48];
	if !any(&live) { return res; }
	x6_0 = arg1;
	x6_8 = x1;
	x6_16 = x2;
	x6_24 = x3;
	x6_28 = x4;
	x6_32 = (x1.wrapping_add(352usize) as *const u32).read_unaligned();
	x6_36 = (x1.wrapping_add(364usize) as *const u32).read_unaligned();
	x6_40 = (x1.wrapping_add(368usize) as *const u32).read_unaligned();
	x6_44 = x5;
	let mut t0 = [0u8; 48];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x6_0);
	(t0.as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x6_8);
	(t0.as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x6_16);
	(t0.as_mut_ptr().add(24) as *mut u32).write_unaligned(x6_24);
	(t0.as_mut_ptr().add(28) as *mut u32).write_unaligned(x6_28);
	(t0.as_mut_ptr().add(32) as *mut u32).write_unaligned(x6_32);
	(t0.as_mut_ptr().add(36) as *mut u32).write_unaligned(x6_36);
	(t0.as_mut_ptr().add(40) as *mut u32).write_unaligned(x6_40);
	(t0.as_mut_ptr().add(44) as *mut u32).write_unaligned(x6_44);
	res = (t0.as_ptr() as *const [u8; 48]).read_unaligned();
	return res;
}

/// `merge_pscan_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i559eddcc9bd4ed78(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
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
	if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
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
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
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
			    (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t11)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x36 = (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	let t16 = i841aecc0a15585cd(l, lid0, splat(u32::MAX), t0.as_ptr(), arg1, arg2, 0i32 != 0);
	let t17 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t17, (t16.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x39 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = ibb398414e703c345(l, lid0, splat(u32::MAX), t18.as_ptr());
	let t21 = if9ee2fac816f33cf(l, lid0, splat(u32::MAX), t19, t16.as_ptr(), t20);
	i9114776ecfc31c91(l, lid0, t18.as_ptr(), x39, x30, x31, shared, arg5);
	i47b06e8bdd5b59f3(l, lid0, t18.as_ptr(), t21.as_ptr(), x30, x31, shared_x28);
}

/// `merge_encruns_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55f01cebc51373fc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_80: u32 = 0;
	let mut x9_88: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i841aecc0a15585cd(l, lid0, live, x0, x1, x2, 0i32 != 0);
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
	let t5 = if9ee2fac816f33cf(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_80 = (t5.as_ptr().wrapping_add(80) as *const u32).read_unaligned();
	x9_88 = (t5.as_ptr().wrapping_add(88) as *const u32).read_unaligned();
	let t6 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		let t8: u32;
		if ((x9_88) > (1u32)) {
			t8 = x9_88;
		} else {
			t8 = 1u32;
		}
		t7 = x9_80.wrapping_mul(t8);
	}
	res = t7;
	return res;
}

/// `sk_bucket`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55fab4fe745dd830(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = (x0.wrapping_shr(8u64 as u32) & 255u64) as u32;
	return res;
}

/// `cache_find`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5616f881f1d09f69(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: *const u8) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = icdebbcf750390b4c(l, lid0, live, x0);
	if ((x4) == (0u32)) {
		res = 4294967295u32;
		return res;
	}
	x5 = i6a300a9cb5326aca(l, lid0, live, x0);
	let t0 = if6c95a7c3fe7bfbf(l, lid0, live, x1, x2, x3);
	x6 = t0 & x4.wrapping_sub(1u32);
	't1: loop {
		if !true { break; }
		x7 = (x0.wrapping_add((x5.wrapping_add(4u32.wrapping_mul(x6)) as u64) as usize) as *const u32).read_unaligned();
		if ((x7) == (0u32)) {
			res = 4294967295u32;
			return res;
		}
		let t2 = i811c2976aac694ba(l, lid0, live, x0, x7, x1, x2, x3);
		if t2 {
			res = x7;
			return res;
		}
		x6 = x6.wrapping_add(1u32) & x4.wrapping_sub(1u32);
	}
	res
}

/// `wave_head_size_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5617ff5c9668e8db(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x37: *const u8 = core::ptr::null();
	let mut x38: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		x33 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x34 = 0u32;
		x35 = 16u32;
		x36 = 0u32;
		let mut t12 = live;
		loop {
			let t13: R<1>;
			let t14 = bits(&t12);
			if t14.count_ones() <= 2 {
				let mut t15 = [0u32; 8];
				let mut t16 = t14;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					let t17 = i6c8e98bfafafbb28(l, lid0, splat(u32::MAX), x33);
					t15[j] = t17;
				}
				t13 = core::mem::transmute::<[u32; 8], R<1>>(t15);
			} else {
				let t18 = i6c8e98bfafafbb28(l, lid0, t12, x33);
				t13 = splat(t18);
			}
			let t19 = splat(x36);
			let t20: R<1> = R([vcltq_u32(t19[0], t13[0])]);
			t12 = R([vandq_u32(t12[0], t20[0])]);
			if !any(&t12) { break; }
			let t21: R<1>;
			let t22 = bits(&t12);
			if t22.count_ones() <= 2 {
				let mut t23 = [0u32; 8];
				let mut t24 = t22;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x33, x36, 3u32);
					t23[j] = t25;
				}
				t21 = core::mem::transmute::<[u32; 8], R<1>>(t23);
			} else {
				let t26 = ida1ddee9d697f8f3(l, lid0, t12, x33, x36, 3u32);
				t21 = splat(t26);
			}
			let t27 = ix_on(t12, t21);
			let t28 = ld_u32(x33 as *const u8, t27, 1);
			let t29: R<1> = R([vshlq_u32(t28[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
			let t30 = splat(6u32);
			let t31: R<1> = R([vceqq_u32(t29[0], t30[0])]);
			let t32: R<1> = R([vandq_u32(t31[0], t12[0])]);
			if any(&t32) {
				let t33 = x34;
				x34 = x34.wrapping_add(1u32);
			}
			let t34: R<1> = R([vandq_u32(t12[0], live[0])]);
			let t35 = x36;
			x36 = x36.wrapping_add(1u32);
		}
		loop {
			if !(x35 < 2u32.wrapping_mul(x34)) { break; }
			x35 = x35.wrapping_mul(2u32);
		}
		let t36 = ia690b10a7c1dba0c(l, lid0, live, arg5, 4u32, 384u32.wrapping_add(16u32.wrapping_mul(x35)) as u64);
		if !(t36) {
			return;
		}
		x37 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		(x37.wrapping_add(320usize) as *mut u32).write_unaligned(x35);
		x38 = 0u32;
		loop {
			if !(x38 < 4u32.wrapping_mul(x35)) { break; }
			(x37.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(x38)) as u64) as usize) as *mut u32).write_unaligned(0u32);
			let t37 = x38;
			x38 = x38.wrapping_add(1u32);
		}
	}
}

/// `tot_a`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i563180420563f295(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t1, 352);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(96u64 as usize) as *const u8, t3, 352);
	let t5: R<1> = R([vmulq_u32(x1[0], t4[0])]);
	let t6: R<1> = R([vaddq_u32(t5[0], x2[0])]);
	let t7 = splat(6u32);
	let t8: R<1> = R([vmulq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vaddq_u32(t8[0], x3[0])]);
	let t10 = splat(128u32);
	let t11: R<1> = R([vmulq_u32(t9[0], t10[0])]);
	res = R([vaddq_u32(t2[0], t11[0])]);
	return res;
}

/// `probe_of_cols`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i56440b3fe3a6e5af(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<2>, x3: R<1>, x4: R<2>, x5: R<1>) -> [[u8; 352]; 8] {
	let mut x6 = [[0u8; 352]; 8];
	let mut live = k;
	let mut res: [[u8; 352]; 8] = [[0u8; 352]; 8];
	if !any(&live) { return res; }
	let t0 = i93e8d22d65abe178(l, lid0, live, x0b, x0i, x1);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)), ((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)) as *mut u8, 352); } }
	let t2 = iota(0u32);
	let t3 = words1(t2);
	stj_u32(live, x5, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(300u64 as usize) as *mut u8).add(t3[j] as usize * 352));
	let t4 = words1(t2);
	stj_u64(live, x2, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(176u64 as usize) as *mut u8).add(t4[j] as usize * 352));
	let t5 = words1(t2);
	stj_u32(live, x3, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(296u64 as usize) as *mut u8).add(t5[j] as usize * 352));
	let t6 = words1(t2);
	stj_u64(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(280u64 as usize) as *mut u8).add(t6[j] as usize * 352));
	let t7 = words1(t2);
	stj_u64(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(288u64 as usize) as *mut u8).add(t7[j] as usize * 352));
	for j in 0..8 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)) as *const [u8; 352]).read_unaligned(); } }
	return res;
}


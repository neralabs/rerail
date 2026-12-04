//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `px_insert`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i48841945a05f40a5(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<2>, x4: R<1>) {
	let mut x5: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9, mut x10] = [Z1; 5];
	let mut live = k;
	if !any(&live) { return; }
	x5 = 0u32;
	let t0 = i6014be497089977a(l, lid0, live, x1);
	let t1: R<1> = R([t0[0]]);
	let t2 = x0 + cat_w(t1, Z1);
	x6 = lda_u32(t2, live);
	let mut t3 = live;
	loop {
		let t4 = splat(x5);
		let t5: R<1> = R([vcltq_u32(t4[0], x6[0])]);
		t3 = R([vandq_u32(t3[0], t5[0])]);
		if !any(&t3) { break; }
		let mut t6 = Z1;
		let t7: R<1>;
		let t8 = bits(&t3);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t11 = [0u32; 8];
			let mut t12 = t8;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], x5, 0u32);
				t11[j] = t13;
			}
			t7 = core::mem::transmute::<[u32; 8], R<1>>(t11);
		} else {
			let t14 = splat(x5);
			t7 = i7eaadaf05cc83777(l, lid0, t3, x0, x1, t14, 0u32);
		}
		let t15: R<1> = R([vcneq_u32(t7[0], x2[0])]);
		let t16: R<1> = R([vandq_u32(t3[0], t15[0])]);
		if any(&t16) {
			t6 = R([vorrq_u32(t6[0], t16[0])]);
		}
		let t17: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t6[0])]);
		if any(&t17) {
			let t18: R<1>;
			let t19 = bits(&t17);
			if t19.count_ones() <= 2 {
				let t20 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t21 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t22 = [0u32; 8];
				let mut t23 = t19;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, t21[j], x5, 1u32);
					t22[j] = t24;
				}
				t18 = core::mem::transmute::<[u32; 8], R<1>>(t22);
			} else {
				let t25 = splat(x5);
				t18 = i7eaadaf05cc83777(l, lid0, t17, x0, x1, t25, 1u32);
			}
			x7 = t18;
			let t26: R<1>;
			let t27 = bits(&t17);
			if t27.count_ones() <= 2 {
				let t28 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t30 = [0u32; 8];
				let mut t31 = t27;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], x5, 2u32);
					t30[j] = t32;
				}
				t26 = core::mem::transmute::<[u32; 8], R<1>>(t30);
			} else {
				let t33 = splat(x5);
				t26 = i7eaadaf05cc83777(l, lid0, t17, x0, x1, t33, 2u32);
			}
			x8 = t26;
			let t34: R<1>;
			let t35 = bits(&t17);
			if t35.count_ones() <= 2 {
				let t36 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t37 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t38 = [0u32; 8];
				let mut t39 = t35;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t36[8 + j] as u64) << 32 | t36[j] as u64) as usize as *const u8, t37[j], x5, 3u32);
					t38[j] = t40;
				}
				t34 = core::mem::transmute::<[u32; 8], R<1>>(t38);
			} else {
				let t41 = splat(x5);
				t34 = i7eaadaf05cc83777(l, lid0, t17, x0, x1, t41, 3u32);
			}
			let t42: R<1>;
			let t43 = bits(&t17);
			if t43.count_ones() <= 2 {
				let t44 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
				let t45 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let t46 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let t47 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t48 = [0u32; 8];
				let mut t49 = t43;
				while t49 != 0 {
					let j = t49.trailing_zeros() as usize;
					t49 &= t49 - 1;
					let t50 = ifa8853ba4c459586(l, lid0, splat(u32::MAX), ((t44[8 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j], t46[j], t47[j]);
					t48[j] = t50;
				}
				t42 = core::mem::transmute::<[u32; 8], R<1>>(t48);
			} else {
				t42 = i86ffbeee3bdf5b02(l, lid0, t17, x3, x4, x2, x7);
			}
			let t51 = splat(1u32);
			let t52: R<1> = R([vsubq_u32(x8[0], t51[0])]);
			let t53: R<1> = R([vandq_u32(t42[0], t52[0])]);
			let t54 = splat(536870911u32);
			let t55: R<1> = R([vandq_u32(t53[0], t54[0])]);
			let t56 = splat(4u32);
			let t57: R<1> = R([vmulq_u32(t56[0], t55[0])]);
			x9 = R([vaddq_u32(t34[0], t57[0])]);
			let t58: R<1> = R([x9[0]]);
			let t59 = x0 + cat_w(t58, Z1);
			let t60: R<1> = R([vaddq_u32(x4[0], t51[0])]);
			x10 = ie38ad06321b9039b(l, lid0, t17, t59, t60);
			let t61: R<1>;
			let t62 = bits(&t17);
			if t62.count_ones() <= 2 {
				let t63 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t64 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t65 = [0u32; 8];
				let mut t66 = t62;
				while t66 != 0 {
					let j = t66.trailing_zeros() as usize;
					t66 &= t66 - 1;
					let t67 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t63[8 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], x5, 4u32);
					t65[j] = t67;
				}
				t61 = core::mem::transmute::<[u32; 8], R<1>>(t65);
			} else {
				let t68 = splat(x5);
				t61 = i7eaadaf05cc83777(l, lid0, t17, x0, x1, t68, 4u32);
			}
			let t69: R<1> = R([vmulq_u32(t56[0], x4[0])]);
			let t70: R<1> = R([vaddq_u32(t61[0], t69[0])]);
			let t71: R<1> = R([t70[0]]);
			let t72 = x0 + cat_w(t71, Z1);
			sta_u32(t72, t17, x10);
		}
		let t73: R<1> = R([vandq_u32(t3[0], live[0])]);
		let t74 = x5;
		x5 = x5.wrapping_add(1u32);
	}
}

/// `sk_share`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i488fb76ad6429a6c(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) > (40u32)) {
		t0 = 0u64;
	} else {
		t0 = 1u64.wrapping_shl((40u32.wrapping_sub(x0) as u64) as u32);
	}
	res = t0;
	return res;
}

/// `rr_text`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i48a411dc0a9644e7(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> [[u8; 24]; 8] {
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [Z1; 2];
	let mut x2_0 = Z2;
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	x2_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x2_0, live);
	let t1 = Z1;
	x2_8 = t1;
	x2_12 = t1;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	let t2 = addrs_w(x0, live);
	x2_0 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	let t3 = addrs_w(x2_0, live);
	let t4 = x0 + splat64(8u64);
	let t5: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t6 = ldj_u64(|j| (t5[j] as *const u8) as *const u8);
	let t7 = x0 + splat64(40u64);
	let t8: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(40u64 as u64 as usize));
	x2_8 = i4ce8cec11fe88405(l, lid0, live, t6, t7, x1);
	let t9 = x0 + splat64(8u64);
	let t10: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	let t12 = x0 + splat64(40u64);
	let t13: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(40u64 as u64 as usize));
	x2_12 = i1144b816ec9d5567(l, lid0, live, t11, t12, x1);
	x2_16 = 0i32 != 0;
	let mut t14 = [[0u8; 24]; 8];
	let t15 = core::mem::transmute::<R<2>, [u32; 16]>(x2_0);
	let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x2_8);
	let t17 = core::mem::transmute::<R<1>, [u32; 8]>(x2_12);
	for j in 0..8 { (t14[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8); (t14[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t16[j]); (t14[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t17[j]); (t14[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t14[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t14[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t14[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `k0_pass_stmts_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i48b7bf3e9f07bb82(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i57debe07090db760(l, lid0, live, arg0, x2);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = iedeb8262966b3b5c(l, lid0, live, x7);
	x10 = 0u32;
	x11 = 0u32;
	loop {
		if !(x11 < x9) { break; }
		x10 = x10.wrapping_add((x6.wrapping_add((420u32.wrapping_add(4u32.wrapping_mul(x11)) as u64) as usize) as *const u32).read_unaligned());
		let t0 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	(x6.wrapping_add((420u32.wrapping_add(4u32.wrapping_mul(x9)) as u64) as usize) as *mut u32).write_unaligned(x10);
	res = x9;
	return res;
}

/// `cd_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i48d9789a765007c4(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(320u64);
	res = lda_u32(t0, live);
	return res;
}

/// `atom_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i491930a5d542dba6(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let [mut x1, mut x2] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x3 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 56);
	let t3 = Z1;
	x6 = t3;
	let mut t4 = live;
	loop {
		let t5 = i832571e07e236597(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
		x5 = t5;
		let t6: R<1> = R([vcneq_u32(t5[0], t3[0])]);
		let t7 = splat(4294967295u32);
		let t8: R<1> = R([vcneq_u32(x5[0], t7[0])]);
		let t9: R<1> = R([vandq_u32(t6[0], t8[0])]);
		t4 = R([vandq_u32(t4[0], t9[0])]);
		if !any(&t4) { break; }
		x7 = 0u32;
		let mut t10 = t4;
		loop {
			let t11 = splat(x7);
			let t12: R<1> = R([vcltq_u32(t11[0], x5[0])]);
			t10 = R([vandq_u32(t10[0], t12[0])]);
			if !any(&t10) { break; }
			let t13: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))]);
			let t14 = splat(255u32);
			let t15: R<1> = R([vandq_u32(t13[0], t14[0])]);
			let t16: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
			let t17 = splat(8u32);
			let t18: R<1> = R([vmulq_u32(t17[0], t16[0])]);
			let t19: R<1> = R([t15[0]]);
			let t20: R<1> = R([t18[0]]);
			let t21 = shlv64(cat_w(t19, Z1), t20);
			let t22 = x2 | t21;
			x2 = R(core::array::from_fn(|r| vbslq_u32(t10[0], t22[r], x2[r])));
			let t23: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
			let t24 = splat(7u32);
			let t25: R<1> = R([vceqq_u32(t23[0], t24[0])]);
			let t26: R<1> = R([vandq_u32(t10[0], t25[0])]);
			{
				let t27: R<2>;
				let t28 = bits(&t26);
				if t28.count_ones() <= 2 {
					let t29 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
					let t30 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
					let mut t31 = [0u32; 16];
					let mut t32 = t28;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = ife2bf14dc6f25c97(l, lid0, splat(u32::MAX), (t29[8 + j] as u64) << 32 | t29[j] as u64, (t30[8 + j] as u64) << 32 | t30[j] as u64);
						let t34: u64 = t33;
						t31[j] = t34 as u32;
						t31[8 + j] = (t34 >> 32) as u32;
					}
					t27 = core::mem::transmute::<[u32; 16], R<2>>(t31);
				} else {
					t27 = i611fd4470fc4c518(l, lid0, t26, x1, x2);
				}
				x1 = R(core::array::from_fn(|r| vbslq_u32(t26[0], t27[r], x1[r])));
				x2 = R(core::array::from_fn(|r| vbslq_u32(t26[0], t0[r], x2[r])));
			}
			let t35: R<1> = R([vandq_u32(t10[0], live[0])]);
			let t36 = x7;
			x7 = x7.wrapping_add(1u32);
			let t37 = x6;
			x6 = R([vsubq_u32(x6[0], t35[0])]);
		}
	}
	let t38: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
	let t39: R<1> = R([vcneq_u32(t38[0], t3[0])]);
	let t40: R<1> = R([vandq_u32(live[0], t39[0])]);
	{
		let t41: R<2>;
		let t42 = bits(&t40);
		if t42.count_ones() <= 2 {
			let t43 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t44 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let mut t45 = [0u32; 16];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = ife2bf14dc6f25c97(l, lid0, splat(u32::MAX), (t43[8 + j] as u64) << 32 | t43[j] as u64, (t44[8 + j] as u64) << 32 | t44[j] as u64);
				let t48: u64 = t47;
				t45[j] = t48 as u32;
				t45[8 + j] = (t48 >> 32) as u32;
			}
			t41 = core::mem::transmute::<[u32; 16], R<2>>(t45);
		} else {
			t41 = i611fd4470fc4c518(l, lid0, t40, x1, x2);
		}
		x1 = R(core::array::from_fn(|r| vbslq_u32(t40[0], t41[r], x1[r])));
	}
	let t49 = cat_w(lo(x6), Z1);
	res = i611fd4470fc4c518(l, lid0, live, x1, t49);
	return res;
}

/// `sk_end_few`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4923f20d84116f98(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: u64) {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut x3 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x3 = x1 & splat64((!4096i64.wrapping_sub(1i64)) as u64);
	x4 = (x0.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
	x5 = ib7c24f594b631e17(l, lid0, live, x1);
	x6 = ib7c24f594b631e17(l, lid0, live, x1);
	x7 = 0u32;
	loop {
		if !(x7 < x4) { break; }
		let t0 = ge64s(splat64((x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64), x3);
		let t1: R<1> = R([vandq_u32(x5[0], t0[0])]);
		let t2 = splat64((x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64) - x3;
		let t3 = lt64s(t2, splat64(4096i64 as u64));
		x5 = R([vandq_u32(t1[0], t3[0])]);
		let t4: R<1> = R([vandq_u32(live[0], x6[0])]);
		let mut t5: R<1> = x6;
		if any(&t4) {
			let t6: R<1>;
			let t7 = bits(&t4);
			if t7.count_ones() <= 2 {
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10: i64 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t11 = i0811a12302195364(l, lid0, splat(u32::MAX), t10);
					t8[j] = if t11 { u32::MAX } else { 0 };
				}
				t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
			} else {
				let t12: i64 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
				let t13 = i0811a12302195364(l, lid0, t4, t12);
				t6 = splat(if t13 { u32::MAX } else { 0 });
			}
			t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
		}
		x6 = t5;
		let t14 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let t15: R<1> = R([vandq_u32(live[0], x5[0])]);
	if any(&t15) {
		x8 = 0u32;
		loop {
			if !(x8 < 4096u32) { break; }
			if any(&t15) { (x0.wrapping_add(2384usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32); }
			let t16 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t17 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
		let t18 = bits(&t15);
		if t18 != 0 { let j = 31 - t18.leading_zeros() as usize; (x0.wrapping_add(24usize) as *mut i64).write_unaligned(((t17[8 + j] as u64) << 32 | t17[j] as u64) as i64); }
		if any(&t15) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned(0u64); }
		if any(&t15) { (x0.wrapping_add(40usize) as *mut u64).write_unaligned(0u64); }
		x9 = 0u32;
		loop {
			if !(x9 < x4) { break; }
			let t19: u32;
			if (((x0.wrapping_add(1360usize).wrapping_add((((x9) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) > (0i64)) {
				t19 = 1u32;
			} else {
				t19 = 0u32;
			}
			if any(&t15) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(t19 as u64)); }
			let t20 = splat64((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64) - x3;
			let t21: R<1> = R([t20[0]]);
			let t22 = splat((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u32);
			let t23 = words1(t21);
			stj_u32(t15, t22, |j| (x0.wrapping_add(2384usize) as *mut u32).add(t23[j] as usize) as *mut u8);
			if any(&t15) { (x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64).wrapping_mul((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64))); }
			let t24 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t25: R<1>;
		let t26 = bits(&t15);
		if t26.count_ones() <= 2 {
			let t27 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let mut t28 = [0u32; 8];
			let mut t29 = t26;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i6872a027d986fbe8(l, lid0, splat(u32::MAX), x0, ((t27[8 + j] as u64) << 32 | t27[j] as u64) as i64, x2);
				t28[j] = if t30 { u32::MAX } else { 0 };
			}
			t25 = core::mem::transmute::<[u32; 8], R<1>>(t28);
		} else {
			t25 = i100fd5a2e5555371(l, lid0, t15, x0, x1, x2);
		}
		if any(&t15) { (x0.wrapping_add(8usize) as *mut u64).write_unaligned(1u64); }
		if any(&t15) { (x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64); }
	}
	let t31: R<1> = R([vbicq_u32(live[0], x5[0])]);
	if any(&t31) {
		let t32: R<1> = R([vandq_u32(t31[0], x6[0])]);
		if any(&t32) {
			let t33 = bits(&t32);
			if t33.count_ones() <= 2 {
				let mut t34 = t33;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					i81cd153d6211179d(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				i81cd153d6211179d(l, lid0, t32, x0);
			}
			x10 = 0u32;
			loop {
				if !(x10 < x4) { break; }
				let t35 = bits(&t32);
				if t35.count_ones() <= 2 {
					let mut t36 = t35;
					while t36 != 0 {
						let j = t36.trailing_zeros() as usize;
						t36 &= t36 - 1;
						let t37: i64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
						let t38: u64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
						i35b2ba8b658743f1(l, lid0, splat(u32::MAX), x0, t37, t38);
					}
				} else {
					let t39: i64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t40: u64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					i35b2ba8b658743f1(l, lid0, t32, x0, t39, t40);
				}
				let t41 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t42: R<1>;
			let t43 = bits(&t32);
			if t43.count_ones() <= 2 {
				let t44 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let mut t45 = [0u32; 8];
				let mut t46 = t43;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = id4f92de0a7d7b1fd(l, lid0, splat(u32::MAX), x0, ((t44[8 + j] as u64) << 32 | t44[j] as u64) as i64, x2);
					t45[j] = if t47 { u32::MAX } else { 0 };
				}
				t42 = core::mem::transmute::<[u32; 8], R<1>>(t45);
			} else {
				t42 = i01c8bcdbaa983924(l, lid0, t32, x0, x1, x2);
			}
		}
		let t48: R<1> = R([vbicq_u32(t31[0], x6[0])]);
		if any(&t48) {
			let t49 = bits(&t48);
			if t49.count_ones() <= 2 {
				let mut t50 = t49;
				while t50 != 0 {
					let j = t50.trailing_zeros() as usize;
					t50 &= t50 - 1;
					i799eab891560be4c(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				i799eab891560be4c(l, lid0, t48, x0);
			}
			x11 = 0u32;
			loop {
				if !(x11 < x4) { break; }
				let t51 = bits(&t48);
				if t51.count_ones() <= 2 {
					let mut t52 = t51;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53: i64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
						let t54: u64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
						i5762d2261d77eb42(l, lid0, splat(u32::MAX), x0, t53, t54);
					}
				} else {
					let t55: i64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t56: u64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					i5762d2261d77eb42(l, lid0, t48, x0, t55, t56);
				}
				let t57 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t58 = bits(&t48);
			if t58.count_ones() <= 2 {
				let t59 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let mut t60 = t58;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					i5762d2261d77eb42(l, lid0, splat(u32::MAX), x0, ((t59[8 + j] as u64) << 32 | t59[j] as u64) as i64, x2);
				}
			} else {
				i14f3a14b315b983d(l, lid0, t48, x0, x1, x2);
			}
			let t61 = bits(&t48);
			if t61.count_ones() <= 2 {
				let mut t62 = t61;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					id69a61805849c379(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				id69a61805849c379(l, lid0, t48, x0);
			}
		}
	}
}

/// `ukl_sg_min_native`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4932fbab06ffa229(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = bits(&live);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(x0);
	let mut t2: u32 = u32::MAX;
	for j in 0..8 { if (t0 >> j) & 1 != 0 { let (r, x) = (t2, t1[j] as u32); t2 = r.min(x); } }
	res = t2 as u32;
	return res;
}

/// `ix_less`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4946f0cb5c58bb96(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x10: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x8, mut x9, mut x11, mut x14, mut x15] = [Z1; 8];
	let [mut x6, mut x7, mut x12, mut x13] = [Z2; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t1, 120);
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t3x.as_mut_ptr().add(8 * r), x1[r]); vst1q_u32(t3y.as_mut_ptr().add(8 * r), t2[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t3x.as_ptr().add(0))]);
	let t4 = ix_on(live, t0);
	let t5 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t4, 120);
	let mut t6x = [0u32; 8];
	let mut t6y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t6x.as_mut_ptr().add(8 * r), x2[r]); vst1q_u32(t6y.as_mut_ptr().add(8 * r), t5[r]); }
	for j in 0..8 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t6x.as_ptr().add(0))]);
	let t7: R<1> = R([vcneq_u32(x3[0], x4[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	{
		let t9: R<1> = R([vcltq_u32(x3[0], x4[0])]);
		res = R([vbslq_u32(t8[0], t9[0], res[0])]);
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t10, 120);
		let t12: R<1> = R([vcgeq_u32(x3[0], t11[0])]);
		let t13: R<1> = R([vandq_u32(live[0], t12[0])]);
		if any(&t13) {
			let t14 = ix_on(t13, t0);
			let t15 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(32u64 as usize).wrapping_add(16u64 as usize) as *const u8, t14, 120);
			let t16 = ix_on(t13, t0);
			let t17 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t16, 120);
			let t18: R<1> = R([vsubq_u32(x3[0], t17[0])]);
			let t19: R<1>;
			let t20 = bits(&t13);
			if t20.count_ones() <= 2 {
				let t21 = core::mem::transmute::<R<2>, [u32; 16]>(t15);
				let t22 = core::mem::transmute::<R<1>, [u32; 8]>(t18);
				let mut t23 = [0u32; 8];
				let mut t24 = t20;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i45ced1c6e7bab206(l, lid0, splat(u32::MAX), ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, t22[j]);
					t23[j] = t25;
				}
				t19 = core::mem::transmute::<[u32; 8], R<1>>(t23);
			} else {
				t19 = i501176d0a0a78123(l, lid0, t13, t15, t18);
			}
			x5 = t19;
			let t26 = ix_on(t13, t0);
			let t27 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t26, 120);
			let mut t28x = [0u32; 8];
			let mut t28y = [0u32; 8];
			for r in 0..1 { vst1q_u32(t28x.as_mut_ptr().add(8 * r), x1[r]); vst1q_u32(t28y.as_mut_ptr().add(8 * r), t27[r]); }
			for j in 0..8 { t28x[j] = (t28x[j] as u32).checked_rem(t28y[j] as u32).unwrap_or(0) as u32; }
			let t29: R<1> = R([vld1q_u32(t28x.as_ptr().add(0))]);
			x6 = i04883dcafdbfbc6c(l, lid0, t13, x0b.wrapping_add(40u64 as usize), x0i, t29, x5);
			let t30 = ix_on(t13, t0);
			let t31 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t30, 120);
			let mut t32x = [0u32; 8];
			let mut t32y = [0u32; 8];
			for r in 0..1 { vst1q_u32(t32x.as_mut_ptr().add(8 * r), x2[r]); vst1q_u32(t32y.as_mut_ptr().add(8 * r), t31[r]); }
			for j in 0..8 { t32x[j] = (t32x[j] as u32).checked_rem(t32y[j] as u32).unwrap_or(0) as u32; }
			let t33: R<1> = R([vld1q_u32(t32x.as_ptr().add(0))]);
			x7 = i04883dcafdbfbc6c(l, lid0, t13, x0b.wrapping_add(40u64 as usize), x0i, t33, x5);
			let t34 = ne64(x6, x7);
			let mut t35 = Z1;
			let t36: R<1> = R([vandq_u32(t13[0], t34[0])]);
			let t37: R<1> = R([vbicq_u32(t13[0], t34[0])]);
			{
				let t38 = lt64s(x6, x7);
				let t39: R<1> = R([vshrq_n_u32::<31>(t38[0])]);
				t35 = R([vbslq_u32(t36[0], t39[0], t35[0])]);
			}
			{
				let t40: R<1> = R([vcltq_u32(x1[0], x2[0])]);
				let t41: R<1> = R([vshrq_n_u32::<31>(t40[0])]);
				t35 = R([vbslq_u32(t37[0], t41[0], t35[0])]);
			}
			let t42: R<1> = R([vtstq_u32(t35[0], t35[0])]);
			res = R([vbslq_u32(t13[0], t42[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		if any(&live) {
			let t43 = ix_on(live, t0);
			let t44 = ld_u32(x0b.wrapping_add(28u64 as usize) as *const u8, t43, 120);
			let t45: R<1> = R([vcgeq_u32(x3[0], t44[0])]);
			let t46: R<1> = R([vandq_u32(live[0], t45[0])]);
			if any(&t46) {
				let t47 = ix_on(t46, t0);
				let t48 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t47, 120);
				let t49 = splat(120u32);
				let t50: R<1> = R([vmulq_u32(x3[0], t49[0])]);
				x8 = R([vaddq_u32(t48[0], t50[0])]);
				let t51 = ix_on(t46, t0);
				let t52 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t51, 120);
				let t53 = Z1;
				let t54: R<1> = R([vaddq_u32(x8[0], t53[0])]);
				let t55: R<1> = R([t54[0]]);
				let t56 = t52 + cat_w(t55, Z1);
				x9 = lda_u32(t56, t46);
				x10 = 0u32;
				let mut t57 = t46;
				loop {
					let t58 = splat(x10);
					let t59: R<1> = R([vcltq_u32(t58[0], x9[0])]);
					t57 = R([vandq_u32(t57[0], t59[0])]);
					if !any(&t57) { break; }
					let t60 = ix_on(t57, t0);
					let t61 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t60, 120);
					let t62: R<1> = R([x8[0]]);
					let t63 = t61 + cat_w(t62, Z1);
					let t64 = t63 + splat64(8u64);
					let t65 = t64 + splat64(2u32.wrapping_mul(x10) as u64);
					x11 = lda_u16(t65, t57);
					let t66 = ix_on(t57, t0);
					let t67 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t66, 120);
					let mut t68x = [0u32; 8];
					let mut t68y = [0u32; 8];
					for r in 0..1 { vst1q_u32(t68x.as_mut_ptr().add(8 * r), x1[r]); vst1q_u32(t68y.as_mut_ptr().add(8 * r), t67[r]); }
					for j in 0..8 { t68x[j] = (t68x[j] as u32).checked_rem(t68y[j] as u32).unwrap_or(0) as u32; }
					let t69: R<1> = R([vld1q_u32(t68x.as_ptr().add(0))]);
					x12 = i04883dcafdbfbc6c(l, lid0, t57, x0b.wrapping_add(40u64 as usize), x0i, t69, x11);
					let t70 = ix_on(t57, t0);
					let t71 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t70, 120);
					let mut t72x = [0u32; 8];
					let mut t72y = [0u32; 8];
					for r in 0..1 { vst1q_u32(t72x.as_mut_ptr().add(8 * r), x2[r]); vst1q_u32(t72y.as_mut_ptr().add(8 * r), t71[r]); }
					for j in 0..8 { t72x[j] = (t72x[j] as u32).checked_rem(t72y[j] as u32).unwrap_or(0) as u32; }
					let t73: R<1> = R([vld1q_u32(t72x.as_ptr().add(0))]);
					x13 = i04883dcafdbfbc6c(l, lid0, t57, x0b.wrapping_add(40u64 as usize), x0i, t73, x11);
					let t74 = ne64(x12, x13);
					let t75: R<1> = R([vandq_u32(t57[0], t74[0])]);
					{
						let t76 = lt64s(x12, x13);
						res = R([vbslq_u32(t75[0], t76[0], res[0])]);
						live = R([vbicq_u32(live[0], t75[0])]);
					}
					let t77: R<1> = R([vandq_u32(t57[0], live[0])]);
					let t78 = x10;
					x10 = x10.wrapping_add(1u32);
					t57 = R([vandq_u32(t57[0], live[0])]);
				}
				let t79: R<1> = R([vandq_u32(t46[0], live[0])]);
				if any(&t79) {
					let t80: R<1> = R([vcltq_u32(x1[0], x2[0])]);
					res = R([vbslq_u32(t79[0], t80[0], res[0])]);
					live = R([vbicq_u32(live[0], t79[0])]);
				}
			}
			if any(&live) {
				let t81 = ix_on(live, t0);
				let t82 = ld_u64(x0b as *const u8, t81, 120);
				let t83 = ix_on(live, t0);
				let t84 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t83, 120);
				let t85 = splat(8u32);
				let t86: R<1> = R([vmulq_u32(t85[0], x1[0])]);
				let t87: R<1> = R([vaddq_u32(t84[0], t86[0])]);
				let t88: R<1> = R([t87[0]]);
				let t89 = t82 + cat_w(t88, Z1);
				let t90 = lda_u64(t89, live);
				let t91: R<1> = R([t90[0]]);
				let t92 = ix_on(live, t0);
				let t93 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t92, 120);
				x14 = R([vandq_u32(t91[0], t93[0])]);
				let t94 = ix_on(live, t0);
				let t95 = ld_u64(x0b as *const u8, t94, 120);
				let t96 = ix_on(live, t0);
				let t97 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t96, 120);
				let t98: R<1> = R([vmulq_u32(t85[0], x2[0])]);
				let t99: R<1> = R([vaddq_u32(t97[0], t98[0])]);
				let t100: R<1> = R([t99[0]]);
				let t101 = t95 + cat_w(t100, Z1);
				let t102 = lda_u64(t101, live);
				let t103: R<1> = R([t102[0]]);
				let t104 = ix_on(live, t0);
				let t105 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t104, 120);
				x15 = R([vandq_u32(t103[0], t105[0])]);
				let t106: R<1> = R([vcneq_u32(x14[0], x15[0])]);
				let t107: R<1> = R([vandq_u32(live[0], t106[0])]);
				{
					let t108: R<1> = R([vcltq_u32(x14[0], x15[0])]);
					res = R([vbslq_u32(t107[0], t108[0], res[0])]);
					live = R([vbicq_u32(live[0], t107[0])]);
				}
				if any(&live) {
					let t109: R<1> = R([vcltq_u32(x1[0], x2[0])]);
					res = R([vbslq_u32(live[0], t109[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `delta_unfold`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i494f05c6933cbcdb(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = x0 + splat64(2u64.wrapping_mul(4u64));
		let t3 = splat(x1);
		let t4 = i6f740536c8e71488(l, lid0, t1, t2, t3);
	}
}

/// `wave_map_scan_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i496d369d5d4343ca(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `choice_bytes`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i49a101448e8aa1ce(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u64 {
    let a0: u32 = (x0 as *const u32).read_unaligned();
    let a1: u64 = (x0.wrapping_add(48usize) as *const u64).read_unaligned();
    let a2: u64 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	let t0: u64;
	if ((a0) == (0u32)) {
		t0 = 0u64;
	} else {
		t0 = 8u64.wrapping_mul(a1.wrapping_add(a2));
	}
	res = t0;
	return res;
}

/// `chains_count_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i49b9bc60d0ff60ed(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = i66cbcdea38c251b5(l, lid0, live, arg0, x2);
	return res;
}

/// `wave_join_write_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i49d6fbe3f59a0b70(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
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
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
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
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = i2c55cc5cea730e3f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i2c55cc5cea730e3f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t31[j]);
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

/// `merge_pscan_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a0d388e267783c3(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_44);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = 1u32;
	}
	res = t4;
	return res;
}

/// `clif_bloom_mask`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a2018214846db0e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>) -> R<2> {
	let mut x5: u64 = 0;
	let mut x8: u64 = 0;
	let mut x13: u64 = 0;
	let mut x18: u64 = 0;
	let mut x23: u64 = 0;
	let mut x28: u64 = 0;
	let [mut x3, mut x6, mut x7, mut x11, mut x12, mut x16, mut x17, mut x21, mut x22, mut x26, mut x27] = [Z1; 11];
	let [mut x4, mut x9, mut x10, mut x14, mut x15, mut x19, mut x20, mut x24, mut x25, mut x29, mut x30] = [Z2; 11];
	let mut live = k;
	let mut res = Z2;
	x3 = Z1;
	x4 = splat64(0u64);
	x3 = x1;
	x4 = x2;
	x5 = 0u64;
	let t0 = shr64(x4, 0u64 as u32);
	x6 = R([t0[0]]);
	let t1 = splat(63u32);
	x7 = R([vandq_u32(x6[0], t1[0])]);
	x8 = 1u64;
	let t2: R<1> = R([vandq_u32(x7[0], t1[0])]);
	let t3: R<1> = R([t2[0]]);
	x9 = shlv64(splat64(x8), t3);
	x10 = splat64(x5) | x9;
	let t4 = shr64(x4, 6u64 as u32);
	x11 = R([t4[0]]);
	x12 = R([vandq_u32(x11[0], t1[0])]);
	x13 = 1u64;
	let t5: R<1> = R([vandq_u32(x12[0], t1[0])]);
	let t6: R<1> = R([t5[0]]);
	x14 = shlv64(splat64(x13), t6);
	x15 = x10 | x14;
	let t7 = shr64(x4, 12u64 as u32);
	x16 = R([t7[0]]);
	x17 = R([vandq_u32(x16[0], t1[0])]);
	x18 = 1u64;
	let t8: R<1> = R([vandq_u32(x17[0], t1[0])]);
	let t9: R<1> = R([t8[0]]);
	x19 = shlv64(splat64(x18), t9);
	x20 = x15 | x19;
	let t10 = shr64(x4, 18u64 as u32);
	x21 = R([t10[0]]);
	x22 = R([vandq_u32(x21[0], t1[0])]);
	x23 = 1u64;
	let t11: R<1> = R([vandq_u32(x22[0], t1[0])]);
	let t12: R<1> = R([t11[0]]);
	x24 = shlv64(splat64(x23), t12);
	x25 = x20 | x24;
	let t13 = shr64(x4, 24u64 as u32);
	x26 = R([t13[0]]);
	x27 = R([vandq_u32(x26[0], t1[0])]);
	x28 = 1u64;
	let t14: R<1> = R([vandq_u32(x27[0], t1[0])]);
	let t15: R<1> = R([t14[0]]);
	x29 = shlv64(splat64(x28), t15);
	x30 = x25 | x29;
	res = x30;
	return res;
}

/// `wave_semi_scan_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a55b97627a9cbaa(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `ukl_stc_u64`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a6f4be587adc416(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: u64) {
	let mut live = k;
	if !any(&live) { return; }
	let mut t0: bool = 1i32 != 0;
	if t0 {
		t0 = (((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32) == 0u32;
	}
	if t0 {
		(x0.wrapping_add(x1 as usize) as *mut u64).write_unaligned(x2);
	} else {
		i61a0e71d612ff442(l, lid0, live, x0, x1, x2, 64u32);
	}
}

/// `wave_semi_write_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a95e9a6969dccb9(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `intern_scan_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b45caf064e54282(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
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
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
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
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = ibd03912201acf7ca(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ibd03912201acf7ca(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t31[j]);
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

/// `shape_ix_key`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b513513f7fb3c00(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<2>) -> R<1> {
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = 64u32.wrapping_add(x1.wrapping_mul(16u32));
	let t0 = x0 + splat64(x3.wrapping_add(4u32) as u64);
	x4 = lda_u32(t0, live);
	x5 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x5);
		let t3: R<1> = R([vcltq_u32(t2[0], x4[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let t4 = x0 + splat64(x3.wrapping_add(8u32).wrapping_add(x5) as u64);
		let t5 = lda_u8(t4, t1);
		let t6 = x2 + splat64((x5 as u64).wrapping_mul(4u64));
		sta_u32(t6, t1, t5);
		let t7: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t8 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `is_delta`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b7806d9e7fd4f05(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(328u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(810440018u32);
	res = R([vceqq_u32(t1[0], t2[0])]);
	return res;
}

/// `src_item`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4bbae0682ccf7f5b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, mut x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> [[u8; 80]; 8] {
	let mut x4 = [[0u8; 80]; 8];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t3, 120);
	let t5 = i8606449c724b172b(l, lid0, live, t2, t4);
	let t6 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
	x5 = 0u32;
	let mut t7 = live;
	loop {
		let t8 = splat(if true { u32::MAX } else { 0 });
		t7 = R([vandq_u32(t7[0], t8[0])]);
		if !any(&t7) { break; }
		let t9 = iota(0u32);
		let t10 = ix_on(t7, t9);
		let t11 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t10, 80);
		let t12 = ix_on(t7, t9);
		let t13 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t12, 80);
		x6 = R([vsubq_u32(t11[0], t13[0])]);
		let t14: R<1>;
		let t15 = bits(&t7);
		if t15.count_ones() <= 2 {
			let mut t16 = [0u32; 8];
			let mut t17 = t15;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t19 = iee711960cdf35c4e(l, lid0, splat(u32::MAX), t18);
				t16[j] = t19;
			}
			t14 = core::mem::transmute::<[u32; 8], R<1>>(t16);
		} else {
			t14 = i509417f24d424a76(l, lid0, t7, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = t14;
		let t20: R<1> = R([vaddq_u32(x6[0], x7[0])]);
		let t21: R<1> = R([vcltq_u32(x1[0], t20[0])]);
		let t22 = ix_on(t7, t0);
		let t23 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t22, 120);
		let t24 = splat(x5.wrapping_add(1u32));
		let t25: R<1> = R([vceqq_u32(t24[0], t23[0])]);
		let t26: R<1> = R([vorrq_u32(t21[0], t25[0])]);
		let t27: R<1> = R([vandq_u32(t7[0], t26[0])]);
		if any(&t27) {
			let t28: R<1> = R([vcgeq_u32(x1[0], x6[0])]);
			(*x3) = R([vbslq_u32(t27[0], t28[0], (*x3)[0])]);
			let mut t29 = Z1;
			let t30: R<1> = R([vandq_u32(t27[0], (*x3)[0])]);
			let t31: R<1> = R([vbicq_u32(t27[0], (*x3)[0])]);
			if any(&t30) {
				let t32 = ix_on(t30, t9);
				let t33 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t32, 80);
				let t34 = ix_on(t30, t9);
				let t35 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t34, 80);
				let t36: R<1>;
				let t37 = bits(&t30);
				if t37.count_ones() <= 2 {
					let t38 = core::mem::transmute::<R<2>, [u32; 16]>(t35);
					let mut t39 = [0u32; 8];
					let mut t40 = t37;
					while t40 != 0 {
						let j = t40.trailing_zeros() as usize;
						t40 &= t40 - 1;
						let t41 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t38[8 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8);
						t39[j] = t41;
					}
					t36 = core::mem::transmute::<[u32; 8], R<1>>(t39);
				} else {
					t36 = i802454d4e888592b(l, lid0, t30, t35);
				}
				let t42: R<1> = R([vaddq_u32(t36[0], x1[0])]);
				let t43: R<1> = R([vsubq_u32(t42[0], x6[0])]);
				let t44: R<2>;
				let t45 = bits(&t30);
				if t45.count_ones() <= 2 {
					let t46 = core::mem::transmute::<R<2>, [u32; 16]>(t33);
					let t47 = core::mem::transmute::<R<1>, [u32; 8]>(t43);
					let mut t48 = [0u32; 16];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], 1u32);
						t48[j] = vgetq_lane_u32::<0>(t50[0]);
						t48[8 + j] = vgetq_lane_u32::<0>(t50[1]);
					}
					t44 = core::mem::transmute::<[u32; 16], R<2>>(t48);
				} else {
					let t51 = splat(1u32);
					t44 = i8662c43f4e55a1aa(l, lid0, t30, t33, t43, t51);
				}
				let t52: R<1> = R([t44[0]]);
				t29 = R([vbslq_u32(t30[0], t52[0], t29[0])]);
			}
			if any(&t31) {
				let t53 = ix_on(t31, t9);
				let t54 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t53, 80);
				let t55: R<1> = R([vaddq_u32(t54[0], x1[0])]);
				t29 = R([vbslq_u32(t31[0], t55[0], t29[0])]);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t27[0], t29[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			let t56 = core::mem::transmute::<R<1>, [u32; 8]>(t27);
			for j in 0..8 { if t56[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t27[0])]);
		}
		let t57: R<1> = R([vandq_u32(t7[0], live[0])]);
		if any(&t57) {
			let t58: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x1 = R([vsubq_u32(x1[0], t58[0])]);
			let t59 = ix_on(t57, t0);
			let t60 = ld_u64(x0b as *const u8, t59, 120);
			let t61 = ix_on(t57, t9);
			let t62 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t61, 80);
			let t63 = i8606449c724b172b(l, lid0, t57, t60, t62);
			let t64 = core::mem::transmute::<R<1>, [u32; 8]>(t57);
			for j in 0..8 { if t64[j] != 0 { core::ptr::copy(((t63.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t65: R<1> = R([vandq_u32(t7[0], live[0])]);
		let t66 = x5;
		x5 = x5.wrapping_add(1u32);
		t7 = R([vandq_u32(t7[0], live[0])]);
	}
	res
}

/// `enc_b`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4bda06a182ca5440(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: bool) -> i64 {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	let mut t0: bool = x3;
	if t0 {
		t0 = a0 == 0u32;
	}
	let t1: i64;
	if t0 {
		t1 = i65e9edabd4d55458(l, lid0, live, x0, a1.wrapping_add(x2), 0u32);
	} else {
		t1 = 0i64;
	}
	res = t1;
	return res;
}

/// `delta_net_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4bde28e73024b731(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<1>) -> R<1> {
    let a0: u32 = (x1.wrapping_add(56usize) as *const u32).read_unaligned();
	let mut x4: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9] = [Z1; 4];
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	loop {
		if !(x4 < a0) { break; }
		let t0 = splat(x4);
		let t1 = i5ed71a725af5884e(l, lid0, live, x1, x2, t0);
		let t2 = splat64(0u64);
		x3 = i9746db4fcee249a6(l, lid0, live, t2, 0u32, x3, t1);
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t4 = splat64(0u64);
	let t5 = splat64(24301u64);
	x3 = i9746db4fcee249a6(l, lid0, live, t4, 0u32, x3, t5);
	let t6 = iota(x0i);
	let t7 = ix_on(live, t6);
	let t8 = ld_u64(x0b as *const u8, t7, 80);
	x5 = i57147dbb4485bbdb(l, lid0, live, t8);
	let t9 = addrs_w(x5, live);
	let t10 = ix_on(live, t6);
	let t11 = ld_u64(x0b as *const u8, t10, 80);
	let t12 = t11 + splat64(632u64);
	x6 = lda_u32(t12, live);
	let t13: R<1> = R([x3[0]]);
	x7 = R([vandq_u32(t13[0], x6[0])]);
	let mut t14 = live;
	loop {
		let t15 = splat(if true { u32::MAX } else { 0 });
		t14 = R([vandq_u32(t14[0], t15[0])]);
		if !any(&t14) { break; }
		let t16: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t17: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t18 = cat_w(t16, t17);
		let t19 = x5 + t18;
		let t20: R<1>;
		let t21 = bits(&t14);
		if t21.count_ones() <= 2 {
			let t22 = core::mem::transmute::<R<2>, [u32; 16]>(t19);
			let mut t23 = [0u32; 8];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as u64 as usize as *const u8);
				t23[j] = t25;
			}
			t20 = core::mem::transmute::<[u32; 8], R<1>>(t23);
		} else {
			t20 = i37864869d0862691(l, lid0, t14, t19);
		}
		x8 = t20;
		let t26 = Z1;
		let t27: R<1> = R([vceqq_u32(x8[0], t26[0])]);
		let t28: R<1> = R([vandq_u32(t14[0], t27[0])]);
		{
			let t29 = splat(0i32 as u32);
			res = R([vbslq_u32(t28[0], t29[0], res[0])]);
			live = R([vbicq_u32(live[0], t28[0])]);
		}
		let t30: R<1> = R([vandq_u32(t14[0], live[0])]);
		if any(&t30) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t31 = t30;
			loop {
				let t32: R<1> = R([vandq_u32(vdupq_n_u32(if x10 < a0 { u32::MAX } else { 0 }), x9[0])]);
				t31 = R([vandq_u32(t31[0], t32[0])]);
				if !any(&t31) { break; }
				let t33 = ix_on(t31, t6);
				let t34 = ld_u64(x0b as *const u8, t33, 80);
				let t35 = splat(1u32);
				let t36: R<1> = R([vsubq_u32(x8[0], t35[0])]);
				let t37: R<2>;
				let t38 = bits(&t31);
				if t38.count_ones() <= 2 {
					let t39 = core::mem::transmute::<R<2>, [u32; 16]>(t34);
					let t40 = core::mem::transmute::<R<1>, [u32; 8]>(t36);
					let mut t41 = [0u32; 16];
					let mut t42 = t38;
					while t42 != 0 {
						let j = t42.trailing_zeros() as usize;
						t42 &= t42 - 1;
						let t43 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t39[8 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8, t40[j], x10);
						let t44: u64 = t43 as u64;
						t41[j] = t44 as u32;
						t41[8 + j] = (t44 >> 32) as u32;
					}
					t37 = core::mem::transmute::<[u32; 16], R<2>>(t41);
				} else {
					let t45 = splat(x10);
					t37 = ida10d64194e4ab8c(l, lid0, t31, t34, t36, t45);
				}
				let t46 = splat(x10);
				let t47 = i5ed71a725af5884e(l, lid0, t31, x1, x2, t46);
				let t48 = eq64(t37, t47);
				x9 = R([vbslq_u32(t31[0], t48[0], x9[0])]);
				let t49: R<1> = R([vandq_u32(t31[0], live[0])]);
				let t50 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t51: R<1> = R([vandq_u32(t30[0], x9[0])]);
			if any(&t51) {
				let t52 = ix_on(t51, t6);
				let t53 = ld_u64(x0b as *const u8, t52, 80);
				let t54: R<1>;
				let t55 = bits(&t51);
				if t55.count_ones() <= 2 {
					let t56 = core::mem::transmute::<R<2>, [u32; 16]>(t53);
					let t57 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
					let mut t58 = [0u32; 8];
					let mut t59 = t55;
					while t59 != 0 {
						let j = t59.trailing_zeros() as usize;
						t59 &= t59 - 1;
						let t60 = i97e47de068cd17ae(l, lid0, splat(u32::MAX), ((t56[8 + j] as u64) << 32 | t56[j] as u64) as usize as *const u8, t57[j]);
						t58[j] = t60 as u32;
					}
					t54 = core::mem::transmute::<[u32; 8], R<1>>(t58);
				} else {
					t54 = icf1759c879d72208(l, lid0, t51, t53, x7);
				}
				res = R([vbslq_u32(t51[0], t54[0], res[0])]);
				live = R([vbicq_u32(live[0], t51[0])]);
			}
		}
		let t61: R<1> = R([vandq_u32(t14[0], live[0])]);
		let t62 = splat(1u32);
		let t63: R<1> = R([vaddq_u32(x7[0], t62[0])]);
		x7 = R([vandq_u32(t63[0], x6[0])]);
		t14 = R([vandq_u32(t14[0], live[0])]);
	}
	res
}

/// `sort_items`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4be8b3c344c51e9f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i34b270b57e2bb40c(l, lid0, live, x0);
	if !(t0) {
		(x2.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
		res = 0u32;
		return res;
	}
	((x1 as *const *const u8).read_unaligned().wrapping_add(8usize) as *mut u32).write_unaligned(0u32);
	i15b47feaab53df79(l, lid0, live, (x1 as *const *const u8).read_unaligned(), 12u32);
	i15b47feaab53df79(l, lid0, live, (x1 as *const *const u8).read_unaligned(), 24u32);
	i15b47feaab53df79(l, lid0, live, (x1 as *const *const u8).read_unaligned(), 32u32);
	res = a0;
	return res;
}

/// `clif_rows_width`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c0345905153113b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = 0u32;
	x4 = 0u32;
	x3 = x1;
	x4 = x2;
	x5 = icfa297f5b042d1cb(l, lid0, live, x0, x3, x4);
	x6 = (x0.wrapping_add((x5 as u64) as usize) as *const u32).read_unaligned();
	res = x6;
	return res;
}

/// `ch_fn_f`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c5607e976bd8cb0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i0497aa5f31fe3e14(l, lid0, live, x0, x1, 1u32);
	res = t0 & 255u32;
	return res;
}

/// `k_arity`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c6ac821d056dfff(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut x1 = [0u8; 36];
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if any(&live) { core::ptr::write_bytes((x1.as_mut_ptr() as *const u8) as *mut u8, 0, 36); }
	((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(3u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(6u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(6u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(3u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u32).write_unaligned(3u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u32).write_unaligned(3u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u32).write_unaligned(2u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u32).write_unaligned(2u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u32).write_unaligned(6u32);
	res = ((x1.as_mut_ptr() as *const u8).wrapping_add((x0 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `fx_checked_here`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c9f68d4e8f2f1b4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(52usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(48usize) as *const u32).read_unaligned();
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = (a0.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x1).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
	let mut t0: bool = a1 == 4u32;
	if t0 {
		t0 = a2 == 1u32;
	}
	if t0 {
		let mut t1: bool = x2 == 1u32;
		if t1 {
			t1 = (a0.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x1).wrapping_add(4u32))) as u64) as usize) as *const u32).read_unaligned() == a3;
		}
		res = t1;
		return res;
	}
	if ((a1) == (4u32)) {
		res = x2 == 3u32;
		return res;
	}
	res = x2 == 0u32;
	return res;
}

/// `wv_rhead`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4cc054573dd6d17e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: R<1>) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(a0 as usize as u64);
	let t1 = i5fc9e3d704c246fd(l, lid0, live, t0, x1, 4u32);
	let t2 = splat(4294967295u32);
	let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5: R<1>;
		let t6 = bits(&t4);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t8 = [0u32; 8];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i096e30986a79374c(l, lid0, splat(u32::MAX), a0, t7[j], 2u32);
				t8[j] = t10;
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			t5 = i5fc9e3d704c246fd(l, lid0, t4, t0, x1, 2u32);
		}
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t11: R<1>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 8];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i1f502b1cead83b08(l, lid0, splat(u32::MAX), x0.wrapping_add(40usize));
				t13[j] = if t15 { u32::MAX } else { 0 };
			}
			t11 = core::mem::transmute::<[u32; 8], R<1>>(t13);
		} else {
			let t16 = i1f502b1cead83b08(l, lid0, live, x0.wrapping_add(40usize));
			t11 = splat(if t16 { u32::MAX } else { 0 });
		}
		let t17: R<1> = R([vmvnq_u32(t11[0])]);
		let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
		if any(&t18) {
			let t19: R<1>;
			let t20 = bits(&t18);
			if t20.count_ones() <= 2 {
				let t21 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t22 = [0u32; 8];
				let mut t23 = t20;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = i096e30986a79374c(l, lid0, splat(u32::MAX), a0, t21[j], 3u32);
					t22[j] = t24;
				}
				t19 = core::mem::transmute::<[u32; 8], R<1>>(t22);
			} else {
				t19 = i5fc9e3d704c246fd(l, lid0, t18, t0, x1, 3u32);
			}
			res = R([vbslq_u32(t18[0], t19[0], res[0])]);
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		if any(&live) {
			let t25: R<1>;
			let t26 = bits(&live);
			if t26.count_ones() <= 2 {
				let t27 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let t28 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut t30 = [0u32; 8];
				let mut t31 = t26;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = i470b51067f3ebedb(l, lid0, splat(u32::MAX), a0, t27[j], t28[j], t29[j] as i32);
					t30[j] = t32;
				}
				t25 = core::mem::transmute::<[u32; 8], R<1>>(t30);
			} else {
				t25 = i6f8c143ff36b8025(l, lid0, live, t0, x1, x2, x3);
			}
			res = R([vbslq_u32(live[0], t25[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `clif_f16_end_of`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ce7fc3f2b7fd128(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = iff269e26c8f9e34e(l, lid0, live, x0, x1, x2);
	res = iee3a3e14b9716773(l, lid0, live, x0, x1, x2, t0);
	return res;
}

/// `change_rows_change_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ce8aae76d67fdb1(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `clif_f16_start`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ce8cec11fe88405(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i4f52d341ecedc41c(l, lid0, live, x0, x1, x2);
	let t1 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t2 = lda_u32(t1, live);
	res = idac1e0f63776b4cc(l, lid0, live, t0, t2);
	return res;
}

/// `i128_max`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d053d48d59f3043(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [[u8; 16]; 8] {
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	let t0 = i372f517e2ef7337d(l, lid0, live, x0b, x0i, x1b, x1i);
	let t1 = i927d5541c11323ba(l, lid0, live, t0, x1b, x1i, x0b, x0i);
	for j in 0..8 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `rec_a`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d3fc0f9a8c091bd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(88usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_add(x1.wrapping_mul(a1).wrapping_add(x2).wrapping_mul(6u32).wrapping_add(x3).wrapping_mul(64u32));
	return res;
}

/// `k0_is_shape`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d676d55236d202f(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 34], x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = eq64((*x0)[28], splat64(0i64 as u64));
	let t1: R<1> = R([vbicq_u32(live[0], t0[0])]);
	let mut t2: R<1> = t0;
	if any(&t1) {
		let t3 = i03a09f49498356a4(l, lid0, t1, &mut (*x0), x1);
		let t4 = splat(18u32);
		let t5: R<1> = R([vcneq_u32(t3[0], t4[0])]);
		t2 = R([vbslq_u32(t1[0], t5[0], t2[0])]);
	}
	let t6: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t6[0], t7[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		x2 = i8872addc078a8839(l, lid0, live, &mut (*x0), x1, 2u32);
		let t8 = splat(4294967295u32);
		let t9: R<1> = R([vcneq_u32(x2[0], t8[0])]);
		let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
		let mut t11: R<1> = t9;
		if any(&t10) {
			let t12 = i6dfa3545a964a59b(l, lid0, t10, &mut (*x0), x2);
			let t13 = eq64(t12, (*x0)[28]);
			t11 = R([vbslq_u32(t10[0], t13[0], t11[0])]);
		}
		res = R([vbslq_u32(live[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ch_loc_src`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d7abf1f3b9c786e(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_shr(8u32 as u32) & 255u32;
	return res;
}

/// `clif_rows_col`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d811ae6bb673851(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13] = [Z1; 11];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	x3 = t0;
	x4 = t0;
	x3 = x1;
	x4 = x2;
	let t1 = splat(24u32);
	let t2: R<1> = R([vaddq_u32(x3[0], t1[0])]);
	let t3: R<1> = R([t2[0]]);
	let t4 = x0 + cat_w(t3, Z1);
	x5 = lda_u32(t4, live);
	x6 = x5;
	x7 = R([vaddq_u32(x3[0], t1[0])]);
	let t5 = splat(18446744073709551608u64 as u32);
	x8 = R([vandq_u32(x7[0], t5[0])]);
	let t6 = splat(8u32);
	x9 = R([vmulq_u32(x6[0], t6[0])]);
	x10 = R([vaddq_u32(x8[0], x9[0])]);
	x11 = x4;
	let t7 = splat(776u32);
	x12 = R([vmulq_u32(x11[0], t7[0])]);
	x13 = R([vaddq_u32(x10[0], x12[0])]);
	res = x13;
	return res;
}

/// `consolidate_stats_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d8159478b43d0c5(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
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
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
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
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = i5a061f7614d159da(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i5a061f7614d159da(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t31[j]);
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

/// `wave_filter_write_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d8f865f7f255006(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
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
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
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
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = if352d85262c0d3d9(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = if352d85262c0d3d9(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t31[j]);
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

/// `probe_open`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4da0369fb7794fb0(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) {
	let mut x2: u32 = 0;
	let mut x6: u32 = 0;
	let mut x9: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x4, mut x5, mut x10, mut x12, mut x13, mut x14, mut x19, mut x20, mut x21, mut x8_0, mut x8_4] = [Z1; 11];
	let [mut x3, mut x7, mut x11, mut x16, mut x18] = [Z2; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 200);
	let t3 = i8606449c724b172b(l, lid0, live, t2, x1);
	let t4 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t4[j] != 0 { core::ptr::copy(((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), (x0b.wrapping_add(16u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 80); } }
	let t5 = words1(t0);
	stj_u32(live, x1, |j| (x0b.wrapping_add(144u64 as usize) as *mut u8).add(t5[j] as usize * 200));
	let t6 = iota(0u32);
	let t7 = ix_on(live, t6);
	let t8 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t7, 80);
	let t9 = words1(t0);
	stj_u32(live, t8, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t9[j] as usize * 200));
	let t10 = ix_on(live, t6);
	let t11 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t10, 80);
	let t12 = words1(t0);
	stj_u32(live, t11, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t12[j] as usize * 200));
	let t13 = ix_on(live, t6);
	let t14 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t13, 80);
	let t15 = words1(t0);
	stj_u32(live, t14, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t15[j] as usize * 200));
	let t16 = splat(2u32);
	let t17 = words1(t0);
	stj_u32(live, t16, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t17[j] as usize * 200));
	let t18 = ix_on(live, t6);
	let t19 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t18, 80);
	let t20 = ix_on(live, t6);
	let t21 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t20, 80);
	let t22: R<1> = R([vceqq_u32(t19[0], t21[0])]);
	let t23 = ix_on(live, t0);
	let t24 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t23, 200);
	let t25 = Z1;
	let t26: R<1> = R([vceqq_u32(t24[0], t25[0])]);
	let t27 = ix_on(live, t0);
	let t28 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t27, 200);
	let t29 = splat(4294967295u32);
	let t30: R<1> = R([vceqq_u32(t28[0], t29[0])]);
	let t31: R<1> = R([vandq_u32(t26[0], t30[0])]);
	let t32: R<1> = R([vorrq_u32(t22[0], t31[0])]);
	let t33: R<1> = R([vandq_u32(live[0], t32[0])]);
	{
		live = R([vbicq_u32(live[0], t33[0])]);
	}
	if any(&live) {
		let t34 = ix_on(live, t6);
		let t35 = ld_u8((t3.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t34, 80);
		let t36: R<1> = R([vtstq_u32(t35[0], t35[0])]);
		let t37: R<1> = R([vandq_u32(live[0], t36[0])]);
		if any(&t37) {
			let t38 = ix_on(t37, t0);
			let t39 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t38, 200);
			let t40: R<1> = R([vceqq_u32(t39[0], t25[0])]);
			let t41: R<1> = R([vandq_u32(t37[0], t40[0])]);
			{
				live = R([vbicq_u32(live[0], t41[0])]);
			}
			let t42: R<1> = R([vandq_u32(t37[0], live[0])]);
			if any(&t42) {
				let t43: R<1>;
				let t44 = bits(&t42);
				if t44.count_ones() <= 2 {
					let mut t45 = [0u32; 8];
					let mut t46 = t44;
					while t46 != 0 {
						let j = t46.trailing_zeros() as usize;
						t46 &= t46 - 1;
						let t47 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
						t45[j] = t47;
					}
					t43 = core::mem::transmute::<[u32; 8], R<1>>(t45);
				} else {
					let t48: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
					let t49: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
					let t50 = cat_w(lo(t48), lo(t49));
					let t51 = splat64(x0b as usize as u64) + t50;
					let t52 = cat_w(lo(t51), hi(t51));
					t43 = i046cb95311d890c8(l, lid0, t42, t52, t25);
				}
				let t53 = splat(16u32);
				let t54: R<1> = R([vcltq_u32(t43[0], t53[0])]);
				let mut t55 = Z2;
				let t56: R<1> = R([vandq_u32(t42[0], t54[0])]);
				let t57: R<1> = R([vbicq_u32(t42[0], t54[0])]);
				if any(&t56) {
					let t58 = ix_on(t56, t6);
					let t59 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t58, 80);
					let t60: R<1>;
					let t61 = bits(&t56);
					if t61.count_ones() <= 2 {
						let mut t62 = [0u32; 8];
						let mut t63 = t61;
						while t63 != 0 {
							let j = t63.trailing_zeros() as usize;
							t63 &= t63 - 1;
							let t64 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							t62[j] = t64;
						}
						t60 = core::mem::transmute::<[u32; 8], R<1>>(t62);
					} else {
						let t65: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
						let t66: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
						let t67 = cat_w(lo(t65), lo(t66));
						let t68 = splat64(x0b as usize as u64) + t67;
						let t69 = cat_w(lo(t68), hi(t68));
						t60 = i046cb95311d890c8(l, lid0, t56, t69, t25);
					}
					let t70 = splat(8u32);
					let t71: R<1> = R([vmulq_u32(t70[0], t60[0])]);
					let t72 = splat(648u32);
					let t73: R<1> = R([vaddq_u32(t72[0], t71[0])]);
					let t74: R<1> = R([t73[0]]);
					let t75 = t59 + cat_w(t74, Z1);
					let t76 = lda_u64(t75, t56);
					t55 = R(core::array::from_fn(|r| vbslq_u32(t56[0], t76[r], t55[r])));
				}
				{
					let t77 = splat64(0u64);
					t55 = R(core::array::from_fn(|r| vbslq_u32(t57[0], t77[r], t55[r])));
				}
				x3 = t55;
				let t78 = eq64(x3, splat64(0u64));
				let t79: R<1> = R([vandq_u32(t42[0], t78[0])]);
				{
					live = R([vbicq_u32(live[0], t79[0])]);
				}
				let t80: R<1> = R([vandq_u32(t42[0], live[0])]);
				if any(&t80) {
					let t81 = ix_on(t80, t6);
					let t82 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t81, 80);
					let t83 = t82 + splat64(632u64);
					x4 = lda_u32(t83, t80);
					let t84 = splat(3u32);
					let t85 = words1(t0);
					stj_u32(t80, t84, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t85[j] as usize * 200));
					let t86: R<2>;
					let t87 = bits(&t80);
					if t87.count_ones() <= 2 {
						let t88 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
						let t89 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
						let mut t90 = [0u32; 16];
						let mut t91 = t87;
						while t91 != 0 {
							let j = t91.trailing_zeros() as usize;
							t91 &= t91 - 1;
							let t92 = i76770aa9d4fe605b(l, lid0, splat(u32::MAX), (t88[8 + j] as u64) << 32 | t88[j] as u64, t89[j]);
							let t93: u64 = t92;
							t90[j] = t93 as u32;
							t90[8 + j] = (t93 >> 32) as u32;
						}
						t86 = core::mem::transmute::<[u32; 16], R<2>>(t90);
					} else {
						t86 = i37f75ddbc29308b4(l, lid0, t80, x3, x4);
					}
					let t94 = words1(t0);
					stj_u64(t80, t86, |j| (x0b.wrapping_add(176u64 as usize) as *mut u8).add(t94[j] as usize * 200));
					let t95 = ix_on(t80, t6);
					let t96 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t95, 80);
					let t97: R<2>;
					let t98 = bits(&t80);
					if t98.count_ones() <= 2 {
						let mut t99 = [0u32; 16];
						let mut t100 = t98;
						while t100 != 0 {
							let j = t100.trailing_zeros() as usize;
							t100 &= t100 - 1;
							let t101 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							let t102: u64 = t101 as u64;
							t99[j] = t102 as u32;
							t99[8 + j] = (t102 >> 32) as u32;
						}
						t97 = core::mem::transmute::<[u32; 16], R<2>>(t99);
					} else {
						let t103: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
						let t104: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
						let t105 = cat_w(lo(t103), lo(t104));
						let t106 = splat64(x0b as usize as u64) + t105;
						let t107 = cat_w(lo(t106), hi(t106));
						t97 = ib450a0b110bca58b(l, lid0, t80, t107, 0u32);
					}
					let t108: R<1>;
					let t109 = bits(&t80);
					if t109.count_ones() <= 2 {
						let t110 = core::mem::transmute::<R<2>, [u32; 16]>(t97);
						let t111 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
						let mut t112 = [0u32; 8];
						let mut t113 = t109;
						while t113 != 0 {
							let j = t113.trailing_zeros() as usize;
							t113 &= t113 - 1;
							let t114 = i87318ad3e22927be(l, lid0, splat(u32::MAX), ((t110[8 + j] as u64) << 32 | t110[j] as u64) as i64, t111[j]);
							t112[j] = t114;
						}
						t108 = core::mem::transmute::<[u32; 8], R<1>>(t112);
					} else {
						t108 = i3e5aa0d5c66006d2(l, lid0, t80, t97, x4);
					}
					let t115 = splat(4u32);
					let t116: R<1> = R([vmulq_u32(t115[0], t108[0])]);
					let t117: R<1> = R([t116[0]]);
					let t118 = x3 + cat_w(t117, Z1);
					let t119 = t96 + t118;
					let t120 = lda_u32(t119, t80);
					let t121 = words1(t0);
					stj_u32(t80, t120, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t121[j] as usize * 200));
					let t122 = words1(t0);
					stj_u32(t80, t25, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t122[j] as usize * 200));
					live = R([vbicq_u32(live[0], t80[0])]);
				}
			}
		}
		if any(&live) {
			let t123 = ix_on(live, t0);
			let t124 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t123, 200);
			let t125: R<1> = R([vcneq_u32(t124[0], t25[0])]);
			let t126: R<1> = R([vandq_u32(live[0], t125[0])]);
			let mut t127: R<1> = t125;
			if any(&t126) {
				let t128: R<1>;
				let t129 = bits(&t126);
				if t129.count_ones() <= 2 {
					let t130 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
					let mut t131 = [0u32; 8];
					let mut t132 = t129;
					while t132 != 0 {
						let j = t132.trailing_zeros() as usize;
						t132 &= t132 - 1;
						let t133 = i97abe7a30354f859(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t130[j]);
						t131[j] = if t133 { u32::MAX } else { 0 };
					}
					t128 = core::mem::transmute::<[u32; 8], R<1>>(t131);
				} else {
					t128 = i6582315689fbd772(l, lid0, t126, x0b, x0i, x1);
				}
				let t134: R<1> = R([vmvnq_u32(t128[0])]);
				t127 = R([vbslq_u32(t126[0], t134[0], t127[0])]);
			}
			let t135: R<1> = R([vandq_u32(live[0], t127[0])]);
			if any(&t135) {
				let t136 = ix_on(t135, t0);
				let t137 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t136, 200);
				let t138 = words1(t0);
				stj_u32(t135, t137, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t138[j] as usize * 200));
				live = R([vbicq_u32(live[0], t135[0])]);
			}
			if any(&live) {
				let t139 = icef8ce02a2856851(l, lid0, live, x0b, x0i, t3.as_ptr() as *const u8, 0u32);
				let t140: R<1> = R([vandq_u32(live[0], t139[0])]);
				{
					live = R([vbicq_u32(live[0], t140[0])]);
				}
				if any(&live) {
					let t141 = ix_on(live, t0);
					let t142 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t141, 200);
					let t143: R<1> = R([vceqq_u32(t142[0], t25[0])]);
					let t144: R<1> = R([vandq_u32(live[0], t143[0])]);
					{
						live = R([vbicq_u32(live[0], t144[0])]);
					}
					if any(&live) {
						x5 = t25;
						let mut t145 = live;
						loop {
							let t146 = ix_on(t145, t0);
							let t147 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t146, 200);
							let t148: R<1> = R([vcltq_u32(x5[0], t147[0])]);
							let t149 = ix_on(t145, t6);
							let t150 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t149, 80);
							let t151: R<1> = R([vcltq_u32(x5[0], t150[0])]);
							let t152: R<1> = R([vandq_u32(t148[0], t151[0])]);
							let t153: R<1> = R([vandq_u32(t145[0], t152[0])]);
							let mut t154: R<1> = t152;
							if any(&t153) {
								let t155 = ix_on(t153, t6);
								let t156 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t155, 80);
								let t157: R<1> = R([x5[0]]);
								let t158 = t156 + cat_w(t157, Z1);
								let t159 = lda_u8(t158, t153);
								let t160: R<1>;
								let t161 = bits(&t153);
								if t161.count_ones() <= 2 {
									let t162 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
									let mut t163 = [0u32; 8];
									let mut t164 = t161;
									while t164 != 0 {
										let j = t164.trailing_zeros() as usize;
										t164 &= t164 - 1;
										let t165 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t162[j]);
										t163[j] = t165;
									}
									t160 = core::mem::transmute::<[u32; 8], R<1>>(t163);
								} else {
									let t166: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
									let t167: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
									let t168 = cat_w(lo(t166), lo(t167));
									let t169 = splat64(x0b as usize as u64) + t168;
									let t170 = cat_w(lo(t169), hi(t169));
									t160 = i046cb95311d890c8(l, lid0, t153, t170, x5);
								}
								let t171: R<1> = R([vceqq_u32(t159[0], t160[0])]);
								t154 = R([vbslq_u32(t153[0], t171[0], t154[0])]);
							}
							t145 = R([vandq_u32(t145[0], t154[0])]);
							if !any(&t145) { break; }
							let t172 = x5;
							x5 = R([vsubq_u32(x5[0], t145[0])]);
						}
						x6 = 0u32;
						let mut t173 = live;
						loop {
							let mut t174 = splat(if x6 < 2u32 { u32::MAX } else { 0 });
							if (((x6) < (2u32))) {
								let t175 = ix_on(t173, t0);
								let t176 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t175, 200);
								t174 = R([vcltq_u32(x5[0], t176[0])]);
							}
							t173 = R([vandq_u32(t173[0], t174[0])]);
							if !any(&t173) { break; }
							let mut t177 = Z1;
							let mut t178 = splat(if x6 == 1u32 { u32::MAX } else { 0 });
							if (((x6) == (1u32))) {
								let t179 = ix_on(t173, t0);
								let t180 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t179, 200);
								let t181 = splat(1u32);
								t178 = R([vceqq_u32(t180[0], t181[0])]);
							}
							let t182 = ix_on(t173, t6);
							let t183 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t182, 80);
							let t184 = ne64(t183, splat64(0u64));
							let t185: R<1> = R([vandq_u32(t178[0], t184[0])]);
							let t186 = ix_on(t173, t6);
							let t187 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t186, 80);
							let t188: R<1> = R([vcneq_u32(t187[0], t16[0])]);
							let t189: R<1> = R([vandq_u32(t185[0], t188[0])]);
							let t190: R<1> = R([vandq_u32(t173[0], t189[0])]);
							if any(&t190) {
								let t191 = ix_on(t190, t6);
								let t192 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t191, 80);
								let t193: R<1>;
								let t194 = bits(&t190);
								if t194.count_ones() <= 2 {
									let mut t195 = [0u32; 8];
									let mut t196 = t194;
									while t196 != 0 {
										let j = t196.trailing_zeros() as usize;
										t196 &= t196 - 1;
										let t197 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
										t195[j] = t197;
									}
									t193 = core::mem::transmute::<[u32; 8], R<1>>(t195);
								} else {
									let t198: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
									let t199: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
									let t200 = cat_w(lo(t198), lo(t199));
									let t201 = splat64(x0b as usize as u64) + t200;
									let t202 = cat_w(lo(t201), hi(t201));
									t193 = i046cb95311d890c8(l, lid0, t190, t202, t25);
								}
								let t203: R<2>;
								let t204 = bits(&t190);
								if t204.count_ones() <= 2 {
									let t205 = core::mem::transmute::<R<2>, [u32; 16]>(t192);
									let t206 = core::mem::transmute::<R<1>, [u32; 8]>(t193);
									let mut t207 = [0u32; 16];
									let mut t208 = t204;
									while t208 != 0 {
										let j = t208.trailing_zeros() as usize;
										t208 &= t208 - 1;
										let t209 = i82c196956b6d4d35(l, lid0, splat(u32::MAX), ((t205[8 + j] as u64) << 32 | t205[j] as u64) as usize as *const u8, t206[j]);
										let t210: u64 = t209 as usize as u64;
										t207[j] = t210 as u32;
										t207[8 + j] = (t210 >> 32) as u32;
									}
									t203 = core::mem::transmute::<[u32; 16], R<2>>(t207);
								} else {
									t203 = i041a820f3f3153ad(l, lid0, t190, t192, t193);
								}
								x7 = t203;
								let t211 = addrs_w(x7, t190);
								let t212 = ne64(x7, splat64(0u64));
								let t213: R<1> = R([vandq_u32(t190[0], t212[0])]);
								if any(&t213) {
									let t214: R<2>;
									let t215 = bits(&t213);
									if t215.count_ones() <= 2 {
										let mut t216 = [0u32; 16];
										let mut t217 = t215;
										while t217 != 0 {
											let j = t217.trailing_zeros() as usize;
											t217 &= t217 - 1;
											let t218 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
											let t219: u64 = t218 as u64;
											t216[j] = t219 as u32;
											t216[8 + j] = (t219 >> 32) as u32;
										}
										t214 = core::mem::transmute::<[u32; 16], R<2>>(t216);
									} else {
										let t220: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
										let t221: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
										let t222 = cat_w(lo(t220), lo(t221));
										let t223 = splat64(x0b as usize as u64) + t222;
										let t224 = cat_w(lo(t223), hi(t223));
										t214 = ib450a0b110bca58b(l, lid0, t213, t224, 0u32);
									}
									let t225 = i76916c19f6a6947e(l, lid0, t213, x7, t214);
									let t226 = ix_on(t213, t6);
									let t227 = ld_u32((t225.as_ptr() as *const u8) as *const u8, t226, 8);
									x8_0 = R([vbslq_u32(t213[0], t227[0], x8_0[0])]);
									let t228 = ix_on(t213, t6);
									let t229 = ld_u32((t225.as_ptr() as *const u8).wrapping_add(4) as *const u8, t228, 8);
									x8_4 = R([vbslq_u32(t213[0], t229[0], x8_4[0])]);
									let t230 = splat(5u32);
									let t231 = words1(t0);
									stj_u32(t213, t230, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t231[j] as usize * 200));
									let t232 = x7 + splat64(136u64);
									let t233: [usize; 8] = core::array::from_fn(|j| t211[j].wrapping_add(136u64 as u64 as usize));
									let t234 = ix_on(t213, t6);
									let t235 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t234, 80);
									let t236 = t232 - t235;
									let t237: u64 = 1i64 as u64;
									let t238 = splat(t237 as u32);
									let t239 = splat((t237 >> 32) as u32);
									let (mut t240xl, mut t240xh, mut t240yl, mut t240yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
									vst1q_u32(t240xl.as_mut_ptr().add(0), t236[0]); vst1q_u32(t240xh.as_mut_ptr().add(0), t236[1]); vst1q_u32(t240yl.as_mut_ptr().add(0), t238[0]); vst1q_u32(t240yh.as_mut_ptr().add(0), t239[0]);
									for j in 0..8 { let q = (((t240xh[j] as u64) << 32 | t240xl[j] as u64) as i64).checked_div(((t240yh[j] as u64) << 32 | t240yl[j] as u64) as i64).unwrap_or(0) as u64; t240xl[j] = q as u32; t240xh[j] = (q >> 32) as u32; }
									let t241: R<1> = R([vld1q_u32(t240xl.as_ptr().add(0))]);
									let t242: R<1> = R([vld1q_u32(t240xh.as_ptr().add(0))]);
									let t243 = cat_w(t241, t242);
									let t244: R<1> = R([t243[0]]);
									let t245 = words1(t0);
									stj_u32(t213, t244, |j| (x0b.wrapping_add(172u64 as usize) as *mut u8).add(t245[j] as usize * 200));
									let t246 = words1(t0);
									stj_u32(t213, x8_0, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t246[j] as usize * 200));
									let t247 = words1(t0);
									stj_u32(t213, x8_4, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t247[j] as usize * 200));
									live = R([vbicq_u32(live[0], t213[0])]);
								}
							}
							let t248: R<1> = R([vbicq_u32(vandq_u32(t173[0], live[0]), t177[0])]);
							if any(&t248) {
								x9 = 0u32;
								let t249: R<1>;
								let t250 = bits(&t248);
								if t250.count_ones() <= 2 {
									let mut t251 = [0u32; 8];
									let mut t252 = t250;
									while t252 != 0 {
										let j = t252.trailing_zeros() as usize;
										t252 &= t252 - 1;
										let t253: *const u8 = ((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t254 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t253);
										t251[j] = t254;
									}
									t249 = core::mem::transmute::<[u32; 8], R<1>>(t251);
								} else {
									t249 = i1d154bedb7f4de09(l, lid0, t248, t3.as_ptr() as *const u8, 0u32);
								}
								x10 = t249;
								let mut t255 = t248;
								loop {
									let t256 = splat(x9);
									let t257: R<1> = R([vcltq_u32(t256[0], x10[0])]);
									t255 = R([vandq_u32(t255[0], t257[0])]);
									if !any(&t255) { break; }
									let mut t258 = Z1;
									let t259: R<2>;
									let t260 = bits(&t255);
									if t260.count_ones() <= 2 {
										let mut t261 = [0u32; 16];
										let mut t262 = t260;
										while t262 != 0 {
											let j = t262.trailing_zeros() as usize;
											t262 &= t262 - 1;
											let t263: *const u8 = ((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t264 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t263, x9);
											let t265: u64 = t264 as usize as u64;
											t261[j] = t265 as u32;
											t261[8 + j] = (t265 >> 32) as u32;
										}
										t259 = core::mem::transmute::<[u32; 16], R<2>>(t261);
									} else {
										t259 = i8c672693af5a6bcf(l, lid0, t255, t3.as_ptr() as *const u8, 0u32, x9);
									}
									x11 = t259;
									let t266 = addrs_w(x11, t255);
									let t267 = x11 + splat64(0u64);
									let t268: [usize; 8] = core::array::from_fn(|j| t266[j].wrapping_add(0u64 as u64 as usize));
									x12 = ldj_u32(|j| (t268[j] as *const u8) as *const u8);
									let t269 = x11 + splat64(4u64);
									let t270: [usize; 8] = core::array::from_fn(|j| t266[j].wrapping_add(4u64 as u64 as usize));
									x13 = ldj_u32(|j| (t270[j] as *const u8) as *const u8);
									let t271: R<1>;
									if ((x6) == (0u32)) {
										let t272: R<1> = R([vceqq_u32(x13[0], t16[0])]);
										let t273 = ix_on(t255, t0);
										let t274 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t273, 200);
										let t275: R<1> = R([vcgeq_u32(x12[0], t274[0])]);
										let t276: R<1> = R([vandq_u32(t272[0], t275[0])]);
										t271 = R([vshrq_n_u32::<31>(t276[0])]);
									} else {
										let t277: R<1> = R([vceqq_u32(x13[0], t25[0])]);
										let t278 = ix_on(t255, t0);
										let t279 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t278, 200);
										let t280: R<1> = R([vceqq_u32(x12[0], t279[0])]);
										let t281: R<1> = R([vandq_u32(t277[0], t280[0])]);
										t271 = R([vshrq_n_u32::<31>(t281[0])]);
									}
									x14 = R([vtstq_u32(t271[0], t271[0])]);
									x15 = 0u32;
									let mut t282 = t255;
									loop {
										let t283 = ix_on(t282, t0);
										let t284 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t283, 200);
										let t285 = splat(x15);
										let t286: R<1> = R([vcltq_u32(t285[0], t284[0])]);
										let t287: R<1> = R([vandq_u32(t286[0], x14[0])]);
										t282 = R([vandq_u32(t282[0], t287[0])]);
										if !any(&t282) { break; }
										let t288: R<1>;
										let t289 = bits(&t282);
										if t289.count_ones() <= 2 {
											let t290 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
											let mut t291 = [0u32; 8];
											let mut t292 = t289;
											while t292 != 0 {
												let j = t292.trailing_zeros() as usize;
												t292 &= t292 - 1;
												let t293 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t290[8 + j] as u64) << 32 | t290[j] as u64) as usize as *const u8, x15);
												t291[j] = t293;
											}
											t288 = core::mem::transmute::<[u32; 8], R<1>>(t291);
										} else {
											let t294 = splat(x15);
											t288 = i71630803d8011a34(l, lid0, t282, x11, t294);
										}
										let t295: R<1>;
										let t296 = bits(&t282);
										if t296.count_ones() <= 2 {
											let mut t297 = [0u32; 8];
											let mut t298 = t296;
											while t298 != 0 {
												let j = t298.trailing_zeros() as usize;
												t298 &= t298 - 1;
												let t299 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x15);
												t297[j] = t299;
											}
											t295 = core::mem::transmute::<[u32; 8], R<1>>(t297);
										} else {
											let t300: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
											let t301: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
											let t302 = cat_w(lo(t300), lo(t301));
											let t303 = splat64(x0b as usize as u64) + t302;
											let t304 = cat_w(lo(t303), hi(t303));
											let t305 = splat(x15);
											t295 = i046cb95311d890c8(l, lid0, t282, t304, t305);
										}
										let t306: R<1> = R([vceqq_u32(t288[0], t295[0])]);
										x14 = R([vbslq_u32(t282[0], t306[0], x14[0])]);
										let t307: R<1> = R([vandq_u32(t282[0], live[0])]);
										let t308 = x15;
										x15 = x15.wrapping_add(1u32);
									}
									let t309: R<1> = R([vmvnq_u32(x14[0])]);
									let t310: R<1> = R([vandq_u32(t255[0], t309[0])]);
									if any(&t310) {
										t258 = R([vorrq_u32(t258[0], t310[0])]);
									}
									let t311: R<1> = R([vbicq_u32(vandq_u32(t255[0], live[0]), t258[0])]);
									if any(&t311) {
										if ((x6) == (0u32)) {
											let t312 = splat(4u32);
											let t313 = words1(t0);
											stj_u32(t311, t312, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t313[j] as usize * 200));
											let t314: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
											let t315: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
											let t316 = cat_w(lo(t314), lo(t315));
											let t317 = splat64(x0b as usize as u64) + t316;
											let t318 = cat_w(lo(t317), hi(t317));
											i2bf616801962a084(l, lid0, t311, t318, x11);
											live = R([vbicq_u32(live[0], t311[0])]);
										}
										let t319: R<1> = R([vbicq_u32(vandq_u32(t311[0], live[0]), t258[0])]);
										if any(&t319) {
											x16 = splat64(2611923443488327891u64);
											x17 = 0u32;
											let mut t320 = t319;
											loop {
												let t321 = ix_on(t320, t0);
												let t322 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t321, 200);
												let t323 = splat(x17);
												let t324: R<1> = R([vcltq_u32(t323[0], t322[0])]);
												t320 = R([vandq_u32(t320[0], t324[0])]);
												if !any(&t320) { break; }
												let t325 = ix_on(t320, t6);
												let t326 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t325, 80);
												let t327: R<2>;
												let t328 = bits(&t320);
												if t328.count_ones() <= 2 {
													let mut t329 = [0u32; 16];
													let mut t330 = t328;
													while t330 != 0 {
														let j = t330.trailing_zeros() as usize;
														t330 &= t330 - 1;
														let t331 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x17);
														let t332: u64 = t331 as u64;
														t329[j] = t332 as u32;
														t329[8 + j] = (t332 >> 32) as u32;
													}
													t327 = core::mem::transmute::<[u32; 16], R<2>>(t329);
												} else {
													let t333: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
													let t334: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
													let t335 = cat_w(lo(t333), lo(t334));
													let t336 = splat64(x0b as usize as u64) + t335;
													let t337 = cat_w(lo(t336), hi(t336));
													t327 = ib450a0b110bca58b(l, lid0, t320, t337, x17);
												}
												let t338: R<2>;
												let t339 = bits(&t320);
												if t339.count_ones() <= 2 {
													let t340 = core::mem::transmute::<R<2>, [u32; 16]>(t326);
													let t341 = core::mem::transmute::<R<2>, [u32; 16]>(x16);
													let t342 = core::mem::transmute::<R<2>, [u32; 16]>(t327);
													let mut t343 = [0u32; 16];
													let mut t344 = t339;
													while t344 != 0 {
														let j = t344.trailing_zeros() as usize;
														t344 &= t344 - 1;
														let t345 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), ((t340[8 + j] as u64) << 32 | t340[j] as u64) as usize as *const u8, 0u32, (t341[8 + j] as u64) << 32 | t341[j] as u64, (t342[8 + j] as u64) << 32 | t342[j] as u64);
														let t346: u64 = t345;
														t343[j] = t346 as u32;
														t343[8 + j] = (t346 >> 32) as u32;
													}
													t338 = core::mem::transmute::<[u32; 16], R<2>>(t343);
												} else {
													t338 = i9746db4fcee249a6(l, lid0, t320, t326, 0u32, x16, t327);
												}
												x16 = R(core::array::from_fn(|r| vbslq_u32(t320[0], t338[r], x16[r])));
												let t347: R<1> = R([vandq_u32(t320[0], live[0])]);
												let t348 = x17;
												x17 = x17.wrapping_add(1u32);
											}
											let t349 = ix_on(t319, t6);
											let t350 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t349, 80);
											let t351: R<2>;
											let t352 = bits(&t319);
											if t352.count_ones() <= 2 {
												let t353 = core::mem::transmute::<R<2>, [u32; 16]>(t350);
												let t354 = core::mem::transmute::<R<2>, [u32; 16]>(x16);
												let mut t355 = [0u32; 16];
												let mut t356 = t352;
												while t356 != 0 {
													let j = t356.trailing_zeros() as usize;
													t356 &= t356 - 1;
													let t357 = i3d892b08e7df27b8(l, lid0, splat(u32::MAX), ((t353[8 + j] as u64) << 32 | t353[j] as u64) as usize as *const u8, 0u32, x9, (t354[8 + j] as u64) << 32 | t354[j] as u64);
													let t358: u64 = t357;
													t355[j] = t358 as u32;
													t355[8 + j] = (t358 >> 32) as u32;
												}
												t351 = core::mem::transmute::<[u32; 16], R<2>>(t355);
											} else {
												t351 = ic27d7adb93d375ca(l, lid0, t319, t350, 0u32, x9, x16);
											}
											x18 = t351;
											let t359 = splat(1u32);
											let t360 = words1(t0);
											stj_u32(t319, t359, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t360[j] as usize * 200));
											let t361 = splat(x9);
											let t362 = words1(t0);
											stj_u32(t319, t361, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t362[j] as usize * 200));
											let t363 = shr64(x18, 32u64 as u32);
											let t364: R<1> = R([t363[0]]);
											let t365 = words1(t0);
											stj_u32(t319, t364, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t365[j] as usize * 200));
											let t366 = ix_on(t319, t0);
											let t367 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t366, 200);
											let t368: R<1> = R([x18[0]]);
											let t369: R<1> = R([vaddq_u32(t367[0], t368[0])]);
											let t370 = words1(t0);
											stj_u32(t319, t369, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t370[j] as usize * 200));
											live = R([vbicq_u32(live[0], t319[0])]);
										}
									}
									let t371: R<1> = R([vandq_u32(t255[0], live[0])]);
									let t372 = x9;
									x9 = x9.wrapping_add(1u32);
									t255 = R([vandq_u32(t255[0], live[0])]);
								}
							}
							let t373: R<1> = R([vandq_u32(t173[0], live[0])]);
							let t374 = x6;
							x6 = x6.wrapping_add(1u32);
							t173 = R([vandq_u32(t173[0], live[0])]);
						}
						if any(&live) {
							let t375: R<1> = R([vceqq_u32(x5[0], t25[0])]);
							let t376: R<1> = R([vandq_u32(live[0], t375[0])]);
							{
								live = R([vbicq_u32(live[0], t376[0])]);
							}
							if any(&live) {
								let t377 = ix_on(live, t6);
								x19 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t377, 80);
								let t378 = ix_on(live, t6);
								x20 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t378, 80);
								let mut t379 = live;
								loop {
									let t380: R<1> = R([vcltq_u32(x19[0], x20[0])]);
									t379 = R([vandq_u32(t379[0], t380[0])]);
									if !any(&t379) { break; }
									let t381: R<1> = R([vaddq_u32(x19[0], x20[0])]);
									x21 = R([vshlq_u32(t381[0], vdupq_n_s32(-1))]);
									let t382: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
									let t383: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
									let t384 = cat_w(lo(t382), lo(t383));
									let t385 = splat64(x0b as usize as u64) + t384;
									let t386 = cat_w(lo(t385), hi(t385));
									let t387 = i485640264fbfc78d(l, lid0, t379, t386, t3.as_ptr() as *const u8, 0u32, x21, x5);
									let t388 = splat(0i32 as u32);
									let t389: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t387[0]), vreinterpretq_s32_u32(t388[0]))]);
									let t390: R<1> = R([vandq_u32(t379[0], t389[0])]);
									{
										let t391 = splat(1u32);
										let t392: R<1> = R([vaddq_u32(x21[0], t391[0])]);
										x19 = R([vbslq_u32(t390[0], t392[0], x19[0])]);
									}
									let t393: R<1> = R([vbicq_u32(t379[0], t389[0])]);
									{
										x20 = R([vbslq_u32(t393[0], x21[0], x20[0])]);
									}
								}
								let t394 = words1(t0);
								stj_u32(live, t25, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t394[j] as usize * 200));
								let t395 = words1(t0);
								stj_u32(live, x5, |j| (x0b.wrapping_add(168u64 as usize) as *mut u8).add(t395[j] as usize * 200));
								let t396 = words1(t0);
								stj_u32(live, x19, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t396[j] as usize * 200));
							}
						}
					}
				}
			}
		}
	}
}


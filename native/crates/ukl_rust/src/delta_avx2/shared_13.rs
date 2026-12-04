//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `src_item`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4de264f04be4aa27(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, mut x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> [[u8; 80]; 8] {
	let mut x4 = [[0u8; 80]; 8];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 312);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t3, 312);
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
		let t23 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t22, 312);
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
			let t60 = ld_u64(x0b as *const u8, t59, 312);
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

/// `house_probe_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e08250c9b31b211(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `own_live`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e0b300a0bb2f78c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3b: *const u8, x3i: u32, x4: R<1>) -> R<1> {
	let mut x7: u32 = 0;
	let mut x6 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i339977a5a530a9c8(l, lid0, live, x3b, x3i, x4);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x5 = i6916e5a333186ecc(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5: R<1> = R([vcneq_u32(x6[0], x2[0])]);
			t4 = R([vandq_u32(t4[0], t5[0])]);
			if !any(&t4) { break; }
			let t6 = i8606449c724b172b(l, lid0, t4, x0, x6);
			let t7 = ia78093b078aa8657(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3b, x3i, x5, x4);
			let t8: R<1> = R([vandq_u32(t4[0], t7[0])]);
			{
				let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t8[0], t9[0], res[0])]);
				live = R([vbicq_u32(live[0], t8[0])]);
			}
			let t10: R<1> = R([vandq_u32(t4[0], live[0])]);
			if any(&t10) {
				let t11 = iota(0u32);
				let t12 = ix_on(t10, t11);
				x6 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t12, 80);
			}
			let t13: R<1> = R([vandq_u32(t4[0], live[0])]);
			t4 = R([vandq_u32(t4[0], live[0])]);
		}
		if any(&live) {
			let t14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `merge_sort_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e41c556dfbfb816(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = i4be8b3c344c51e9f(l, lid0, live, t0.as_ptr(), t2.as_ptr(), x5);
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i86f4558e6ca85366(l, lid0, live, (t0.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned(), t3, (x2.wrapping_add(16usize) as *const u32).read_unaligned(), x8.wrapping_add(432usize));
	res = x9;
	return res;
}

/// `text_len`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e49c56be9947465(l: &Launch, lid0: u32, x0: *const u8) -> R<1> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let [mut x1, mut x2, mut x3, mut x4] = [Z1; 4];
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	x1 = splat(a0);
	let t0 = Z1;
	x4 = t0;
	let mut t1 = live;
	loop {
		let t2 = i40fa696889852631(l, lid0, t1, x0, &mut x1, &mut x2);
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

/// `k0_pass_docs_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e4e09772ec9ec45(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i57debe07090db760(l, lid0, live, arg0, x2);
	res = iedeb8262966b3b5c(l, lid0, live, t0);
	return res;
}

/// `po_rel`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e5eadc27e3a8283(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t1, 56);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x1b.wrapping_add(32u64 as usize) as *const u8, t3, 56);
	let t5 = i26b403a8f3a1de7b(l, lid0, live, x0, t2, t4, x2);
	let t6 = splat64(a0 as usize as u64);
	let t7 = splat(a1);
	let t8 = splat(5u32);
	res = ie66e47c31f67939d(l, lid0, live, t6, t7, t5, t8);
	return res;
}

/// `state_reading`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e7ba4e81950d12d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32, x3: &mut [R<2>; 3]) {
	let mut x5: u32 = 0;
	let mut x4 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat64(0u64);
	(*x3)[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t0[r], (*x3)[0][r])));
	(*x3)[1] = R(core::array::from_fn(|r| vbslq_u32(live[0], t0[r], (*x3)[1][r])));
	(*x3)[2] = R(core::array::from_fn(|r| vbslq_u32(live[0], t0[r], (*x3)[2][r])));
	x4 = x1;
	let mut t1 = live;
	loop {
		let t2 = splat(4294967295u32);
		let t3: R<1> = R([vcneq_u32(x4[0], t2[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let t4 = splat64(x0 as usize as u64);
		let t5 = i8606449c724b172b(l, lid0, t1, t4, x4);
		let t6 = iota(0u32);
		let t7 = ix_on(t1, t6);
		let t8 = ld_u8((t5.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t7, 80);
		let t9: R<1> = R([vceqzq_u32(t8[0])]);
		let t10: R<1> = R([vandq_u32(t1[0], t9[0])]);
		if any(&t10) {
			let t11 = t5.as_ptr() as *const u8;
			let t12 = i81a6735c034b680e(l, lid0, t10, t11, 0u32, x2, &mut (*x3));
			let t13: R<1> = R([vmvnq_u32(t12[0])]);
			let t14: R<1> = R([vandq_u32(t10[0], t13[0])]);
			{
				(*x3)[0] = R(core::array::from_fn(|r| vbslq_u32(t14[0], t0[r], (*x3)[0][r])));
				(*x3)[1] = R(core::array::from_fn(|r| vbslq_u32(t14[0], t0[r], (*x3)[1][r])));
				(*x3)[2] = R(core::array::from_fn(|r| vbslq_u32(t14[0], t0[r], (*x3)[2][r])));
			}
			live = R([vbicq_u32(live[0], t10[0])]);
		}
		let t15: R<1> = R([vandq_u32(t1[0], live[0])]);
		if any(&t15) {
			let t16 = ix_on(t15, t6);
			x4 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t16, 80);
		}
		let t17: R<1> = R([vandq_u32(t1[0], live[0])]);
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
}

/// `st_side`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e7f85ed6c92bde8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(12u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = lda_u32(t3, live);
	let t5: R<1> = R([vshlq_u32(t4[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t6 = splat(255u32);
	res = R([vandq_u32(t5[0], t6[0])]);
	return res;
}

/// `layer_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e99dd696fd2ddd3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
    let a1: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(32usize) as *const *const u8).read_unaligned();
    let a5: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	i1f5086f597907bbb(l, lid0, live, a0, 1u32);
	if a1 {
		let t0 = splat(a3);
		let t1: R<1> = R([vsubq_u32(x1[0], t0[0])]);
		let t2 = splat64(a2 as usize as u64);
		res = ida10d64194e4ab8c(l, lid0, live, t2, t1, x2);
		return res;
	}
	if ((a4) == (((0u64) as u64 as usize as *const u8))) {
		let t3 = splat64(a2 as usize as u64);
		res = iff84610868c66a6c(l, lid0, live, t3, x1, x2);
		return res;
	}
	let t4: R<2>;
	if ((a5) == (2u32)) {
		let t5 = splat(a3);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7 = splat64(a4 as usize as u64);
		t4 = i22e1dc45614ecf98(l, lid0, live, t7, t6, x2);
	} else {
		let t8 = splat(a3);
		let t9: R<1> = R([vsubq_u32(x1[0], t8[0])]);
		let t10 = splat64(a4 as usize as u64);
		t4 = i87ee83fcd475e0d9(l, lid0, live, t10, t9, x2);
	}
	res = t4;
	return res;
}

/// `rel_end`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ea0ba58beddf592(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i802454d4e888592b(l, lid0, live, x0);
	let t1 = i4fc4a558b1a67e64(l, lid0, live, x0, 0u32);
	res = R([vaddq_u32(t0[0], t1[0])]);
	return res;
}

/// `house_hash_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ea0e8dba2ee6515(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ib969cad30dabc045(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib969cad30dabc045(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `sk_end_few`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ea6c23c99a3b0f3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64, x2: u64) {
	let mut x3: i64 = 0;
	let mut x4: u32 = 0;
	let mut x5: bool = false;
	let mut x6: bool = false;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = x1 & (!4096i64.wrapping_sub(1i64));
	x4 = (x0.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
	x5 = i0811a12302195364(l, lid0, live, x1);
	x6 = i0811a12302195364(l, lid0, live, x1);
	x7 = 0u32;
	loop {
		if !(x7 < x4) { break; }
		let mut t0: bool = x5;
		if t0 {
			t0 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() >= x3;
		}
		let mut t1: bool = t0;
		if t1 {
			t1 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_sub(x3) < 4096i64;
		}
		x5 = t1;
		let mut t2: bool = x6;
		if t2 {
			let t3: i64 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
			t2 = i0811a12302195364(l, lid0, live, t3);
		}
		x6 = t2;
		let t4 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	if x5 {
		x8 = 0u32;
		loop {
			if !(x8 < 4096u32) { break; }
			(x0.wrapping_add(2384usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
			let t5 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		(x0.wrapping_add(24usize) as *mut i64).write_unaligned(x3);
		(x0.wrapping_add(32usize) as *mut u64).write_unaligned(0u64);
		(x0.wrapping_add(40usize) as *mut u64).write_unaligned(0u64);
		x9 = 0u32;
		loop {
			if !(x9 < x4) { break; }
			let t6: u32;
			if (((x0.wrapping_add(1360usize).wrapping_add((((x9) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) > (0i64)) {
				t6 = 1u32;
			} else {
				t6 = 0u32;
			}
			(x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(t6 as u64));
			(x0.wrapping_add(2384usize).wrapping_add((((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_sub(x3) as u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u32);
			(x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64).wrapping_mul((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64)));
			let t7 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t8 = i6872a027d986fbe8(l, lid0, live, x0, x1, x2);
		(x0.wrapping_add(8usize) as *mut u64).write_unaligned(1u64);
		(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
	} else {
		if x6 {
			i81cd153d6211179d(l, lid0, live, x0);
			x10 = 0u32;
			loop {
				if !(x10 < x4) { break; }
				let t9: i64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
				let t10: u64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
				i35b2ba8b658743f1(l, lid0, live, x0, t9, t10);
				let t11 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t12 = id4f92de0a7d7b1fd(l, lid0, live, x0, x1, x2);
		} else {
			i799eab891560be4c(l, lid0, live, x0);
			x11 = 0u32;
			loop {
				if !(x11 < x4) { break; }
				let t13: i64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
				let t14: u64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
				i5762d2261d77eb42(l, lid0, live, x0, t13, t14);
				let t15 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			i5762d2261d77eb42(l, lid0, live, x0, x1, x2);
			id69a61805849c379(l, lid0, live, x0);
		}
	}
}

/// `side_b`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ecaf2ebb6448d25(l: &Launch, lid0: u32, k: R<1>, arg2: *const u8) -> [u8; 8] {
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 8] = [0u8; 8];
	if !any(&live) { return res; }
	x1_0 = 0u32;
	x1_4 = 0u32;
	x1_0 = (arg2.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
	x1_4 = (arg2.wrapping_add(24usize) as *const u64).read_unaligned() as u32;
	let mut t0 = [0u8; 8];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	res = (t0.as_ptr() as *const [u8; 8]).read_unaligned();
	return res;
}

/// `runs_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f183bad7316eb74(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut x3: u64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x3 = (x0.wrapping_add((472u32.wrapping_add(8u32.wrapping_mul(x2)) as u64) as usize) as *const u64).read_unaligned();
	let t0: i64;
	if (((((x0.wrapping_add((((376u32).wrapping_add(x2)) as u64) as usize) as *const u8).read_unaligned()) as u32)) != (0u32)) {
		t0 = (x0.wrapping_add(x3.wrapping_add(8u32.wrapping_mul(x1) as u64) as usize) as *const i64).read_unaligned();
	} else {
		t0 = (x0.wrapping_add(x3.wrapping_add(4u32.wrapping_mul(x1) as u64) as usize) as *const i32).read_unaligned() as i64;
	}
	res = t0;
	return res;
}

/// `fx_runs`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f1e80375c560e64(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: *const u8, x2: R<1>) -> R<2> {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(a1);
	let t1: R<1> = R([vaddq_u32(t0[0], x2[0])]);
	let t2 = ix_on(live, t1);
	let t3 = a0 as *const u32;
	let mut t4 = Z1;
	let t5 = words1(t2);
	t4 = ldj_u32(|j| t3.add(t5[j] as usize) as *const u8);
	res = i46ba30499d95dd4a(l, lid0, live, x0, t4);
	return res;
}

/// `probe_none`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f31f119f8080060(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [u8; 200] {
	let mut x2 = [0u8; 200];
	let mut live = k;
	let mut res: [u8; 200] = [0u8; 200];
	if !any(&live) { return res; }
	((x2.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x0);
	((x2.as_mut_ptr() as *const u8).wrapping_add(140usize) as *mut u32).write_unaligned(x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(144usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(148usize) as *mut u32).write_unaligned(x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(136usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(152usize) as *mut u32).write_unaligned(2u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(156usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(160usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(164usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(168usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(172usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut u64).write_unaligned(0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(192usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
	((x2.as_mut_ptr() as *const u8).wrapping_add(128usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(132usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(104usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(112usize) as *mut u64).write_unaligned(0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(120usize) as *mut u64).write_unaligned(0u64);
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 200]).read_unaligned();
	return res;
}

/// `clif_f16_start_stated`.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f52d341ecedc41c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let [mut x3, mut x5, mut x6, mut x12] = [Z1; 4];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z2; 6];
	let mut live = k;
	let mut res = Z1;
	x3 = R([vshlq_u32(x2[0], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))]);
	x4 = ide9609e8fea1c079(l, lid0, live, x0, x1, x3);
	let t0 = splat(8u32);
	x5 = R([vmulq_u32(x3[0], t0[0])]);
	x6 = R([vsubq_u32(x2[0], x5[0])]);
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(x6[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4: R<1> = R([x4[0]]);
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5: R<1>;
		let t6 = bits(&live);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t8 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let mut t9 = [0u32; 8];
			let mut t10 = t6;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i1949ce74b563d1ed(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, 1u32);
				t9[j] = t11;
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t9);
		} else {
			t5 = ie7b0a19cc4546f6b(l, lid0, live, x0, x1, 1u32);
		}
		let t12 = splat(1u32);
		let t13: R<1> = R([vceqq_u32(t5[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		if any(&t14) {
			let t15: R<1> = R([vshlq_u32(x5[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
			let t16: R<1>;
			let t17 = bits(&t14);
			if t17.count_ones() <= 2 {
				let t18 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t19 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let t20 = core::mem::transmute::<R<1>, [u32; 8]>(t15);
				let mut t21 = [0u32; 8];
				let mut t22 = t17;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = i232915115eac4db6(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, 2u32, t20[j]);
					t21[j] = t23;
				}
				t16 = core::mem::transmute::<[u32; 8], R<1>>(t21);
			} else {
				t16 = id5fca817e27ac488(l, lid0, t14, x0, x1, 2u32, t15);
			}
			let t24 = splat(1023u32);
			let t25: R<1> = R([vandq_u32(x5[0], t24[0])]);
			let t26: R<2>;
			let t27 = bits(&t14);
			if t27.count_ones() <= 2 {
				let t28 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t29 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let t30 = core::mem::transmute::<R<1>, [u32; 8]>(t16);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t25);
				let mut t32 = [0u32; 16];
				let mut t33 = t27;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = ifdf990ae77f4e02b(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j], t31[j], 8u32);
					let t35: u64 = t34;
					t32[j] = t35 as u32;
					t32[8 + j] = (t35 >> 32) as u32;
				}
				t26 = core::mem::transmute::<[u32; 16], R<2>>(t32);
			} else {
				t26 = id54357cdfcf8d192(l, lid0, t14, x0, x1, t16, t25, 8u32);
			}
			x7 = t26;
			let t36 = splat(7u32);
			let t37: R<1> = R([vsubq_u32(t36[0], x6[0])]);
			let t38: R<1> = R([vmulq_u32(t37[0], t0[0])]);
			let t39: R<1> = R([t38[0]]);
			let t40 = shrv64(splat64(!0u64), t39);
			x8 = t40 & splat64(!255u64);
			x7 = x7 & x8;
			x9 = R(core::array::from_fn(|r| vmvnq_u32(x7[r])));
			let t41 = x9 & splat64(9187201950435737471u64);
			let t42 = t41 + splat64(9187201950435737471u64);
			let t43 = t42 | x9;
			let t44 = !t43;
			x10 = t44 & splat64(9259542123273814144u64);
			let t45 = x10 & x8;
			let t46 = eq64(t45, splat64(0u64));
			let t47: R<1> = R([vandq_u32(t14[0], t46[0])]);
			if any(&t47) {
				let t48 = x7 & splat64(71777214294589695u64);
				let t49 = shr64(x7, 8u64 as u32);
				let t50 = t49 & splat64(71777214294589695u64);
				let t51 = t48 + t50;
				x7 = R(core::array::from_fn(|r| vbslq_u32(t47[0], t51[r], x7[r])));
				let t52 = x7 & splat64(281470681808895u64);
				let t53 = shr64(x7, 16u64 as u32);
				let t54 = t53 & splat64(281470681808895u64);
				let t55 = t52 + t54;
				x7 = R(core::array::from_fn(|r| vbslq_u32(t47[0], t55[r], x7[r])));
				let t56 = splat(4294967295u32);
				let t57: R<1> = R([vandq_u32(x7[0], t56[0])]);
				let t58 = shr64(x7, 32u64 as u32);
				let t59 = cat_w(t57, Z1) + t58;
				x7 = R(core::array::from_fn(|r| vbslq_u32(t47[0], t59[r], x7[r])));
				let t60 = x4 + x7;
				let t61: R<1> = R([t60[0]]);
				res = R([vbslq_u32(t47[0], t61[0], res[0])]);
				live = R([vbicq_u32(live[0], t47[0])]);
			}
		}
		if any(&live) {
			x11 = x4;
			x12 = R([vaddq_u32(x5[0], t12[0])]);
			let mut t62 = live;
			loop {
				let t63: R<1> = R([vcleq_u32(x12[0], x2[0])]);
				t62 = R([vandq_u32(t62[0], t63[0])]);
				if !any(&t62) { break; }
				let t64: R<2>;
				let t65 = bits(&t62);
				if t65.count_ones() <= 2 {
					let t66 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
					let t67 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
					let t68 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
					let mut t69 = [0u32; 16];
					let mut t70 = t65;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						let t71 = ied1403fe4c287308(l, lid0, splat(u32::MAX), ((t66[8 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, ((t67[8 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8, 1u32, t68[j]);
						t69[j] = vgetq_lane_u32::<0>(t71[0]);
						t69[8 + j] = vgetq_lane_u32::<0>(t71[1]);
					}
					t64 = core::mem::transmute::<[u32; 16], R<2>>(t69);
				} else {
					t64 = i190e9ae4ce8c7bf1(l, lid0, t62, x0, x1, 1u32, x12);
				}
				let t72 = x11 + t64;
				x11 = R(core::array::from_fn(|r| vbslq_u32(t62[0], t72[r], x11[r])));
				let t73: R<1> = R([vandq_u32(t62[0], live[0])]);
				let t74: R<1> = R([vaddq_u32(x12[0], t12[0])]);
				let t75 = x12;
				x12 = t74;
			}
			let t76: R<1> = R([x11[0]]);
			res = R([vbslq_u32(live[0], t76[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `merge_segments_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f66361c60d1e5bb(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i1da309614d7326d2(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i1da309614d7326d2(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `kill_place`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f9e61dfcd7fe5fe(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>, x3: R<1>, x4: R<1>, x5: u32) -> R<1> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z1; 10];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	x6 = R([vmulq_u32(x4[0], t0[0])]);
	let t1 = iota(x5);
	let mut t2x = [0u32; 8];
	let mut t2y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t2x.as_mut_ptr().add(8 * r), t1[r]); vst1q_u32(t2y.as_mut_ptr().add(8 * r), x6[r]); }
	for j in 0..8 { t2x[j] = (t2x[j] as u32).checked_div(t2y[j] as u32).unwrap_or(0) as u32; }
	let t3: R<1> = R([vld1q_u32(t2x.as_ptr().add(0))]);
	x7 = R([vmulq_u32(t3[0], x6[0])]);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(8 * r), t1[r]); vst1q_u32(t4y.as_mut_ptr().add(8 * r), x4[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	let t5: R<1> = R([vld1q_u32(t4x.as_ptr().add(0))]);
	x8 = R([vmulq_u32(t5[0], x4[0])]);
	let t6: R<1> = R([vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t7: R<1> = R([vaddq_u32(x2[0], t6[0])]);
	let t8: R<1> = R([t7[0]]);
	let t9 = x1 + cat_w(t8, Z1);
	x9 = lda_u32(t9, live);
	let t10: R<1> = R([vsubq_u32(t1[0], x8[0])]);
	x10 = R([vaddq_u32(x7[0], t10[0])]);
	let t11: R<1> = R([vsubq_u32(x3[0], x7[0])]);
	let t12: R<1> = R([vcltq_u32(t11[0], x6[0])]);
	let mut t13 = Z1;
	let t14: R<1> = R([vandq_u32(live[0], t12[0])]);
	let t15: R<1> = R([vbicq_u32(live[0], t12[0])]);
	{
		t13 = R([vbslq_u32(t14[0], x3[0], t13[0])]);
	}
	{
		let t16: R<1> = R([vaddq_u32(x7[0], x6[0])]);
		t13 = R([vbslq_u32(t15[0], t16[0], t13[0])]);
	}
	x11 = t13;
	x12 = x7;
	let mut t17 = live;
	loop {
		let t18: R<1> = R([vcltq_u32(x12[0], x11[0])]);
		t17 = R([vandq_u32(t17[0], t18[0])]);
		if !any(&t17) { break; }
		let mut t19 = Z1;
		let t20: R<1> = R([vceqq_u32(x12[0], x8[0])]);
		let t21: R<1> = R([vandq_u32(t17[0], t20[0])]);
		if any(&t21) {
			t19 = R([vorrq_u32(t19[0], t21[0])]);
		}
		let t22: R<1> = R([vbicq_u32(vandq_u32(t17[0], live[0]), t19[0])]);
		if any(&t22) {
			x13 = x12;
			let t23: R<1> = R([vsubq_u32(x11[0], x12[0])]);
			let t24: R<1> = R([vcltq_u32(t23[0], x4[0])]);
			let mut t25 = Z1;
			let t26: R<1> = R([vandq_u32(t22[0], t24[0])]);
			let t27: R<1> = R([vbicq_u32(t22[0], t24[0])]);
			{
				t25 = R([vbslq_u32(t26[0], x11[0], t25[0])]);
			}
			{
				let t28: R<1> = R([vaddq_u32(x12[0], x4[0])]);
				t25 = R([vbslq_u32(t27[0], t28[0], t25[0])]);
			}
			x14 = t25;
			let mut t29 = t22;
			loop {
				let t30: R<1> = R([vcltq_u32(x13[0], x14[0])]);
				t29 = R([vandq_u32(t29[0], t30[0])]);
				if !any(&t29) { break; }
				let t31: R<1> = R([vaddq_u32(x13[0], x14[0])]);
				x15 = R([vshlq_u32(t31[0], vdupq_n_s32(-1))]);
				let t32 = splat(4u32);
				let t33: R<1> = R([vmulq_u32(t32[0], x15[0])]);
				let t34: R<1> = R([vaddq_u32(x2[0], t33[0])]);
				let t35: R<1> = R([t34[0]]);
				let t36 = x1 + cat_w(t35, Z1);
				let t37 = lda_u32(t36, t29);
				let t38: R<1>;
				let t39 = bits(&t29);
				if t39.count_ones() <= 2 {
					let t40 = core::mem::transmute::<R<1>, [u32; 8]>(t37);
					let t41 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
					let mut t42 = [0u32; 8];
					let mut t43 = t39;
					while t43 != 0 {
						let j = t43.trailing_zeros() as usize;
						t43 &= t43 - 1;
						let t44 = i77a8abf871356497(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(16)), t40[j], t41[j]);
						t42[j] = if t44 { u32::MAX } else { 0 };
					}
					t38 = core::mem::transmute::<[u32; 8], R<1>>(t42);
				} else {
					t38 = id6c3322b79c14b0c(l, lid0, t29, x0b, x0i, t37, x9);
				}
				let t45: R<1> = R([vandq_u32(t29[0], t38[0])]);
				{
					let t46 = splat(1u32);
					let t47: R<1> = R([vaddq_u32(x15[0], t46[0])]);
					x13 = R([vbslq_u32(t45[0], t47[0], x13[0])]);
				}
				let t48: R<1> = R([vbicq_u32(t29[0], t38[0])]);
				{
					x14 = R([vbslq_u32(t48[0], x15[0], x14[0])]);
				}
			}
			let t49: R<1> = R([vsubq_u32(x13[0], x12[0])]);
			let t50: R<1> = R([vaddq_u32(x10[0], t49[0])]);
			x10 = R([vbslq_u32(t22[0], t50[0], x10[0])]);
		}
		let t51: R<1> = R([vandq_u32(t17[0], live[0])]);
		let t52: R<1> = R([vaddq_u32(x12[0], x4[0])]);
		x12 = R([vbslq_u32(t51[0], t52[0], x12[0])]);
	}
	res = x10;
	return res;
}

/// `own_alive`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4fc427388a550086(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 200);
	let t3: R<1> = R([vceqzq_u32(t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t6, 200);
		x2 = R([vsubq_u32(x1[0], t7[0])]);
		let t8 = ix_on(live, t0);
		let t9 = ld_u64(x0b as *const u8, t8, 200);
		let t10: R<1>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 16]>(t9);
			let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t14 = [0u32; 8];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i08907385b38ebd81(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j]);
				t14[j] = if t16 { u32::MAX } else { 0 };
			}
			t10 = core::mem::transmute::<[u32; 8], R<1>>(t14);
		} else {
			t10 = i2af5ae17bf97d19d(l, lid0, live, t9, x2);
		}
		let t17: R<1> = R([vandq_u32(live[0], t10[0])]);
		let mut t18: R<1> = t10;
		if any(&t17) {
			let t19 = ix_on(t17, t0);
			let t20 = ld_u64(x0b as *const u8, t19, 200);
			let t21: R<1>;
			let t22 = bits(&t17);
			if t22.count_ones() <= 2 {
				let t23 = core::mem::transmute::<R<2>, [u32; 16]>(t20);
				let t24 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t25 = [0u32; 8];
				let mut t26 = t22;
				while t26 != 0 {
					let j = t26.trailing_zeros() as usize;
					t26 &= t26 - 1;
					let t27 = ia71573b6ad53452b(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j]);
					t25[j] = t27 as u32;
				}
				t21 = core::mem::transmute::<[u32; 8], R<1>>(t25);
			} else {
				t21 = i04388703f7e34912(l, lid0, t17, t20, x2);
			}
			let t28 = splat(0i32 as u32);
			let t29: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(t21[0]), vreinterpretq_s32_u32(t28[0]))]);
			t18 = R([vbslq_u32(t17[0], t29[0], t18[0])]);
		}
		res = R([vbslq_u32(live[0], t18[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_rel_len`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4fc4a558b1a67e64(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) -> R<1> {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	x2 = 0u32;
	x2 = x1;
	x3 = x2.wrapping_add(40u32);
	x4 = ia453644f7f2680f4(l, lid0, live, x0, x3);
	res = x4;
	return res;
}

/// `sk_register`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4fcc8480e509d425(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = 32u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x2 > 0u32 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2 = splat(32u32);
		let t3: R<1> = R([vmulq_u32(x1[0], t2[0])]);
		let t4 = splat(x2);
		let t5: R<1> = R([vaddq_u32(t3[0], t4[0])]);
		let t6 = splat(1u32);
		let t7: R<1> = R([vsubq_u32(t5[0], t6[0])]);
		let t8 = ix_on(t0, t7);
		let t9 = x0.wrapping_add(51536usize) as *const u32;
		let mut t10 = Z1;
		let t11 = words1(t8);
		t10 = ldj_u32(|j| t9.add(t11[j] as usize) as *const u8);
		let t12 = Z1;
		let t13: R<1> = R([vcgtq_u32(t10[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(t0[0], t13[0])]);
		{
			let t15 = splat((x2 as u8) as u32);
			res = R([vbslq_u32(t14[0], t15[0], res[0])]);
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		let t16: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t17 = x2;
		x2 = x2.wrapping_sub(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t18 = splat(0u8 as u32);
		res = R([vbslq_u32(live[0], t18[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `probe_open_below`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4fccdc4613b1329a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32) -> R<1> {
	let mut x11: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x14, mut x17, mut x18, mut x19, mut x20] = [Z1; 15];
	let [mut x13, mut x16] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(184u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(4294967295u32);
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6 = x0 + splat64(136u64);
		x2 = lda_u32(t6, live);
		let t7 = Z1;
		x3 = t7;
		let mut t8 = live;
		loop {
			let t9: R<1> = R([vcltq_u32(x3[0], x2[0])]);
			let t10 = iota(x1i);
			let t11 = ix_on(t8, t10);
			let t12 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t11, 80);
			let t13: R<1> = R([vcltq_u32(x3[0], t12[0])]);
			let t14: R<1> = R([vandq_u32(t9[0], t13[0])]);
			let t15: R<1> = R([vandq_u32(t8[0], t14[0])]);
			let mut t16: R<1> = t14;
			if any(&t15) {
				let t17 = ix_on(t15, t10);
				let t18 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t17, 80);
				let t19: R<1> = R([x3[0]]);
				let t20 = t18 + cat_w(t19, Z1);
				let t21 = lda_u8(t20, t15);
				let t22: R<1>;
				let t23 = bits(&t15);
				if t23.count_ones() <= 2 {
					let t24 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
					let t25 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
					let mut t26 = [0u32; 8];
					let mut t27 = t23;
					while t27 != 0 {
						let j = t27.trailing_zeros() as usize;
						t27 &= t27 - 1;
						let t28 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j]);
						t26[j] = t28;
					}
					t22 = core::mem::transmute::<[u32; 8], R<1>>(t26);
				} else {
					t22 = i046cb95311d890c8(l, lid0, t15, x0, x3);
				}
				let t29: R<1> = R([vceqq_u32(t21[0], t22[0])]);
				t16 = R([vbslq_u32(t15[0], t29[0], t16[0])]);
			}
			t8 = R([vandq_u32(t8[0], t16[0])]);
			if !any(&t8) { break; }
			let t30 = x3;
			x3 = R([vsubq_u32(x3[0], t8[0])]);
		}
		let t31: R<1> = R([vceqq_u32(x3[0], x2[0])]);
		let t32 = iota(x1i);
		let t33 = ix_on(live, t32);
		let t34 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t33, 80);
		let t35: R<1> = R([vcltq_u32(x2[0], t34[0])]);
		let t36: R<1> = R([vandq_u32(t31[0], t35[0])]);
		let t37 = ix_on(live, t32);
		let t38 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t37, 80);
		let t39: R<1> = R([x2[0]]);
		let t40 = t38 + cat_w(t39, Z1);
		let t41 = lda_u8(t40, live);
		let t42 = x0 + splat64(184u64);
		let t43 = lda_u32(t42, live);
		let t44: R<1> = R([vceqq_u32(t41[0], t43[0])]);
		let t45: R<1> = R([vandq_u32(t36[0], t44[0])]);
		let t46: R<1> = R([vandq_u32(live[0], t45[0])]);
		if any(&t46) {
			let t47 = ix_on(t46, t32);
			x4 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t47, 80);
			let t48 = ix_on(t46, t32);
			x5 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t48, 80);
			let mut t49 = t46;
			loop {
				let t50: R<1> = R([vcltq_u32(x4[0], x5[0])]);
				t49 = R([vandq_u32(t49[0], t50[0])]);
				if !any(&t49) { break; }
				let t51: R<1> = R([vaddq_u32(x4[0], x5[0])]);
				x6 = R([vshlq_u32(t51[0], vdupq_n_s32(-1))]);
				let t52 = i086b432f25f1b3e0(l, lid0, t49, x0, x1b, x1i, x6, x2);
				let t53 = splat(0i32 as u32);
				let t54: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t52[0]), vreinterpretq_s32_u32(t53[0]))]);
				let t55: R<1> = R([vandq_u32(t49[0], t54[0])]);
				{
					let t56 = splat(1u32);
					let t57: R<1> = R([vaddq_u32(x6[0], t56[0])]);
					x4 = R([vbslq_u32(t55[0], t57[0], x4[0])]);
				}
				let t58: R<1> = R([vbicq_u32(t49[0], t54[0])]);
				{
					x5 = R([vbslq_u32(t58[0], x6[0], x5[0])]);
				}
			}
			x7 = x4;
			let t59 = ix_on(t46, t32);
			x5 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t59, 80);
			let mut t60 = t46;
			loop {
				let t61: R<1> = R([vcltq_u32(x4[0], x5[0])]);
				t60 = R([vandq_u32(t60[0], t61[0])]);
				if !any(&t60) { break; }
				let t62: R<1> = R([vaddq_u32(x4[0], x5[0])]);
				x8 = R([vshlq_u32(t62[0], vdupq_n_s32(-1))]);
				let t63 = i086b432f25f1b3e0(l, lid0, t60, x0, x1b, x1i, x8, x2);
				let t64 = splat(0i32 as u32);
				let t65: R<1> = R([vcleq_s32(vreinterpretq_s32_u32(t63[0]), vreinterpretq_s32_u32(t64[0]))]);
				let t66: R<1> = R([vandq_u32(t60[0], t65[0])]);
				{
					let t67 = splat(1u32);
					let t68: R<1> = R([vaddq_u32(x8[0], t67[0])]);
					x4 = R([vbslq_u32(t66[0], t68[0], x4[0])]);
				}
				let t69: R<1> = R([vbicq_u32(t60[0], t65[0])]);
				{
					x5 = R([vbslq_u32(t69[0], x8[0], x5[0])]);
				}
			}
			x9 = x4;
			x4 = x7;
			x5 = x9;
			let mut t70 = t46;
			loop {
				let t71: R<1> = R([vcltq_u32(x4[0], x5[0])]);
				t70 = R([vandq_u32(t70[0], t71[0])]);
				if !any(&t70) { break; }
				let t72: R<1> = R([vaddq_u32(x4[0], x5[0])]);
				x10 = R([vshlq_u32(t72[0], vdupq_n_s32(-1))]);
				let t73 = x0 + splat64(184u64);
				let t74 = lda_u32(t73, t70);
				let t75 = ie6dfbb56dc12d7be(l, lid0, t70, x1b, x1i, x10, t74);
				let t76 = x0 + splat64(192u64);
				let t77 = lda_u64(t76, t70);
				let t78 = lt64s(t75, t77);
				let t79: R<1> = R([vandq_u32(t70[0], t78[0])]);
				{
					let t80 = splat(1u32);
					let t81: R<1> = R([vaddq_u32(x10[0], t80[0])]);
					x4 = R([vbslq_u32(t79[0], t81[0], x4[0])]);
				}
				let t82: R<1> = R([vbicq_u32(t70[0], t78[0])]);
				{
					x5 = R([vbslq_u32(t82[0], x10[0], x5[0])]);
				}
			}
			let t83 = x0 + splat64(152u64);
			sta_u32(t83, t46, t7);
			let t84 = x0 + splat64(168u64);
			sta_u32(t84, t46, x2);
			let t85 = x0 + splat64(160u64);
			sta_u32(t85, t46, x7);
			let t86 = x0 + splat64(164u64);
			sta_u32(t86, t46, x4);
			let t87 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t46[0], t87[0], res[0])]);
			live = R([vbicq_u32(live[0], t46[0])]);
		}
		if any(&live) {
			x11 = 0u32;
			let t88: R<1>;
			let t89 = bits(&live);
			if t89.count_ones() <= 2 {
				let mut t90 = [0u32; 8];
				let mut t91 = t89;
				while t91 != 0 {
					let j = t91.trailing_zeros() as usize;
					t91 &= t91 - 1;
					let t92 = id58af15ebada9a13(l, lid0, splat(u32::MAX), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(80)));
					t90[j] = t92;
				}
				t88 = core::mem::transmute::<[u32; 8], R<1>>(t90);
			} else {
				t88 = i1d154bedb7f4de09(l, lid0, live, x1b, x1i);
			}
			x12 = t88;
			let mut t93 = live;
			loop {
				let t94 = splat(x11);
				let t95: R<1> = R([vcltq_u32(t94[0], x12[0])]);
				t93 = R([vandq_u32(t93[0], t95[0])]);
				if !any(&t93) { break; }
				let mut t96 = Z1;
				let t97: R<2>;
				let t98 = bits(&t93);
				if t98.count_ones() <= 2 {
					let mut t99 = [0u32; 16];
					let mut t100 = t98;
					while t100 != 0 {
						let j = t100.trailing_zeros() as usize;
						t100 &= t100 - 1;
						let t101 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(80)), x11);
						let t102: u64 = t101 as usize as u64;
						t99[j] = t102 as u32;
						t99[8 + j] = (t102 >> 32) as u32;
					}
					t97 = core::mem::transmute::<[u32; 16], R<2>>(t99);
				} else {
					t97 = i8c672693af5a6bcf(l, lid0, t93, x1b, x1i, x11);
				}
				x13 = t97;
				let t103 = addrs_w(x13, t93);
				let t104 = x13 + splat64(4u64);
				let t105: [usize; 8] = core::array::from_fn(|j| t103[j].wrapping_add(4u64 as u64 as usize));
				let t106 = ldj_u32(|j| (t105[j] as *const u8) as *const u8);
				let t107 = splat(2u32);
				let t108: R<1> = R([vceqq_u32(t106[0], t107[0])]);
				let t109 = x13 + splat64(0u64);
				let t110: [usize; 8] = core::array::from_fn(|j| t103[j].wrapping_add(0u64 as u64 as usize));
				let t111 = ldj_u32(|j| (t110[j] as *const u8) as *const u8);
				let t112: R<1> = R([vcgtq_u32(t111[0], x2[0])]);
				let t113: R<1> = R([vandq_u32(t108[0], t112[0])]);
				let t114: R<1> = R([vandq_u32(t93[0], t113[0])]);
				let mut t115: R<1> = t113;
				if any(&t114) {
					let t116: R<1>;
					let t117 = bits(&t114);
					if t117.count_ones() <= 2 {
						let t118 = core::mem::transmute::<R<2>, [u32; 16]>(x13);
						let t119 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let mut t120 = [0u32; 8];
						let mut t121 = t117;
						while t121 != 0 {
							let j = t121.trailing_zeros() as usize;
							t121 &= t121 - 1;
							let t122 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t118[8 + j] as u64) << 32 | t118[j] as u64) as usize as *const u8, t119[j]);
							t120[j] = t122;
						}
						t116 = core::mem::transmute::<[u32; 8], R<1>>(t120);
					} else {
						t116 = i71630803d8011a34(l, lid0, t114, x13, x2);
					}
					let t123 = x0 + splat64(184u64);
					let t124 = lda_u32(t123, t114);
					let t125: R<1> = R([vceqq_u32(t116[0], t124[0])]);
					t115 = R([vbslq_u32(t114[0], t125[0], t115[0])]);
				}
				x14 = t115;
				x15 = 0u32;
				let mut t126 = t93;
				loop {
					let t127 = splat(x15);
					let t128: R<1> = R([vcltq_u32(t127[0], x2[0])]);
					let t129: R<1> = R([vandq_u32(t128[0], x14[0])]);
					t126 = R([vandq_u32(t126[0], t129[0])]);
					if !any(&t126) { break; }
					let t130: R<1>;
					let t131 = bits(&t126);
					if t131.count_ones() <= 2 {
						let t132 = core::mem::transmute::<R<2>, [u32; 16]>(x13);
						let mut t133 = [0u32; 8];
						let mut t134 = t131;
						while t134 != 0 {
							let j = t134.trailing_zeros() as usize;
							t134 &= t134 - 1;
							let t135 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t132[8 + j] as u64) << 32 | t132[j] as u64) as usize as *const u8, x15);
							t133[j] = t135;
						}
						t130 = core::mem::transmute::<[u32; 8], R<1>>(t133);
					} else {
						let t136 = splat(x15);
						t130 = i71630803d8011a34(l, lid0, t126, x13, t136);
					}
					let t137: R<1>;
					let t138 = bits(&t126);
					if t138.count_ones() <= 2 {
						let t139 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
						let mut t140 = [0u32; 8];
						let mut t141 = t138;
						while t141 != 0 {
							let j = t141.trailing_zeros() as usize;
							t141 &= t141 - 1;
							let t142 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), ((t139[8 + j] as u64) << 32 | t139[j] as u64) as usize as *const u8, x15);
							t140[j] = t142;
						}
						t137 = core::mem::transmute::<[u32; 8], R<1>>(t140);
					} else {
						let t143 = splat(x15);
						t137 = i046cb95311d890c8(l, lid0, t126, x0, t143);
					}
					let t144: R<1> = R([vceqq_u32(t130[0], t137[0])]);
					x14 = R([vbslq_u32(t126[0], t144[0], x14[0])]);
					let t145: R<1> = R([vandq_u32(t126[0], live[0])]);
					let t146 = x15;
					x15 = x15.wrapping_add(1u32);
				}
				let t147: R<1> = R([vmvnq_u32(x14[0])]);
				let t148: R<1> = R([vandq_u32(t93[0], t147[0])]);
				if any(&t148) {
					t96 = R([vorrq_u32(t96[0], t148[0])]);
				}
				let t149: R<1> = R([vbicq_u32(vandq_u32(t93[0], live[0]), t96[0])]);
				if any(&t149) {
					let t150 = x0 + splat64(152u64);
					let t151 = splat(4u32);
					sta_u32(t150, t149, t151);
					let t152: R<1> = R([vcneq_u32(x2[0], t7[0])]);
					let t153: R<1> = R([vandq_u32(t149[0], t152[0])]);
					{
						iaa884c4a758c8f56(l, lid0, t153, x0, x13);
					}
					let t154: R<1> = R([vbicq_u32(t149[0], t152[0])]);
					if any(&t154) {
						let t155 = ix_on(t154, t32);
						x16 = ld_u64(x1b as *const u8, t155, 80);
						let t156 = addrs_w(x16, t154);
						let t157 = x13 - x16;
						let t158: u64 = 1i64 as u64;
						let t159 = splat(t158 as u32);
						let t160 = splat((t158 >> 32) as u32);
						let (mut t161xl, mut t161xh, mut t161yl, mut t161yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
						vst1q_u32(t161xl.as_mut_ptr().add(0), t157[0]); vst1q_u32(t161xh.as_mut_ptr().add(0), t157[1]); vst1q_u32(t161yl.as_mut_ptr().add(0), t159[0]); vst1q_u32(t161yh.as_mut_ptr().add(0), t160[0]);
						for j in 0..8 { let q = (((t161xh[j] as u64) << 32 | t161xl[j] as u64) as i64).checked_div(((t161yh[j] as u64) << 32 | t161yl[j] as u64) as i64).unwrap_or(0) as u64; t161xl[j] = q as u32; t161xh[j] = (q >> 32) as u32; }
						let t162: R<1> = R([vld1q_u32(t161xl.as_ptr().add(0))]);
						let t163: R<1> = R([vld1q_u32(t161xh.as_ptr().add(0))]);
						let t164 = cat_w(t162, t163);
						x17 = R([t164[0]]);
						let t165 = splat(40u32);
						let t166: R<1> = R([vaddq_u32(x17[0], t165[0])]);
						let t167: R<1>;
						let t168 = bits(&t154);
						if t168.count_ones() <= 2 {
							let t169 = core::mem::transmute::<R<2>, [u32; 16]>(x16);
							let t170 = core::mem::transmute::<R<1>, [u32; 8]>(t166);
							let mut t171 = [0u32; 8];
							let mut t172 = t168;
							while t172 != 0 {
								let j = t172.trailing_zeros() as usize;
								t172 &= t172 - 1;
								let t173 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), ((t169[8 + j] as u64) << 32 | t169[j] as u64) as usize as *const u8, t170[j], 4u32);
								t171[j] = t173;
							}
							t167 = core::mem::transmute::<[u32; 8], R<1>>(t171);
						} else {
							t167 = i9b1c3f4b861184ea(l, lid0, t154, x16, t166, 4u32);
						}
						let t174 = x0 + splat64(172u64);
						sta_u32(t174, t154, t167);
						let t175 = x0 + splat64(160u64);
						sta_u32(t175, t154, t7);
						let t176: R<1> = R([vaddq_u32(x17[0], t165[0])]);
						let t177: R<1>;
						let t178 = bits(&t154);
						if t178.count_ones() <= 2 {
							let t179 = core::mem::transmute::<R<2>, [u32; 16]>(x16);
							let t180 = core::mem::transmute::<R<1>, [u32; 8]>(t176);
							let mut t181 = [0u32; 8];
							let mut t182 = t178;
							while t182 != 0 {
								let j = t182.trailing_zeros() as usize;
								t182 &= t182 - 1;
								let t183 = i6cd9c82ced3f1e84(l, lid0, splat(u32::MAX), ((t179[8 + j] as u64) << 32 | t179[j] as u64) as usize as *const u8, t180[j]);
								t181[j] = t183;
							}
							t177 = core::mem::transmute::<[u32; 8], R<1>>(t181);
						} else {
							t177 = ia794f45399d118eb(l, lid0, t154, x16, t176);
						}
						let t184 = x0 + splat64(164u64);
						sta_u32(t184, t154, t177);
					}
					let t185 = x0 + splat64(160u64);
					x18 = lda_u32(t185, t149);
					let t186 = x0 + splat64(164u64);
					x19 = lda_u32(t186, t149);
					let mut t187 = t149;
					loop {
						let t188: R<1> = R([vcltq_u32(x18[0], x19[0])]);
						t187 = R([vandq_u32(t187[0], t188[0])]);
						if !any(&t187) { break; }
						let t189: R<1> = R([vaddq_u32(x18[0], x19[0])]);
						x20 = R([vshlq_u32(t189[0], vdupq_n_s32(-1))]);
						let t190: R<1>;
						let t191 = bits(&t187);
						if t191.count_ones() <= 2 {
							let t192 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
							let t193 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
							let mut t194 = [0u32; 8];
							let mut t195 = t191;
							while t195 != 0 {
								let j = t195.trailing_zeros() as usize;
								t195 &= t195 - 1;
								let t196 = i46bbd718f10b34e1(l, lid0, splat(u32::MAX), ((t192[8 + j] as u64) << 32 | t192[j] as u64) as usize as *const u8, t193[j]);
								t194[j] = t196;
							}
							t190 = core::mem::transmute::<[u32; 8], R<1>>(t194);
						} else {
							t190 = i6f93f05bd9060bb2(l, lid0, t187, x0, x20);
						}
						let t197 = x0 + splat64(184u64);
						let t198 = lda_u32(t197, t187);
						let t199 = ie6dfbb56dc12d7be(l, lid0, t187, x1b, x1i, t190, t198);
						let t200 = x0 + splat64(192u64);
						let t201 = lda_u64(t200, t187);
						let t202 = lt64s(t199, t201);
						let t203: R<1> = R([vandq_u32(t187[0], t202[0])]);
						{
							let t204 = splat(1u32);
							let t205: R<1> = R([vaddq_u32(x20[0], t204[0])]);
							x18 = R([vbslq_u32(t203[0], t205[0], x18[0])]);
						}
						let t206: R<1> = R([vbicq_u32(t187[0], t202[0])]);
						{
							x19 = R([vbslq_u32(t206[0], x20[0], x19[0])]);
						}
					}
					let t207 = x0 + splat64(164u64);
					sta_u32(t207, t149, x18);
					let t208 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t149[0], t208[0], res[0])]);
					live = R([vbicq_u32(live[0], t149[0])]);
				}
				let t209: R<1> = R([vandq_u32(t93[0], live[0])]);
				let t210 = x11;
				x11 = x11.wrapping_add(1u32);
				t93 = R([vandq_u32(t93[0], live[0])]);
			}
			if any(&live) {
				let t211 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(live[0], t211[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `wv_xemit`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4fe33aa207b2ca18(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: i32, x4: *const u8, x5: u32, x6: u32) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if ((x4) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = ic5dbd219deeb38f0(l, lid0, live, a2, x1);
		i98747490a51aa722(l, lid0, live, a0, a1, x4, x5.wrapping_add(x6), x3, t0, x2);
	}
	res = x6.wrapping_add(1u32);
	return res;
}

/// `extra_col`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i501176d0a0a78123(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, mut x1: R<1>) -> R<1> {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = x0 + splat64(24u64);
		let t2 = lda_u32(t1, t0);
		let t3 = splat(x2);
		let t4: R<1> = R([vcltq_u32(t3[0], t2[0])]);
		t0 = R([vandq_u32(t0[0], t4[0])]);
		if !any(&t0) { break; }
		let t5: R<1>;
		let t6 = bits(&t0);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t8 = [0u32; 8];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i369924d78e255c9f(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, x2);
				t8[j] = t10;
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			t5 = ib506404988dba191(l, lid0, t0, x0, x2);
		}
		let t11 = splat(32u32);
		let t12: R<1> = R([vceqq_u32(t5[0], t11[0])]);
		let t13: R<1> = R([vandq_u32(t0[0], t12[0])]);
		let mut t14: R<1> = t12;
		if any(&t13) {
			let t15 = x1;
			x1 = R([vaddq_u32(x1[0], t13[0])]);
			let t16 = Z1;
			let t17: R<1> = R([vceqq_u32(t15[0], t16[0])]);
			t14 = R([vbslq_u32(t13[0], t17[0], t14[0])]);
		}
		let t18: R<1> = R([vandq_u32(t0[0], t14[0])]);
		{
			let t19 = x0 + splat64(64u32.wrapping_add(x2.wrapping_mul(16u32)).wrapping_add(8u32) as u64);
			let t20 = lda_u8(t19, t18);
			res = R([vbslq_u32(t18[0], t20[0], res[0])]);
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		let t21: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t22 = x2;
		x2 = x2.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		res = R([vbslq_u32(live[0], x1[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_port`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50321490c9300ff2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> R<1> {
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = i9033b74275546b8b(l, lid0, live, x0, x1, x2, x3, x4, x5);
	let t0 = ida1ddee9d697f8f3(l, lid0, live, x2, x3, 2u32);
	let mut t1 = splat(if ((x2.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned() as i32) < 0i32 { u32::MAX } else { 0 });
	if ((((((x2.wrapping_add(((t0) as u64) as usize) as *const u32).read_unaligned()) as i32)) < (0i32))) {
		let t2 = ia86fc9e79bc454af(l, lid0, live, x0, x1, x2, x3, x4);
		let t3 = splat(4294967295u32);
		t1 = R([vceqq_u32(t2[0], t3[0])]);
	}
	x7 = t1;
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], x7[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], x7[0])]);
	{
		let t7 = splat(2147483648u32);
		t4 = R([vbslq_u32(t5[0], t7[0], t4[0])]);
	}
	{
		let t8 = Z1;
		t4 = R([vbslq_u32(t6[0], t8[0], t4[0])]);
	}
	res = R([vorrq_u32(x6[0], t4[0])]);
	return res;
}

/// `own_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5071e4dc54a12315(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 192);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 192);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t9, 192);
		let t11 = splat(4u32);
		let t12: R<1> = R([vmulq_u32(t11[0], x1[0])]);
		let t13: R<1> = R([vaddq_u32(t10[0], t12[0])]);
		let t14: R<1> = R([t13[0]]);
		let t15 = t8 + cat_w(t14, Z1);
		let t16 = lda_u32(t15, t5);
		let t17 = i1cab5a160a1e53f8(l, lid0, t5, x0b.wrapping_add(32u64 as usize), x0i, t16, x2);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t17[r], t4[r])));
	}
	if any(&t6) {
		let t18 = ix_on(t6, t0);
		let t19 = ld_u64(x0b as *const u8, t18, 192);
		let t20 = ix_on(t6, t0);
		let t21 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 192);
		let t22: R<2>;
		let t23 = bits(&t6);
		if t23.count_ones() <= 2 {
			let t24 = core::mem::transmute::<R<2>, [u32; 16]>(t19);
			let t25 = core::mem::transmute::<R<1>, [u32; 8]>(t21);
			let t26 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let t27 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t28 = [0u32; 16];
			let mut t29 = t23;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i7a883994139c7412(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], t26[j], t27[j]);
				t28[j] = vgetq_lane_u32::<0>(t30[0]);
				t28[8 + j] = vgetq_lane_u32::<0>(t30[1]);
			}
			t22 = core::mem::transmute::<[u32; 16], R<2>>(t28);
		} else {
			t22 = i5d27fc58b0be2896(l, lid0, t6, t19, t21, x1, x2);
		}
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t22[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `layer_kills_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i509417f24d424a76(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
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
	{
		let t7 = Z1;
		t4 = R([vbslq_u32(t5[0], t7[0], t4[0])]);
	}
	if any(&t6) {
		let t8 = ix_on(t6, t0);
		let t9 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t8, 80);
		let t10: R<1>;
		let t11 = bits(&t6);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 16]>(t9);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i33913ec16f0e851f(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8);
				t13[j] = t15;
			}
			t10 = core::mem::transmute::<[u32; 8], R<1>>(t13);
		} else {
			t10 = i4ea0ba58beddf592(l, lid0, t6, t9);
		}
		let t16 = ix_on(t6, t0);
		let t17 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t16, 80);
		let t18: R<1>;
		let t19 = bits(&t6);
		if t19.count_ones() <= 2 {
			let t20 = core::mem::transmute::<R<2>, [u32; 16]>(t17);
			let mut t21 = [0u32; 8];
			let mut t22 = t19;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8);
				t21[j] = t23;
			}
			t18 = core::mem::transmute::<[u32; 8], R<1>>(t21);
		} else {
			t18 = i802454d4e888592b(l, lid0, t6, t17);
		}
		let t24: R<1> = R([vsubq_u32(t10[0], t18[0])]);
		t4 = R([vbslq_u32(t6[0], t24[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `named_blocks_named_blocks_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50e8f2d583e3526d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = if984483fd4c3f8d9(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = if984483fd4c3f8d9(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `fr_stride`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50f14941f585e4f8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(324usize) as *const u32).read_unaligned();
	return res;
}

/// `replace_rows_replace_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51499d663f91626f(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_value`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5198fa1aac9d4476(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: i64, x3: *const u8, x4: u32, x5: u32) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = x5 & 255u32;
	x7 = x5.wrapping_shr(8u32 as u32) & 255u32;
	x8 = x5.wrapping_shr(16u32 as u32) & 255u32;
	if ((x7) == (255u32)) {
		res = splat64(x2 as u64);
		return res;
	}
	let mut t0: bool = x7 == 6u32;
	if !t0 {
		t0 = x6 == 255u32;
	}
	let t1: u32;
	if t0 {
		t1 = 0u32;
	} else {
		let t2 = ida1ddee9d697f8f3(l, lid0, live, x3, x4, 4u32.wrapping_add(x6));
		t1 = (x3.wrapping_add((t2 as u64) as usize) as *const u32).read_unaligned();
	}
	x9 = t1;
	res = id3b2e2deb7d46235(l, lid0, live, x0, x1, x2, x7, x9, x8);
	return res;
}

/// `semi_flipped`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51a3096c3e7d0ca7(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: u32, x3: bool, x4: R<1>, x5: &mut R<2>) -> R<1> {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: u32;
	if x3 {
		t0 = a0;
	} else {
		t0 = a1;
	}
	x6 = t0;
	let t1: u32;
	if x3 {
		t1 = a1;
	} else {
		t1 = a0;
	}
	x7 = t1;
	let t2 = splat64(arg0 as usize as u64);
	let t3 = splat(x6);
	let t4 = iaa6bad32afffe77b(l, lid0, live, t2, t3, x4);
	let t5: R<1> = R([vmvnq_u32(t4[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t5[0])]);
	let mut t7: R<1> = t5;
	if any(&t6) {
		let t8 = splat64(arg0 as usize as u64);
		let t9 = splat(x7);
		let t10 = iaa6bad32afffe77b(l, lid0, t6, t8, t9, x4);
		t7 = R([vbslq_u32(t6[0], t10[0], t7[0])]);
	}
	let t11: R<1> = R([vandq_u32(live[0], t7[0])]);
	{
		let t12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t11[0], t12[0], res[0])]);
		live = R([vbicq_u32(live[0], t11[0])]);
	}
	if any(&live) {
		let t13 = splat64(arg0 as usize as u64);
		let t14 = splat(x6);
		let t15 = splat(x2);
		let t16 = iec7d8b25d6ee4b51(l, lid0, live, t13, t14, x4, t15);
		(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t16[r], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0].0[r])));
		let t17 = i36026dcf47aceb8e(l, lid0, live, arg0, x7, x2, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
		let t18: R<1> = R([vmvnq_u32(t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		let mut t20: R<1> = t18;
		if any(&t19) {
			let t21 = icd92f255d937ba05(l, lid0, t19, arg0, x6, x2, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
			let t22: R<1> = R([vceqq_u32(t21[0], x4[0])]);
			t20 = R([vbslq_u32(t19[0], t22[0], t20[0])]);
		}
		res = R([vbslq_u32(live[0], t20[0], res[0])]);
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

/// `enc_row`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5214bf92d9ec2f69(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(80usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(184usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(80usize).wrapping_add(84usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(80usize).wrapping_add(64usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add((a1.wrapping_add(4u32.wrapping_mul(a2.wrapping_add(x1).wrapping_mul(a3).wrapping_add(x2))) as u64) as usize) as *const u32).read_unaligned().checked_rem(a3).unwrap_or(0);
	return res;
}

/// `clif_bloom_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i524dbc1ccc23b93c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: R<2>) -> R<2> {
	let mut x3: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20] = [Z1; 16];
	let [mut x4, mut x21, mut x22, mut x23, mut x24] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	x3 = 0u32;
	x4 = splat64(0u64);
	x3 = x1;
	x4 = x2;
	x5 = R([x4[0]]);
	let t0 = shr64(x4, 32u64 as u32);
	x6 = R([t0[0]]);
	x7 = x6;
	let t1 = splat(18446744072069020081u64 as u32);
	x8 = R([vmulq_u32(x7[0], t1[0])]);
	x9 = R([veorq_u32(x5[0], x8[0])]);
	x10 = R([vshlq_u32(x9[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	x11 = R([veorq_u32(x9[0], x10[0])]);
	let t2 = splat(18446744071661406827u64 as u32);
	x12 = R([vmulq_u32(x11[0], t2[0])]);
	x13 = R([vshlq_u32(x12[0], vnegq_s32(vdupq_n_s32((13u32 & 31) as i32)))]);
	x14 = R([veorq_u32(x12[0], x13[0])]);
	let t3 = splat(18446744072681074229u64 as u32);
	x15 = R([vmulq_u32(x14[0], t3[0])]);
	x16 = R([vshlq_u32(x15[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	x17 = R([veorq_u32(x15[0], x16[0])]);
	let t4 = splat(668265263u32);
	x18 = R([vmulq_u32(x17[0], t4[0])]);
	x19 = R([vshlq_u32(x18[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
	x20 = R([veorq_u32(x18[0], x19[0])]);
	x21 = cat_w(lo(x17), Z1);
	x22 = cat_w(lo(x20), Z1);
	x23 = shl64(x22, 32u64 as u32);
	x24 = x23 | x21;
	res = x24;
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

/// `consolidate_segments_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i526ae23348b3e03e(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_44);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = x6_44;
	return res;
}

/// `state_live`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i528d0ba5eb22eeb9(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = i97dca44da4d3ad58(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4 = i8606449c724b172b(l, lid0, t2, x0, x3);
		let t5 = i4e0b300a0bb2f78c(l, lid0, t2, x0, x1, x3, t4.as_ptr() as *const u8, 0u32, x2);
		t3 = R([vbslq_u32(t2[0], t5[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `sk_atomic_add`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53125de833df590d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>, x1: R<1>) {
	let mut live = k;
	let t0: R<1> = R([vshlq_n_u32::<2>(x0i[0])]);
	let t1: R<1> = R([vshrq_n_u32::<30>(x0i[0])]);
	let t2 = cat_w(t0, t1);
	let t3 = splat64(x0b as usize as u64) + t2;
	let t4 = cat_w(lo(t3), hi(t3));
	let t5 = i6f740536c8e71488(l, lid0, live, t4, x1);
}

/// `consolidate_ranges_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i532640195bdb3c78(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = icc6aaa53443cdadb(l, lid0, live, t0.as_ptr());
		let t6 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t7 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t8 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t9: u32 = (t6.as_ptr() as *const u32).read_unaligned().wrapping_add((t7.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t8);
		t4 = i3587e9efd9ca59e9(l, lid0, live, t5.wrapping_add(8u32), t9);
	}
	res = t4;
	return res;
}

/// `anti_rows_anti_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i533ffa233ad1c558(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15_0: u32 = 0;
	let mut x15_4: u32 = 0;
	let mut x15_8: u64 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let mut x15_24: u32 = 0;
	let mut x15_28: u32 = 0;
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
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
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
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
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
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15_0 = (arg2 as *const u32).read_unaligned();
	x15_4 = (arg2.wrapping_add(4) as *const u32).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u64).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	x15_24 = (arg2.wrapping_add(24) as *const u32).read_unaligned();
	x15_28 = (arg2.wrapping_add(28) as *const u32).read_unaligned();
	let mut t15 = [0u8; 32];
	(t15.as_mut_ptr().add(0) as *mut u32).write_unaligned(x15_0);
	(t15.as_mut_ptr().add(4) as *mut u32).write_unaligned(x15_4);
	(t15.as_mut_ptr().add(8) as *mut u64).write_unaligned(x15_8);
	(t15.as_mut_ptr().add(16) as *mut u32).write_unaligned(x15_16);
	(t15.as_mut_ptr().add(20) as *mut u32).write_unaligned(x15_20);
	(t15.as_mut_ptr().add(24) as *mut u32).write_unaligned(x15_24);
	(t15.as_mut_ptr().add(28) as *mut u32).write_unaligned(x15_28);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	iaaea5377d71de5e3(l, lid0, arg0, t15.as_ptr(), t16.wrapping_add(x15_8 as usize), t17, x9, x10, arg8, arg8_x7);
}

/// `wv_xoutputs`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5344510300707c1a(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<1>, x3: R<2>, x4: R<1>) -> R<1> {
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 88);
	x5 = ie3f59bb709e17b41(l, lid0, live, t2, x2);
	let t3 = splat(1u32);
	let t4: R<1> = R([vceqq_u32(x5[0], t3[0])]);
	let t5 = splat(2u32);
	let t6: R<1> = R([vceqq_u32(x5[0], t5[0])]);
	let t7: R<1> = R([vorrq_u32(t4[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	if any(&t8) {
		let t9 = ifdd20af51b5a4d32(l, lid0, t8, x0b, x0i, x2, 0i32 != 0, x3, x4);
		res = R([vbslq_u32(t8[0], t9[0], res[0])]);
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t10 = splat(7u32);
		let t11: R<1> = R([vceqq_u32(x5[0], t10[0])]);
		let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
		if any(&t12) {
			let t13 = i993f781799e71a45(l, lid0, t12, x0b, x0i, x1, x2);
			let mut t14 = Z1;
			let t15: R<1> = R([vandq_u32(t12[0], t13[0])]);
			let t16: R<1> = R([vbicq_u32(t12[0], t13[0])]);
			{
				t14 = R([vbslq_u32(t15[0], t3[0], t14[0])]);
			}
			{
				let t17 = Z1;
				t14 = R([vbslq_u32(t16[0], t17[0], t14[0])]);
			}
			x6 = R([vbslq_u32(t12[0], t14[0], x6[0])]);
		}
		let t18: R<1> = R([vbicq_u32(live[0], t11[0])]);
		if any(&t18) {
			let t19 = splat(4u32);
			let t20: R<1> = R([vceqq_u32(x5[0], t19[0])]);
			let t21: R<1> = R([vandq_u32(t18[0], t20[0])]);
			let mut t22: R<1> = t20;
			if any(&t21) {
				let t23 = ix_on(t21, t0);
				let t24 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t23, 88);
				let t25: R<1>;
				let t26 = bits(&t21);
				if t26.count_ones() <= 2 {
					let t27 = core::mem::transmute::<R<2>, [u32; 16]>(t24);
					let t28 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t29 = [0u32; 8];
					let mut t30 = t26;
					while t30 != 0 {
						let j = t30.trailing_zeros() as usize;
						t30 &= t30 - 1;
						let t31 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t27[8 + j] as u64) << 32 | t27[j] as u64) as usize as *const u8, t28[j]);
						t29[j] = t31;
					}
					t25 = core::mem::transmute::<[u32; 8], R<1>>(t29);
				} else {
					t25 = i4e7f85ed6c92bde8(l, lid0, t21, t24, x2);
				}
				let t32: R<1> = R([vceqq_u32(t25[0], t19[0])]);
				t22 = R([vbslq_u32(t21[0], t32[0], t22[0])]);
			}
			let t33: R<1> = R([vandq_u32(t18[0], t22[0])]);
			if any(&t33) {
				let t34 = i8a7fa050d07c698f(l, lid0, t33, x0b, x0i, x2, 0u32);
				let t35: R<1> = R([vmvnq_u32(t34[0])]);
				let t36: R<1> = R([vandq_u32(t33[0], t35[0])]);
				let mut t37: R<1> = t35;
				if any(&t36) {
					let t38 = i8a7fa050d07c698f(l, lid0, t36, x0b, x0i, x2, 1u32);
					let t39: R<1> = R([vmvnq_u32(t38[0])]);
					t37 = R([vbslq_u32(t36[0], t39[0], t37[0])]);
				}
				let mut t40 = Z1;
				let t41: R<1> = R([vandq_u32(t33[0], t37[0])]);
				let t42: R<1> = R([vbicq_u32(t33[0], t37[0])]);
				{
					t40 = R([vbslq_u32(t41[0], t3[0], t40[0])]);
				}
				{
					let t43 = Z1;
					t40 = R([vbslq_u32(t42[0], t43[0], t40[0])]);
				}
				x6 = R([vbslq_u32(t33[0], t40[0], x6[0])]);
			}
			let t44: R<1> = R([vbicq_u32(t18[0], t22[0])]);
			if any(&t44) {
				let t45 = splat(3u32);
				let t46: R<1> = R([vceqq_u32(x5[0], t45[0])]);
				let t47: R<1> = R([vceqq_u32(x5[0], t19[0])]);
				let t48: R<1> = R([vorrq_u32(t46[0], t47[0])]);
				let t49: R<1> = R([vandq_u32(t44[0], t48[0])]);
				if any(&t49) {
					let t50 = splat64(0u64);
					let t51 = Z1;
					let t52 = ifdd20af51b5a4d32(l, lid0, t49, x0b, x0i, x2, 1i32 != 0, t50, t51);
					let t53: R<1> = R([vcgtq_u32(t52[0], t51[0])]);
					let t54 = ix_on(t49, t0);
					let t55 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t54, 88);
					let t56: R<1>;
					let t57 = bits(&t49);
					if t57.count_ones() <= 2 {
						let t58 = core::mem::transmute::<R<2>, [u32; 16]>(t55);
						let t59 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let mut t60 = [0u32; 8];
						let mut t61 = t57;
						while t61 != 0 {
							let j = t61.trailing_zeros() as usize;
							t61 &= t61 - 1;
							let t62 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t58[8 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, t59[j]);
							t60[j] = if t62 { u32::MAX } else { 0 };
						}
						t56 = core::mem::transmute::<[u32; 8], R<1>>(t60);
					} else {
						t56 = i9b718872bf565273(l, lid0, t49, t55, x2);
					}
					let t63: R<1> = R([vshrq_n_u32::<31>(t53[0])]);
					let t64: R<1> = R([vshrq_n_u32::<31>(t56[0])]);
					let t65: R<1> = R([vcneq_u32(t63[0], t64[0])]);
					let mut t66 = Z1;
					let t67: R<1> = R([vandq_u32(t49[0], t65[0])]);
					let t68: R<1> = R([vbicq_u32(t49[0], t65[0])]);
					{
						t66 = R([vbslq_u32(t67[0], t3[0], t66[0])]);
					}
					{
						t66 = R([vbslq_u32(t68[0], t51[0], t66[0])]);
					}
					x6 = R([vbslq_u32(t49[0], t66[0], x6[0])]);
				}
				let t69: R<1> = R([vbicq_u32(t44[0], t48[0])]);
				if any(&t69) {
					let t70 = ix_on(t69, t0);
					let t71 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t70, 88);
					let t72: R<1>;
					let t73 = bits(&t69);
					if t73.count_ones() <= 2 {
						let t74 = core::mem::transmute::<R<2>, [u32; 16]>(t71);
						let t75 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let mut t76 = [0u32; 8];
						let mut t77 = t73;
						while t77 != 0 {
							let j = t77.trailing_zeros() as usize;
							t77 &= t77 - 1;
							let t78 = i2eefbc2c77567abc(l, lid0, splat(u32::MAX), ((t74[8 + j] as u64) << 32 | t74[j] as u64) as usize as *const u8, t75[j]);
							t76[j] = t78;
						}
						t72 = core::mem::transmute::<[u32; 8], R<1>>(t76);
					} else {
						t72 = i1501218a68f73c85(l, lid0, t69, t71, x2);
					}
					let t79: R<1>;
					let t80 = bits(&t69);
					if t80.count_ones() <= 2 {
						let t81 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let mut t82 = [0u32; 8];
						let mut t83 = t80;
						while t83 != 0 {
							let j = t83.trailing_zeros() as usize;
							t83 &= t83 - 1;
							let t84 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t81[j], 0u32);
							t82[j] = t84;
						}
						t79 = core::mem::transmute::<[u32; 8], R<1>>(t82);
					} else {
						let t85 = Z1;
						t79 = i76407ef7fb0397e1(l, lid0, t69, x2, t85);
					}
					let t86 = i2a66e0ebd81ab588(l, lid0, t69, x0b, x0i, t79);
					let t87: R<1>;
					let t88 = bits(&t69);
					if t88.count_ones() <= 2 {
						let t89 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let mut t90 = [0u32; 8];
						let mut t91 = t88;
						while t91 != 0 {
							let j = t91.trailing_zeros() as usize;
							t91 &= t91 - 1;
							let t92 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t89[j], 1u32);
							t90[j] = t92;
						}
						t87 = core::mem::transmute::<[u32; 8], R<1>>(t90);
					} else {
						t87 = i76407ef7fb0397e1(l, lid0, t69, x2, t3);
					}
					let t93 = i2a66e0ebd81ab588(l, lid0, t69, x0b, x0i, t87);
					let t94: R<1>;
					let t95 = bits(&t69);
					if t95.count_ones() <= 2 {
						let t96 = core::mem::transmute::<R<1>, [u32; 8]>(t72);
						let t97 = core::mem::transmute::<R<2>, [u32; 16]>(t86);
						let t98 = core::mem::transmute::<R<2>, [u32; 16]>(t93);
						let mut t99 = [0u32; 8];
						let mut t100 = t95;
						while t100 != 0 {
							let j = t100.trailing_zeros() as usize;
							t100 &= t100 - 1;
							let t101 = i8228aa2bb06dde08(l, lid0, splat(u32::MAX), t96[j], ((t97[8 + j] as u64) << 32 | t97[j] as u64) as i64, ((t98[8 + j] as u64) << 32 | t98[j] as u64) as i64);
							t99[j] = if t101 { u32::MAX } else { 0 };
						}
						t94 = core::mem::transmute::<[u32; 8], R<1>>(t99);
					} else {
						t94 = i567d57b89b0971a2(l, lid0, t69, t72, t86, t93);
					}
					let mut t102 = Z1;
					let t103: R<1> = R([vandq_u32(t69[0], t94[0])]);
					let t104: R<1> = R([vbicq_u32(t69[0], t94[0])]);
					{
						t102 = R([vbslq_u32(t103[0], t3[0], t102[0])]);
					}
					{
						let t105 = Z1;
						t102 = R([vbslq_u32(t104[0], t105[0], t102[0])]);
					}
					x6 = R([vbslq_u32(t69[0], t102[0], x6[0])]);
				}
			}
		}
		let t106: R<1> = R([vceqq_u32(x6[0], t3[0])]);
		let t107 = ne64(x3, splat64(0u64));
		let t108: R<1> = R([vandq_u32(t106[0], t107[0])]);
		let t109: R<1> = R([vandq_u32(live[0], t108[0])]);
		if any(&t109) {
			let t110 = ix_on(t109, t0);
			let t111 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t110, 88);
			let t112 = ix_on(t109, t0);
			let t113 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t112, 88);
			let t114 = bits(&t109);
			if t114.count_ones() <= 2 {
				let t115 = core::mem::transmute::<R<2>, [u32; 16]>(t111);
				let t116 = core::mem::transmute::<R<1>, [u32; 8]>(t113);
				let t117 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
				let t118 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut t119 = t114;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					i98747490a51aa722(l, lid0, splat(u32::MAX), ((t115[8 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t116[j], ((t117[8 + j] as u64) << 32 | t117[j] as u64) as usize as *const u8, t118[j], 1i32, 4294967295u32, 0u32);
				}
			} else {
				let t120 = splat(1i32 as u32);
				let t121 = splat(4294967295u32);
				let t122 = Z1;
				i69f38b0511cbefe1(l, lid0, t109, t111, t113, x3, x4, t120, t121, t122);
			}
		}
		res = R([vbslq_u32(live[0], x6[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `src_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5348256fe4a97a49(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 120);
	let t3 = ne64(t2, splat64(0u64));
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 120);
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(t6);
			let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t12 = [0u32; 16];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 16], R<2>>(t12);
		} else {
			t7 = ida10d64194e4ab8c(l, lid0, t4, t6, x1, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t4[0], t7[r], res[r])));
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t16 = i4bbae0682ccf7f5b(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], x4[0])]);
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 120);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t22, 120);
			let t24 = i726eb9c947aab882(l, lid0, t18, t21, t23, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t24[r], t17[r])));
		}
		if any(&t19) {
			let t25 = i40203ab05b57a920(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t19[0], t25[r], t17[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wave_retract_scan_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i534e0fc25b3b7e31(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iabf9c24c955fa955(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iabf9c24c955fa955(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ch_is_test`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i535375b3349342fc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<2>, x5: R<2>, x6: R<1>, x7: R<1>, x8: R<1>, x9: R<2>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x16: u32 = 0;
	let [mut x14, mut x15, mut x17, mut x18, mut x20] = [Z1; 5];
	let [mut x10, mut x11, mut x12, mut x13, mut x19] = [Z2; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x10 = i28f2cc2fe7408237(l, lid0, live, x0, x6);
	x11 = ia88efc4e3f2d8073(l, lid0, live, x0, x6);
	let t0 = splat64(a0 as usize as u64);
	let t1 = splat(a1);
	let t2 = splat(4u32);
	x12 = ie66e47c31f67939d(l, lid0, live, t0, t1, x6, t2);
	let t3 = splat(5u32);
	x13 = ie66e47c31f67939d(l, lid0, live, t0, t1, x6, t3);
	x14 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x15 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x16 = 0u32;
	x17 = i1a5493a2aded57ce(l, lid0, live, x0, x4, x5, x10, x11);
	let mut t4 = live;
	loop {
		let t5 = splat(x16);
		let t6: R<1> = R([vcltq_u32(t5[0], x17[0])]);
		t4 = R([vandq_u32(t4[0], t6[0])]);
		if !any(&t4) { break; }
		let t7 = splat(x16);
		x18 = i5df711292f71c72e(l, lid0, t4, x0, x4, x5, x10, x11, t7);
		let t8 = splat(4294967295u32);
		let t9: R<1> = R([vceqq_u32(x18[0], t8[0])]);
		let t10: R<1> = R([vandq_u32(t4[0], t9[0])]);
		{
			let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t10[0], t11[0], res[0])]);
			live = R([vbicq_u32(live[0], t10[0])]);
		}
		let t12: R<1> = R([vandq_u32(t4[0], live[0])]);
		if any(&t12) {
			let t13 = cat_w(lo(x18), Z1);
			x20 = ic528e7dee18a5e47(l, lid0, t12, x0, x4, t13, &mut x19);
			let t14 = Z1;
			let t15: R<1> = R([vceqq_u32(x20[0], t14[0])]);
			let t16: R<1> = R([vandq_u32(t12[0], t15[0])]);
			{
				let t17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t16[0], t17[0], res[0])]);
				live = R([vbicq_u32(live[0], t16[0])]);
			}
			let t18: R<1> = R([vandq_u32(t12[0], live[0])]);
			if any(&t18) {
				let t19 = splat(1u32);
				let t20: R<1> = R([vceqq_u32(x20[0], t19[0])]);
				let t21: R<1> = R([vandq_u32(t18[0], t20[0])]);
				let mut t22: R<1> = t20;
				if any(&t21) {
					let t23: R<1>;
					let t24 = bits(&t21);
					if t24.count_ones() <= 2 {
						let t25 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let t26 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
						let t27 = core::mem::transmute::<R<2>, [u32; 16]>(x19);
						let mut t28 = [0u32; 8];
						let mut t29 = t24;
						while t29 != 0 {
							let j = t29.trailing_zeros() as usize;
							t29 &= t29 - 1;
							let t30 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t25[j], t26[j], ((t27[8 + j] as u64) << 32 | t27[j] as u64) as i64);
							t28[j] = t30;
						}
						t23 = core::mem::transmute::<[u32; 8], R<1>>(t28);
					} else {
						t23 = i942dc814623c258a(l, lid0, t21, x1, x2, x3, x19);
					}
					let t31: R<1> = R([vceqq_u32(t23[0], t8[0])]);
					t22 = R([vbslq_u32(t21[0], t31[0], t22[0])]);
				}
				let t32: R<1> = R([vandq_u32(t18[0], t22[0])]);
				{
					let t33 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					x14 = R([vbslq_u32(t32[0], t33[0], x14[0])]);
				}
				let t34 = splat(6u32);
				let t35: R<1> = R([vceqq_u32(x20[0], t34[0])]);
				let t36: R<1> = R([vandq_u32(t18[0], t35[0])]);
				{
					let t37 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					x15 = R([vbslq_u32(t36[0], t37[0], x15[0])]);
				}
			}
		}
		let t38: R<1> = R([vandq_u32(t4[0], live[0])]);
		let t39 = x16;
		x16 = x16.wrapping_add(1u32);
		t4 = R([vandq_u32(t4[0], live[0])]);
	}
	if any(&live) {
		let t40: R<1> = R([vandq_u32(live[0], x14[0])]);
		{
			let t41 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t40[0], t41[0], res[0])]);
			live = R([vbicq_u32(live[0], t40[0])]);
		}
		if any(&live) {
			let t42: R<2>;
			let t43 = bits(&live);
			if t43.count_ones() <= 2 {
				let mut t44 = [0u32; 16];
				let mut t45 = t43;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 23u32);
					let t47: u64 = t46 as u64;
					t44[j] = t47 as u32;
					t44[8 + j] = (t47 >> 32) as u32;
				}
				t42 = core::mem::transmute::<[u32; 16], R<2>>(t44);
			} else {
				let t48 = i33c18fc931fb820f(l, lid0, live, x1, 23u32);
				t42 = splat64(t48 as u64);
			}
			let t49 = eq64(x12, t42);
			let t50: R<1> = R([vandq_u32(live[0], t49[0])]);
			{
				let t51: R<1> = R([vmvnq_u32(x15[0])]);
				res = R([vbslq_u32(t50[0], t51[0], res[0])]);
				live = R([vbicq_u32(live[0], t50[0])]);
			}
			if any(&live) {
				let t52: R<2>;
				let t53 = bits(&live);
				if t53.count_ones() <= 2 {
					let mut t54 = [0u32; 16];
					let mut t55 = t53;
					while t55 != 0 {
						let j = t55.trailing_zeros() as usize;
						t55 &= t55 - 1;
						let t56 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 22u32);
						let t57: u64 = t56 as u64;
						t54[j] = t57 as u32;
						t54[8 + j] = (t57 >> 32) as u32;
					}
					t52 = core::mem::transmute::<[u32; 16], R<2>>(t54);
				} else {
					let t58 = i33c18fc931fb820f(l, lid0, live, x1, 22u32);
					t52 = splat64(t58 as u64);
				}
				let t59 = eq64(x12, t52);
				let t60: R<1> = R([vbicq_u32(live[0], t59[0])]);
				let mut t61: R<1> = t59;
				if any(&t60) {
					let t62: R<1> = R([vmvnq_u32(x7[0])]);
					let t63: R<1> = R([vandq_u32(x15[0], t62[0])]);
					let t64: R<1> = R([vmvnq_u32(x8[0])]);
					let t65: R<1> = R([vandq_u32(t63[0], t64[0])]);
					let t66: R<1> = R([vbicq_u32(t60[0], t65[0])]);
					let mut t67: R<1> = t65;
					if any(&t66) {
						let t68: R<1> = R([vmvnq_u32(x7[0])]);
						let t69: R<1> = R([vandq_u32(t66[0], t68[0])]);
						let mut t70: R<1> = t68;
						if any(&t69) {
							let t71 = eq64(x13, x9);
							let t72: R<1> = R([vbicq_u32(t69[0], t71[0])]);
							let mut t73: R<1> = t71;
							if any(&t72) {
								let t74 = i754acf1eb9c44677(l, lid0, t72, x0, x13);
								t73 = R([vbslq_u32(t72[0], t74[0], t73[0])]);
							}
							t70 = R([vbslq_u32(t69[0], t73[0], t70[0])]);
						}
						t67 = R([vbslq_u32(t66[0], t70[0], t67[0])]);
					}
					let t75: R<1> = R([vmvnq_u32(t67[0])]);
					t61 = R([vbslq_u32(t60[0], t75[0], t61[0])]);
				}
				res = R([vbslq_u32(live[0], t61[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}


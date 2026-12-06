//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_pv_key`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i523da98b349c06f2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2b: *const u8, x2i: u32, x3: R<1>, x4: &mut R<2>, x5: &mut R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(4294967294u32);
	let t1: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3 = iota(x2i);
		let t4 = ix_on(t2, t3);
		let t5 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t4, 56);
		let t6: R<2>;
		let t7 = bits(&t2);
		if t7.count_ones() <= 2 {
			let t8 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t9 = core::mem::transmute::<R<1>, [u32; 16]>(t5);
			let mut t10 = [0u32; 32];
			let mut t11 = t7;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ic749f2aafec7a6e5(l, lid0, splat(u32::MAX), ((t8[16 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j]);
				let t13: u64 = t12 as u64;
				t10[j] = t13 as u32;
				t10[16 + j] = (t13 >> 32) as u32;
			}
			t6 = core::mem::transmute::<[u32; 32], R<2>>(t10);
		} else {
			t6 = i8349fdfae9a40bd4(l, lid0, t2, x1, t5);
		}
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(t2[0], t6[r], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0].0[r])));
		let t14 = splat64(((-2i32) as i64) as u64);
		(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(t2[0], t14[r], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0].0[r])));
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t15 = i7d19448374910ed6(l, lid0, live, x0, x3);
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t15[r], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0].0[r])));
		let t16 = i4482cd6f36c0d1a2(l, lid0, live, x0, x3);
		(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t16[r], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0].0[r])));
	}
}

/// `wv_value`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5247010dd6c767e8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: i64, x3: *const u8, x4: u32, x5: u32) -> R<2> {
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
	if ((x7) == (253u32)) {
		let t0 = ida1ddee9d697f8f3(l, lid0, live, x3, x4, 4u32.wrapping_add(x6));
		let t1 = i358eb926e38b5413(l, lid0, live, (x1.wrapping_add(32usize) as *const *const u8).read_unaligned(), (x3.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned());
		res = splat64(t1 as u64);
		return res;
	}
	let mut t2: bool = x7 == 6u32;
	if !t2 {
		t2 = x6 == 255u32;
	}
	let t3: u32;
	if t2 {
		t3 = 0u32;
	} else {
		let t4 = ida1ddee9d697f8f3(l, lid0, live, x3, x4, 4u32.wrapping_add(x6));
		t3 = (x3.wrapping_add((t4 as u64) as usize) as *const u32).read_unaligned();
	}
	x9 = t3;
	res = i80422062e351790f(l, lid0, live, x0, x1, x2, x7, x9, x8);
	return res;
}

/// `delta_work`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i524ceb8a82eb5d04(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let [mut x1, mut x2] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x1 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64(8u64);
	let t2: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	let t3 = x1 - splat64(1u64);
	let t4 = t3 * splat64(32u64);
	x2 = t1 + t4;
	let t5 = addrs_w(x2, live);
	let t6 = ne64(x1, splat64(0u64));
	let t7 = ldj_u32(|j| (t5[j] as *const u8) as *const u8);
	let t8 = splat(4294967295u32);
	let t9: R<1> = R([vceqq_u32(t7[0], t8[0])]);
	let t10: R<1> = R([vandq_u32(t6[0], t9[0])]);
	let mut t11 = Z2;
	let t12: R<1> = R([vandq_u32(live[0], t10[0])]);
	let t13: R<1> = R([vbicq_u32(live[0], t10[0])]);
	{
		let t14 = x2 + splat64(16u64);
		let t15: [usize; 16] = core::array::from_fn(|j| t5[j].wrapping_add(16u64 as u64 as usize));
		let t16 = ldj_u64(|j| (t15[j] as *const u8) as *const u8);
		let t17 = t16 + splat64(320u64);
		t11 = R(core::array::from_fn(|r| vbslq_u32(t12[0], t17[r], t11[r])));
	}
	{
		let t18 = splat64(0u64);
		t11 = R(core::array::from_fn(|r| vbslq_u32(t13[0], t18[r], t11[r])));
	}
	res = t11;
	return res;
}

/// `clif_bloom_hash`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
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
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `wv_xbound`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5265ca6bf678b8fc(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut x10 = [[0u8; 208]; 16];
	let mut x18 = [[0u8; 208]; 16];
	let mut x21: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x19, mut x20] = [Z1; 17];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 120);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x1);
	x2 = id498eff907f92423(l, lid0, live, t2, t5);
	let t6 = ix_on(live, t0);
	let t7 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t6, 120);
	x3 = i4e7f85ed6c92bde8(l, lid0, live, t7, x1);
	let t8 = splat(4294967295u32);
	let t9: R<1> = R([vceqq_u32(x2[0], t8[0])]);
	let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
	{
		let t11 = Z1;
		res = R([vbslq_u32(t10[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], t10[0])]);
	}
	if any(&live) {
		let t12 = splat(2u32);
		let t13: R<1> = R([vceqq_u32(x3[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		if any(&t14) {
			let t15 = ix_on(t14, t0);
			let t16 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t15, 120);
			let t17: R<1>;
			let t18 = bits(&t14);
			if t18.count_ones() <= 2 {
				let t19 = core::mem::transmute::<R<2>, [u32; 32]>(t16);
				let t20 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t21 = [0u32; 16];
				let mut t22 = t18;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t24 = i9485cf7ab08bfcc9(l, lid0, splat(u32::MAX), ((t19[16 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t23, t20[j]);
					t21[j] = t24;
				}
				t17 = core::mem::transmute::<[u32; 16], R<1>>(t21);
			} else {
				t17 = i173f440489d068de(l, lid0, t14, t16, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x4 = t17;
			let t25: R<1> = R([vcneq_u32(x4[0], t8[0])]);
			let t26: R<1> = R([vandq_u32(t14[0], t25[0])]);
			if any(&t26) {
				let t27: R<1>;
				let t28 = bits(&t26);
				if t28.count_ones() <= 2 {
					let t29 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut t30 = [0u32; 16];
					let mut t31 = t28;
					while t31 != 0 {
						let j = t31.trailing_zeros() as usize;
						t31 &= t31 - 1;
						let t32: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t33 = i652e6620f433241a(l, lid0, splat(u32::MAX), t32, t29[j]);
						t30[j] = t33;
					}
					t27 = core::mem::transmute::<[u32; 16], R<1>>(t30);
				} else {
					t27 = i91ca01abcac2a8ea(l, lid0, t26, x0b.wrapping_add(40u64 as usize), x0i, x4);
				}
				x5 = t27;
				let t34: R<1>;
				let t35 = bits(&t26);
				if t35.count_ones() <= 2 {
					let t36 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut t37 = [0u32; 16];
					let mut t38 = t35;
					while t38 != 0 {
						let j = t38.trailing_zeros() as usize;
						t38 &= t38 - 1;
						let t39: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t40 = i7081941516efe9cd(l, lid0, splat(u32::MAX), t39, t36[j]);
						t37[j] = t40;
					}
					t34 = core::mem::transmute::<[u32; 16], R<1>>(t37);
				} else {
					t34 = iea8db5a70420b40d(l, lid0, t26, x0b.wrapping_add(40u64 as usize), x0i, x4);
				}
				x6 = t34;
				let t41: R<1> = R([vcltq_u32(x5[0], x6[0])]);
				let mut t42 = Z1;
				let t43: R<1> = R([vandq_u32(t26[0], t41[0])]);
				let t44: R<1> = R([vbicq_u32(t26[0], t41[0])]);
				{
					let t45: R<1> = R([vsubq_u32(x6[0], x5[0])]);
					t42 = R([vbslq_u32(t43[0], t45[0], t42[0])]);
				}
				{
					let t46 = Z1;
					t42 = R([vbslq_u32(t44[0], t46[0], t42[0])]);
				}
				res = R([vbslq_u32(t26[0], t42[0], res[0])]);
				live = R([vbicq_u32(live[0], t26[0])]);
			}
			let t47: R<1> = R([vandq_u32(t14[0], live[0])]);
			if any(&t47) {
				let t48: R<1>;
				let t49 = bits(&t47);
				if t49.count_ones() <= 2 {
					let mut t50 = [0u32; 16];
					let mut t51 = t49;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t53 = i1f502b1cead83b08(l, lid0, splat(u32::MAX), t52);
						t50[j] = if t53 { u32::MAX } else { 0 };
					}
					t48 = core::mem::transmute::<[u32; 16], R<1>>(t50);
				} else {
					t48 = i7813a1234be5318a(l, lid0, t47, x0b.wrapping_add(40u64 as usize), x0i);
				}
				let t54: R<1> = R([vmvnq_u32(t48[0])]);
				let t55: R<1> = R([vandq_u32(t47[0], t54[0])]);
				{
					let t56 = Z1;
					res = R([vbslq_u32(t55[0], t56[0], res[0])]);
					live = R([vbicq_u32(live[0], t55[0])]);
				}
			}
		}
		let t57: R<1> = R([vbicq_u32(live[0], t13[0])]);
		if any(&t57) {
			let t58 = ix_on(t57, t0);
			let t59 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t58, 120);
			let t60 = ix_on(t57, t0);
			let t61 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t60, 120);
			let t62 = ix_on(t57, t0);
			let t63 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t62, 120);
			let t64: R<1>;
			let t65 = bits(&t57);
			if t65.count_ones() <= 2 {
				let t66 = core::mem::transmute::<R<2>, [u32; 32]>(t61);
				let t67 = core::mem::transmute::<R<1>, [u32; 16]>(t63);
				let mut t68 = [0u32; 16];
				let mut t69 = t65;
				while t69 != 0 {
					let j = t69.trailing_zeros() as usize;
					t69 &= t69 - 1;
					let t70 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t66[16 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, t67[j], 2u32);
					t68[j] = t70;
				}
				t64 = core::mem::transmute::<[u32; 16], R<1>>(t68);
			} else {
				t64 = i5eb6b67aede8ef98(l, lid0, t57, t61, t63, t12);
			}
			let t71: R<1> = R([t64[0]]);
			let t72 = t59 + cat_w(t71, Z1);
			let t73 = lda_u32(t72, t57);
			let t74: R<1>;
			let t75 = bits(&t57);
			if t75.count_ones() <= 2 {
				let t76 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let t77 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let t78 = core::mem::transmute::<R<1>, [u32; 16]>(t73);
				let mut t79 = [0u32; 16];
				let mut t80 = t75;
				while t80 != 0 {
					let j = t80.trailing_zeros() as usize;
					t80 &= t80 - 1;
					let t81 = i754bee682957cf06(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t76[j], t77[j], t78[j] as i32);
					t79[j] = t81;
				}
				t74 = core::mem::transmute::<[u32; 16], R<1>>(t79);
			} else {
				t74 = ib7942784f7b0431c(l, lid0, t57, x0b, x0i, x2, x3, t73);
			}
			x7 = t74;
			let t82 = ix_on(t57, t0);
			let t83 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t82, 120);
			let t84: R<1>;
			let t85 = bits(&t57);
			if t85.count_ones() <= 2 {
				let t86 = core::mem::transmute::<R<2>, [u32; 32]>(t83);
				let t87 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t88 = [0u32; 16];
				let mut t89 = t85;
				while t89 != 0 {
					let j = t89.trailing_zeros() as usize;
					t89 &= t89 - 1;
					let t90: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t91 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), ((t86[16 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8, t90, t87[j]);
					t88[j] = t91;
				}
				t84 = core::mem::transmute::<[u32; 16], R<1>>(t88);
			} else {
				t84 = i5729ddc6d5959468(l, lid0, t57, t83, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x8 = t84;
			let t92: R<1> = R([vcneq_u32(x8[0], t8[0])]);
			let mut t93 = Z1;
			let t94: R<1> = R([vandq_u32(t57[0], t92[0])]);
			let t95: R<1> = R([vbicq_u32(t57[0], t92[0])]);
			if any(&t94) {
				let t96 = i443b942b3471bd70(l, lid0, t94, x0b, x0i, x1, x8);
				t93 = R([vbslq_u32(t94[0], t96[0], t93[0])]);
			}
			{
				let t97 = Z1;
				t93 = R([vbslq_u32(t95[0], t97[0], t93[0])]);
			}
			x9 = t93;
			let t98: R<1> = R([vceqq_u32(x7[0], t8[0])]);
			let t99: R<1> = R([vandq_u32(t57[0], t98[0])]);
			{
				res = R([vbslq_u32(t99[0], x9[0], res[0])]);
				live = R([vbicq_u32(live[0], t99[0])]);
			}
			let t100: R<1> = R([vandq_u32(t57[0], live[0])]);
			if any(&t100) {
				let t101 = splat(4u32);
				let t102: R<1> = R([vceqq_u32(x3[0], t101[0])]);
				let t103: R<1> = R([vandq_u32(t100[0], t102[0])]);
				let mut t104: R<1> = t102;
				if any(&t103) {
					let t105 = ix_on(t103, t0);
					let t106 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t105, 120);
					let t107: R<1>;
					let t108 = bits(&t103);
					if t108.count_ones() <= 2 {
						let t109 = core::mem::transmute::<R<2>, [u32; 32]>(t106);
						let t110 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
						let mut t111 = [0u32; 16];
						let mut t112 = t108;
						while t112 != 0 {
							let j = t112.trailing_zeros() as usize;
							t112 &= t112 - 1;
							let t113 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t109[16 + j] as u64) << 32 | t109[j] as u64) as usize as *const u8, t110[j], 2u32);
							t111[j] = t113;
						}
						t107 = core::mem::transmute::<[u32; 16], R<1>>(t111);
					} else {
						t107 = i5fc9e3d704c246fd(l, lid0, t103, t106, x2, 2u32);
					}
					let t114: R<1> = R([vceqq_u32(t107[0], t8[0])]);
					t104 = R([vbslq_u32(t103[0], t114[0], t104[0])]);
				}
				let t115: R<1> = R([vandq_u32(t100[0], t104[0])]);
				{
					let t116 = Z1;
					res = R([vbslq_u32(t115[0], t116[0], res[0])]);
					live = R([vbicq_u32(live[0], t115[0])]);
				}
				let t117: R<1> = R([vandq_u32(t100[0], live[0])]);
				if any(&t117) {
					let t118 = i11a3a7076709ebf0(l, lid0, t117, x0b, x0i, x1, x2, x7);
					let t119 = core::mem::transmute::<R<1>, [u32; 16]>(t117);
					for j in 0..16 { if t119[j] != 0 { core::ptr::copy(((t118.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
					i62e431bc640148c2(l, lid0, t117, x0b, x0i, x10.as_mut_ptr() as *const u8, 0u32, x1, x2, x8);
					let t120 = ide6a7350b5999875(l, lid0, t117, x10.as_mut_ptr() as *const u8, 0u32);
					let t121: R<1> = R([vaddq_u32(t120[0], x9[0])]);
					res = R([vbslq_u32(t117[0], t121[0], res[0])]);
					live = R([vbicq_u32(live[0], t117[0])]);
				}
			}
		}
		if any(&live) {
			let t122 = ix_on(live, t0);
			let t123 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t122, 120);
			let t124: R<1>;
			let t125 = bits(&live);
			if t125.count_ones() <= 2 {
				let t126 = core::mem::transmute::<R<2>, [u32; 32]>(t123);
				let t127 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t128 = [0u32; 16];
				let mut t129 = t125;
				while t129 != 0 {
					let j = t129.trailing_zeros() as usize;
					t129 &= t129 - 1;
					let t130 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t126[16 + j] as u64) << 32 | t126[j] as u64) as usize as *const u8, t127[j], 2u32);
					t128[j] = t130;
				}
				t124 = core::mem::transmute::<[u32; 16], R<1>>(t128);
			} else {
				t124 = i5fc9e3d704c246fd(l, lid0, live, t123, x2, 2u32);
			}
			x11 = t124;
			let t131 = ix_on(live, t0);
			let t132 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t131, 120);
			let t133: R<1>;
			let t134 = bits(&live);
			if t134.count_ones() <= 2 {
				let t135 = core::mem::transmute::<R<2>, [u32; 32]>(t132);
				let t136 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t137 = [0u32; 16];
				let mut t138 = t134;
				while t138 != 0 {
					let j = t138.trailing_zeros() as usize;
					t138 &= t138 - 1;
					let t139 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t135[16 + j] as u64) << 32 | t135[j] as u64) as usize as *const u8, t136[j], 3u32);
					t137[j] = t139;
				}
				t133 = core::mem::transmute::<[u32; 16], R<1>>(t137);
			} else {
				t133 = i5fc9e3d704c246fd(l, lid0, live, t132, x2, 3u32);
			}
			x12 = t133;
			let t140 = ix_on(live, t0);
			let t141 = ld_u64(x0b as *const u8, t140, 120);
			let t142: R<1>;
			let t143 = bits(&live);
			if t143.count_ones() <= 2 {
				let t144 = core::mem::transmute::<R<2>, [u32; 32]>(t141);
				let t145 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
				let mut t146 = [0u32; 16];
				let mut t147 = t143;
				while t147 != 0 {
					let j = t147.trailing_zeros() as usize;
					t147 &= t147 - 1;
					let t148 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t144[16 + j] as u64) << 32 | t144[j] as u64) as usize as *const u8, t145[j]);
					t146[j] = vgetq_lane_u32::<0>(t148[0]);
				}
				t142 = core::mem::transmute::<[u32; 16], R<1>>(t146);
			} else {
				t142 = i1076c85d08a18ff8(l, lid0, live, t141, x11);
			}
			x13 = t142;
			let t149 = ix_on(live, t0);
			let t150 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t149, 120);
			let t151: R<1>;
			let t152 = bits(&live);
			if t152.count_ones() <= 2 {
				let t153 = core::mem::transmute::<R<2>, [u32; 32]>(t150);
				let t154 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t155 = [0u32; 16];
				let mut t156 = t152;
				while t156 != 0 {
					let j = t156.trailing_zeros() as usize;
					t156 &= t156 - 1;
					let t157 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t153[16 + j] as u64) << 32 | t153[j] as u64) as usize as *const u8, t154[j]);
					t155[j] = if t157 { u32::MAX } else { 0 };
				}
				t151 = core::mem::transmute::<[u32; 16], R<1>>(t155);
			} else {
				t151 = i9b718872bf565273(l, lid0, live, t150, x1);
			}
			let mut t158 = Z1;
			let t159: R<1> = R([vandq_u32(live[0], t151[0])]);
			let t160: R<1> = R([vbicq_u32(live[0], t151[0])]);
			{
				let t161 = splat((-1i32) as u32);
				t158 = R([vbslq_u32(t159[0], t161[0], t158[0])]);
			}
			{
				let t162 = splat(1i32 as u32);
				t158 = R([vbslq_u32(t160[0], t162[0], t158[0])]);
			}
			x14 = t158;
			let t163: R<1>;
			let t164 = bits(&live);
			if t164.count_ones() <= 2 {
				let mut t165 = [0u32; 16];
				let mut t166 = t164;
				while t166 != 0 {
					let j = t166.trailing_zeros() as usize;
					t166 &= t166 - 1;
					let t167 = ia9bb32a5b1fddf7b(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)));
					t165[j] = vgetq_lane_u32::<0>(t167[0]);
				}
				t163 = core::mem::transmute::<[u32; 16], R<1>>(t165);
			} else {
				t163 = ib9068438b861d9ba(l, lid0, live, x0b, x0i);
			}
			x15 = t163;
			let t168: R<1>;
			let t169 = bits(&live);
			if t169.count_ones() <= 2 {
				let t170 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
				let t171 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
				let mut t172 = [0u32; 16];
				let mut t173 = t169;
				while t173 != 0 {
					let j = t173.trailing_zeros() as usize;
					t173 &= t173 - 1;
					let t174: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t175 = if9baf0ef4d8a2ea8(l, lid0, splat(u32::MAX), t174, t170[j] as i32, t171[j] != 0);
					t172[j] = if t175 { u32::MAX } else { 0 };
				}
				t168 = core::mem::transmute::<[u32; 16], R<1>>(t172);
			} else {
				t168 = i92f50a85705ca457(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x14, x15);
			}
			x16 = t168;
			let t176: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x14[0])))]);
			let t177: R<1>;
			let t178 = bits(&live);
			if t178.count_ones() <= 2 {
				let t179 = core::mem::transmute::<R<1>, [u32; 16]>(t176);
				let t180 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
				let mut t181 = [0u32; 16];
				let mut t182 = t178;
				while t182 != 0 {
					let j = t182.trailing_zeros() as usize;
					t182 &= t182 - 1;
					let t183: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t184 = if9baf0ef4d8a2ea8(l, lid0, splat(u32::MAX), t183, t179[j] as i32, t180[j] != 0);
					t181[j] = if t184 { u32::MAX } else { 0 };
				}
				t177 = core::mem::transmute::<[u32; 16], R<1>>(t181);
			} else {
				t177 = i92f50a85705ca457(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t176, x15);
			}
			x17 = t177;
			let t185: R<1> = R([vceqq_u32(x12[0], t8[0])]);
			let t186: R<1> = R([vandq_u32(live[0], t185[0])]);
			if any(&t186) {
				let t187: R<1> = R([vceqq_u32(x11[0], t8[0])]);
				let t188: R<1> = R([vmvnq_u32(x17[0])]);
				let t189: R<1> = R([vorrq_u32(t187[0], t188[0])]);
				let t190: R<1> = R([vandq_u32(t186[0], t189[0])]);
				{
					let t191 = Z1;
					res = R([vbslq_u32(t190[0], t191[0], res[0])]);
					live = R([vbicq_u32(live[0], t190[0])]);
				}
				let t192: R<1> = R([vandq_u32(t186[0], live[0])]);
				if any(&t192) {
					let t193 = ix_on(t192, t0);
					let t194 = ld_u64(x0b as *const u8, t193, 120);
					let t195 = i808dbb2f1da53745(l, lid0, t192, t194, x11);
					let t196 = core::mem::transmute::<R<1>, [u32; 16]>(t192);
					for j in 0..16 { if t196[j] != 0 { core::ptr::copy(((t195.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x18.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
					let t197 = ide6a7350b5999875(l, lid0, t192, x18.as_mut_ptr() as *const u8, 0u32);
					res = R([vbslq_u32(t192[0], t197[0], res[0])]);
					live = R([vbicq_u32(live[0], t192[0])]);
				}
			}
			if any(&live) {
				let mut t198 = Z1;
				let t199: R<1> = R([vandq_u32(live[0], x16[0])]);
				let t200: R<1> = R([vbicq_u32(live[0], x16[0])]);
				if any(&t199) {
					let t201 = ix_on(t199, t0);
					let t202 = ld_u64(x0b as *const u8, t201, 120);
					let t203: R<1>;
					let t204 = bits(&t199);
					if t204.count_ones() <= 2 {
						let t205 = core::mem::transmute::<R<2>, [u32; 32]>(t202);
						let t206 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
						let mut t207 = [0u32; 16];
						let mut t208 = t204;
						while t208 != 0 {
							let j = t208.trailing_zeros() as usize;
							t208 &= t208 - 1;
							let t209 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t205[16 + j] as u64) << 32 | t205[j] as u64) as usize as *const u8, t206[j]);
							t207[j] = vgetq_lane_u32::<0>(t209[0]);
						}
						t203 = core::mem::transmute::<[u32; 16], R<1>>(t207);
					} else {
						t203 = i1076c85d08a18ff8(l, lid0, t199, t202, x12);
					}
					let t210: R<1> = R([vsubq_u32(t203[0], x13[0])]);
					t198 = R([vbslq_u32(t199[0], t210[0], t198[0])]);
				}
				{
					let t211 = Z1;
					t198 = R([vbslq_u32(t200[0], t211[0], t198[0])]);
				}
				x19 = t198;
				let t212: R<1> = R([vceqq_u32(x11[0], t8[0])]);
				let t213: R<1> = R([vmvnq_u32(x17[0])]);
				let t214: R<1> = R([vorrq_u32(t212[0], t213[0])]);
				let t215: R<1> = R([vandq_u32(live[0], t214[0])]);
				{
					res = R([vbslq_u32(t215[0], x19[0], res[0])]);
					live = R([vbicq_u32(live[0], t215[0])]);
				}
				if any(&live) {
					x20 = x12;
					let mut t216 = live;
					loop {
						let t217: R<1> = R([vcneq_u32(x20[0], t8[0])]);
						let t218: R<1> = R([vcneq_u32(x20[0], x11[0])]);
						let t219: R<1> = R([vandq_u32(t217[0], t218[0])]);
						t216 = R([vandq_u32(t216[0], t219[0])]);
						if !any(&t216) { break; }
						let t220 = ix_on(t216, t0);
						let t221 = ld_u64(x0b as *const u8, t220, 120);
						let t222 = i134db8613b1ab0de(l, lid0, t216, t221, x20);
						let t223 = iota(0u32);
						let t224 = ix_on(t216, t223);
						let t225 = ld_u32((t222.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t224, 80);
						x20 = R([vbslq_u32(t216[0], t225[0], x20[0])]);
					}
					let t226: R<1> = R([vcneq_u32(x20[0], x11[0])]);
					let t227: R<1> = R([vandq_u32(live[0], t226[0])]);
					{
						let t228: R<1> = R([vaddq_u32(x19[0], x13[0])]);
						res = R([vbslq_u32(t227[0], t228[0], res[0])]);
						live = R([vbicq_u32(live[0], t227[0])]);
					}
					if any(&live) {
						x20 = x12;
						let mut t229 = live;
						loop {
							let t230: R<1> = R([vcneq_u32(x20[0], x11[0])]);
							t229 = R([vandq_u32(t229[0], t230[0])]);
							if !any(&t229) { break; }
							let t231 = ix_on(t229, t0);
							let t232 = ld_u64(x0b as *const u8, t231, 120);
							let t233 = i134db8613b1ab0de(l, lid0, t229, t232, x20);
							let t234: R<1>;
							let t235 = bits(&t229);
							if t235.count_ones() <= 2 {
								let mut t236 = [0u32; 16];
								let mut t237 = t235;
								while t237 != 0 {
									let j = t237.trailing_zeros() as usize;
									t237 &= t237 - 1;
									let t238: *const u8 = ((t233.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
									let t239 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t238);
									t236[j] = t239;
								}
								t234 = core::mem::transmute::<[u32; 16], R<1>>(t236);
							} else {
								t234 = i042de1e4b481dca5(l, lid0, t229, t233.as_ptr() as *const u8, 0u32);
							}
							let t240: R<1> = R([vaddq_u32(x19[0], t234[0])]);
							x19 = R([vbslq_u32(t229[0], t240[0], x19[0])]);
							let t241 = iota(0u32);
							let t242 = ix_on(t229, t241);
							x20 = ld_u32((t233.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t242, 80);
							let t243: R<1> = R([vandq_u32(t229[0], live[0])]);
						}
						res = R([vbslq_u32(live[0], x19[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `consolidate_segments_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `probe_bound`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i529053c5518821ea(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut x3: u32 = 0;
	let mut x17: u32 = 0;
	let mut x21: u32 = 0;
	let mut x24: u32 = 0;
	let mut x28: u32 = 0;
	let mut x30: u32 = 0;
	let [mut x1, mut x2, mut x4, mut x5, mut x7, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x18, mut x20, mut x25, mut x27, mut x23_0, mut x23_4] = [Z1; 19];
	let [mut x6, mut x8, mut x19, mut x22, mut x26, mut x29] = [Z2; 6];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	x1 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x2 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t2, 208);
	let mut t3 = live;
	loop {
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vcneq_u32(x2[0], t4[0])]);
		t3 = R([vandq_u32(t3[0], t5[0])]);
		if !any(&t3) { break; }
		let mut t6 = Z1;
		let t7 = ix_on(t3, t1);
		let t8 = ld_u64(x0b as *const u8, t7, 208);
		let t9 = i134db8613b1ab0de(l, lid0, t3, t8, x2);
		x4 = x2;
		let t10 = iota(0u32);
		let t11 = ix_on(t3, t10);
		let t12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t11, 80);
		let t13 = ix_on(t3, t10);
		let t14 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t13, 80);
		x5 = R([vsubq_u32(t12[0], t14[0])]);
		let t15 = ix_on(t3, t10);
		let t16 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t15, 80);
		x2 = R([vbslq_u32(t3[0], t16[0], x2[0])]);
		let t17 = core::mem::transmute::<R<1>, [u32; 16]>(t3);
		for j in 0..16 { if t17[j] != 0 { core::ptr::copy(((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), (x0b.wrapping_add(16u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 80); } }
		let t18: R<1> = R([vceqq_u32(x5[0], t0[0])]);
		let t19: R<1> = R([vandq_u32(t3[0], t18[0])]);
		if any(&t19) {
			t6 = R([vorrq_u32(t6[0], t19[0])]);
		}
		let t20: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t6[0])]);
		if any(&t20) {
			let t21 = ix_on(t20, t10);
			let t22 = ld_u8((t9.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t21, 80);
			let t23: R<1> = R([vtstq_u32(t22[0], t22[0])]);
			let t24: R<1> = R([vandq_u32(t20[0], t23[0])]);
			if any(&t24) {
				let t25 = ix_on(t24, t1);
				let t26 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t25, 208);
				let t27: R<1> = R([vcneq_u32(t26[0], t0[0])]);
				let mut t28 = Z2;
				let t29: R<1> = R([vandq_u32(t24[0], t27[0])]);
				let t30: R<1> = R([vbicq_u32(t24[0], t27[0])]);
				if any(&t29) {
					let t31 = ix_on(t29, t10);
					let t32 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t31, 80);
					let t33: R<1>;
					let t34 = bits(&t29);
					if t34.count_ones() <= 2 {
						let mut t35 = [0u32; 16];
						let mut t36 = t34;
						while t36 != 0 {
							let j = t36.trailing_zeros() as usize;
							t36 &= t36 - 1;
							let t37 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
							t35[j] = t37;
						}
						t33 = core::mem::transmute::<[u32; 16], R<1>>(t35);
					} else {
						let t38: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
						let t39: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
						let t40 = cat_w(lo(t38), lo(t39));
						let t41 = splat64(x0b as usize as u64) + t40;
						let t42 = cat_w(lo(t41), hi(t41));
						t33 = i046cb95311d890c8(l, lid0, t29, t42, t0);
					}
					let t43 = splat(8u32);
					let t44: R<1> = R([vmulq_u32(t43[0], t33[0])]);
					let t45 = splat(648u32);
					let t46: R<1> = R([vaddq_u32(t45[0], t44[0])]);
					let t47: R<1> = R([t46[0]]);
					let t48 = t32 + cat_w(t47, Z1);
					let t49 = lda_u64(t48, t29);
					t28 = R(core::array::from_fn(|r| vbslq_u32(t29[0], t49[r], t28[r])));
				}
				{
					let t50 = splat64(0u64);
					t28 = R(core::array::from_fn(|r| vbslq_u32(t30[0], t50[r], t28[r])));
				}
				x6 = t28;
				let t51 = eq64(x6, splat64(0u64));
				let t52: R<1> = R([vandq_u32(t24[0], t51[0])]);
				if any(&t52) {
					let t53: R<1> = R([vaddq_u32(x1[0], x5[0])]);
					x1 = R([vbslq_u32(t52[0], t53[0], x1[0])]);
					t6 = R([vorrq_u32(t6[0], t52[0])]);
				}
				let t54: R<1> = R([vbicq_u32(vandq_u32(t24[0], live[0]), t6[0])]);
				if any(&t54) {
					let t55 = ix_on(t54, t10);
					let t56 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t55, 80);
					let t57 = t56 + splat64(632u64);
					x7 = lda_u32(t57, t54);
					let t58: R<2>;
					let t59 = bits(&t54);
					if t59.count_ones() <= 2 {
						let t60 = core::mem::transmute::<R<2>, [u32; 32]>(x6);
						let t61 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
						let mut t62 = [0u32; 32];
						let mut t63 = t59;
						while t63 != 0 {
							let j = t63.trailing_zeros() as usize;
							t63 &= t63 - 1;
							let t64 = i76770aa9d4fe605b(l, lid0, splat(u32::MAX), (t60[16 + j] as u64) << 32 | t60[j] as u64, t61[j]);
							let t65: u64 = t64;
							t62[j] = t65 as u32;
							t62[16 + j] = (t65 >> 32) as u32;
						}
						t58 = core::mem::transmute::<[u32; 32], R<2>>(t62);
					} else {
						t58 = ib078bf246a262a09(l, lid0, t54, x6, x7);
					}
					x8 = t58;
					let t66 = ix_on(t54, t10);
					let t67 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t66, 80);
					let t68: R<2>;
					let t69 = bits(&t54);
					if t69.count_ones() <= 2 {
						let mut t70 = [0u32; 32];
						let mut t71 = t69;
						while t71 != 0 {
							let j = t71.trailing_zeros() as usize;
							t71 &= t71 - 1;
							let t72 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
							let t73: u64 = t72 as u64;
							t70[j] = t73 as u32;
							t70[16 + j] = (t73 >> 32) as u32;
						}
						t68 = core::mem::transmute::<[u32; 32], R<2>>(t70);
					} else {
						let t74: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
						let t75: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
						let t76 = cat_w(lo(t74), lo(t75));
						let t77 = splat64(x0b as usize as u64) + t76;
						let t78 = cat_w(lo(t77), hi(t77));
						t68 = ib7ea59d01a9d09cb(l, lid0, t54, t78, 0u32);
					}
					let t79: R<1>;
					let t80 = bits(&t54);
					if t80.count_ones() <= 2 {
						let t81 = core::mem::transmute::<R<2>, [u32; 32]>(t68);
						let t82 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
						let mut t83 = [0u32; 16];
						let mut t84 = t80;
						while t84 != 0 {
							let j = t84.trailing_zeros() as usize;
							t84 &= t84 - 1;
							let t85 = i87318ad3e22927be(l, lid0, splat(u32::MAX), ((t81[16 + j] as u64) << 32 | t81[j] as u64) as i64, t82[j]);
							t83[j] = t85;
						}
						t79 = core::mem::transmute::<[u32; 16], R<1>>(t83);
					} else {
						t79 = i3e5aa0d5c66006d2(l, lid0, t54, t68, x7);
					}
					let t86 = splat(4u32);
					let t87: R<1> = R([vmulq_u32(t86[0], t79[0])]);
					let t88: R<1> = R([t87[0]]);
					let t89 = x6 + cat_w(t88, Z1);
					let t90 = t67 + t89;
					x9 = lda_u32(t90, t54);
					let mut t91 = t54;
					loop {
						let t92: R<1> = R([vcneq_u32(x9[0], t0[0])]);
						t91 = R([vandq_u32(t91[0], t92[0])]);
						if !any(&t91) { break; }
						let t93 = ix_on(t91, t10);
						let t94 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t93, 80);
						let t95: R<1> = R([vaddq_u32(t94[0], x9[0])]);
						let t96 = splat(1u32);
						let t97: R<1> = R([vsubq_u32(t95[0], t96[0])]);
						let t98 = ix_on(t91, t1);
						let t99 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t98, 208);
						let t100: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
						let t101: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
						let t102 = cat_w(lo(t100), lo(t101));
						let t103 = splat64(x0b as usize as u64) + t102;
						let t104 = cat_w(lo(t103), hi(t103));
						let t105 = i9a376e827a92c760(l, lid0, t91, t104, t9.as_ptr() as *const u8, 0u32, t97, t99);
						let t106 = splat(0i32 as u32);
						let t107: R<1> = R([vceqq_u32(t105[0], t106[0])]);
						let t108: R<1> = R([vandq_u32(t91[0], t107[0])]);
						let mut t109: R<1> = t107;
						if any(&t108) {
							let t110 = ix_on(t108, t10);
							let t111 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t110, 80);
							let t112: R<1> = R([vaddq_u32(t111[0], x9[0])]);
							let t113: R<1> = R([vsubq_u32(t112[0], t96[0])]);
							let t114: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
							let t115: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
							let t116 = cat_w(lo(t114), lo(t115));
							let t117 = splat64(x0b as usize as u64) + t116;
							let t118 = cat_w(lo(t117), hi(t117));
							let t119 = i5e67ddbea6e1c046(l, lid0, t108, t118, t9.as_ptr() as *const u8, 0u32, t113);
							let t120: R<1> = R([vmvnq_u32(t119[0])]);
							t109 = R([vbslq_u32(t108[0], t120[0], t109[0])]);
						}
						let t121: R<1> = R([vandq_u32(t91[0], t109[0])]);
						{
							let t122 = x1;
							x1 = R([vsubq_u32(x1[0], t121[0])]);
						}
						let t123: R<1> = R([vandq_u32(t91[0], live[0])]);
						if any(&t123) {
							let t124 = ix_on(t123, t10);
							let t125 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t124, 80);
							let t126: R<1> = R([vsubq_u32(x9[0], t96[0])]);
							let t127: R<1> = R([vmulq_u32(t86[0], t126[0])]);
							let t128: R<1> = R([t127[0]]);
							let t129 = x8 + cat_w(t128, Z1);
							let t130 = t125 + t129;
							let t131 = lda_u32(t130, t123);
							x9 = R([vbslq_u32(t123[0], t131[0], x9[0])]);
						}
					}
					t6 = R([vorrq_u32(t6[0], t54[0])]);
				}
			}
			let t132: R<1> = R([vbicq_u32(vandq_u32(t20[0], live[0]), t6[0])]);
			if any(&t132) {
				let t133 = ix_on(t132, t1);
				let t134 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t133, 208);
				let t135: R<1> = R([vcneq_u32(t134[0], t0[0])]);
				let t136: R<1> = R([vandq_u32(t132[0], t135[0])]);
				let mut t137: R<1> = t135;
				if any(&t136) {
					let t138: R<1>;
					let t139 = bits(&t136);
					if t139.count_ones() <= 2 {
						let t140 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
						let mut t141 = [0u32; 16];
						let mut t142 = t139;
						while t142 != 0 {
							let j = t142.trailing_zeros() as usize;
							t142 &= t142 - 1;
							let t143 = i97abe7a30354f859(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t140[j]);
							t141[j] = if t143 { u32::MAX } else { 0 };
						}
						t138 = core::mem::transmute::<[u32; 16], R<1>>(t141);
					} else {
						t138 = i3dba5ff9119875df(l, lid0, t136, x0b, x0i, x4);
					}
					let t144: R<1> = R([vmvnq_u32(t138[0])]);
					t137 = R([vbslq_u32(t136[0], t144[0], t137[0])]);
				}
				let t145: R<1> = R([vandq_u32(t132[0], t137[0])]);
				if any(&t145) {
					t6 = R([vorrq_u32(t6[0], t145[0])]);
				}
				let t146: R<1> = R([vbicq_u32(vandq_u32(t132[0], live[0]), t6[0])]);
				if any(&t146) {
					let t147 = i35bdc6390cf422d5(l, lid0, t146, x0b, x0i, t9.as_ptr() as *const u8, 0u32);
					let t148: R<1> = R([vandq_u32(t146[0], t147[0])]);
					if any(&t148) {
						let t149 = ix_on(t148, t1);
						let t150 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t149, 208);
						let t151 = ix_on(t148, t1);
						let t152 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t151, 208);
						let t153: R<1> = R([vsubq_u32(t150[0], t152[0])]);
						let t154: R<1> = R([vaddq_u32(x1[0], t153[0])]);
						x1 = R([vbslq_u32(t148[0], t154[0], x1[0])]);
						t6 = R([vorrq_u32(t6[0], t148[0])]);
					}
					let t155: R<1> = R([vbicq_u32(vandq_u32(t146[0], live[0]), t6[0])]);
					if any(&t155) {
						let t156 = ix_on(t155, t1);
						let t157 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t156, 208);
						let t158: R<1> = R([vceqq_u32(t157[0], t0[0])]);
						let t159: R<1> = R([vandq_u32(t155[0], t158[0])]);
						if any(&t159) {
							let t160: R<1> = R([vaddq_u32(x1[0], x5[0])]);
							x1 = R([vbslq_u32(t159[0], t160[0], x1[0])]);
							t6 = R([vorrq_u32(t6[0], t159[0])]);
						}
						let t161: R<1> = R([vbicq_u32(vandq_u32(t155[0], live[0]), t6[0])]);
						if any(&t161) {
							x10 = t0;
							let mut t162 = t161;
							loop {
								let t163 = ix_on(t162, t1);
								let t164 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t163, 208);
								let t165: R<1> = R([vcltq_u32(x10[0], t164[0])]);
								let t166 = ix_on(t162, t10);
								let t167 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t166, 80);
								let t168: R<1> = R([vcltq_u32(x10[0], t167[0])]);
								let t169: R<1> = R([vandq_u32(t165[0], t168[0])]);
								let t170: R<1> = R([vandq_u32(t162[0], t169[0])]);
								let mut t171: R<1> = t169;
								if any(&t170) {
									let t172 = ix_on(t170, t10);
									let t173 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t172, 80);
									let t174: R<1> = R([x10[0]]);
									let t175 = t173 + cat_w(t174, Z1);
									let t176 = lda_u8(t175, t170);
									let t177: R<1>;
									let t178 = bits(&t170);
									if t178.count_ones() <= 2 {
										let t179 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
										let mut t180 = [0u32; 16];
										let mut t181 = t178;
										while t181 != 0 {
											let j = t181.trailing_zeros() as usize;
											t181 &= t181 - 1;
											let t182 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t179[j]);
											t180[j] = t182;
										}
										t177 = core::mem::transmute::<[u32; 16], R<1>>(t180);
									} else {
										let t183: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
										let t184: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
										let t185 = cat_w(lo(t183), lo(t184));
										let t186 = splat64(x0b as usize as u64) + t185;
										let t187 = cat_w(lo(t186), hi(t186));
										t177 = i046cb95311d890c8(l, lid0, t170, t187, x10);
									}
									let t188: R<1> = R([vceqq_u32(t176[0], t177[0])]);
									t171 = R([vbslq_u32(t170[0], t188[0], t171[0])]);
								}
								t162 = R([vandq_u32(t162[0], t171[0])]);
								if !any(&t162) { break; }
								let t189 = x10;
								x10 = R([vsubq_u32(x10[0], t162[0])]);
							}
							let t190 = ix_on(t161, t1);
							let t191 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t190, 208);
							let t192: R<1> = R([vceqq_u32(x10[0], t191[0])]);
							let t193: R<1> = R([vandq_u32(t161[0], t192[0])]);
							if any(&t193) {
								let t194 = ix_on(t193, t10);
								x11 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t194, 80);
								let t195 = ix_on(t193, t10);
								x12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t195, 80);
								let mut t196 = t193;
								loop {
									let t197: R<1> = R([vcltq_u32(x11[0], x12[0])]);
									t196 = R([vandq_u32(t196[0], t197[0])]);
									if !any(&t196) { break; }
									let t198: R<1> = R([vaddq_u32(x11[0], x12[0])]);
									x13 = R([vshlq_u32(t198[0], vdupq_n_s32(-1))]);
									let t199: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
									let t200: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
									let t201 = cat_w(lo(t199), lo(t200));
									let t202 = splat64(x0b as usize as u64) + t201;
									let t203 = cat_w(lo(t202), hi(t202));
									let t204 = i9a376e827a92c760(l, lid0, t196, t203, t9.as_ptr() as *const u8, 0u32, x13, x10);
									let t205 = splat(0i32 as u32);
									let t206: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t204[0]), vreinterpretq_s32_u32(t205[0]))]);
									let t207: R<1> = R([vandq_u32(t196[0], t206[0])]);
									{
										let t208 = splat(1u32);
										let t209: R<1> = R([vaddq_u32(x13[0], t208[0])]);
										x11 = R([vbslq_u32(t207[0], t209[0], x11[0])]);
									}
									let t210: R<1> = R([vbicq_u32(t196[0], t206[0])]);
									{
										x12 = R([vbslq_u32(t210[0], x13[0], x12[0])]);
									}
								}
								x14 = x11;
								let t211 = ix_on(t193, t10);
								x12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t211, 80);
								let mut t212 = t193;
								loop {
									let t213: R<1> = R([vcltq_u32(x11[0], x12[0])]);
									t212 = R([vandq_u32(t212[0], t213[0])]);
									if !any(&t212) { break; }
									let t214: R<1> = R([vaddq_u32(x11[0], x12[0])]);
									x15 = R([vshlq_u32(t214[0], vdupq_n_s32(-1))]);
									let t215: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
									let t216: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
									let t217 = cat_w(lo(t215), lo(t216));
									let t218 = splat64(x0b as usize as u64) + t217;
									let t219 = cat_w(lo(t218), hi(t218));
									let t220 = i9a376e827a92c760(l, lid0, t212, t219, t9.as_ptr() as *const u8, 0u32, x15, x10);
									let t221 = splat(0i32 as u32);
									let t222: R<1> = R([vcleq_s32(vreinterpretq_s32_u32(t220[0]), vreinterpretq_s32_u32(t221[0]))]);
									let t223: R<1> = R([vandq_u32(t212[0], t222[0])]);
									{
										let t224 = splat(1u32);
										let t225: R<1> = R([vaddq_u32(x15[0], t224[0])]);
										x11 = R([vbslq_u32(t223[0], t225[0], x11[0])]);
									}
									let t226: R<1> = R([vbicq_u32(t212[0], t222[0])]);
									{
										x12 = R([vbslq_u32(t226[0], x15[0], x12[0])]);
									}
								}
								let t227: R<1> = R([vsubq_u32(x11[0], x14[0])]);
								let t228: R<1> = R([vaddq_u32(x1[0], t227[0])]);
								x1 = R([vbslq_u32(t193[0], t228[0], x1[0])]);
								t6 = R([vorrq_u32(t6[0], t193[0])]);
							}
							let t229: R<1> = R([vbicq_u32(vandq_u32(t161[0], live[0]), t6[0])]);
							if any(&t229) {
								x16 = t4;
								x17 = 0u32;
								let t230: R<1>;
								let t231 = bits(&t229);
								if t231.count_ones() <= 2 {
									let mut t232 = [0u32; 16];
									let mut t233 = t231;
									while t233 != 0 {
										let j = t233.trailing_zeros() as usize;
										t233 &= t233 - 1;
										let t234: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t235 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t234);
										t232[j] = t235;
									}
									t230 = core::mem::transmute::<[u32; 16], R<1>>(t232);
								} else {
									t230 = i1d154bedb7f4de09(l, lid0, t229, t9.as_ptr() as *const u8, 0u32);
								}
								x18 = t230;
								let mut t236 = t229;
								loop {
									let t237 = splat(x17);
									let t238: R<1> = R([vcltq_u32(t237[0], x18[0])]);
									let t239: R<1> = R([vceqq_u32(x16[0], t4[0])]);
									let t240: R<1> = R([vandq_u32(t238[0], t239[0])]);
									t236 = R([vandq_u32(t236[0], t240[0])]);
									if !any(&t236) { break; }
									let mut t241 = Z1;
									let t242: R<2>;
									let t243 = bits(&t236);
									if t243.count_ones() <= 2 {
										let mut t244 = [0u32; 32];
										let mut t245 = t243;
										while t245 != 0 {
											let j = t245.trailing_zeros() as usize;
											t245 &= t245 - 1;
											let t246: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t247 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t246, x17);
											let t248: u64 = t247 as usize as u64;
											t244[j] = t248 as u32;
											t244[16 + j] = (t248 >> 32) as u32;
										}
										t242 = core::mem::transmute::<[u32; 32], R<2>>(t244);
									} else {
										t242 = i8c672693af5a6bcf(l, lid0, t236, t9.as_ptr() as *const u8, 0u32, x17);
									}
									x19 = t242;
									let t249 = addrs_w(x19, t236);
									let t250 = x19 + splat64(4u64);
									let t251: [usize; 16] = core::array::from_fn(|j| t249[j].wrapping_add(4u64 as u64 as usize));
									let t252 = ldj_u32(|j| (t251[j] as *const u8) as *const u8);
									let t253 = splat(2u32);
									let t254: R<1> = R([vceqq_u32(t252[0], t253[0])]);
									let t255 = x19 + splat64(0u64);
									let t256: [usize; 16] = core::array::from_fn(|j| t249[j].wrapping_add(0u64 as u64 as usize));
									let t257 = ldj_u32(|j| (t256[j] as *const u8) as *const u8);
									let t258 = ix_on(t236, t1);
									let t259 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t258, 208);
									let t260: R<1> = R([vcgeq_u32(t257[0], t259[0])]);
									x20 = R([vandq_u32(t254[0], t260[0])]);
									x21 = 0u32;
									let mut t261 = t236;
									loop {
										let t262 = ix_on(t261, t1);
										let t263 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t262, 208);
										let t264 = splat(x21);
										let t265: R<1> = R([vcltq_u32(t264[0], t263[0])]);
										let t266: R<1> = R([vandq_u32(t265[0], x20[0])]);
										t261 = R([vandq_u32(t261[0], t266[0])]);
										if !any(&t261) { break; }
										let t267: R<1>;
										let t268 = bits(&t261);
										if t268.count_ones() <= 2 {
											let t269 = core::mem::transmute::<R<2>, [u32; 32]>(x19);
											let mut t270 = [0u32; 16];
											let mut t271 = t268;
											while t271 != 0 {
												let j = t271.trailing_zeros() as usize;
												t271 &= t271 - 1;
												let t272 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t269[16 + j] as u64) << 32 | t269[j] as u64) as usize as *const u8, x21);
												t270[j] = t272;
											}
											t267 = core::mem::transmute::<[u32; 16], R<1>>(t270);
										} else {
											let t273 = splat(x21);
											t267 = i71630803d8011a34(l, lid0, t261, x19, t273);
										}
										let t274: R<1>;
										let t275 = bits(&t261);
										if t275.count_ones() <= 2 {
											let mut t276 = [0u32; 16];
											let mut t277 = t275;
											while t277 != 0 {
												let j = t277.trailing_zeros() as usize;
												t277 &= t277 - 1;
												let t278 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), x21);
												t276[j] = t278;
											}
											t274 = core::mem::transmute::<[u32; 16], R<1>>(t276);
										} else {
											let t279: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
											let t280: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
											let t281 = cat_w(lo(t279), lo(t280));
											let t282 = splat64(x0b as usize as u64) + t281;
											let t283 = cat_w(lo(t282), hi(t282));
											let t284 = splat(x21);
											t274 = i046cb95311d890c8(l, lid0, t261, t283, t284);
										}
										let t285: R<1> = R([vceqq_u32(t267[0], t274[0])]);
										x20 = R([vbslq_u32(t261[0], t285[0], x20[0])]);
										let t286: R<1> = R([vandq_u32(t261[0], live[0])]);
										let t287 = x21;
										x21 = x21.wrapping_add(1u32);
									}
									let t288: R<1> = R([vmvnq_u32(x20[0])]);
									let t289: R<1> = R([vandq_u32(t236[0], t288[0])]);
									if any(&t289) {
										t241 = R([vorrq_u32(t241[0], t289[0])]);
									}
									let t290: R<1> = R([vbicq_u32(vandq_u32(t236[0], live[0]), t241[0])]);
									if any(&t290) {
										let t291: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
										let t292: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
										let t293 = cat_w(lo(t291), lo(t292));
										let t294 = splat64(x0b as usize as u64) + t293;
										let t295 = cat_w(lo(t294), hi(t294));
										iefbd6f1376c69a03(l, lid0, t290, t295, x19);
										let t296 = ix_on(t290, t1);
										let t297 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t296, 208);
										let t298 = ix_on(t290, t1);
										let t299 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t298, 208);
										let t300: R<1> = R([vsubq_u32(t297[0], t299[0])]);
										x16 = R([vbslq_u32(t290[0], t300[0], x16[0])]);
									}
									let t301: R<1> = R([vandq_u32(t236[0], live[0])]);
									let t302 = x17;
									x17 = x17.wrapping_add(1u32);
								}
								let t303: R<1> = R([vceqq_u32(x16[0], t4[0])]);
								let t304 = ix_on(t229, t1);
								let t305 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t304, 208);
								let t306 = splat(1u32);
								let t307: R<1> = R([vceqq_u32(t305[0], t306[0])]);
								let t308: R<1> = R([vandq_u32(t303[0], t307[0])]);
								let t309 = ix_on(t229, t10);
								let t310 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t309, 80);
								let t311 = ne64(t310, splat64(0u64));
								let t312: R<1> = R([vandq_u32(t308[0], t311[0])]);
								let t313 = ix_on(t229, t10);
								let t314 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t313, 80);
								let t315 = splat(2u32);
								let t316: R<1> = R([vcneq_u32(t314[0], t315[0])]);
								let t317: R<1> = R([vandq_u32(t312[0], t316[0])]);
								let t318: R<1> = R([vandq_u32(t229[0], t317[0])]);
								if any(&t318) {
									let t319 = ix_on(t318, t10);
									let t320 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t319, 80);
									let t321: R<1>;
									let t322 = bits(&t318);
									if t322.count_ones() <= 2 {
										let mut t323 = [0u32; 16];
										let mut t324 = t322;
										while t324 != 0 {
											let j = t324.trailing_zeros() as usize;
											t324 &= t324 - 1;
											let t325 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
											t323[j] = t325;
										}
										t321 = core::mem::transmute::<[u32; 16], R<1>>(t323);
									} else {
										let t326: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
										let t327: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
										let t328 = cat_w(lo(t326), lo(t327));
										let t329 = splat64(x0b as usize as u64) + t328;
										let t330 = cat_w(lo(t329), hi(t329));
										t321 = i046cb95311d890c8(l, lid0, t318, t330, t0);
									}
									let t331: R<2>;
									let t332 = bits(&t318);
									if t332.count_ones() <= 2 {
										let t333 = core::mem::transmute::<R<2>, [u32; 32]>(t320);
										let t334 = core::mem::transmute::<R<1>, [u32; 16]>(t321);
										let mut t335 = [0u32; 32];
										let mut t336 = t332;
										while t336 != 0 {
											let j = t336.trailing_zeros() as usize;
											t336 &= t336 - 1;
											let t337 = i82c196956b6d4d35(l, lid0, splat(u32::MAX), ((t333[16 + j] as u64) << 32 | t333[j] as u64) as usize as *const u8, t334[j]);
											let t338: u64 = t337 as usize as u64;
											t335[j] = t338 as u32;
											t335[16 + j] = (t338 >> 32) as u32;
										}
										t331 = core::mem::transmute::<[u32; 32], R<2>>(t335);
									} else {
										t331 = i227c51ba3514b5aa(l, lid0, t318, t320, t321);
									}
									x22 = t331;
									let t339 = addrs_w(x22, t318);
									let t340 = ne64(x22, splat64(0u64));
									let t341: R<1> = R([vandq_u32(t318[0], t340[0])]);
									if any(&t341) {
										let t342: R<2>;
										let t343 = bits(&t341);
										if t343.count_ones() <= 2 {
											let mut t344 = [0u32; 32];
											let mut t345 = t343;
											while t345 != 0 {
												let j = t345.trailing_zeros() as usize;
												t345 &= t345 - 1;
												let t346 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
												let t347: u64 = t346 as u64;
												t344[j] = t347 as u32;
												t344[16 + j] = (t347 >> 32) as u32;
											}
											t342 = core::mem::transmute::<[u32; 32], R<2>>(t344);
										} else {
											let t348: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
											let t349: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
											let t350 = cat_w(lo(t348), lo(t349));
											let t351 = splat64(x0b as usize as u64) + t350;
											let t352 = cat_w(lo(t351), hi(t351));
											t342 = ib7ea59d01a9d09cb(l, lid0, t341, t352, 0u32);
										}
										let t353 = icba029c2629288b7(l, lid0, t341, x22, t342);
										let t354 = ix_on(t341, t10);
										let t355 = ld_u32((t353.as_ptr() as *const u8) as *const u8, t354, 8);
										x23_0 = R([vbslq_u32(t341[0], t355[0], x23_0[0])]);
										let t356 = ix_on(t341, t10);
										let t357 = ld_u32((t353.as_ptr() as *const u8).wrapping_add(4) as *const u8, t356, 8);
										x23_4 = R([vbslq_u32(t341[0], t357[0], x23_4[0])]);
										let t358: R<1> = R([vsubq_u32(x23_4[0], x23_0[0])]);
										x16 = R([vbslq_u32(t341[0], t358[0], x16[0])]);
									}
								}
								x24 = 0u32;
								let t359: R<1>;
								let t360 = bits(&t229);
								if t360.count_ones() <= 2 {
									let mut t361 = [0u32; 16];
									let mut t362 = t360;
									while t362 != 0 {
										let j = t362.trailing_zeros() as usize;
										t362 &= t362 - 1;
										let t363: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t364 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t363);
										t361[j] = t364;
									}
									t359 = core::mem::transmute::<[u32; 16], R<1>>(t361);
								} else {
									t359 = i1d154bedb7f4de09(l, lid0, t229, t9.as_ptr() as *const u8, 0u32);
								}
								x25 = t359;
								let mut t365 = t229;
								loop {
									let t366 = splat(x24);
									let t367: R<1> = R([vcltq_u32(t366[0], x25[0])]);
									let t368: R<1> = R([vceqq_u32(x16[0], t4[0])]);
									let t369: R<1> = R([vandq_u32(t367[0], t368[0])]);
									t365 = R([vandq_u32(t365[0], t369[0])]);
									if !any(&t365) { break; }
									let mut t370 = Z1;
									let t371: R<2>;
									let t372 = bits(&t365);
									if t372.count_ones() <= 2 {
										let mut t373 = [0u32; 32];
										let mut t374 = t372;
										while t374 != 0 {
											let j = t374.trailing_zeros() as usize;
											t374 &= t374 - 1;
											let t375: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t376 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t375, x24);
											let t377: u64 = t376 as usize as u64;
											t373[j] = t377 as u32;
											t373[16 + j] = (t377 >> 32) as u32;
										}
										t371 = core::mem::transmute::<[u32; 32], R<2>>(t373);
									} else {
										t371 = i8c672693af5a6bcf(l, lid0, t365, t9.as_ptr() as *const u8, 0u32, x24);
									}
									x26 = t371;
									let t378 = addrs_w(x26, t365);
									let t379 = x26 + splat64(4u64);
									let t380: [usize; 16] = core::array::from_fn(|j| t378[j].wrapping_add(4u64 as u64 as usize));
									let t381 = ldj_u32(|j| (t380[j] as *const u8) as *const u8);
									let t382: R<1> = R([vceqq_u32(t381[0], t0[0])]);
									let t383 = x26 + splat64(0u64);
									let t384: [usize; 16] = core::array::from_fn(|j| t378[j].wrapping_add(0u64 as u64 as usize));
									let t385 = ldj_u32(|j| (t384[j] as *const u8) as *const u8);
									let t386 = ix_on(t365, t1);
									let t387 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t386, 208);
									let t388: R<1> = R([vceqq_u32(t385[0], t387[0])]);
									x27 = R([vandq_u32(t382[0], t388[0])]);
									x28 = 0u32;
									let mut t389 = t365;
									loop {
										let t390 = ix_on(t389, t1);
										let t391 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t390, 208);
										let t392 = splat(x28);
										let t393: R<1> = R([vcltq_u32(t392[0], t391[0])]);
										let t394: R<1> = R([vandq_u32(t393[0], x27[0])]);
										t389 = R([vandq_u32(t389[0], t394[0])]);
										if !any(&t389) { break; }
										let t395: R<1>;
										let t396 = bits(&t389);
										if t396.count_ones() <= 2 {
											let t397 = core::mem::transmute::<R<2>, [u32; 32]>(x26);
											let mut t398 = [0u32; 16];
											let mut t399 = t396;
											while t399 != 0 {
												let j = t399.trailing_zeros() as usize;
												t399 &= t399 - 1;
												let t400 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t397[16 + j] as u64) << 32 | t397[j] as u64) as usize as *const u8, x28);
												t398[j] = t400;
											}
											t395 = core::mem::transmute::<[u32; 16], R<1>>(t398);
										} else {
											let t401 = splat(x28);
											t395 = i71630803d8011a34(l, lid0, t389, x26, t401);
										}
										let t402: R<1>;
										let t403 = bits(&t389);
										if t403.count_ones() <= 2 {
											let mut t404 = [0u32; 16];
											let mut t405 = t403;
											while t405 != 0 {
												let j = t405.trailing_zeros() as usize;
												t405 &= t405 - 1;
												let t406 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), x28);
												t404[j] = t406;
											}
											t402 = core::mem::transmute::<[u32; 16], R<1>>(t404);
										} else {
											let t407: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
											let t408: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
											let t409 = cat_w(lo(t407), lo(t408));
											let t410 = splat64(x0b as usize as u64) + t409;
											let t411 = cat_w(lo(t410), hi(t410));
											let t412 = splat(x28);
											t402 = i046cb95311d890c8(l, lid0, t389, t411, t412);
										}
										let t413: R<1> = R([vceqq_u32(t395[0], t402[0])]);
										x27 = R([vbslq_u32(t389[0], t413[0], x27[0])]);
										let t414: R<1> = R([vandq_u32(t389[0], live[0])]);
										let t415 = x28;
										x28 = x28.wrapping_add(1u32);
									}
									let t416: R<1> = R([vmvnq_u32(x27[0])]);
									let t417: R<1> = R([vandq_u32(t365[0], t416[0])]);
									if any(&t417) {
										t370 = R([vorrq_u32(t370[0], t417[0])]);
									}
									let t418: R<1> = R([vbicq_u32(vandq_u32(t365[0], live[0]), t370[0])]);
									if any(&t418) {
										x29 = splat64(2611923443488327891u64);
										x30 = 0u32;
										let mut t419 = t418;
										loop {
											let t420 = ix_on(t419, t1);
											let t421 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t420, 208);
											let t422 = splat(x30);
											let t423: R<1> = R([vcltq_u32(t422[0], t421[0])]);
											t419 = R([vandq_u32(t419[0], t423[0])]);
											if !any(&t419) { break; }
											let t424 = ix_on(t419, t10);
											let t425 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t424, 80);
											let t426: R<2>;
											let t427 = bits(&t419);
											if t427.count_ones() <= 2 {
												let mut t428 = [0u32; 32];
												let mut t429 = t427;
												while t429 != 0 {
													let j = t429.trailing_zeros() as usize;
													t429 &= t429 - 1;
													let t430 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), x30);
													let t431: u64 = t430 as u64;
													t428[j] = t431 as u32;
													t428[16 + j] = (t431 >> 32) as u32;
												}
												t426 = core::mem::transmute::<[u32; 32], R<2>>(t428);
											} else {
												let t432: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
												let t433: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
												let t434 = cat_w(lo(t432), lo(t433));
												let t435 = splat64(x0b as usize as u64) + t434;
												let t436 = cat_w(lo(t435), hi(t435));
												t426 = ib7ea59d01a9d09cb(l, lid0, t419, t436, x30);
											}
											let t437: R<2>;
											let t438 = bits(&t419);
											if t438.count_ones() <= 2 {
												let t439 = core::mem::transmute::<R<2>, [u32; 32]>(t425);
												let t440 = core::mem::transmute::<R<2>, [u32; 32]>(x29);
												let t441 = core::mem::transmute::<R<2>, [u32; 32]>(t426);
												let mut t442 = [0u32; 32];
												let mut t443 = t438;
												while t443 != 0 {
													let j = t443.trailing_zeros() as usize;
													t443 &= t443 - 1;
													let t444 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), ((t439[16 + j] as u64) << 32 | t439[j] as u64) as usize as *const u8, 0u32, (t440[16 + j] as u64) << 32 | t440[j] as u64, (t441[16 + j] as u64) << 32 | t441[j] as u64);
													let t445: u64 = t444;
													t442[j] = t445 as u32;
													t442[16 + j] = (t445 >> 32) as u32;
												}
												t437 = core::mem::transmute::<[u32; 32], R<2>>(t442);
											} else {
												t437 = i9746db4fcee249a6(l, lid0, t419, t425, 0u32, x29, t426);
											}
											x29 = R(core::array::from_fn(|r| vbslq_u32(t419[0], t437[r], x29[r])));
											let t446: R<1> = R([vandq_u32(t419[0], live[0])]);
											let t447 = x30;
											x30 = x30.wrapping_add(1u32);
										}
										let t448 = ix_on(t418, t10);
										let t449 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t448, 80);
										let t450: R<2>;
										let t451 = bits(&t418);
										if t451.count_ones() <= 2 {
											let t452 = core::mem::transmute::<R<2>, [u32; 32]>(t449);
											let t453 = core::mem::transmute::<R<2>, [u32; 32]>(x29);
											let mut t454 = [0u32; 32];
											let mut t455 = t451;
											while t455 != 0 {
												let j = t455.trailing_zeros() as usize;
												t455 &= t455 - 1;
												let t456 = i3d892b08e7df27b8(l, lid0, splat(u32::MAX), ((t452[16 + j] as u64) << 32 | t452[j] as u64) as usize as *const u8, 0u32, x24, (t453[16 + j] as u64) << 32 | t453[j] as u64);
												let t457: u64 = t456;
												t454[j] = t457 as u32;
												t454[16 + j] = (t457 >> 32) as u32;
											}
											t450 = core::mem::transmute::<[u32; 32], R<2>>(t454);
										} else {
											t450 = ic27d7adb93d375ca(l, lid0, t418, t449, 0u32, x24, x29);
										}
										let t458: R<1> = R([t450[0]]);
										x16 = R([vbslq_u32(t418[0], t458[0], x16[0])]);
									}
									let t459: R<1> = R([vandq_u32(t365[0], live[0])]);
									let t460 = x24;
									x24 = x24.wrapping_add(1u32);
								}
								let t461: R<1> = R([vceqq_u32(x16[0], t4[0])]);
								let mut t462 = Z1;
								let t463: R<1> = R([vandq_u32(t229[0], t461[0])]);
								let t464: R<1> = R([vbicq_u32(t229[0], t461[0])]);
								{
									t462 = R([vbslq_u32(t463[0], x5[0], t462[0])]);
								}
								{
									t462 = R([vbslq_u32(t464[0], x16[0], t462[0])]);
								}
								let t465: R<1> = R([vaddq_u32(x1[0], t462[0])]);
								x1 = R([vbslq_u32(t229[0], t465[0], x1[0])]);
							}
						}
					}
				}
			}
		}
		let t466: R<1> = R([vandq_u32(t3[0], live[0])]);
	}
	res = x1;
	return res;
}

/// `clif_f16_width`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52e2ee69e4207cd0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 31], x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i6aeccbcff03dc744(l, lid0, live, x0, &mut (*x1), 16u32);
	let t1: R<1> = R([vshlq_u32(t0[0], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x2) & 31) as i32)))]);
	let t2 = splat(15u32);
	res = R([vandq_u32(t1[0], t2[0])]);
	return res;
}

/// `wv_put`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i530c0a62a65041a1(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>, x3: R<1>, x4: R<1>, x5: R<1>, x6: R<1>) {
	let mut x9: u32 = 0;
	let [mut x7, mut x8] = [Z1; 2];
	let mut live = k;
	if !any(&live) { return; }
	x7 = if5adf496533b22be(l, lid0, live, x0);
	let t0 = Z1;
	x8 = i5eb6b67aede8ef98(l, lid0, live, x2, x3, t0);
	x9 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x9);
		let t3: R<1> = R([vcltq_u32(t2[0], x7[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let t4: R<1>;
		if ((x9) == (3u32)) {
			t4 = t0;
		} else {
			let t5: R<1>;
			let t6 = bits(&t1);
			if t6.count_ones() <= 2 {
				let t7 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let t8 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t9 = [0u32; 16];
				let mut t10 = t6;
				while t10 != 0 {
					let j = t10.trailing_zeros() as usize;
					t10 &= t10 - 1;
					let t11 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t7[16 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, t8[j], x9);
					t9[j] = t11;
				}
				t5 = core::mem::transmute::<[u32; 16], R<1>>(t9);
			} else {
				let t12 = splat(x9);
				t5 = i5eb6b67aede8ef98(l, lid0, t1, x0, x1, t12);
			}
			let t13: R<1> = R([t5[0]]);
			let t14 = x0 + cat_w(t13, Z1);
			t4 = lda_u32(t14, t1);
		}
		let t15 = splat(4u32.wrapping_mul(x9));
		let t16: R<1> = R([vaddq_u32(x8[0], t15[0])]);
		let t17: R<1> = R([t16[0]]);
		let t18 = x2 + cat_w(t17, Z1);
		sta_u32(t18, t1, t4);
		let t19: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t20 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t21 = splat(2u32);
	let t22 = i5eb6b67aede8ef98(l, lid0, live, x0, x1, t21);
	let t23: R<1> = R([t22[0]]);
	let t24 = x0 + cat_w(t23, Z1);
	let t25 = lda_u32(t24, live);
	let t26: R<1> = R([vmulq_u32(t25[0], x4[0])]);
	let t27 = splat(8u32);
	let t28: R<1> = R([vaddq_u32(x8[0], t27[0])]);
	let t29: R<1> = R([t28[0]]);
	let t30 = x2 + cat_w(t29, Z1);
	sta_u32(t30, live, t26);
	let t31 = splat(4294967295u32);
	let t32: R<1> = R([vcneq_u32(x5[0], t31[0])]);
	let t33: R<1> = R([vandq_u32(live[0], t32[0])]);
	{
		let t34 = splat(4u32);
		let t35: R<1> = R([vaddq_u32(t34[0], x5[0])]);
		let t36: R<1> = R([vmulq_u32(t34[0], t35[0])]);
		let t37: R<1> = R([vaddq_u32(x8[0], t36[0])]);
		let t38: R<1> = R([t37[0]]);
		let t39 = x2 + cat_w(t38, Z1);
		sta_u32(t39, t33, x6);
	}
}

/// `consolidate_ranges_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `atoms_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53284a6378676c6b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> [[u8; 16]; 16] {
	let mut x1_12: u32 = 0;
	let mut x1_8 = Z1;
	let mut x1_0 = Z2;
	let mut live = k;
	let mut res: [[u8; 16]; 16] = [[0u8; 16]; 16];
	if !any(&live) { return res; }
	x1_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x1_0, live);
	x1_8 = Z1;
	x1_12 = 0u32;
	x1_0 = x0;
	let t1 = addrs_w(x1_0, live);
	let t2 = x0 + splat64(40u64);
	x1_8 = lda_u32(t2, live);
	let mut t3 = [[0u8; 16]; 16];
	let t4 = core::mem::transmute::<R<2>, [u32; 32]>(x1_0);
	let t5 = core::mem::transmute::<R<1>, [u32; 16]>(x1_8);
	for j in 0..16 { (t3[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t4[16 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8); (t3[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t5[j]); (t3[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12); }
	for j in 0..16 { { res[j] = (((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `ix_place`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i535bb6417b0d200d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>, x3: R<1>, x4: R<1>, x5: R<1>) -> R<1> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z1; 10];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	x6 = R([vmulq_u32(x4[0], t0[0])]);
	let mut t1x = [0u32; 16];
	let mut t1y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t1x.as_mut_ptr().add(16 * r), x5[r]); vst1q_u32(t1y.as_mut_ptr().add(16 * r), x6[r]); }
	for j in 0..16 { t1x[j] = (t1x[j] as u32).checked_div(t1y[j] as u32).unwrap_or(0) as u32; }
	let t2: R<1> = R([vld1q_u32(t1x.as_ptr().add(0))]);
	x7 = R([vmulq_u32(t2[0], x6[0])]);
	let mut t3x = [0u32; 16];
	let mut t3y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t3x.as_mut_ptr().add(16 * r), x5[r]); vst1q_u32(t3y.as_mut_ptr().add(16 * r), x4[r]); }
	for j in 0..16 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	let t4: R<1> = R([vld1q_u32(t3x.as_ptr().add(0))]);
	x8 = R([vmulq_u32(t4[0], x4[0])]);
	let t5 = splat(4u32);
	let t6: R<1> = R([vmulq_u32(t5[0], x5[0])]);
	let t7: R<1> = R([vaddq_u32(x2[0], t6[0])]);
	let t8: R<1> = R([t7[0]]);
	let t9 = x1 + cat_w(t8, Z1);
	x9 = lda_u32(t9, live);
	let t10: R<1> = R([vsubq_u32(x5[0], x8[0])]);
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
				let t32: R<1> = R([vmulq_u32(t5[0], x15[0])]);
				let t33: R<1> = R([vaddq_u32(x2[0], t32[0])]);
				let t34: R<1> = R([t33[0]]);
				let t35 = x1 + cat_w(t34, Z1);
				let t36 = lda_u32(t35, t29);
				let t37 = i03b9a7b9f57d6101(l, lid0, t29, x0b, x0i, t36, x9);
				let t38: R<1> = R([vandq_u32(t29[0], t37[0])]);
				{
					let t39 = splat(1u32);
					let t40: R<1> = R([vaddq_u32(x15[0], t39[0])]);
					x13 = R([vbslq_u32(t38[0], t40[0], x13[0])]);
				}
				let t41: R<1> = R([vbicq_u32(t29[0], t37[0])]);
				{
					x14 = R([vbslq_u32(t41[0], x15[0], x14[0])]);
				}
			}
			let t42: R<1> = R([vsubq_u32(x13[0], x12[0])]);
			let t43: R<1> = R([vaddq_u32(x10[0], t42[0])]);
			x10 = R([vbslq_u32(t22[0], t43[0], x10[0])]);
		}
		let t44: R<1> = R([vandq_u32(t17[0], live[0])]);
		let t45: R<1> = R([vaddq_u32(x12[0], x4[0])]);
		x12 = R([vbslq_u32(t44[0], t45[0], x12[0])]);
	}
	res = x10;
	return res;
}

/// `src_item`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5380c7fee77a8b27(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, mut x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> [[u8; 80]; 16] {
	let mut x4 = [[0u8; 80]; 16];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 16] = [[0u8; 80]; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t3, 120);
	let t5 = i134db8613b1ab0de(l, lid0, live, t2, t4);
	let t6 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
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
			let mut t16 = [0u32; 16];
			let mut t17 = t15;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t19 = iee711960cdf35c4e(l, lid0, splat(u32::MAX), t18);
				t16[j] = t19;
			}
			t14 = core::mem::transmute::<[u32; 16], R<1>>(t16);
		} else {
			t14 = i80798cef8da89bec(l, lid0, t7, x4.as_mut_ptr() as *const u8, 0u32);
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
					let t38 = core::mem::transmute::<R<2>, [u32; 32]>(t35);
					let mut t39 = [0u32; 16];
					let mut t40 = t37;
					while t40 != 0 {
						let j = t40.trailing_zeros() as usize;
						t40 &= t40 - 1;
						let t41 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t38[16 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8);
						t39[j] = t41;
					}
					t36 = core::mem::transmute::<[u32; 16], R<1>>(t39);
				} else {
					t36 = i802454d4e888592b(l, lid0, t30, t35);
				}
				let t42: R<1> = R([vaddq_u32(t36[0], x1[0])]);
				let t43: R<1> = R([vsubq_u32(t42[0], x6[0])]);
				let t44: R<2>;
				let t45 = bits(&t30);
				if t45.count_ones() <= 2 {
					let t46 = core::mem::transmute::<R<2>, [u32; 32]>(t33);
					let t47 = core::mem::transmute::<R<1>, [u32; 16]>(t43);
					let mut t48 = [0u32; 32];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t46[16 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], 1u32);
						t48[j] = vgetq_lane_u32::<0>(t50[0]);
						t48[16 + j] = vgetq_lane_u32::<0>(t50[1]);
					}
					t44 = core::mem::transmute::<[u32; 32], R<2>>(t48);
				} else {
					let t51 = splat(1u32);
					t44 = ifcc406ae282bdf4e(l, lid0, t30, t33, t43, t51);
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
			let t56 = core::mem::transmute::<R<1>, [u32; 16]>(t27);
			for j in 0..16 { if t56[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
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
			let t63 = i134db8613b1ab0de(l, lid0, t57, t60, t62);
			let t64 = core::mem::transmute::<R<1>, [u32; 16]>(t57);
			for j in 0..16 { if t64[j] != 0 { core::ptr::copy(((t63.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t65: R<1> = R([vandq_u32(t7[0], live[0])]);
		let t66 = x5;
		x5 = x5.wrapping_add(1u32);
		t7 = R([vandq_u32(t7[0], live[0])]);
	}
	res
}

/// `own_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53a66157b2824fb0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
    let a0: bool = (x0.wrapping_add(24usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(20usize) as *const u32).read_unaligned();
    let a3: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a4: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if a0 {
		let t1 = splat(4u32);
		let t2: R<1> = R([vmulq_u32(t1[0], x1[0])]);
		let t3 = splat(a2);
		let t4: R<1> = R([vaddq_u32(t3[0], t2[0])]);
		let t5 = ix_on(live, t4);
		let t6 = ld_u32(a1 as *const u8, t5, 1);
		t0 = ia6d7b110a0afa03b(l, lid0, live, x0.wrapping_add(32usize), t6, x2);
	} else {
		let t7 = splat64(a3 as usize as u64);
		let t8 = splat(a4);
		t0 = ic3bf9e2590c16834(l, lid0, live, t7, t8, x1, x2);
	}
	res = t0;
	return res;
}

/// `own_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53f84efd37c87b54(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3b: *const u8, x3i: u32, x4: R<1>) -> R<1> {
	let mut x7: u32 = 0;
	let mut x6 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ice2c97a2e3df69ac(l, lid0, live, x3b, x3i, x4);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x5 = i4098d356b0a3da14(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5: R<1> = R([vcneq_u32(x6[0], x2[0])]);
			t4 = R([vandq_u32(t4[0], t5[0])]);
			if !any(&t4) { break; }
			let t6 = i134db8613b1ab0de(l, lid0, t4, x0, x6);
			let t7 = i053493da2f9885b8(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3b, x3i, x5, x4);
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

/// `src_item`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i54272caaafb65eb7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, mut x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> [[u8; 80]; 16] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut x4 = [0u8; 80];
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = Z1;
	let mut live = k;
	let mut res: [[u8; 80]; 16] = [[0u8; 80]; 16];
	if !any(&live) { return res; }
	let t0 = iccf92246b536d40a(l, lid0, live, a0, a1);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 80); }
	x5 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(if true { u32::MAX } else { 0 });
		t1 = R([vandq_u32(t1[0], t2[0])]);
		if !any(&t1) { break; }
		x6 = ((x4.as_mut_ptr() as *const u8).wrapping_add(48usize) as *const u32).read_unaligned().wrapping_sub(((x4.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
		let t3: R<1>;
		let t4 = bits(&t1);
		if t4.count_ones() <= 2 {
			let mut t5 = [0u32; 16];
			let mut t6 = t4;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = iee711960cdf35c4e(l, lid0, splat(u32::MAX), x4.as_mut_ptr() as *const u8);
				t5[j] = t7;
			}
			t3 = core::mem::transmute::<[u32; 16], R<1>>(t5);
		} else {
			let t8 = iee711960cdf35c4e(l, lid0, t1, x4.as_mut_ptr() as *const u8);
			t3 = splat(t8);
		}
		x7 = t3;
		let t9 = splat(x6);
		let t10: R<1> = R([vaddq_u32(t9[0], x7[0])]);
		let t11: R<1> = R([vcltq_u32(x1[0], t10[0])]);
		let t12 = splat(if x5.wrapping_add(1u32) == a2 { u32::MAX } else { 0 });
		let t13: R<1> = R([vorrq_u32(t11[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(t1[0], t13[0])]);
		if any(&t14) {
			let t15 = splat(x6);
			let t16: R<1> = R([vcgeq_u32(x1[0], t15[0])]);
			(*x3) = R([vbslq_u32(t14[0], t16[0], (*x3)[0])]);
			let mut t17 = Z1;
			let t18: R<1> = R([vandq_u32(t14[0], (*x3)[0])]);
			let t19: R<1> = R([vbicq_u32(t14[0], (*x3)[0])]);
			if any(&t18) {
				let t20: R<1>;
				let t21 = bits(&t18);
				if t21.count_ones() <= 2 {
					let mut t22 = [0u32; 16];
					let mut t23 = t21;
					while t23 != 0 {
						let j = t23.trailing_zeros() as usize;
						t23 &= t23 - 1;
						let t24: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
						let t25 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), t24);
						t22[j] = t25;
					}
					t20 = core::mem::transmute::<[u32; 16], R<1>>(t22);
				} else {
					let t26: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
					let t27 = ie713fe6cb41d6eb5(l, lid0, t18, t26);
					t20 = splat(t27);
				}
				let t28: R<1> = R([vaddq_u32(t20[0], x1[0])]);
				let t29 = splat(x6);
				let t30: R<1> = R([vsubq_u32(t28[0], t29[0])]);
				let t31: R<2>;
				let t32 = bits(&t18);
				if t32.count_ones() <= 2 {
					let t33 = core::mem::transmute::<R<1>, [u32; 16]>(t30);
					let mut t34 = [0u32; 32];
					let mut t35 = t32;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						let t36: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
						let t37 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), t36, t33[j], 1u32);
						t34[j] = vgetq_lane_u32::<0>(t37[0]);
						t34[16 + j] = vgetq_lane_u32::<0>(t37[1]);
					}
					t31 = core::mem::transmute::<[u32; 32], R<2>>(t34);
				} else {
					let t38: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
					let t39 = splat64(t38 as usize as u64);
					let t40 = splat(1u32);
					t31 = ifcc406ae282bdf4e(l, lid0, t18, t39, t30, t40);
				}
				let t41: R<1> = R([t31[0]]);
				t17 = R([vbslq_u32(t18[0], t41[0], t17[0])]);
			}
			{
				let t42 = splat(((x4.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
				let t43: R<1> = R([vaddq_u32(t42[0], x1[0])]);
				t17 = R([vbslq_u32(t19[0], t43[0], t17[0])]);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t14[0], t17[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			let t44 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
			for j in 0..16 { if t44[j] != 0 { res[j] = ((x4.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		let t45: R<1> = R([vandq_u32(t1[0], live[0])]);
		if any(&t45) {
			let t46 = splat(x6);
			let t47: R<1> = R([vaddq_u32(t46[0], x7[0])]);
			x1 = R([vsubq_u32(x1[0], t47[0])]);
			let t48 = iccf92246b536d40a(l, lid0, t45, a0, ((x4.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
			if any(&t45) { core::ptr::copy(t48.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 80); }
		}
		let t49: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t50 = x5;
		x5 = x5.wrapping_add(1u32);
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	res
}

/// `wave_semi_scan_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i54662df8e3d0077d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: *const u8 = core::ptr::null();
	let mut x24: *const u8 = core::ptr::null();
	let mut x25: *const u8 = core::ptr::null();
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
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
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i6c8e98bfafafbb28(l, lid0, live, x12);
		x14 = 0u32;
		x15 = 0u32;
		x16 = 0u32;
		x17 = i0062eac0917f9572(l, lid0, live, x11);
		x18 = (arg2 as *const u32).read_unaligned();
		x19 = 0u32;
		't11: loop {
			if !(x19 < x13) { break; }
			't12: {
				let t13 = ida1ddee9d697f8f3(l, lid0, live, x12, x19, 3u32);
				x20 = (x12.wrapping_add((t13 as u64) as usize) as *const u32).read_unaligned();
				if (((x20).wrapping_shr((28u32) as u32)) != (3u32)) {
					break 't12;
				}
				let t14 = i6f91336f2336839a(l, lid0, live, x11, x12, x19, x18);
				if t14 {
					x15 = x15.wrapping_add(x20 & 268435455u32);
				} else {
					x14 = x14.wrapping_add(x20 & 268435455u32);
					let t15 = x16;
					x16 = x16.wrapping_add(1u32);
				}
			}
			let t16 = x19;
			x19 = x19.wrapping_add(1u32);
		}
		let t17: u32;
		if (((arg2.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
			t17 = 0u32;
		} else {
			let t18 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t17 = i6c8e98bfafafbb28(l, lid0, live, t18);
		}
		x21 = t17;
		let t19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x22 = i6c8e98bfafafbb28(l, lid0, live, t19);
		let t20: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x17).wrapping_mul(x21.wrapping_add(x14))) as u64;
		let t21 = i13d2d51d43a9d28e(l, lid0, live, arg5, 4u32, t20);
		if !(t21) {
			return;
		}
		let t22: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x17).wrapping_mul(x22.wrapping_add(x15))) as u64;
		let t23 = i13d2d51d43a9d28e(l, lid0, live, arg5, 7u32, t22);
		if !(t23) {
			return;
		}
		let t24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(17u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i4de660a89ca89e3f(l, lid0, live, x11, x12, t24, x13, x18, 3u32);
		x23 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x26 = x21;
		x27 = x22;
		x28 = 0u32;
		't25: loop {
			if !(x28 < x13) { break; }
			't26: {
				let t27 = ida1ddee9d697f8f3(l, lid0, live, x12, x28, 3u32);
				x29 = (x12.wrapping_add((t27 as u64) as usize) as *const u32).read_unaligned();
				if (((x29).wrapping_shr((28u32) as u32)) != (3u32)) {
					break 't26;
				}
				let t28 = i6f91336f2336839a(l, lid0, live, x11, x12, x28, x18);
				if t28 {
					let t29 = ida1ddee9d697f8f3(l, lid0, live, x12, x28, 3u32);
					(x12.wrapping_add((t29 as u64) as usize) as *mut u32).write_unaligned(805306368u32 | x27);
					x27 = x27.wrapping_add(x29 & 268435455u32);
				} else {
					let t30 = ida1ddee9d697f8f3(l, lid0, live, x12, x28, 3u32);
					(x12.wrapping_add((t30 as u64) as usize) as *mut u32).write_unaligned(805306368u32 | x26);
					x26 = x26.wrapping_add(x29 & 268435455u32);
				}
			}
			let t31 = x28;
			x28 = x28.wrapping_add(1u32);
		}
		(x23.wrapping_add(320usize) as *mut u32).write_unaligned(x26);
		(x23.wrapping_add(324usize) as *mut u32).write_unaligned(x17);
		(x24.wrapping_add(320usize) as *mut u32).write_unaligned(x27);
		(x24.wrapping_add(324usize) as *mut u32).write_unaligned(x17);
		let mut t32: bool = 3u32 == 1u32;
		if !t32 {
			t32 = 3u32 == 2u32;
		}
		let mut t33: bool = t32;
		if !t33 {
			t33 = 3u32 == 3u32;
		}
		if t33 {
			(x25.wrapping_add(336usize) as *mut u64).write_unaligned((x25.wrapping_add(336usize) as *const u64).read_unaligned().wrapping_add(x16 as u64));
		}
	}
}

/// `k0_term`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i548dc8ed27a3044b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>, x3: &mut R<1>) -> R<1> {
	let mut x4 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(288))]);
	let t2: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(288))]);
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	x4 = i35bdedd5006cfd63(l, lid0, live, t5, x2);
	let t6 = splat(42u32);
	let t7: R<1> = R([vceqq_u32(x4[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	if any(&t8) {
		let t9 = ix_on(t8, t0);
		let t10 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t9, 288);
		let t11: R<2>;
		let t12 = bits(&t8);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t14 = [0u32; 32];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = icd45087a90455ab4(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t13[j]);
				let t17: u64 = t16 as u64;
				t14[j] = t17 as u32;
				t14[16 + j] = (t17 >> 32) as u32;
			}
			t11 = core::mem::transmute::<[u32; 32], R<2>>(t14);
		} else {
			let t18: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(288))]);
			let t19: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(288))]);
			let t20 = cat_w(lo(t18), lo(t19));
			let t21 = splat64(x0b as usize as u64) + t20;
			let t22 = cat_w(lo(t21), hi(t21));
			t11 = i2e36442fbb214c05(l, lid0, t8, t22, x2);
		}
		let t23 = cat_w(lo(x2), Z1);
		let t24 = splat64(0i64 as u64);
		i62d8f00039284d42(l, lid0, t8, x1b, x1i, 3u32, t10, t23, t11, t24, t24, t24);
	}
	let t25: R<1> = R([vbicq_u32(live[0], t7[0])]);
	if any(&t25) {
		let t26 = splat(46u32);
		let t27: R<1> = R([vceqq_u32(x4[0], t26[0])]);
		let t28: R<1> = R([vandq_u32(t25[0], t27[0])]);
		if any(&t28) {
			let t29: R<1>;
			let t30 = bits(&t28);
			if t30.count_ones() <= 2 {
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t32 = [0u32; 16];
				let mut t33 = t30;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = i32bf6400d51ced76(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t31[j]);
					t32[j] = t34;
				}
				t29 = core::mem::transmute::<[u32; 16], R<1>>(t32);
			} else {
				let t35: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(288))]);
				let t36: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(288))]);
				let t37 = cat_w(lo(t35), lo(t36));
				let t38 = splat64(x0b as usize as u64) + t37;
				let t39 = cat_w(lo(t38), hi(t38));
				t29 = ib6ac208a007de605(l, lid0, t28, t39, x2);
			}
			let t40 = Z1;
			let t41: R<1> = R([vceqq_u32(t29[0], t40[0])]);
			let t42: R<1> = R([vandq_u32(t28[0], t41[0])]);
			if any(&t42) {
				let mut t43 = t42;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t43[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
					res = R([vbslq_u32(t43[0], t40[0], res[0])]);
					live = R([vbicq_u32(live[0], t43[0])]);
					t43 = R([vandq_u32(t43[0], live[0])]);
					if any(&t43) {
						let t44 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t43 = R([vandq_u32(t43[0], t44[0])]);
					}
					if !any(&t43) { break; }
				}
			}
			let t45: R<1> = R([vandq_u32(t28[0], live[0])]);
			if any(&t45) {
				let t46 = ix_on(t45, t0);
				let t47 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t46, 288);
				let t48: R<1>;
				let t49 = bits(&t45);
				if t49.count_ones() <= 2 {
					let t50 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t51 = [0u32; 16];
					let mut t52 = t49;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = i32bf6400d51ced76(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t50[j]);
						t51[j] = t53;
					}
					t48 = core::mem::transmute::<[u32; 16], R<1>>(t51);
				} else {
					let t54: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(288))]);
					let t55: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(288))]);
					let t56 = cat_w(lo(t54), lo(t55));
					let t57 = splat64(x0b as usize as u64) + t56;
					let t58 = cat_w(lo(t57), hi(t57));
					t48 = ib6ac208a007de605(l, lid0, t45, t58, x2);
				}
				let t59 = cat_w(lo(x2), Z1);
				let t60 = cat_w(lo(t48), Z1);
				let t61 = splat64(0i64 as u64);
				i62d8f00039284d42(l, lid0, t45, x1b, x1i, 4u32, t47, t59, t60, t61, t61, t61);
			}
		}
		let t62: R<1> = R([vbicq_u32(t25[0], t27[0])]);
		if any(&t62) {
			let t63 = splat(44u32);
			let t64: R<1> = R([vceqq_u32(x4[0], t63[0])]);
			let t65: R<1> = R([vandq_u32(t62[0], t64[0])]);
			if any(&t65) {
				let t66: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(288))]);
				let t67: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(288))]);
				let t68 = cat_w(lo(t66), lo(t67));
				let t69 = splat64(x0b as usize as u64) + t68;
				let t70 = cat_w(lo(t69), hi(t69));
				let t71 = ic49c27649fa5046c(l, lid0, t65, t70, x2, &mut x5);
				let t72: R<1> = R([vmvnq_u32(t71[0])]);
				let t73: R<1> = R([vandq_u32(t65[0], t72[0])]);
				if any(&t73) {
					let mut t74 = t73;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t74[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
						let t75 = splat(1u32);
						res = R([vbslq_u32(t74[0], t75[0], res[0])]);
						live = R([vbicq_u32(live[0], t74[0])]);
						t74 = R([vandq_u32(t74[0], live[0])]);
						if any(&t74) {
							let t76 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t74 = R([vandq_u32(t74[0], t76[0])]);
						}
						if !any(&t74) { break; }
					}
				}
				let t77: R<1> = R([vandq_u32(t65[0], live[0])]);
				if any(&t77) {
					let t78 = ix_on(t77, t0);
					let t79 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t78, 288);
					let t80 = cat_w(lo(x2), Z1);
					let t81 = splat64(0i64 as u64);
					i62d8f00039284d42(l, lid0, t77, x1b, x1i, 5u32, t79, t80, x5, t81, t81, t81);
				}
			}
			let t82: R<1> = R([vbicq_u32(t62[0], t64[0])]);
			if any(&t82) {
				let t83 = splat(43u32);
				let t84: R<1> = R([vceqq_u32(x4[0], t83[0])]);
				let t85: R<1> = R([vandq_u32(t82[0], t84[0])]);
				if any(&t85) {
					let t86 = ix_on(t85, t0);
					let t87 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t86, 288);
					let t88 = cat_w(lo(x2), Z1);
					let t89 = splat64(0i64 as u64);
					i62d8f00039284d42(l, lid0, t85, x1b, x1i, 6u32, t87, t88, t89, t89, t89, t89);
				}
				let t90: R<1> = R([vbicq_u32(t82[0], t84[0])]);
				if any(&t90) {
					let mut t91 = t90;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t91[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
						let t92 = splat(2u32);
						res = R([vbslq_u32(t91[0], t92[0], res[0])]);
						live = R([vbicq_u32(live[0], t91[0])]);
						t91 = R([vandq_u32(t91[0], live[0])]);
						if any(&t91) {
							let t93 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t91 = R([vandq_u32(t91[0], t93[0])]);
						}
						if !any(&t91) { break; }
					}
				}
			}
		}
	}
	if any(&live) {
		let t94 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t94[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `blob_find`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i549e82c984274429(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: &mut [R<2>; 4], x3: &mut [R<1>; 3]) -> R<1> {
	let mut x4 = [[0u8; 208]; 16];
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = i41ff470613f9dc09(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
	let t2 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t2[j] != 0 { core::ptr::copy(((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	x5 = i73db4e1a9f328985(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
	let mut t3 = live;
	loop {
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vcneq_u32(x5[0], t4[0])]);
		t3 = R([vandq_u32(t3[0], t5[0])]);
		if !any(&t3) { break; }
		let mut t6 = Z1;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t7 = t3;
		loop {
			let t8: R<1> = R([vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[0])]);
			t7 = R([vandq_u32(t7[0], t8[0])]);
			if !any(&t7) { break; }
			let t9 = splat(x7);
			let t10 = i35c2d45e0abb7129(l, lid0, t7, x0, x1, x5, t9);
			let t11 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t12 = eq64(t10, (*x2)[t11]);
			x6 = R([vbslq_u32(t7[0], t12[0], x6[0])]);
			let t13: R<1> = R([vandq_u32(t7[0], live[0])]);
			let t14 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t15: R<1> = R([vmvnq_u32(x6[0])]);
		let t16: R<1> = R([vandq_u32(t3[0], t15[0])]);
		if any(&t16) {
			t6 = R([vorrq_u32(t6[0], t16[0])]);
		}
		let t17: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t6[0])]);
		if any(&t17) {
			let t18 = splat(4u32);
			let t19 = i35c2d45e0abb7129(l, lid0, t17, x0, x1, x5, t18);
			let t20: R<1> = R([t19[0]]);
			(*x3)[0] = R([vbslq_u32(t17[0], t20[0], (*x3)[0][0])]);
			let t21 = splat(5u32);
			let t22 = i35c2d45e0abb7129(l, lid0, t17, x0, x1, x5, t21);
			let t23: R<1> = R([t22[0]]);
			(*x3)[1] = R([vbslq_u32(t17[0], t23[0], (*x3)[1][0])]);
			let t24 = splat(6u32);
			let t25 = i35c2d45e0abb7129(l, lid0, t17, x0, x1, x5, t24);
			let t26: R<1> = R([t25[0]]);
			(*x3)[2] = R([vbslq_u32(t17[0], t26[0], (*x3)[2][0])]);
			let t27 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t17[0], t27[0], res[0])]);
			live = R([vbicq_u32(live[0], t17[0])]);
		}
		let t28: R<1> = R([vandq_u32(t3[0], live[0])]);
		let t29 = i73db4e1a9f328985(l, lid0, t28, x4.as_mut_ptr() as *const u8, 0u32);
		x5 = R([vbslq_u32(t28[0], t29[0], x5[0])]);
		t3 = R([vandq_u32(t3[0], live[0])]);
	}
	if any(&live) {
		let t30 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t30[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_f16_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i54cd4115f7e83a6a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = ie70256970ca01312(l, lid0, live, x0, x1, x2);
	let t0 = ib237630f2c2650c3(l, lid0, live, x0, x1, x2);
	let t1 = i1ffe33dbef75b232(l, lid0, live, t0, x3);
	let t2 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t3 = lda_u32(t2, live);
	res = idac1e0f63776b4cc(l, lid0, live, t1, t3);
	return res;
}

/// `src_arity`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i54ce8d1602b191d5(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 48);
	let t3 = t2 + splat64(0u64);
	res = lda_u32(t3, live);
	return res;
}

/// `intern_made_hash_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5513368bd46e0c23(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i63ca752fdd884c65(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i63ca752fdd884c65(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `po_key_order`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i552d74c646e1f3d0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) {
	let mut x2: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x2 = 0u32;
	loop {
		if !(x2 < 64u32) { break; }
		let t0 = splat(24u32);
		let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
		let t2 = splat(x2);
		let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
		let t4 = splat((x2 as u8) as u32);
		let t5 = words1(t3);
		stj_u8(live, t4, |j| (x0 as *mut u8).add(t5[j] as usize * 1));
		let t6 = splat(88u32);
		let t7: R<1> = R([vaddq_u32(x1[0], t6[0])]);
		let t8 = splat(x2);
		let t9: R<1> = R([vaddq_u32(t7[0], t8[0])]);
		let t10 = splat(0u8 as u32);
		let t11 = words1(t9);
		stj_u8(live, t10, |j| (x0 as *mut u8).add(t11[j] as usize * 1));
		let t12 = splat(152u32);
		let t13: R<1> = R([vaddq_u32(x1[0], t12[0])]);
		let t14 = splat(4u32.wrapping_mul(x2));
		let t15: R<1> = R([vaddq_u32(t13[0], t14[0])]);
		let t16 = Z1;
		let t17 = words1(t15);
		stj_u32(live, t16, |j| (x0 as *mut u8).add(t17[j] as usize * 1));
		let t18 = x2;
		x2 = x2.wrapping_add(1u32);
	}
}


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `clif_f16_side`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib940b9b5d8b706a0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: u32, x3: R<1>) -> R<2> {
	let mut x16: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x24, mut x25, mut x26] = [Z1; 18];
	let [mut x17, mut x20, mut x21, mut x22] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	x4 = ibec2856a1e328437(l, lid0, live, x0, x1, 44u32.wrapping_add(4u32.wrapping_mul(x2)));
	x5 = ibec2856a1e328437(l, lid0, live, x0, x1, 60u32.wrapping_add(4u32.wrapping_mul(x2)));
	x6 = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(x6[0], t0[0])]);
	let t2 = id91c8f241d35c9b0(l, lid0, live, x0, x1, x5, t1, 4u32);
	x7 = R([t2[0]]);
	let t3: R<1> = R([vmulq_u32(x6[0], t0[0])]);
	let t4: R<1> = R([vaddq_u32(t3[0], t0[0])]);
	let t5 = id91c8f241d35c9b0(l, lid0, live, x0, x1, x5, t4, 4u32);
	x8 = R([t5[0]]);
	let t6 = ibec2856a1e328437(l, lid0, live, x0, x1, 4u32);
	let t7 = splat(255u32);
	let t8: R<1> = R([vaddq_u32(t6[0], t7[0])]);
	x9 = R([vshlq_u32(t8[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t9: R<1> = R([vmulq_u32(x6[0], t0[0])]);
	let t10: R<1> = R([vsubq_u32(x9[0], t9[0])]);
	x10 = idac1e0f63776b4cc(l, lid0, live, t0, t10);
	let t11: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t12 = splat(3u32);
	x11 = R([vandq_u32(t11[0], t12[0])]);
	let t13 = Z1;
	let t14: R<1> = R([vceqq_u32(x11[0], t13[0])]);
	let mut t15 = Z1;
	let t16: R<1> = R([vandq_u32(live[0], t14[0])]);
	let t17: R<1> = R([vbicq_u32(live[0], t14[0])]);
	{
		t15 = R([vbslq_u32(t16[0], t13[0], t15[0])]);
	}
	if any(&t17) {
		let t18 = splat(1u32);
		let t19: R<1> = R([vsubq_u32(x11[0], t18[0])]);
		let t20 = splat(2u32);
		let t21: R<1> = R([vmulq_u32(t20[0], t19[0])]);
		let t22: R<1> = R([vaddq_u32(x7[0], t21[0])]);
		let t23: R<1>;
		let t24 = bits(&t17);
		if t24.count_ones() <= 2 {
			let t25 = core::mem::transmute::<R<1>, [u32; 16]>(t22);
			let t26 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t27 = [0u32; 16];
			let mut t28 = t24;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = i5a8e63d4f8652547(l, lid0, splat(u32::MAX), t25[j], t26[j]);
				t27[j] = t29;
			}
			t23 = core::mem::transmute::<[u32; 16], R<1>>(t27);
		} else {
			t23 = idac1e0f63776b4cc(l, lid0, t17, t22, x8);
		}
		let t30: R<2>;
		let t31 = bits(&t17);
		if t31.count_ones() <= 2 {
			let t32 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t33 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t34 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let t35 = core::mem::transmute::<R<1>, [u32; 16]>(t23);
			let mut t36 = [0u32; 32];
			let mut t37 = t31;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = ifdf990ae77f4e02b(l, lid0, splat(u32::MAX), ((t32[16 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8, ((t33[16 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8, t34[j], t35[j], 2u32);
				let t39: u64 = t38;
				t36[j] = t39 as u32;
				t36[16 + j] = (t39 >> 32) as u32;
			}
			t30 = core::mem::transmute::<[u32; 32], R<2>>(t36);
		} else {
			t30 = id91c8f241d35c9b0(l, lid0, t17, x0, x1, x4, t23, 2u32);
		}
		let t40: R<1> = R([t30[0]]);
		t15 = R([vbslq_u32(t17[0], t40[0], t15[0])]);
	}
	x12 = t15;
	let t41 = splat(2u32);
	let t42: R<1> = R([vmulq_u32(t41[0], x11[0])]);
	let t43: R<1> = R([vaddq_u32(x7[0], t42[0])]);
	let t44 = idac1e0f63776b4cc(l, lid0, live, t43, x8);
	let t45 = id91c8f241d35c9b0(l, lid0, live, x0, x1, x4, t44, 2u32);
	x13 = R([t45[0]]);
	let t46: R<1> = R([vmulq_u32(t41[0], x10[0])]);
	x14 = R([vaddq_u32(x7[0], t46[0])]);
	x15 = R([vandq_u32(x3[0], t7[0])]);
	x16 = 9259542123273814144u64;
	let t47: R<1> = R([x15[0]]);
	x17 = cat_w(t47, Z1) * splat64(72340172838076673u64);
	x18 = x12;
	x19 = x12;
	let mut t48 = live;
	loop {
		let t49: R<1> = R([vcltq_u32(x19[0], x13[0])]);
		t48 = R([vandq_u32(t48[0], t49[0])]);
		if !any(&t48) { break; }
		let t50: R<1> = R([vaddq_u32(x14[0], x19[0])]);
		let t51: R<1>;
		let t52 = bits(&t48);
		if t52.count_ones() <= 2 {
			let t53 = core::mem::transmute::<R<1>, [u32; 16]>(t50);
			let t54 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t55 = [0u32; 16];
			let mut t56 = t52;
			while t56 != 0 {
				let j = t56.trailing_zeros() as usize;
				t56 &= t56 - 1;
				let t57 = i5a8e63d4f8652547(l, lid0, splat(u32::MAX), t53[j], t54[j]);
				t55[j] = t57;
			}
			t51 = core::mem::transmute::<[u32; 16], R<1>>(t55);
		} else {
			t51 = idac1e0f63776b4cc(l, lid0, t48, t50, x8);
		}
		let t58: R<2>;
		let t59 = bits(&t48);
		if t59.count_ones() <= 2 {
			let t60 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t61 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t62 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let t63 = core::mem::transmute::<R<1>, [u32; 16]>(t51);
			let mut t64 = [0u32; 32];
			let mut t65 = t59;
			while t65 != 0 {
				let j = t65.trailing_zeros() as usize;
				t65 &= t65 - 1;
				let t66 = ifdf990ae77f4e02b(l, lid0, splat(u32::MAX), ((t60[16 + j] as u64) << 32 | t60[j] as u64) as usize as *const u8, ((t61[16 + j] as u64) << 32 | t61[j] as u64) as usize as *const u8, t62[j], t63[j], 8u32);
				let t67: u64 = t66;
				t64[j] = t67 as u32;
				t64[16 + j] = (t67 >> 32) as u32;
			}
			t58 = core::mem::transmute::<[u32; 32], R<2>>(t64);
		} else {
			t58 = id91c8f241d35c9b0(l, lid0, t48, x0, x1, x4, t51, 8u32);
		}
		x20 = t58;
		let t68 = x20 | splat64(x16);
		let t69 = x17 & splat64(!x16);
		x21 = t68 - t69;
		let t70: R<2> = R(core::array::from_fn(|r| vmvnq_u32(x20[r])));
		let t71 = t70 & x17;
		let t72 = x20 ^ x17;
		let t73 = !t72;
		let t74 = !x21;
		let t75 = t73 & t74;
		let t76 = t71 | t75;
		x22 = splat64(x16) & t76;
		x23 = R([vsubq_u32(x13[0], x19[0])]);
		let t77 = splat(8u32);
		let t78: R<1> = R([vcgeq_u32(x23[0], t77[0])]);
		let mut t79 = Z2;
		let t80: R<1> = R([vandq_u32(t48[0], t78[0])]);
		let t81: R<1> = R([vbicq_u32(t48[0], t78[0])]);
		{
			t79 = R(core::array::from_fn(|r| vbslq_u32(t80[0], x22[r], t79[r])));
		}
		{
			let t82: R<1> = R([vmulq_u32(t77[0], x23[0])]);
			let t83: R<1> = R([t82[0]]);
			let t84 = shlv64(splat64(1u64), t83);
			let t85 = t84 - splat64(1u64);
			let t86 = x22 & t85;
			t79 = R(core::array::from_fn(|r| vbslq_u32(t81[0], t86[r], t79[r])));
		}
		let t87: R<1>;
		let t88 = bits(&t48);
		if t88.count_ones() <= 2 {
			let t89 = core::mem::transmute::<R<2>, [u32; 32]>(t79);
			let mut t90 = [0u32; 16];
			let mut t91 = t88;
			while t91 != 0 {
				let j = t91.trailing_zeros() as usize;
				t91 &= t91 - 1;
				let t92 = i810d938260f55650(l, lid0, splat(u32::MAX), (t89[16 + j] as u64) << 32 | t89[j] as u64);
				t90[j] = t92;
			}
			t87 = core::mem::transmute::<[u32; 16], R<1>>(t90);
		} else {
			t87 = i20c3911fd564d54f(l, lid0, t48, t79);
		}
		let t93: R<1> = R([vaddq_u32(x18[0], t87[0])]);
		x18 = R([vbslq_u32(t48[0], t93[0], x18[0])]);
		let t94: R<1> = R([vandq_u32(t48[0], live[0])]);
		x19 = R([vaddq_u32(x19[0], t77[0])]);
	}
	x12 = x18;
	let t95 = ibec2856a1e328437(l, lid0, live, x0, x1, 16u32);
	let t96: R<1> = R([vshlq_u32(t95[0], vnegq_s32(vdupq_n_s32(((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) & 31) as i32)))]);
	let t97 = splat(15u32);
	x24 = R([vandq_u32(t96[0], t97[0])]);
	let t98 = splat(1u32);
	let t99: R<1> = R([vsubq_u32(x10[0], t98[0])]);
	let t100: R<1> = R([vmulq_u32(t41[0], t99[0])]);
	let t101: R<1> = R([vaddq_u32(x7[0], t100[0])]);
	let t102 = idac1e0f63776b4cc(l, lid0, live, t101, x8);
	let t103 = id91c8f241d35c9b0(l, lid0, live, x0, x1, x4, t102, 2u32);
	x25 = R([t103[0]]);
	let t104: R<1> = R([vaddq_u32(x14[0], x25[0])]);
	let t105: R<1> = R([vmulq_u32(x12[0], x24[0])]);
	let t106: R<1> = R([vaddq_u32(t104[0], t105[0])]);
	x26 = idac1e0f63776b4cc(l, lid0, live, t106, x8);
	let t107 = id91c8f241d35c9b0(l, lid0, live, x0, x1, x4, x26, 8u32);
	let t108 = i021962cfc8765814(l, lid0, live, x24);
	res = t107 & t108;
	return res;
}

/// `house_hash_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib969cad30dabc045(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = id6cb6480bc2e3961(l, lid0, live, x1, arg0, x2);
	res = idb16c44b2d552bb4(l, lid0, live, t0);
	return res;
}

/// `ch_projects`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9796940e721c271(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: bool = false;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x3 = x1.wrapping_add(48u32);
	x4 = x3;
	x5 = 0u32;
	loop {
		if !(x5 < x2) { break; }
		x4 = x4.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((x4.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
		let t0 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	x6 = (x0.wrapping_add((x4.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	x7 = 0u32;
	't1: loop {
		if !(x7 < x2) { break; }
		x8 = (x0.wrapping_add((x3.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
		x9 = 0u32;
		't2: loop {
			if !(x9 < x8) { break; }
			't3: {
				x10 = x3.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x9))));
				if (((x0.wrapping_add(((x10) as u64) as usize) as *const u32).read_unaligned()) != (1u32)) {
					break 't3;
				}
				x11 = 0i32 != 0;
				x12 = 0u32;
				loop {
					let mut t4: bool = x12 < x6;
					if t4 {
						t4 = !x11;
					}
					if !t4 { break; }
					x13 = x4.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x12))));
					let mut t5: bool = (x0.wrapping_add((x13 as u64) as usize) as *const u32).read_unaligned() == 2u32;
					if t5 {
						t5 = (x0.wrapping_add((x13.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() == (x0.wrapping_add((x10.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
					}
					let mut t6: bool = t5;
					if t6 {
						t6 = (x0.wrapping_add((x13.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() == (x0.wrapping_add((x10.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
					}
					x11 = t6;
					let t7 = x12;
					x12 = x12.wrapping_add(1u32);
				}
				if !(x11) {
					res = 1i32 != 0;
					return res;
				}
			}
			let t8 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		x3 = x3.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x8))));
		let t9 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	res = 0i32 != 0;
	return res;
}

/// `wv_outputs`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9926eac24414bb2(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: u32, x8: R<1>, x9: u32, x10: R<2>, x11: R<1>) -> R<1> {
	let mut x13: u32 = 0;
	let [mut x12, mut x15, mut x16, mut x18, mut x19, mut x20, mut x21, mut x23, mut x24, mut x25] = [Z1; 10];
	let [mut x14, mut x17, mut x22] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = ie3f59bb709e17b41(l, lid0, live, t0, x8);
	let t2 = i432ee795c44c84ee(l, lid0, live, t1);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let t4 = ne64(x10, splat64(0u64));
		let t5: R<1> = R([vandq_u32(t3[0], t4[0])]);
		{
			let t6 = bits(&t5);
			if t6.count_ones() <= 2 {
				let t7 = core::mem::transmute::<R<2>, [u32; 32]>(x10);
				let t8 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
				let mut t9 = t6;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					i98747490a51aa722(l, lid0, splat(u32::MAX), x6, x7.wrapping_add(j as u32), ((t7[16 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, t8[j], 1i32, 4294967295u32, 0u32);
				}
			} else {
				let t10 = splat64(x6 as usize as u64);
				let t11 = iota(x7);
				let t12 = splat(4294967295u32);
				let t13 = Z1;
				i00fdd5b06d0efcc2(l, lid0, t5, t10, t11, x10, x11, 1i32, t12, t13);
			}
		}
		let t14 = splat(1u32);
		res = R([vbslq_u32(t3[0], t14[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t15: R<1>;
		let t16 = bits(&live);
		if t16.count_ones() <= 2 {
			let mut t17 = [0u32; 16];
			let mut t18 = t16;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x6, x7.wrapping_add(j as u32), 0u32);
				t17[j] = t19;
			}
			t15 = core::mem::transmute::<[u32; 16], R<1>>(t17);
		} else {
			let t20 = splat64(x6 as usize as u64);
			let t21 = iota(x7);
			let t22 = Z1;
			t15 = i5eb6b67aede8ef98(l, lid0, live, t20, t21, t22);
		}
		let t23 = ix_on(live, t15);
		let t24 = ld_u32(x6 as *const u8, t23, 1);
		let t25: R<1>;
		let t26 = bits(&live);
		if t26.count_ones() <= 2 {
			let t27 = core::mem::transmute::<R<1>, [u32; 16]>(t24);
			let mut t28 = [0u32; 16];
			let mut t29 = t26;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i40d7fc972253f69e(l, lid0, splat(u32::MAX), x1, t27[j]);
				t28[j] = t30;
			}
			t25 = core::mem::transmute::<[u32; 16], R<1>>(t28);
		} else {
			t25 = ie87b9e27d1fb4d24(l, lid0, live, x1, t24);
		}
		let t31 = Z1;
		let t32: R<1> = R([vcneq_u32(t25[0], t31[0])]);
		let t33: R<1> = R([vandq_u32(live[0], t32[0])]);
		if any(&t33) {
			let t34 = iota(x7);
			let t35 = i9360360d5ea4c073(l, lid0, t33, arg0, x1, x4, x6, t34);
			let t36 = i07edae95d5cbc882(l, lid0, t33, t35.as_ptr() as *const u8, 0u32, x5, x8, x10, x11);
			res = R([vbslq_u32(t33[0], t36[0], res[0])]);
			live = R([vbicq_u32(live[0], t33[0])]);
		}
		if any(&live) {
			let t37: R<1>;
			let t38 = bits(&live);
			if t38.count_ones() <= 2 {
				let mut t39 = [0u32; 16];
				let mut t40 = t38;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					let t41 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x6, x7.wrapping_add(j as u32), 1u32);
					t39[j] = t41;
				}
				t37 = core::mem::transmute::<[u32; 16], R<1>>(t39);
			} else {
				let t42 = splat64(x6 as usize as u64);
				let t43 = iota(x7);
				let t44 = splat(1u32);
				t37 = i5eb6b67aede8ef98(l, lid0, live, t42, t43, t44);
			}
			let t45 = ix_on(live, t37);
			x12 = ld_u32(x6 as *const u8, t45, 1);
			let t46 = i0f4f9439a8f8e9c9(l, lid0, live, arg0, x2, x12, x3);
			let t47: R<2>;
			let t48 = bits(&live);
			if t48.count_ones() <= 2 {
				let t49 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
				let mut t50 = [0u32; 32];
				let mut t51 = t48;
				while t51 != 0 {
					let j = t51.trailing_zeros() as usize;
					t51 &= t51 - 1;
					let t52 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x2, t49[j]);
					let t53: u64 = t52 as u64;
					t50[j] = t53 as u32;
					t50[16 + j] = (t53 >> 32) as u32;
				}
				t47 = core::mem::transmute::<[u32; 32], R<2>>(t50);
			} else {
				t47 = iad27f547e8f12d89(l, lid0, live, x2, x12);
			}
			x14 = t47;
			x15 = t31;
			let mut t54: bool = x9 == 1u32;
			if !t54 {
				t54 = x9 == 2u32;
			}
			if t54 {
				let t55: R<1>;
				let t56 = bits(&live);
				if t56.count_ones() <= 2 {
					let t57 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
					let mut t58 = [0u32; 16];
					let mut t59 = t56;
					while t59 != 0 {
						let j = t59.trailing_zeros() as usize;
						t59 &= t59 - 1;
						let t60 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), x1, t57[j]);
						t58[j] = t60;
					}
					t55 = core::mem::transmute::<[u32; 16], R<1>>(t58);
				} else {
					let t61 = splat64(x1 as usize as u64);
					t55 = iad5df55d7c5124bd(l, lid0, live, t61, x8);
				}
				x16 = t55;
				let t62: R<2>;
				let t63 = bits(&live);
				if t63.count_ones() <= 2 {
					let t64 = core::mem::transmute::<R<2>, [u32; 32]>(x14);
					let t65 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
					let mut t66 = [0u32; 32];
					let mut t67 = t63;
					while t67 != 0 {
						let j = t67.trailing_zeros() as usize;
						t67 &= t67 - 1;
						let t68: *const u8 = ((t46.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
						let t69 = i140bac435834a0e3(l, lid0, x1, t68, ((t64[16 + j] as u64) << 32 | t64[j] as u64) as i64, x6, x7.wrapping_add(j as u32), t65[j]);
						t66[j] = vgetq_lane_u32::<0>(t69[0]);
						t66[16 + j] = vgetq_lane_u32::<0>(t69[1]);
					}
					t62 = core::mem::transmute::<[u32; 32], R<2>>(t66);
				} else {
					let t70 = iota(0u32);
					let t71: R<1> = R([vmulq_u32(t70[0], vdupq_n_u32(168))]);
					let t72: R<1> = R([vmulhiq_u32(t70[0], vdupq_n_u32(168))]);
					let t73 = cat_w(lo(t71), lo(t72));
					let t74 = splat64((t46.as_ptr() as *const u8) as usize as u64) + t73;
					let t75 = cat_w(lo(t74), hi(t74));
					t62 = if15eec92dc387f5c(l, lid0, live, x1, t75, x14, x6, x7, x8);
				}
				x17 = t62;
				x18 = R([x17[0]]);
				let t76 = shr64(x17, 32u64 as u32);
				x19 = R([t76[0]]);
				let t77: R<1>;
				let t78 = bits(&live);
				if t78.count_ones() <= 2 {
					let t79 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
					let t80 = core::mem::transmute::<R<1>, [u32; 16]>(x18);
					let mut t81 = [0u32; 16];
					let mut t82 = t78;
					while t82 != 0 {
						let j = t82.trailing_zeros() as usize;
						t82 &= t82 - 1;
						let t83: *const u8 = ((t46.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
						let t84 = i76acb8dbef277f11(l, lid0, splat(u32::MAX), t83, t79[j], t80[j]);
						t81[j] = vgetq_lane_u32::<0>(t84[0]);
					}
					t77 = core::mem::transmute::<[u32; 16], R<1>>(t81);
				} else {
					t77 = i231c235da155e5b7(l, lid0, live, t46.as_ptr() as *const u8, 0u32, x19, x18);
				}
				x20 = t77;
				let mut t85 = live;
				loop {
					let t86 = splat(4294967295u32);
					let t87: R<1> = R([vcneq_u32(x20[0], t86[0])]);
					t85 = R([vandq_u32(t85[0], t87[0])]);
					if !any(&t85) { break; }
					let t88: R<1>;
					let t89 = bits(&t85);
					if t89.count_ones() <= 2 {
						let t90 = core::mem::transmute::<R<2>, [u32; 32]>(x14);
						let t91 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
						let t92 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
						let mut t93 = [0u32; 16];
						let mut t94 = t89;
						while t94 != 0 {
							let j = t94.trailing_zeros() as usize;
							t94 &= t94 - 1;
							let t95: *const u8 = ((t46.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t96 = i80ed2983b35b6e2b(l, lid0, x1, t95, ((t90[16 + j] as u64) << 32 | t90[j] as u64) as i64, x6, x7.wrapping_add(j as u32), t91[j], t92[j]);
							t93[j] = vgetq_lane_u32::<0>(t96[0]);
						}
						t88 = core::mem::transmute::<[u32; 16], R<1>>(t93);
					} else {
						let t97 = iota(0u32);
						let t98: R<1> = R([vmulq_u32(t97[0], vdupq_n_u32(168))]);
						let t99: R<1> = R([vmulhiq_u32(t97[0], vdupq_n_u32(168))]);
						let t100 = cat_w(lo(t98), lo(t99));
						let t101 = splat64((t46.as_ptr() as *const u8) as usize as u64) + t100;
						let t102 = cat_w(lo(t101), hi(t101));
						t88 = i039ab9986397a9a1(l, lid0, t85, x1, t102, x14, x6, x7, x8, x20);
					}
					let t103: R<1> = R([vandq_u32(t85[0], t88[0])]);
					{
						let t104 = ne64(x10, splat64(0u64));
						let t105: R<1> = R([vandq_u32(t103[0], t104[0])]);
						{
							let t106: R<1> = R([vaddq_u32(x11[0], x15[0])]);
							let t107 = bits(&t105);
							if t107.count_ones() <= 2 {
								let t108 = core::mem::transmute::<R<2>, [u32; 32]>(x10);
								let t109 = core::mem::transmute::<R<1>, [u32; 16]>(t106);
								let t110 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
								let t111 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
								let mut t112 = t107;
								while t112 != 0 {
									let j = t112.trailing_zeros() as usize;
									t112 &= t112 - 1;
									i98747490a51aa722(l, lid0, splat(u32::MAX), x6, x7.wrapping_add(j as u32), ((t108[16 + j] as u64) << 32 | t108[j] as u64) as usize as *const u8, t109[j], 1i32, t110[j], t111[j]);
								}
							} else {
								let t113 = splat64(x6 as usize as u64);
								let t114 = iota(x7);
								i00fdd5b06d0efcc2(l, lid0, t105, t113, t114, x10, t106, 1i32, x16, x20);
							}
						}
						let t115 = x15;
						x15 = R([vsubq_u32(x15[0], t103[0])]);
					}
					let t116: R<1> = R([vandq_u32(t85[0], live[0])]);
					let t117: R<1>;
					let t118 = bits(&t116);
					if t118.count_ones() <= 2 {
						let t119 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
						let t120 = core::mem::transmute::<R<1>, [u32; 16]>(x18);
						let t121 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
						let mut t122 = [0u32; 16];
						let mut t123 = t118;
						while t123 != 0 {
							let j = t123.trailing_zeros() as usize;
							t123 &= t123 - 1;
							let t124: *const u8 = ((t46.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t125 = i31efad080ea63b2f(l, lid0, splat(u32::MAX), t124, t119[j], t120[j], t121[j]);
							t122[j] = vgetq_lane_u32::<0>(t125[0]);
						}
						t117 = core::mem::transmute::<[u32; 16], R<1>>(t122);
					} else {
						let t126 = iota(0u32);
						let t127: R<1> = R([vmulq_u32(t126[0], vdupq_n_u32(168))]);
						let t128: R<1> = R([vmulhiq_u32(t126[0], vdupq_n_u32(168))]);
						let t129 = cat_w(lo(t127), lo(t128));
						let t130 = splat64((t46.as_ptr() as *const u8) as usize as u64) + t129;
						let t131 = cat_w(lo(t130), hi(t130));
						t117 = iaa488a4acb8e10e9(l, lid0, t116, t131, x19, x18, x20);
					}
					x20 = t117;
				}
				res = R([vbslq_u32(live[0], x15[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
			if any(&live) {
				if ((x9) == (3u32)) {
					x21 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					let t132: R<2>;
					let t133 = bits(&live);
					if t133.count_ones() <= 2 {
						let t134 = core::mem::transmute::<R<2>, [u32; 32]>(x14);
						let t135 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
						let mut t136 = [0u32; 32];
						let mut t137 = t133;
						while t137 != 0 {
							let j = t137.trailing_zeros() as usize;
							t137 &= t137 - 1;
							let t138: *const u8 = ((t46.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t139 = i140bac435834a0e3(l, lid0, x1, t138, ((t134[16 + j] as u64) << 32 | t134[j] as u64) as i64, x6, x7.wrapping_add(j as u32), t135[j]);
							t136[j] = vgetq_lane_u32::<0>(t139[0]);
							t136[16 + j] = vgetq_lane_u32::<0>(t139[1]);
						}
						t132 = core::mem::transmute::<[u32; 32], R<2>>(t136);
					} else {
						let t140 = iota(0u32);
						let t141: R<1> = R([vmulq_u32(t140[0], vdupq_n_u32(168))]);
						let t142: R<1> = R([vmulhiq_u32(t140[0], vdupq_n_u32(168))]);
						let t143 = cat_w(lo(t141), lo(t142));
						let t144 = splat64((t46.as_ptr() as *const u8) as usize as u64) + t143;
						let t145 = cat_w(lo(t144), hi(t144));
						t132 = if15eec92dc387f5c(l, lid0, live, x1, t145, x14, x6, x7, x8);
					}
					x22 = t132;
					x23 = R([x22[0]]);
					let t146 = shr64(x22, 32u64 as u32);
					x24 = R([t146[0]]);
					let t147: R<1>;
					let t148 = bits(&live);
					if t148.count_ones() <= 2 {
						let t149 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
						let t150 = core::mem::transmute::<R<1>, [u32; 16]>(x23);
						let mut t151 = [0u32; 16];
						let mut t152 = t148;
						while t152 != 0 {
							let j = t152.trailing_zeros() as usize;
							t152 &= t152 - 1;
							let t153: *const u8 = ((t46.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t154 = i76acb8dbef277f11(l, lid0, splat(u32::MAX), t153, t149[j], t150[j]);
							t151[j] = vgetq_lane_u32::<0>(t154[0]);
						}
						t147 = core::mem::transmute::<[u32; 16], R<1>>(t151);
					} else {
						t147 = i231c235da155e5b7(l, lid0, live, t46.as_ptr() as *const u8, 0u32, x24, x23);
					}
					x25 = t147;
					let mut t155 = live;
					let mut t156 = Z1;
					loop {
						let t157 = splat(4294967295u32);
						let t158: R<1> = R([vcneq_u32(x25[0], t157[0])]);
						t155 = R([vandq_u32(vbicq_u32(t155[0], t156[0]), t158[0])]);
						if !any(&t155) { break; }
						let t159: R<1>;
						let t160 = bits(&t155);
						if t160.count_ones() <= 2 {
							let t161 = core::mem::transmute::<R<2>, [u32; 32]>(x14);
							let t162 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
							let t163 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
							let mut t164 = [0u32; 16];
							let mut t165 = t160;
							while t165 != 0 {
								let j = t165.trailing_zeros() as usize;
								t165 &= t165 - 1;
								let t166: *const u8 = ((t46.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
								let t167 = i80ed2983b35b6e2b(l, lid0, x1, t166, ((t161[16 + j] as u64) << 32 | t161[j] as u64) as i64, x6, x7.wrapping_add(j as u32), t162[j], t163[j]);
								t164[j] = vgetq_lane_u32::<0>(t167[0]);
							}
							t159 = core::mem::transmute::<[u32; 16], R<1>>(t164);
						} else {
							let t168 = iota(0u32);
							let t169: R<1> = R([vmulq_u32(t168[0], vdupq_n_u32(168))]);
							let t170: R<1> = R([vmulhiq_u32(t168[0], vdupq_n_u32(168))]);
							let t171 = cat_w(lo(t169), lo(t170));
							let t172 = splat64((t46.as_ptr() as *const u8) as usize as u64) + t171;
							let t173 = cat_w(lo(t172), hi(t172));
							t159 = i039ab9986397a9a1(l, lid0, t155, x1, t173, x14, x6, x7, x8, x25);
						}
						let t174: R<1> = R([vandq_u32(t155[0], t159[0])]);
						if any(&t174) {
							let t175 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x21 = R([vbslq_u32(t174[0], t175[0], x21[0])]);
							t156 = R([vorrq_u32(t156[0], t174[0])]);
						}
						let t176: R<1> = R([vbicq_u32(vandq_u32(t155[0], live[0]), t156[0])]);
						let t177: R<1>;
						let t178 = bits(&t176);
						if t178.count_ones() <= 2 {
							let t179 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
							let t180 = core::mem::transmute::<R<1>, [u32; 16]>(x23);
							let t181 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
							let mut t182 = [0u32; 16];
							let mut t183 = t178;
							while t183 != 0 {
								let j = t183.trailing_zeros() as usize;
								t183 &= t183 - 1;
								let t184: *const u8 = ((t46.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
								let t185 = i31efad080ea63b2f(l, lid0, splat(u32::MAX), t184, t179[j], t180[j], t181[j]);
								t182[j] = vgetq_lane_u32::<0>(t185[0]);
							}
							t177 = core::mem::transmute::<[u32; 16], R<1>>(t182);
						} else {
							let t186 = iota(0u32);
							let t187: R<1> = R([vmulq_u32(t186[0], vdupq_n_u32(168))]);
							let t188: R<1> = R([vmulhiq_u32(t186[0], vdupq_n_u32(168))]);
							let t189 = cat_w(lo(t187), lo(t188));
							let t190 = splat64((t46.as_ptr() as *const u8) as usize as u64) + t189;
							let t191 = cat_w(lo(t190), hi(t190));
							t177 = iaa488a4acb8e10e9(l, lid0, t176, t191, x24, x23, x25);
						}
						x25 = t177;
					}
					let t192: R<1>;
					let t193 = bits(&live);
					if t193.count_ones() <= 2 {
						let t194 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
						let mut t195 = [0u32; 16];
						let mut t196 = t193;
						while t196 != 0 {
							let j = t196.trailing_zeros() as usize;
							t196 &= t196 - 1;
							let t197 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), x1, t194[j]);
							t195[j] = if t197 { u32::MAX } else { 0 };
						}
						t192 = core::mem::transmute::<[u32; 16], R<1>>(t195);
					} else {
						let t198 = splat64(x1 as usize as u64);
						t192 = i9b718872bf565273(l, lid0, live, t198, x8);
					}
					let t199: R<1> = R([vshrq_n_u32::<31>(x21[0])]);
					let t200: R<1> = R([vshrq_n_u32::<31>(t192[0])]);
					let t201: R<1> = R([vcneq_u32(t199[0], t200[0])]);
					let mut t202 = Z1;
					let t203: R<1> = R([vandq_u32(live[0], t201[0])]);
					let t204: R<1> = R([vbicq_u32(live[0], t201[0])]);
					{
						let t205 = splat(1u32);
						t202 = R([vbslq_u32(t203[0], t205[0], t202[0])]);
					}
					{
						t202 = R([vbslq_u32(t204[0], t31[0], t202[0])]);
					}
					x15 = t202;
				} else {
					let t206: R<1>;
					let t207 = bits(&live);
					if t207.count_ones() <= 2 {
						let t208 = core::mem::transmute::<R<2>, [u32; 32]>(x14);
						let t209 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
						let mut t210 = [0u32; 16];
						let mut t211 = t207;
						while t211 != 0 {
							let j = t211.trailing_zeros() as usize;
							t211 &= t211 - 1;
							let t212: *const u8 = ((t46.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t213 = ie3311545432d75b0(l, lid0, x1, t212, ((t208[16 + j] as u64) << 32 | t208[j] as u64) as i64, x6, x7.wrapping_add(j as u32), t209[j]);
							t210[j] = vgetq_lane_u32::<0>(t213[0]);
						}
						t206 = core::mem::transmute::<[u32; 16], R<1>>(t210);
					} else {
						let t214 = iota(0u32);
						let t215: R<1> = R([vmulq_u32(t214[0], vdupq_n_u32(168))]);
						let t216: R<1> = R([vmulhiq_u32(t214[0], vdupq_n_u32(168))]);
						let t217 = cat_w(lo(t215), lo(t216));
						let t218 = splat64((t46.as_ptr() as *const u8) as usize as u64) + t217;
						let t219 = cat_w(lo(t218), hi(t218));
						t206 = i576086d3134f1a1a(l, lid0, live, x1, t219, x14, x6, x7, x8);
					}
					let mut t220 = Z1;
					let t221: R<1> = R([vandq_u32(live[0], t206[0])]);
					let t222: R<1> = R([vbicq_u32(live[0], t206[0])]);
					{
						let t223 = splat(1u32);
						t220 = R([vbslq_u32(t221[0], t223[0], t220[0])]);
					}
					{
						t220 = R([vbslq_u32(t222[0], t31[0], t220[0])]);
					}
					x15 = t220;
				}
				let t224 = splat(1u32);
				let t225: R<1> = R([vceqq_u32(x15[0], t224[0])]);
				let t226 = ne64(x10, splat64(0u64));
				let t227: R<1> = R([vandq_u32(t225[0], t226[0])]);
				let t228: R<1> = R([vandq_u32(live[0], t227[0])]);
				{
					let t229 = bits(&t228);
					if t229.count_ones() <= 2 {
						let t230 = core::mem::transmute::<R<2>, [u32; 32]>(x10);
						let t231 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
						let mut t232 = t229;
						while t232 != 0 {
							let j = t232.trailing_zeros() as usize;
							t232 &= t232 - 1;
							i98747490a51aa722(l, lid0, splat(u32::MAX), x6, x7.wrapping_add(j as u32), ((t230[16 + j] as u64) << 32 | t230[j] as u64) as usize as *const u8, t231[j], 1i32, 4294967295u32, 0u32);
						}
					} else {
						let t233 = splat64(x6 as usize as u64);
						let t234 = iota(x7);
						let t235 = splat(4294967295u32);
						i00fdd5b06d0efcc2(l, lid0, t228, t233, t234, x10, x11, 1i32, t235, t31);
					}
				}
				res = R([vbslq_u32(live[0], x15[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `k0_args`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9c4a063fa40d473(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>, x4: R<1>, x5: &mut R<1>) -> R<1> {
	let [mut x6, mut x7, mut x8] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = splat(0i32 as u32);
	x7 = ie19e89d2597f780d(l, lid0, live, &mut (*x0), x4);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x7[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let mut t3 = Z1;
		let t4 = i724363eeb1150a66(l, lid0, t0, &mut (*x0), x7);
		let t5: R<1> = R([vmvnq_u32(t4[0])]);
		let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
		if any(&t6) {
			t3 = R([vorrq_u32(t3[0], t6[0])]);
		}
		let t7: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t3[0])]);
		if any(&t7) {
			let t8 = sx64(x3);
			let t9 = x6;
			x6 = R([vsubq_u32(x6[0], t7[0])]);
			let t10 = sx64(t9);
			let t11 = cat_w(lo(x2), Z1);
			let t12 = cat_w(lo(x7), Z1);
			i514e9e3a3740e4cd(l, lid0, t7, x1b, x1i, 2u32, (*x0)[21], t11, t8, (-1i32) as i64, t10, t12);
			let mut t13 = t7;
			loop {
				x8 = idfe51f8f18251e12(l, lid0, t13, &mut (*x0), x1b, x1i, x7, &mut (*x5));
				let t14: R<1> = R([vcneq_u32(x8[0], t1[0])]);
				let t15: R<1> = R([vandq_u32(t13[0], t14[0])]);
				{
					res = R([vbslq_u32(t15[0], x8[0], res[0])]);
					live = R([vbicq_u32(live[0], t15[0])]);
				}
				t13 = R([vandq_u32(t13[0], live[0])]);
				if any(&t13) {
					let t16 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t13 = R([vandq_u32(t13[0], t16[0])]);
				}
				if !any(&t13) { break; }
			}
		}
		let t17: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t18 = i503ec0dac976738b(l, lid0, t17, &mut (*x0), x4, x7);
		x7 = R([vbslq_u32(t17[0], t18[0], x7[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t19 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t19[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `enc_region`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9db659f05db2968(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: u32, x4: R<1>, x5: u32, x6: R<1>, x7: u32) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x8 = ((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned() as u64) as usize) as *const u32).read_unaligned();
	x9 = (x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(64u32).wrapping_add(x8.wrapping_mul(32u32));
	let t0 = bits(&live);
	if t0 != 0 {
	    let j = 31 - t0.leading_zeros() as usize;
	    ((x0 as *const *const u8).read_unaligned().wrapping_add((x9 as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x1)[j]);
	}
	let t1 = bits(&live);
	if t1 != 0 {
	    let j = 31 - t1.leading_zeros() as usize;
	    ((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x2)[j]);
	}
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned());
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(x3);
	let t2 = bits(&live);
	if t2 != 0 {
	    let j = 31 - t2.leading_zeros() as usize;
	    ((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(16u32) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x4)[j]);
	}
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(20u32) as u64) as usize) as *mut u32).write_unaligned(x5);
	let t3 = bits(&live);
	if t3 != 0 {
	    let j = 31 - t3.leading_zeros() as usize;
	    ((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x6)[j]);
	}
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(x7);
	((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned() as u64) as usize) as *mut u32).write_unaligned(x8.wrapping_add(1u32));
	let t4 = splat(((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned());
	let t5: R<1> = R([vaddq_u32(t4[0], x2[0])]);
	let t6 = bits(&live);
	if t6 != 0 {
	    let j = 31 - t6.leading_zeros() as usize;
	    ((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t5)[j]);
	}
}

/// `k0_pass_count_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9ef19a143871f0d(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i57debe07090db760(l, lid0, live, arg0, x2);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = iedeb8262966b3b5c(l, lid0, live, x7);
	res = i6874341529fc457a(l, lid0, live, x6, x9);
	return res;
}

/// `sk_end_few`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9f6c71a14ba195f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: u64) {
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
				let mut t8 = [0u32; 16];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10: i64 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t11 = i0811a12302195364(l, lid0, splat(u32::MAX), t10);
					t8[j] = if t11 { u32::MAX } else { 0 };
				}
				t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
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
		let t17 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
		let t18 = bits(&t15);
		if t18 != 0 { let j = 31 - t18.leading_zeros() as usize; (x0.wrapping_add(24usize) as *mut i64).write_unaligned(((t17[16 + j] as u64) << 32 | t17[j] as u64) as i64); }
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
			let t27 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let mut t28 = [0u32; 16];
			let mut t29 = t26;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i6872a027d986fbe8(l, lid0, splat(u32::MAX), x0, ((t27[16 + j] as u64) << 32 | t27[j] as u64) as i64, x2);
				t28[j] = if t30 { u32::MAX } else { 0 };
			}
			t25 = core::mem::transmute::<[u32; 16], R<1>>(t28);
		} else {
			t25 = i9a973df47c4d60b2(l, lid0, t15, x0, x1, x2);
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
				let t44 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
				let mut t45 = [0u32; 16];
				let mut t46 = t43;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = id4f92de0a7d7b1fd(l, lid0, splat(u32::MAX), x0, ((t44[16 + j] as u64) << 32 | t44[j] as u64) as i64, x2);
					t45[j] = if t47 { u32::MAX } else { 0 };
				}
				t42 = core::mem::transmute::<[u32; 16], R<1>>(t45);
			} else {
				t42 = iad8f16fdb2e20327(l, lid0, t32, x0, x1, x2);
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
				let t59 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
				let mut t60 = t58;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					i5762d2261d77eb42(l, lid0, splat(u32::MAX), x0, ((t59[16 + j] as u64) << 32 | t59[j] as u64) as i64, x2);
				}
			} else {
				i7d180aa8a3427080(l, lid0, t48, x0, x1, x2);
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

/// `pcol_whole`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba4b1aab4d86ce52(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> i64 {
	let mut x2: u32 = 0;
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(0usize) as *const u32).read_unaligned();
	x3 = i69b7e33750a67faf(l, lid0, live, x0.wrapping_add(8usize), x1);
	let t0: i64;
	if ((x2) == (0u32)) {
		t0 = x3;
	} else {
		let t1 = i69b7e33750a67faf(l, lid0, live, x0.wrapping_add(72usize), x1);
		t0 = ((x3 as u64).wrapping_shl((x2 as u64) as u32) | (t1 as u64)) as i64;
	}
	res = t0;
	return res;
}

/// `side_a`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba981afb3b278e7a(l: &Launch, lid0: u32, k: R<1>, arg2: *const u8) -> [u8; 8] {
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 8] = [0u8; 8];
	if !any(&live) { return res; }
	x1_0 = 0u32;
	x1_4 = 0u32;
	x1_0 = (arg2 as *const u64).read_unaligned() as u32;
	x1_4 = (arg2.wrapping_add(8usize) as *const u64).read_unaligned() as u32;
	let mut t0 = [0u8; 8];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	res = (t0.as_ptr() as *const [u8; 8]).read_unaligned();
	return res;
}

/// `clif_rel_group_row`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibaa008ab1e0cd56f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25] = [Z1; 19];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = 0u32;
	let t0 = Z1;
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = x0 + splat64(x4.wrapping_add(112u32) as u64);
	x7 = lda_u32(t1, live);
	x8 = x7;
	x9 = x4.wrapping_add(112u32);
	x10 = x9 & (18446744073709551608u64 as u32);
	let t2 = splat(8u32);
	x11 = R([vmulq_u32(x8[0], t2[0])]);
	let t3 = splat(x10);
	x12 = R([vaddq_u32(t3[0], x11[0])]);
	x13 = x5;
	let t4 = splat(120u32);
	x14 = R([vmulq_u32(x13[0], t4[0])]);
	x15 = R([vaddq_u32(x12[0], x14[0])]);
	let t5 = splat(40u32);
	let t6: R<1> = R([vaddq_u32(x15[0], t5[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = x0 + cat_w(t7, Z1);
	x16 = lda_u32(t8, live);
	x17 = x16;
	x18 = R([vaddq_u32(x15[0], t5[0])]);
	let t9 = splat(18446744073709551612u64 as u32);
	x19 = R([vandq_u32(x18[0], t9[0])]);
	let t10 = splat(4u32);
	x20 = R([vmulq_u32(x17[0], t10[0])]);
	x21 = R([vaddq_u32(x19[0], x20[0])]);
	x22 = x6;
	x23 = R([vmulq_u32(x22[0], t10[0])]);
	x24 = R([vaddq_u32(x21[0], x23[0])]);
	let t11: R<1> = R([x24[0]]);
	let t12 = x0 + cat_w(t11, Z1);
	x25 = lda_u32(t12, live);
	res = x25;
	return res;
}

/// `sk_group_steps`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibabe63f1d019ea4c(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: *const u8, x3: u32, mut x4: R<1>, x5: u32, x6: u32, arg8: *const u8) -> R<1> {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x8, mut x11, mut x13, mut x12_0, mut x14_0, mut x12_4, mut x14_4] = [Z1; 7];
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	let t0 = Z1;
	x8 = t0;
	x9 = 0u32;
	loop {
		if !(x9 < x1) { break; }
		x10 = x5.wrapping_add(x9);
		let t1 = iota(x10);
		let t2 = splat(x1);
		let t3: R<1> = R([vcltq_u32(t1[0], t2[0])]);
		let mut t4 = Z1;
		let t5: R<1> = R([vmvnq_u32(t3[0])]);
		if any(&t3) {
			let mut t6: R<1>;
			if all(&t3) {
				let t7 = (x0 as *const u32).add(x10 as usize);
				t6 = R([vld1q_u32(t7.add(0))]);
			} else {
				let t8 = ix_on(t3, t1);
				let t9 = x0 as *const u32;
				let mut t10 = Z1;
				let t11 = words1(t8);
				t10 = ldj_u32(|j| t9.add(t11[j] as usize) as *const u8);
				t6 = t10;
			}
			t4 = R([vbslq_u32(t3[0], t6[0], t4[0])]);
		}
		{
			t4 = R([vbslq_u32(t5[0], t0[0], t4[0])]);
		}
		x11 = t4;
		let t12: R<1> = R([vcneq_u32(x11[0], t0[0])]);
		let mut t13 = Z1;
		let t14: R<1> = R([vmvnq_u32(t12[0])]);
		{
			let t15 = iota(x10.wrapping_add(1u32));
			t13 = R([vbslq_u32(t12[0], t15[0], t13[0])]);
		}
		{
			t13 = R([vbslq_u32(t14[0], t0[0], t13[0])]);
		}
		let t16 = i16fe01d6e29a032a(l, lid0, t13, x5, x6, arg8);
		let t17 = iota(0u32);
		x12_0 = ld_u32((t16.as_ptr() as *const u8) as *const u8, t17, 8);
		x12_4 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(4) as *const u8, t17, 8);
		let t18: R<1> = R([vcneq_u32(x12_0[0], t0[0])]);
		let mut t19 = Z1;
		let t20: R<1> = R([vmvnq_u32(t18[0])]);
		{
			let t21 = splat(1u32);
			let t22: R<1> = R([vsubq_u32(x12_0[0], t21[0])]);
			t19 = R([vbslq_u32(t18[0], t22[0], t19[0])]);
		}
		{
			t19 = R([vbslq_u32(t20[0], x8[0], t19[0])]);
		}
		x13 = t19;
		let t23: R<1> = R([vcneq_u32(x11[0], t0[0])]);
		let mut t24 = Z1;
		let t25: R<1> = R([vmvnq_u32(t23[0])]);
		if any(&t23) {
			let t26: R<1> = R([vsubq_u32(t1[0], x13[0])]);
			let t27: R<1>;
			let t28 = bits(&t23);
			if t28.count_ones() <= 2 {
				let t29 = core::mem::transmute::<R<1>, [u32; 16]>(t26);
				let mut t30 = [0u32; 16];
				let mut t31 = t28;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = ib74f182592f6f703(l, lid0, splat(u32::MAX), (t29[j] as usize).wrapping_mul(1) as u64);
					t30[j] = t32;
				}
				t27 = core::mem::transmute::<[u32; 16], R<1>>(t30);
			} else {
				let t33 = cat_w(lo(t26), Z1);
				t27 = i90dca857219f549d(l, lid0, t23, t33);
			}
			let t34: R<1>;
			let t35 = bits(&t23);
			if t35.count_ones() <= 2 {
				let t36 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
				let mut t37 = [0u32; 16];
				let mut t38 = t35;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = ib74f182592f6f703(l, lid0, splat(u32::MAX), (t36[j] as usize).wrapping_mul(1) as u64);
					t37[j] = t39;
				}
				t34 = core::mem::transmute::<[u32; 16], R<1>>(t37);
			} else {
				let t40 = cat_w(lo(x11), Z1);
				t34 = i90dca857219f549d(l, lid0, t23, t40);
			}
			let t41: R<1> = R([vaddq_u32(t27[0], t34[0])]);
			t24 = R([vbslq_u32(t23[0], t41[0], t24[0])]);
		}
		{
			t24 = R([vbslq_u32(t25[0], t0[0], t24[0])]);
		}
		let t42 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), t24, x5, x6, arg8);
		x14_0 = ld_u32((t42.as_ptr() as *const u8) as *const u8, t17, 8);
		x14_4 = ld_u32((t42.as_ptr() as *const u8).wrapping_add(4) as *const u8, t17, 8);
		let t43: R<1> = R([vcneq_u32(x11[0], t0[0])]);
		let t44: R<1> = R([vandq_u32(vdupq_n_u32(if x2 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t43[0])]);
		{
			let t45 = splat(x3);
			let t46: R<1> = R([vaddq_u32(t45[0], x4[0])]);
			let t47: R<1> = R([vaddq_u32(t46[0], x14_0[0])]);
			let t48: R<1> = R([vsubq_u32(t1[0], x13[0])]);
			let t49: R<1>;
			let t50 = bits(&t44);
			if t50.count_ones() <= 2 {
				let t51 = core::mem::transmute::<R<1>, [u32; 16]>(t47);
				let t52 = core::mem::transmute::<R<1>, [u32; 16]>(t48);
				let mut t53 = [0u32; 16];
				let mut t54 = t50;
				while t54 != 0 {
					let j = t54.trailing_zeros() as usize;
					t54 &= t54 - 1;
					let t55 = ic5de1b2bef998174(l, lid0, x2, t51[j], (t52[j] as usize).wrapping_mul(1) as u64);
					t53[j] = t55;
				}
				t49 = core::mem::transmute::<[u32; 16], R<1>>(t53);
			} else {
				let t56 = cat_w(lo(t48), Z1);
				t49 = iea1ff49f07fdfdc2(l, lid0, t44, x2, t47, t56);
			}
			let t57: R<1>;
			let t58 = bits(&t44);
			if t58.count_ones() <= 2 {
				let t59 = core::mem::transmute::<R<1>, [u32; 16]>(t49);
				let t60 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
				let mut t61 = [0u32; 16];
				let mut t62 = t58;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63 = ic5de1b2bef998174(l, lid0, x2, t59[j], (t60[j] as usize).wrapping_mul(1) as u64);
					t61[j] = t63;
				}
				t57 = core::mem::transmute::<[u32; 16], R<1>>(t61);
			} else {
				let t64 = cat_w(lo(x11), Z1);
				t57 = iea1ff49f07fdfdc2(l, lid0, t44, x2, t49, t64);
			}
		}
		x4 = R([vaddq_u32(x4[0], x14_4[0])]);
		let t65: R<1> = R([vcneq_u32(x12_4[0], t0[0])]);
		if any(&t65) {
			let t66 = splat(1u32);
			x8 = R([vsubq_u32(x12_4[0], t66[0])]);
		}
		x9 = x9.wrapping_add(x6);
	}
	res = x4;
	return res;
}

/// `k0_item`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibaf337f55d32b272(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: R<1>, x4: &mut [R<2>; 25], x5: &mut R<1>) -> R<1> {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i57debe07090db760(l, lid0, live, arg0, arg2);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = iedeb8262966b3b5c(l, lid0, live, x7);
	let t0 = ifaeaa7447b81b56f(l, lid0, live, x9);
	let t1 = i6874341529fc457a(l, lid0, live, x6, x9);
	let t2 = splat(2u32);
	let t3: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t4 = Z1;
	let t5: R<1> = R([vaddq_u32(t3[0], t4[0])]);
	let t6 = splat(4u32);
	let t7: R<1> = R([vmulq_u32(t6[0], t5[0])]);
	let t8 = splat(t0.wrapping_add(32u32.wrapping_mul(t1)));
	let t9: R<1> = R([vaddq_u32(t8[0], t7[0])]);
	let t10 = ix_on(live, t9);
	let t11 = ld_u32(x6 as *const u8, t10, 1);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t11[0], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0].0[0])]);
	let t12 = i9cfba28390378804(l, lid0, live, arg0, x7, x8, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
	let t13 = iota(0u32);
	let t14 = ix_on(live, t13);
	let t15 = ld_u64((t12.as_ptr() as *const u8) as *const u8, t14, 168);
	(*x4)[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t15[r], (*x4)[0][r])));
	let t16 = ix_on(live, t13);
	let t17 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(8) as *const u8, t16, 168);
	(*x4)[1] = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], (*x4)[1][r])));
	let t18 = ix_on(live, t13);
	let t19 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(16) as *const u8, t18, 168);
	(*x4)[2] = R(core::array::from_fn(|r| vbslq_u32(live[0], t19[r], (*x4)[2][r])));
	let t20 = ix_on(live, t13);
	let t21 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(24) as *const u8, t20, 168);
	(*x4)[3] = R(core::array::from_fn(|r| vbslq_u32(live[0], t21[r], (*x4)[3][r])));
	let t22 = ix_on(live, t13);
	let t23 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(32) as *const u8, t22, 168);
	(*x4)[4] = R(core::array::from_fn(|r| vbslq_u32(live[0], t23[r], (*x4)[4][r])));
	let t24 = ix_on(live, t13);
	let t25 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(40) as *const u8, t24, 168);
	(*x4)[5] = R(core::array::from_fn(|r| vbslq_u32(live[0], t25[r], (*x4)[5][r])));
	let t26 = ix_on(live, t13);
	let t27 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(48) as *const u8, t26, 168);
	(*x4)[6] = R(core::array::from_fn(|r| vbslq_u32(live[0], t27[r], (*x4)[6][r])));
	let t28 = ix_on(live, t13);
	let t29 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(56) as *const u8, t28, 168);
	(*x4)[7] = R(core::array::from_fn(|r| vbslq_u32(live[0], t29[r], (*x4)[7][r])));
	let t30 = ix_on(live, t13);
	let t31 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(64) as *const u8, t30, 168);
	(*x4)[8] = R(core::array::from_fn(|r| vbslq_u32(live[0], t31[r], (*x4)[8][r])));
	let t32 = ix_on(live, t13);
	let t33 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(72) as *const u8, t32, 168);
	(*x4)[9] = R(core::array::from_fn(|r| vbslq_u32(live[0], t33[r], (*x4)[9][r])));
	let t34 = ix_on(live, t13);
	let t35 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(80) as *const u8, t34, 168);
	(*x4)[10] = R(core::array::from_fn(|r| vbslq_u32(live[0], t35[r], (*x4)[10][r])));
	let t36 = ix_on(live, t13);
	let t37 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(88) as *const u8, t36, 168);
	(*x4)[11] = R(core::array::from_fn(|r| vbslq_u32(live[0], t37[r], (*x4)[11][r])));
	let t38 = ix_on(live, t13);
	let t39 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(96) as *const u8, t38, 168);
	(*x4)[12] = R(core::array::from_fn(|r| vbslq_u32(live[0], t39[r], (*x4)[12][r])));
	let t40 = ix_on(live, t13);
	let t41 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(104) as *const u8, t40, 168);
	(*x4)[13] = R(core::array::from_fn(|r| vbslq_u32(live[0], t41[r], (*x4)[13][r])));
	let t42 = ix_on(live, t13);
	let t43 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(112) as *const u8, t42, 168);
	(*x4)[14] = R(core::array::from_fn(|r| vbslq_u32(live[0], t43[r], (*x4)[14][r])));
	let t44 = ix_on(live, t13);
	let t45 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(120) as *const u8, t44, 168);
	(*x4)[15] = R(core::array::from_fn(|r| vbslq_u32(live[0], t45[r], (*x4)[15][r])));
	let t46 = ix_on(live, t13);
	let t47 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(128) as *const u8, t46, 168);
	(*x4)[16] = R(core::array::from_fn(|r| vbslq_u32(live[0], t47[r], (*x4)[16][r])));
	let t48 = ix_on(live, t13);
	let t49 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(136) as *const u8, t48, 168);
	(*x4)[17] = R(core::array::from_fn(|r| vbslq_u32(live[0], t49[r], (*x4)[17][r])));
	let t50 = ix_on(live, t13);
	let t51 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(144) as *const u8, t50, 168);
	(*x4)[18] = R(core::array::from_fn(|r| vbslq_u32(live[0], t51[r], (*x4)[18][r])));
	let t52 = ix_on(live, t13);
	let t53 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(152) as *const u8, t52, 168);
	(*x4)[19] = R(core::array::from_fn(|r| vbslq_u32(live[0], t53[r], (*x4)[19][r])));
	let t54 = ix_on(live, t13);
	let t55 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(160) as *const u8, t54, 168);
	(*x4)[20] = R(core::array::from_fn(|r| vbslq_u32(live[0], t55[r], (*x4)[20][r])));
	let t56 = iad27f547e8f12d89(l, lid0, live, x7, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
	(*x4)[21] = R(core::array::from_fn(|r| vbslq_u32(live[0], t56[r], (*x4)[21][r])));
	let t57 = splat64(((x6.wrapping_add(384usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[22] = R(core::array::from_fn(|r| vbslq_u32(live[0], t57[r], (*x4)[22][r])));
	let t58 = splat64(((x6.wrapping_add(388usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[23] = R(core::array::from_fn(|r| vbslq_u32(live[0], t58[r], (*x4)[23][r])));
	let t59 = splat64(((x6.wrapping_add(392usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[24] = R(core::array::from_fn(|r| vbslq_u32(live[0], t59[r], (*x4)[24][r])));
	let t60 = ifaeaa7447b81b56f(l, lid0, live, x9);
	let t61 = i6874341529fc457a(l, lid0, live, x6, x9);
	let t62: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t63 = splat(1u32);
	let t64: R<1> = R([vaddq_u32(t62[0], t63[0])]);
	let t65: R<1> = R([vmulq_u32(t6[0], t64[0])]);
	let t66 = splat(t60.wrapping_add(32u32.wrapping_mul(t61)));
	let t67: R<1> = R([vaddq_u32(t66[0], t65[0])]);
	let t68 = ix_on(live, t67);
	res = ld_u32(x6 as *const u8, t68, 1);
	return res;
}

/// `consolidate_ranges_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb0a3c6f30d82ad4(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i2c9bed2bcd406934(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = i9f1df5d194b99a0f(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ifaf1a6fbb6f826b8(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = i19ec44f86206fddd(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t21 = splat(8u32);
		let t22: R<1> = R([vaddq_u32(t20[0], t21[0])]);
		let t23: R<1> = R([vcltq_u32(t0[0], t22[0])]);
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		if any(&t24) {
			let t25 = ida8f1d9d1900b599(l, lid0, t24, t11.as_ptr() as *const u8, 0u32, x13);
			let t26 = bits(&t24);
			if t26.count_ones() <= 2 {
				let mut t27 = t26;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28: *const u8 = ((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(104));
					let t29: *const u8 = ((t25.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112));
					if06b8ef10f4b7d90(l, lid0, x13, t28, t29, x10.wrapping_add(j as u32));
				}
			} else {
				i315363d4c17da8c4(l, lid0, t24, x13, t19.as_ptr() as *const u8, 0u32, t25.as_ptr() as *const u8, 0u32, x10);
			}
		}
		let t30 = i62c20ef25663bf5f(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t31 = ix_on(live, t13);
		let t32 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t31, 216);
		let t33 = i62c20ef25663bf5f(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t34 = ix_on(live, t13);
		let t35 = ld_u32((t33.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t34, 216);
		let t36: R<1> = R([vaddq_u32(t32[0], t35[0])]);
		let t37 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t38: R<1> = R([vmulq_u32(t36[0], t37[0])]);
		let t39: R<1> = R([vcltq_u32(t0[0], t38[0])]);
		let t40: R<1> = R([vandq_u32(live[0], t39[0])]);
		if any(&t40) {
			let t41 = i155971bb4d3d76a8(l, lid0, t40, t11.as_ptr() as *const u8, 0u32, x13);
			let t42 = ix_on(t40, t13);
			let t43 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t42, 64);
			let t44 = ix_on(t40, t13);
			let t45 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t44, 104);
			let t46 = ix_on(t40, t13);
			let t47 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t46, 104);
			let t48: R<1>;
			let t49 = bits(&t40);
			if t49.count_ones() <= 2 {
				let t50 = core::mem::transmute::<R<2>, [u32; 32]>(t43);
				let t51 = core::mem::transmute::<R<1>, [u32; 16]>(t45);
				let t52 = core::mem::transmute::<R<1>, [u32; 16]>(t47);
				let mut t53 = [0u32; 16];
				let mut t54 = t49;
				while t54 != 0 {
					let j = t54.trailing_zeros() as usize;
					t54 &= t54 - 1;
					let t55 = ied48224a11c59d7f(l, lid0, splat(u32::MAX), ((t50[16 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8, 32u32, t51[j], t52[j]);
					t53[j] = t55;
				}
				t48 = core::mem::transmute::<[u32; 16], R<1>>(t53);
			} else {
				t48 = i869658fcd4733343(l, lid0, t40, t43, 32u32, t45, t47);
			}
			i8934d3769965defa(l, lid0, t40, x13, t19.as_ptr() as *const u8, 0u32, t41.as_ptr() as *const u8, 0u32, t48, x10);
		}
	}
}

/// `ord_a0`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb116806632ad0f2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(108usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(120usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(132usize) as *const u32).read_unaligned();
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

/// `row_blob`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb16a619f0c4bfa2(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32, x2: *const u8, x3: R<1>, x4: u32, x5: &mut [R<1>; 3]) -> R<1> {
	let mut x6: [R<2>; 4] = [Z2; 4];
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x7 = 0u32;
	loop {
		if !(x7 < 4u32) { break; }
		let t0 = splat64(x2 as usize as u64);
		let t1 = splat(x4.wrapping_add(x7));
		let t2 = ida10d64194e4ab8c(l, lid0, live, t0, x3, t1);
		let t3 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
		x6[t3] = R(core::array::from_fn(|r| vbslq_u32(live[0], t2[r], x6[t3][r])));
		let t4 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let t5 = splat64(arg0 as usize as u64);
	let t6 = splat(x1);
	res = i246f63732af729dc(l, lid0, live, t5, t6, &mut x6, &mut (*x5));
	return res;
}

/// `ic_runs`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb3056cac68f2731(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(56u32);
	let t1 = i9b1c3f4b861184ea(l, lid0, live, x0, t0, 8u32);
	let t2: R<1> = R([t1[0]]);
	res = x0 + cat_w(t2, Z1);
	return res;
}

/// `n_add`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb398414e703c345(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(4usize) as *const u32).read_unaligned();
	return res;
}

/// `clif_f16_start`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb63414ee8087003(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i6fc9e7a31181365f(l, lid0, live, x0, x1, x2);
	let t1 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t2 = lda_u32(t1, live);
	res = idac1e0f63776b4cc(l, lid0, live, t0, t2);
	return res;
}

/// `ch_arity`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc0de9185dc3a746(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x6: u32 = 0;
	let [mut x5, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = Z1;
		return res;
	}
	x5 = Z1;
	let t0 = i285569494eb98f32(l, lid0, live, a1, a0, 0u32, x1, 1u32, x2);
	x7 = i5605a1ae00724536(l, lid0, live, t0.as_ptr() as *const u8, 0u32);
	let mut t1 = live;
	loop {
		let t2 = splat(4294967295u32);
		let t3: R<1> = R([vcneq_u32(x7[0], t2[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let t4 = splat64(a1 as usize as u64);
		let t5 = splat(a0);
		let t6 = splat(2u32);
		let t7 = i35c2d45e0abb7129(l, lid0, t1, t4, t5, x7, t6);
		let t8 = eq64(t7, x3);
		let t9: R<1> = R([vandq_u32(t1[0], t8[0])]);
		let mut t10: R<1> = t8;
		if any(&t9) {
			let t11 = splat(3u32);
			let t12 = i35c2d45e0abb7129(l, lid0, t9, t4, t5, x7, t11);
			let t13 = eq64(t12, x4);
			t10 = R([vbslq_u32(t9[0], t13[0], t10[0])]);
		}
		let t14: R<1> = R([vandq_u32(t1[0], t10[0])]);
		{
			let t15 = x5;
			x5 = R([vsubq_u32(x5[0], t14[0])]);
		}
		let t16: R<1> = R([vandq_u32(t1[0], live[0])]);
		x7 = i5605a1ae00724536(l, lid0, t16, t0.as_ptr() as *const u8, 0u32);
	}
	res = x5;
	return res;
}

/// `enc_raw`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc192271f967d06b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b as *const u8, t1, 32);
	let t3 = Z1;
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t5) {
		let t6 = ix_on(t5, t0);
		let t7 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t6, 32);
		let t8: R<1> = R([vaddq_u32(t7[0], x2[0])]);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t9, 32);
		let t11 = i5ca82f96c6fdc2bd(l, lid0, t5, x0b, x0i, t8, t10);
		res = R(core::array::from_fn(|r| vbslq_u32(t5[0], t11[r], res[r])));
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t12 = ix_on(live, t0);
		let t13 = ld_u32(x1b as *const u8, t12, 32);
		let t14 = splat(1u32);
		let t15: R<1> = R([vceqq_u32(t13[0], t14[0])]);
		let t16: R<1> = R([vandq_u32(live[0], t15[0])]);
		if any(&t16) {
			let t17 = ix_on(t16, t0);
			let t18 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t17, 32);
			let t19: R<1>;
			let t20 = bits(&t16);
			if t20.count_ones() <= 2 {
				let t21 = core::mem::transmute::<R<1>, [u32; 16]>(t18);
				let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t23 = [0u32; 16];
				let mut t24 = t20;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = idf0e54a19bd5efd7(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)), t21[j], t22[j]);
					t23[j] = t25;
				}
				t19 = core::mem::transmute::<[u32; 16], R<1>>(t23);
			} else {
				t19 = ia1382836287051cd(l, lid0, t16, x0b, x0i, t18, x2);
			}
			let t26 = iota(x0i);
			let t27 = ix_on(t16, t26);
			let t28 = ld_u64(x0b.wrapping_add(32u64 as usize).wrapping_add(16u64 as usize) as *const u8, t27, 184);
			let t29 = ix_on(t16, t0);
			let t30 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t29, 32);
			let t31: R<1>;
			let t32 = bits(&t16);
			if t32.count_ones() <= 2 {
				let t33 = core::mem::transmute::<R<2>, [u32; 32]>(t28);
				let t34 = core::mem::transmute::<R<1>, [u32; 16]>(t30);
				let mut t35 = [0u32; 16];
				let mut t36 = t32;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = i45ced1c6e7bab206(l, lid0, splat(u32::MAX), ((t33[16 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8, t34[j]);
					t35[j] = t37;
				}
				t31 = core::mem::transmute::<[u32; 16], R<1>>(t35);
			} else {
				t31 = icc902e6f7f316a22(l, lid0, t16, t28, t30);
			}
			let t38 = i5ca82f96c6fdc2bd(l, lid0, t16, x0b, x0i, t19, t31);
			res = R(core::array::from_fn(|r| vbslq_u32(t16[0], t38[r], res[r])));
			live = R([vbicq_u32(live[0], t16[0])]);
		}
		if any(&live) {
			let t39 = ix_on(live, t0);
			let t40 = ld_u32(x1b as *const u8, t39, 32);
			let t41 = splat(2u32);
			let t42: R<1> = R([vceqq_u32(t40[0], t41[0])]);
			let t43: R<1> = R([vandq_u32(live[0], t42[0])]);
			if any(&t43) {
				let t44 = ix_on(t43, t0);
				let t45 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t44, 32);
				let t46: R<1>;
				let t47 = bits(&t43);
				if t47.count_ones() <= 2 {
					let t48 = core::mem::transmute::<R<1>, [u32; 16]>(t45);
					let t49 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t50 = [0u32; 16];
					let mut t51 = t47;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52 = idf0e54a19bd5efd7(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)), t48[j], t49[j]);
						t50[j] = t52;
					}
					t46 = core::mem::transmute::<[u32; 16], R<1>>(t50);
				} else {
					t46 = ia1382836287051cd(l, lid0, t43, x0b, x0i, t45, x2);
				}
				let t53 = cat_w(lo(t46), Z1);
				res = R(core::array::from_fn(|r| vbslq_u32(t43[0], t53[r], res[r])));
				live = R([vbicq_u32(live[0], t43[0])]);
			}
			if any(&live) {
				let t54 = ix_on(live, t0);
				let t55 = ld_u32(x1b as *const u8, t54, 32);
				let t56 = splat(3u32);
				let t57: R<1> = R([vceqq_u32(t55[0], t56[0])]);
				let t58: R<1> = R([vandq_u32(live[0], t57[0])]);
				if any(&t58) {
					let t59 = iota(x0i);
					let t60 = ix_on(t58, t59);
					let t61 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t60, 184);
					let t62 = ix_on(t58, t59);
					let t63 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(56u64 as usize) as *const u8, t62, 184);
					let t64 = ix_on(t58, t0);
					let t65 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t64, 32);
					let t66 = ix_on(t58, t59);
					let t67 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(64u64 as usize) as *const u8, t66, 184);
					let t68: R<1> = R([vmulq_u32(t65[0], t67[0])]);
					let t69: R<1> = R([vaddq_u32(t68[0], x2[0])]);
					let t70 = splat(8u32);
					let t71: R<1> = R([vmulq_u32(t70[0], t69[0])]);
					let t72: R<1> = R([vaddq_u32(t63[0], t71[0])]);
					let t73: R<1> = R([t72[0]]);
					let t74 = t61 + cat_w(t73, Z1);
					let t75 = lda_u64(t74, t58);
					res = R(core::array::from_fn(|r| vbslq_u32(t58[0], t75[r], res[r])));
					live = R([vbicq_u32(live[0], t58[0])]);
				}
				if any(&live) {
					let t76 = iota(x0i);
					let t77 = ix_on(live, t76);
					let t78 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t77, 184);
					let t79 = ix_on(live, t76);
					let t80 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(52u64 as usize) as *const u8, t79, 184);
					let t81 = ix_on(live, t0);
					let t82 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t81, 32);
					let t83 = ix_on(live, t76);
					let t84 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(64u64 as usize) as *const u8, t83, 184);
					let t85: R<1> = R([vaddq_u32(t84[0], t14[0])]);
					let t86: R<1> = R([vmulq_u32(t82[0], t85[0])]);
					let t87: R<1> = R([vaddq_u32(t86[0], x2[0])]);
					let t88 = splat(4u32);
					let t89: R<1> = R([vmulq_u32(t88[0], t87[0])]);
					let t90: R<1> = R([vaddq_u32(t80[0], t89[0])]);
					let t91: R<1> = R([t90[0]]);
					let t92 = t78 + cat_w(t91, Z1);
					let t93 = lda_u32(t92, live);
					let t94 = cat_w(lo(t93), Z1);
					res = R(core::array::from_fn(|r| vbslq_u32(live[0], t94[r], res[r])));
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `kept_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc5f4d4010cd36e2(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<2>, x5: R<1>, x6: *const u8, x7: R<1>, x8: *const u8, x9: R<1>, x10: u32) -> R<1> {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x12, mut x13] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat(a0);
	let t2 = ia39f4ffb3f5259b3(l, lid0, live, t0, t1, x2, x4);
	x12 = Z1;
	x13 = i5605a1ae00724536(l, lid0, live, t2.as_ptr() as *const u8, 0u32);
	let mut t3 = live;
	loop {
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vcneq_u32(x13[0], t4[0])]);
		t3 = R([vandq_u32(t3[0], t5[0])]);
		if !any(&t3) { break; }
		let mut t6 = Z1;
		let t7 = if813f80f60be7217(l, lid0, t3, arg0, x1, x13);
		let t8: R<1> = R([vmvnq_u32(t7[0])]);
		let t9: R<1> = R([vandq_u32(t3[0], t8[0])]);
		if any(&t9) {
			t6 = R([vorrq_u32(t6[0], t9[0])]);
		}
		let t10: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t6[0])]);
		if any(&t10) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x14 = 0u32;
				loop {
					if !(x14 < x3) { break; }
					let t11: R<1> = R([vaddq_u32(x7[0], x12[0])]);
					let t12 = splat64(arg0 as usize as u64);
					let t13 = splat(x14);
					let t14 = i694e1522b53c85dd(l, lid0, t10, t12, t1, x13, t13);
					let t15 = bits(&t10);
					if t15.count_ones() <= 2 {
						let t16 = core::mem::transmute::<R<1>, [u32; 16]>(t11);
						let t17 = core::mem::transmute::<R<2>, [u32; 32]>(t14);
						let mut t18 = t15;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t16[j], x14, ((t17[16 + j] as u64) << 32 | t17[j] as u64) as i64);
						}
					} else {
						let t19 = splat64(x6 as usize as u64);
						let t20 = splat(x14);
						ib268247b768f5e80(l, lid0, t10, t19, t11, t20, t14);
					}
					let t21 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t22: R<1> = R([vaddq_u32(x7[0], x12[0])]);
				let t23 = splat64(x6 as usize as u64);
				i84f4132c5a021e4d(l, lid0, t10, t23, t22, x5);
			}
			let t24 = splat(x10);
			let t25: R<1> = R([vceqq_u32(x5[0], t24[0])]);
			let t26: R<1> = R([vandq_u32(vdupq_n_u32(if x8 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t25[0])]);
			let t27: R<1> = R([vandq_u32(t26[0], t10[0])]);
			if any(&t27) {
				let t28: R<1> = R([vaddq_u32(x9[0], x12[0])]);
				let t29 = bits(&t10);
				if t29.count_ones() <= 2 {
					let t30 = core::mem::transmute::<R<1>, [u32; 16]>(t28);
					let t31 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
					let mut t32 = t29;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						i80ebbc824f838156(l, lid0, splat(u32::MAX), x8, t30[j], ((t31[16 + j] as u64) << 32 | t31[j] as u64) as i64);
					}
				} else {
					idd78f41517331159(l, lid0, t10, x8, t28, x4);
				}
			}
			let t33 = x12;
			x12 = R([vsubq_u32(x12[0], t10[0])]);
		}
		let t34: R<1> = R([vandq_u32(t3[0], live[0])]);
		let t35 = i5605a1ae00724536(l, lid0, t34, t2.as_ptr() as *const u8, 0u32);
		x13 = R([vbslq_u32(t34[0], t35[0], x13[0])]);
	}
	res = x12;
	return res;
}

/// `rel_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc61fadce402ebef(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i0f670d6835133b61(l, lid0, live, x0, 0u32, x1, x2, 0u64);
	return res;
}

/// `probe_of_key`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc82be6e8f2b4f0c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>, x3: R<1>, x4: R<1>) -> [[u8; 184]; 16] {
	let mut x6: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	let mut res: [[u8; 184]; 16] = [[0u8; 184]; 16];
	x5 = splat64(0u64);
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let mut x4_j: u32 = t3[j];
				let t4 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
				let mut x5_j: u64 = (t4[16 + j] as u64) << 32 | t4[j] as u64;
				let mut x6_j: u32 = x6;
				loop {
					if !(x6_j < x4_j) { break; }
					x5_j = x5_j | (x6_j as u64).wrapping_shl((4u32.wrapping_mul(x6_j) as u64) as u32);
					let t5 = x6_j;
					x6_j = x6_j.wrapping_add(1u32);
				}
				let mut t6 = words2(x5);
				t6[j] = x5_j as u32;
				t6[16 + j] = (x5_j as u64 >> 32) as u32;
				x5 = regs2(t6);
			}
			break;
		}
		let t7 = splat(x6);
		let t8: R<1> = R([vcltq_u32(t7[0], x4[0])]);
		t0 = R([vandq_u32(t0[0], t8[0])]);
		if !any(&t0) { break; }
		let t9 = x5 | splat64((x6 as u64).wrapping_shl((4u32.wrapping_mul(x6) as u64) as u32));
		x5 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t9[r], x5[r])));
		let t10: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t11 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t12 = ifc457491170dec7d(l, lid0, live, x0, x1, x2, x3, x5, x4);
	for j in 0..16 { { res[j] = (((t12.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)) as *const [u8; 184]).read_unaligned(); } }
	return res;
}

/// `wave_join_count_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibcfd127bb8111ebb(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `intern_scan_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd03912201acf7ca(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `i128_pick`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd10874c239b7478(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32) -> [[u8; 16]; 16] {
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
		let t8 = ld_u64(x2b as *const u8, t7, 16);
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
		let t17 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t16, 16);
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

/// `k0_is_statement`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd20a9c91bc8d3b1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1);
	let t1 = Z1;
	let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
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
				let t9 = ifdd5201f30056a9e(l, lid0, splat(u32::MAX), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1.wrapping_add(j as u32));
				t7[j] = vgetq_lane_u32::<0>(t9[0]);
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
		} else {
			let t10 = splat64((x0.wrapping_add(8usize) as *const *const u8).read_unaligned() as usize as u64);
			let t11 = splat64(x0.wrapping_add(32usize) as usize as u64);
			t5 = i110fa4169e3edb82(l, lid0, t3, t10, t11, t0);
		}
		let t12: R<1> = R([vceqq_u32(t5[0], t1[0])]);
		t4 = R([vbslq_u32(t3[0], t12[0], t4[0])]);
	}
	let t13: R<1> = R([vandq_u32(live[0], t4[0])]);
	let mut t14: R<1> = t4;
	if any(&t13) {
		let t15: R<1>;
		let t16 = bits(&t13);
		if t16.count_ones() <= 2 {
			let mut t17 = [0u32; 16];
			let mut t18 = t16;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i44cc0483fd77e7fd(l, lid0, splat(u32::MAX), x0, x1.wrapping_add(j as u32));
				t17[j] = vgetq_lane_u32::<0>(t19[0]);
			}
			t15 = core::mem::transmute::<[u32; 16], R<1>>(t17);
		} else {
			let t20 = splat64(x0 as usize as u64);
			t15 = i84ba200539be6069(l, lid0, t13, t20, t0);
		}
		t14 = R([vbslq_u32(t13[0], t15[0], t14[0])]);
	}
	res = t14;
	return res;
}

/// `wv_port`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd3975ccff8ebb19(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> R<1> {
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = i52fcb1c89286f0bd(l, lid0, live, x0, x1, x2, x3, x4, x5);
	let t0 = ida1ddee9d697f8f3(l, lid0, live, x2, x3, 2u32);
	let mut t1 = splat(if ((x2.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned() as i32) < 0i32 { u32::MAX } else { 0 });
	if ((((((x2.wrapping_add(((t0) as u64) as usize) as *const u32).read_unaligned()) as i32)) < (0i32))) {
		let t2 = ia85b8e0315454690(l, lid0, live, x0, x1, x2, x3, x4);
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

/// `state_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd39f3c7ac914b14(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i785e2817ffd84874(l, lid0, live, x0, x1, x2);
	let t1 = splat64(x0 as usize as u64);
	let t2 = i134db8613b1ab0de(l, lid0, live, t1, t0);
	let t3 = splat(x2);
	let t4 = splat(x3);
	res = i81ec57fa4bfb0930(l, lid0, live, t2.as_ptr() as *const u8, 0u32, t3, t4);
	return res;
}

/// `layer_part_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd9004f5bbf24437(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t1, 184);
	let t3 = splat(4294967295u32);
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let mut t5 = Z2;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t8 = splat64(0i64 as u64);
		t5 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t8[r], t5[r])));
	}
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t9, 184);
		let t11 = i1346e6c4017cf77f(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t11[r], t5[r])));
	}
	res = t5;
	return res;
}

/// `clif_f16_side`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibda2be0d5585d43e(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> u64 {
	let mut x4: u32 = 0;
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
	let mut x16: u64 = 0;
	let mut x17: u64 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
	let mut x22: u64 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	x4 = i8efd9c99f6e4b838(l, lid0, splat(u32::MAX), x0, x1, 44u32.wrapping_add(4u32.wrapping_mul(x2)));
	x5 = i8efd9c99f6e4b838(l, lid0, splat(u32::MAX), x0, x1, 60u32.wrapping_add(4u32.wrapping_mul(x2)));
	x6 = x3.wrapping_shr(10u32 as u32);
	let t0 = ifdf990ae77f4e02b(l, lid0, splat(u32::MAX), x0, x1, x5, x6.wrapping_mul(4u32), 4u32);
	x7 = t0 as u32;
	let t1 = ifdf990ae77f4e02b(l, lid0, splat(u32::MAX), x0, x1, x5, x6.wrapping_mul(4u32).wrapping_add(4u32), 4u32);
	x8 = t1 as u32;
	let t2 = i8efd9c99f6e4b838(l, lid0, splat(u32::MAX), x0, x1, 4u32);
	x9 = t2.wrapping_add(255u32).wrapping_shr(8u32 as u32);
	x10 = i5a8e63d4f8652547(l, lid0, splat(u32::MAX), 4u32, x9.wrapping_sub(x6.wrapping_mul(4u32)));
	x11 = x3.wrapping_shr(8u32 as u32) & 3u32;
	let t3: u32;
	if ((x11) == (0u32)) {
		t3 = 0u32;
	} else {
		let t4 = i5a8e63d4f8652547(l, lid0, splat(u32::MAX), x7.wrapping_add(2u32.wrapping_mul(x11.wrapping_sub(1u32))), x8);
		let t5 = ifdf990ae77f4e02b(l, lid0, splat(u32::MAX), x0, x1, x4, t4, 2u32);
		t3 = t5 as u32;
	}
	x12 = t3;
	let t6 = i5a8e63d4f8652547(l, lid0, splat(u32::MAX), x7.wrapping_add(2u32.wrapping_mul(x11)), x8);
	let t7 = ifdf990ae77f4e02b(l, lid0, splat(u32::MAX), x0, x1, x4, t6, 2u32);
	x13 = t7 as u32;
	x14 = x7.wrapping_add(2u32.wrapping_mul(x10));
	x15 = x3 & 255u32;
	x16 = 9259542123273814144u64;
	x17 = (x15 as u64).wrapping_mul(72340172838076673u64);
	x18 = x12;
	x19 = x12;
	loop {
		if !(x19 < x13) { break; }
		let t8 = i5a8e63d4f8652547(l, lid0, splat(u32::MAX), x14.wrapping_add(x19), x8);
		x20 = ifdf990ae77f4e02b(l, lid0, splat(u32::MAX), x0, x1, x4, t8, 8u32);
		x21 = (x20 | x16).wrapping_sub(x17 & (!x16));
		x22 = x16 & (((!x20) & x17) | ((!(x20 ^ x17)) & (!x21)));
		x23 = x13.wrapping_sub(x19);
		let t9: u64;
		if ((x23) >= (8u32)) {
			t9 = x22;
		} else {
			t9 = x22 & 1u64.wrapping_shl((8u32.wrapping_mul(x23) as u64) as u32).wrapping_sub(1u64);
		}
		let t10 = i810d938260f55650(l, lid0, splat(u32::MAX), t9);
		x18 = x18.wrapping_add(t10);
		x19 = x19.wrapping_add(8u32);
	}
	x12 = x18;
	let t11 = i8efd9c99f6e4b838(l, lid0, splat(u32::MAX), x0, x1, 16u32);
	x24 = t11.wrapping_shr((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) as u32) & 15u32;
	let t12 = i5a8e63d4f8652547(l, lid0, splat(u32::MAX), x7.wrapping_add(2u32.wrapping_mul(x10.wrapping_sub(1u32))), x8);
	let t13 = ifdf990ae77f4e02b(l, lid0, splat(u32::MAX), x0, x1, x4, t12, 2u32);
	x25 = t13 as u32;
	x26 = i5a8e63d4f8652547(l, lid0, splat(u32::MAX), x14.wrapping_add(x25).wrapping_add(x12.wrapping_mul(x24)), x8);
	let t14 = ifdf990ae77f4e02b(l, lid0, splat(u32::MAX), x0, x1, x4, x26, 8u32);
	let t15 = i23d466352d98c3fc(l, lid0, splat(u32::MAX), x24);
	res = t14 & t15;
	return res;
}

/// `wv_stride`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibdb7485fa58ac7c8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = 4u32.wrapping_add((x0.wrapping_add(496usize) as *const u32).read_unaligned());
	return res;
}

/// `wave_head_size_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibdbe3c5fb3bf1f1b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: u32 = 0;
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = 0u32;
		x13 = 16u32;
		x14 = 0u32;
		let mut t11 = live;
		loop {
			let t12: R<1>;
			let t13 = bits(&t11);
			if t13.count_ones() <= 2 {
				let mut t14 = [0u32; 16];
				let mut t15 = t13;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16 = i6c8e98bfafafbb28(l, lid0, splat(u32::MAX), x11);
					t14[j] = t16;
				}
				t12 = core::mem::transmute::<[u32; 16], R<1>>(t14);
			} else {
				let t17 = i6c8e98bfafafbb28(l, lid0, t11, x11);
				t12 = splat(t17);
			}
			let t18 = splat(x14);
			let t19: R<1> = R([vcltq_u32(t18[0], t12[0])]);
			t11 = R([vandq_u32(t11[0], t19[0])]);
			if !any(&t11) { break; }
			let t20: R<1>;
			let t21 = bits(&t11);
			if t21.count_ones() <= 2 {
				let mut t22 = [0u32; 16];
				let mut t23 = t21;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x11, x14, 3u32);
					t22[j] = t24;
				}
				t20 = core::mem::transmute::<[u32; 16], R<1>>(t22);
			} else {
				let t25 = ida1ddee9d697f8f3(l, lid0, t11, x11, x14, 3u32);
				t20 = splat(t25);
			}
			let t26 = ix_on(t11, t20);
			let t27 = ld_u32(x11 as *const u8, t26, 1);
			let t28: R<1> = R([vshlq_u32(t27[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
			let t29 = splat(6u32);
			let t30: R<1> = R([vceqq_u32(t28[0], t29[0])]);
			let t31: R<1> = R([vandq_u32(t30[0], t11[0])]);
			if any(&t31) {
				let t32 = x12;
				x12 = x12.wrapping_add(1u32);
			}
			let t33: R<1> = R([vandq_u32(t11[0], live[0])]);
			let t34 = x14;
			x14 = x14.wrapping_add(1u32);
		}
		loop {
			if !(x13 < 2u32.wrapping_mul(x12)) { break; }
			x13 = x13.wrapping_mul(2u32);
		}
		let t35 = i13d2d51d43a9d28e(l, lid0, live, arg5, 4u32, 384u32.wrapping_add(16u32.wrapping_mul(x13)) as u64);
		if !(t35) {
			return;
		}
		x15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		(x15.wrapping_add(320usize) as *mut u32).write_unaligned(x13);
		x16 = 0u32;
		loop {
			if !(x16 < 4u32.wrapping_mul(x13)) { break; }
			(x15.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(x16)) as u64) as usize) as *mut u32).write_unaligned(0u32);
			let t36 = x16;
			x16 = x16.wrapping_add(1u32);
		}
	}
}

/// `rr_entry`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibdc4475d5a554697(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	let t1 = i7dd8094e76f362e4(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<2>; 21])), x1);
	let t2 = splat(4u32);
	let t3: R<1> = R([vmulq_u32(t2[0], t1[0])]);
	let t4 = splat(336u32);
	let t5: R<1> = R([vaddq_u32(t4[0], t3[0])]);
	let t6: R<1> = R([t5[0]]);
	let t7 = (*x0)[3] + cat_w(t6, Z1);
	res = lda_u32(t7, live);
	return res;
}

/// `rr_string`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe161295ddf91a1d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>) -> R<1> {
	let mut x4_16: bool = false;
	let mut x4_17: u8 = 0;
	let mut x4_18: u16 = 0;
	let mut x4_20: u32 = 0;
	let [mut x3_8, mut x4_8, mut x3_12, mut x4_12] = [Z1; 4];
	let [mut x3_0, mut x4_0] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ic8a85980d2634ae8(l, lid0, live, x0, x1);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x3_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t2, 24);
	let t3 = addrs_w(x3_0, live);
	let t4 = ix_on(live, t1);
	x3_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 24);
	let t5 = ix_on(live, t1);
	x3_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 24);
	let t6 = i8617aed69e46bb67(l, lid0, live, x0, x1);
	let t7 = splat(46u32);
	let t8: R<1> = R([vcneq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vsubq_u32(x3_12[0], x3_8[0])]);
	let t10 = splat(2u32);
	let t11: R<1> = R([vcltq_u32(t9[0], t10[0])]);
	let t12: R<1> = R([vorrq_u32(t8[0], t11[0])]);
	let t13: R<1> = R([x3_8[0]]);
	let t14 = x3_0 + cat_w(t13, Z1);
	let t15 = lda_u8(t14, live);
	let t16 = splat(34i32 as u32);
	let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
	let t18: R<1> = R([vorrq_u32(t12[0], t17[0])]);
	let t19 = splat(1u32);
	let t20: R<1> = R([vsubq_u32(x3_12[0], t19[0])]);
	let t21: R<1> = R([t20[0]]);
	let t22 = x3_0 + cat_w(t21, Z1);
	let t23 = lda_u8(t22, live);
	let t24: R<1> = R([vcneq_u32(t23[0], t16[0])]);
	let t25: R<1> = R([vorrq_u32(t18[0], t24[0])]);
	let t26: R<1> = R([vandq_u32(live[0], t25[0])]);
	{
		let t27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t26[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], t26[0])]);
	}
	if any(&live) {
		x4_0 = splat64((0usize as *const u8) as usize as u64);
		let t28 = addrs_w(x4_0, live);
		let t29 = Z1;
		x4_8 = t29;
		x4_12 = t29;
		x4_16 = false;
		x4_17 = 0u8;
		x4_18 = 0u16;
		x4_20 = 0u32;
		x4_0 = x3_0;
		let t30 = addrs_w(x4_0, live);
		x4_8 = R([vaddq_u32(x3_8[0], t19[0])]);
		x4_12 = R([vsubq_u32(x3_12[0], t19[0])]);
		x4_16 = 1i32 != 0;
		sta_u64(x2, live, x4_0);
		let t31 = x2 + splat64(8u64);
		sta_u32(t31, live, x4_8);
		let t32 = x2 + splat64(12u64);
		sta_u32(t32, live, x4_12);
		let t33 = x2 + splat64(16u64);
		let t34 = core::mem::transmute::<R<2>, [u32; 32]>(t33);
		let t35 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t35[j] != 0 { ((((t34[16 + j] as u64) << 32 | t34[j] as u64) as usize as *const u8) as *mut u8).write_unaligned(x4_16 as u8); } }
		let t36 = x2 + splat64(17u64);
		let t37 = splat(x4_17 as u32);
		sta_u8(t36, live, t37);
		let t38 = x2 + splat64(18u64);
		let t39 = splat(x4_18 as u32);
		sta_u16(t38, live, t39);
		let t40 = x2 + splat64(20u64);
		let t41 = splat(x4_20);
		sta_u32(t40, live, t41);
		let mut t42 = [[0u8; 24]; 16];
		let t43 = core::mem::transmute::<R<2>, [u32; 32]>(x4_0);
		let t44 = core::mem::transmute::<R<1>, [u32; 16]>(x4_8);
		let t45 = core::mem::transmute::<R<1>, [u32; 16]>(x4_12);
		for j in 0..16 { (t42[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t43[16 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8); (t42[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t44[j]); (t42[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t45[j]); (t42[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x4_16); (t42[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x4_17); (t42[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x4_18); (t42[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20); }
		let t46: R<1>;
		let t47 = bits(&live);
		if t47.count_ones() <= 2 {
			let mut t48 = [0u32; 16];
			let mut t49 = t47;
			while t49 != 0 {
				let j = t49.trailing_zeros() as usize;
				t49 &= t49 - 1;
				let t50: *const u8 = ((t42.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t51 = i6e5766a3a7982b13(l, lid0, splat(u32::MAX), t50);
				t48[j] = vgetq_lane_u32::<0>(t51[0]);
			}
			t46 = core::mem::transmute::<[u32; 16], R<1>>(t48);
		} else {
			t46 = i177fc53c00029a23(l, lid0, live, t42.as_ptr() as *const u8, 0u32);
		}
		res = R([vbslq_u32(live[0], t46[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `runs_nets`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe37619447d73233(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	res = x0.wrapping_add((x0.wrapping_add(624usize) as *const u64).read_unaligned() as usize);
	return res;
}

/// `ic_runs`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe3b12774145c74b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	let t0 = idbd574e8f70b9cd0(l, lid0, live, x0, 56u32, 8u32);
	res = x0.wrapping_add((t0 as u64) as usize);
	return res;
}

/// `text_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe52f8ac600b8d44(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: &mut R<1>, x2: &mut R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: bool = (x0.wrapping_add(16usize) as *const bool).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(t1[0], live[0])]);
	if any(&t2) {
		res = Z1;
		return res;
	}
	let t3 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
	let t4 = splat(1u32);
	let t5: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t4[0])]);
	(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t5[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
	let t6 = ix_on(live, t3);
	x3 = ld_u8(a1 as *const u8, t6, 1);
	let t7 = splat(92u32);
	let t8: R<1> = R([vcneq_u32(x3[0], t7[0])]);
	let t9: R<1> = R([vorrq_u32(vdupq_n_u32(if !a2 { u32::MAX } else { 0 }), t8[0])]);
	let t10: R<1> = R([vandq_u32(t9[0], live[0])]);
	if any(&t10) {
		let t11 = splat(128u32);
		let t12: R<1> = R([vcltq_u32(x3[0], t11[0])]);
		let mut t13 = Z1;
		let t14: R<1> = R([vandq_u32(live[0], t12[0])]);
		let t15: R<1> = R([vbicq_u32(live[0], t12[0])]);
		{
			t13 = R([vbslq_u32(t14[0], t4[0], t13[0])]);
		}
		{
			let t16 = splat(224u32);
			let t17: R<1> = R([vcltq_u32(x3[0], t16[0])]);
			let mut t18 = Z1;
			let t19: R<1> = R([vandq_u32(t15[0], t17[0])]);
			let t20: R<1> = R([vbicq_u32(t15[0], t17[0])]);
			{
				let t21 = splat(2u32);
				t18 = R([vbslq_u32(t19[0], t21[0], t18[0])]);
			}
			{
				let t22 = splat(240u32);
				let t23: R<1> = R([vcltq_u32(x3[0], t22[0])]);
				let mut t24 = Z1;
				let t25: R<1> = R([vandq_u32(t20[0], t23[0])]);
				let t26: R<1> = R([vbicq_u32(t20[0], t23[0])]);
				{
					let t27 = splat(3u32);
					t24 = R([vbslq_u32(t25[0], t27[0], t24[0])]);
				}
				{
					let t28 = splat(4u32);
					t24 = R([vbslq_u32(t26[0], t28[0], t24[0])]);
				}
				t18 = R([vbslq_u32(t20[0], t24[0], t18[0])]);
			}
			t13 = R([vbslq_u32(t15[0], t18[0], t13[0])]);
		}
		x4 = t13;
		(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x3[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
		x5 = 1u32;
		loop {
			let t29 = splat(x5);
			let t30: R<1> = R([vcltq_u32(t29[0], x4[0])]);
			let t31: R<1> = R([vcltq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t0[0])]);
			let t32: R<1> = R([vandq_u32(t30[0], t31[0])]);
			let t33: R<1> = R([vandq_u32(t32[0], live[0])]);
			if !any(&t33) { break; }
			let t34 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
			let t35: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t4[0])]);
			(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t35[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
			let t36 = ix_on(live, t34);
			let t37 = ld_u8(a1 as *const u8, t36, 1);
			let t38: R<1> = R([vshlq_u32(t37[0], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))]);
			let t39: R<1> = R([vorrq_u32((*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0], t38[0])]);
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t39[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			let t40 = x5;
			x5 = x5.wrapping_add(1u32);
		}
		res = x4;
		return res;
	}
	let t41: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t0[0])]);
	let t42: R<1> = R([vandq_u32(t41[0], live[0])]);
	if any(&t42) {
		let t43 = if4a548d2324559dc(l, lid0, live, t7, &mut (*x2));
		res = splat(t43);
		return res;
	}
	let t44 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
	let t45: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t4[0])]);
	(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t45[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
	let t46 = ix_on(live, t44);
	x6 = ld_u8(a1 as *const u8, t46, 1);
	let t47 = R([vdupq_n_u32(6)]);
	let t48: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(117u32)), vdupq_n_u32(5), t47[0])]);
	let t49: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(114u32)), vdupq_n_u32(4), t48[0])]);
	let t50: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(116u32)), vdupq_n_u32(3), t49[0])]);
	let t51: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(110u32)), vdupq_n_u32(2), t50[0])]);
	let t52: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(92u32)), vdupq_n_u32(1), t51[0])]);
	let t53: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(34u32)), Z, t52[0])]);
	let t54 = t53;
	't55: {
		let t56: R<1> = R([vandq_u32(live[0], vcleq_u32(t54[0], Z))]);
		if any(&t56) {
			let t57 = splat(34u32);
			let t58 = if4a548d2324559dc(l, lid0, t56, t57, &mut (*x2));
			let t59 = splat(t58);
			res = R([vbslq_u32(t56[0], t59[0], res[0])]);
			live = R([vbicq_u32(live[0], t56[0])]);
		}
		let t60: R<1> = R([vandq_u32(live[0], vcleq_u32(t54[0], vdupq_n_u32(1)))]);
		if any(&t60) {
			let t61 = if4a548d2324559dc(l, lid0, t60, t7, &mut (*x2));
			let t62 = splat(t61);
			res = R([vbslq_u32(t60[0], t62[0], res[0])]);
			live = R([vbicq_u32(live[0], t60[0])]);
		}
		let t63: R<1> = R([vandq_u32(live[0], vcleq_u32(t54[0], vdupq_n_u32(2)))]);
		if any(&t63) {
			let t64 = splat(10u32);
			let t65 = if4a548d2324559dc(l, lid0, t63, t64, &mut (*x2));
			let t66 = splat(t65);
			res = R([vbslq_u32(t63[0], t66[0], res[0])]);
			live = R([vbicq_u32(live[0], t63[0])]);
		}
		let t67: R<1> = R([vandq_u32(live[0], vcleq_u32(t54[0], vdupq_n_u32(3)))]);
		if any(&t67) {
			let t68 = splat(9u32);
			let t69 = if4a548d2324559dc(l, lid0, t67, t68, &mut (*x2));
			let t70 = splat(t69);
			res = R([vbslq_u32(t67[0], t70[0], res[0])]);
			live = R([vbicq_u32(live[0], t67[0])]);
		}
		let t71: R<1> = R([vandq_u32(live[0], vcleq_u32(t54[0], vdupq_n_u32(4)))]);
		if any(&t71) {
			let t72 = splat(13u32);
			let t73 = if4a548d2324559dc(l, lid0, t71, t72, &mut (*x2));
			let t74 = splat(t73);
			res = R([vbslq_u32(t71[0], t74[0], res[0])]);
			live = R([vbicq_u32(live[0], t71[0])]);
		}
		let t75: R<1> = R([vandq_u32(live[0], vcleq_u32(t54[0], vdupq_n_u32(5)))]);
		if any(&t75) {
			let t76 = i64e0c9f3bfe358cb(l, lid0, t75, x0, &mut (*x1));
			x7 = R([vbslq_u32(t75[0], t76[0], x7[0])]);
			let t77 = splat(4294967295u32);
			let t78: R<1> = R([vceqq_u32(x7[0], t77[0])]);
			let mut t79 = Z1;
			let t80: R<1> = R([vandq_u32(t75[0], t78[0])]);
			let t81: R<1> = R([vbicq_u32(t75[0], t78[0])]);
			{
				t79 = R([vbslq_u32(t80[0], t77[0], t79[0])]);
			}
			if any(&t81) {
				let t82 = if4a548d2324559dc(l, lid0, t81, x7, &mut (*x2));
				let t83 = splat(t82);
				t79 = R([vbslq_u32(t81[0], t83[0], t79[0])]);
			}
			res = R([vbslq_u32(t75[0], t79[0], res[0])]);
			live = R([vbicq_u32(live[0], t75[0])]);
		}
		let t84: R<1> = R([vandq_u32(live[0], vcleq_u32(t54[0], vdupq_n_u32(6)))]);
		if any(&t84) {
			let t85 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
			let t86: R<1> = R([vsubq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t4[0])]);
			(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t84[0], t86[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
			let t87 = if4a548d2324559dc(l, lid0, t84, t7, &mut (*x2));
			let t88 = splat(t87);
			res = R([vbslq_u32(t84[0], t88[0], res[0])]);
			live = R([vbicq_u32(live[0], t84[0])]);
		}
	}
	res
}

/// `house_word`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe660331f38e0100(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if (40u32) == 8u32 && ((x1.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add((8u32).wrapping_mul(x2))) as u64) + 15 * ((40u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x0 as *const u8).add((x1.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(8u32.wrapping_mul(x2)) as usize) * 1);
		let t2 = vld2q_u32((t1 as *const u32).add(0));
		t0 = R([t2.0, t2.1]);
	} else {
		let mut t3 = Z2;
		if ((x1.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add((8u32).wrapping_mul(x2))) as u64) + 15 * ((40u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t4 = (x0 as *const u8).add((x1.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(8u32.wrapping_mul(x2)) as usize) * 1);
			let t5 = (40u32 as usize) * 1;
			t3 = ldj_u64(|j| t4.add(j * t5) as *const u8);
		} else {
			let t6: R<1> = R([vmlaq_u32(vdupq_n_u32(x1.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(8u32.wrapping_mul(x2))), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(40u32))]);
			let t7 = ix_on(live, t6);
			t3 = ld_u64(x0 as *const u8, t7, 1);
		}
		t0 = t3;
	}
	res = t0;
	return res;
}

/// `consolidate_passes_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe9eaf7ab9df5277(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let [mut x12_16, mut x12_20] = [Z1; 2];
	let mut x12_0 = Z2;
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
		let t11 = i2c9bed2bcd406934(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = i9f1df5d194b99a0f(l, lid0, live, t12, t15);
		let t17 = ix_on(live, t13);
		x12_0 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t17, 64);
		let t18 = addrs_w(x12_0, live);
		let t19 = ix_on(live, t13);
		x12_16 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16) as *const u8, t19, 64);
		let t20 = ix_on(live, t13);
		x12_20 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(20) as *const u8, t20, 64);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t21 = ix_on(live, t13);
		let t22 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t21, 40);
		i58dd4affcfa3fd18(l, lid0, live, t11.as_ptr() as *const u8, 0u32, x12_0, 12u32, x12_0, x12_16, x12_20, t22, x10);
	}
}

/// `rr_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibea41bb96d39ef7a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>, x6: *const u8) -> [u8; 168] {
	let mut x7 = [0u8; 168];
	let mut live = k;
	let mut res: [u8; 168] = [0u8; 168];
	if !any(&live) { return res; }
	let t0 = x0 + x1;
	let t1 = core::mem::transmute::<R<2>, [u32; 32]>(t0);
	let t2 = bits(&live);
	if t2 != 0 { let j = 31 - t2.leading_zeros() as usize; ((x7.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t1[16 + j] as u64) << 32 | t1[j] as u64) as u64 as usize as *const u8); }
	let t3 = x2 + x3;
	let t4 = core::mem::transmute::<R<2>, [u32; 32]>(t3);
	let t5 = bits(&live);
	if t5 != 0 { let j = 31 - t5.leading_zeros() as usize; ((x7.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(((t4[16 + j] as u64) << 32 | t4[j] as u64) as u64 as usize as *const u8); }
	let t6 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
	let t7 = bits(&live);
	if t7 != 0 { let j = 31 - t7.leading_zeros() as usize; ((x7.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(((t6[16 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); }
	((x7.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(x6);
	let t8: *const u8 = ((x7.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const *const u8).read_unaligned();
	let t9 = splat64(t8 as usize as u64);
	let t10 = splat64((x7.as_mut_ptr() as *const u8).wrapping_add(32usize) as usize as u64);
	ifbc44c644352c743(l, lid0, live, t9, x4, t10);
	res = ((x7.as_mut_ptr() as *const u8) as *const [u8; 168]).read_unaligned();
	return res;
}

/// `clif_f16_view`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibec2856a1e328437(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x1 + splat64((x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	res = lda_u32(t0, live);
	return res;
}


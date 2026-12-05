//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `chunk_rows`.
#[inline]
pub(super) unsafe fn iee58707c3c356a0e(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = 1u64.wrapping_shl((x1.wrapping_add(x0.checked_div(4u32).unwrap_or(0)).wrapping_sub(2u32) as u64) as u32);
	return res;
}

/// `wv_px_code`.
pub(super) unsafe fn iee72b981b358870e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> R<2> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x7, mut x8] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = ifc2dc792248371e5(l, lid0, live, x0, x3);
	x5 = ice037572c33bfb1c(l, lid0, live, x0, t0, x4);
	x6 = if0a5a4c89b79c623(l, lid0, live, x0, x5);
	let t1 = i3abc32d4dd4c7f9e(l, lid0, live, x6);
	let mut t2: bool = t1;
	if !t2 {
		let t3 = ifb066e14d7cc12e7(l, lid0, live, x0, x5);
		t2 = t3 != 255u32;
	}
	let mut t4: bool = t2;
	if !t4 {
		t4 = x6 == 7u32;
	}
	let mut t5: bool = t4;
	if !t5 {
		t5 = x6 == 5u32;
	}
	let mut t6: bool = t5;
	if !t6 {
		let t7 = i0f1bf1c1546fc93c(l, lid0, live, x0, x5);
		t6 = t7 == 2u32;
	}
	if t6 {
		res = Z2;
		return res;
	}
	let t8 = i363b06b5ed58c25c(l, lid0, live, x0, x5);
	x7 = i2b9699e1792e407b(l, lid0, live, x1, t8);
	let t9 = splat(4294967295u32);
	let t10 = ceq_r(x7, t9);
	let t11 = live & t10;
	{
		let t12 = Z2;
		res = bsl_r(t11, t12, res);
		live = live & !t11;
	}
	if any(&live) {
		let t13: R<2>;
		let t14 = bits(&live);
		if t14.count_ones() <= 2 {
			let t15 = words2(x7);
			let mut t16 = [0u32; 8];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x1, t15[j], 4u32);
				t16[j] = t18;
			}
			t13 = regs2(t16);
		} else {
			let t19 = splat64(x1 as usize as u64);
			t13 = iac98e9ce7091c25a(l, lid0, live, t19, x7, 4u32);
		}
		x8 = t13;
		let t20 = ceq_r(x8, t9);
		let t21: R<2> = R(core::array::from_fn(|r| vshlq_u32(x8[r], vdupq_n_s32(-3))));
		let t22 = splat(x2);
		let t23 = cne_r(t21, t22);
		let t24 = t20 | t23;
		let t25 = live & !t24;
		let mut t26: R<2> = t24;
		if any(&t25) {
			let t27: R<2>;
			let t28 = bits(&t25);
			if t28.count_ones() <= 2 {
				let t29 = words2(x8);
				let mut t30 = [0u32; 8];
				let mut t31 = t28;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), x1, t29[j]);
					t30[j] = if t32 { u32::MAX } else { 0 };
				}
				t27 = regs2(t30);
			} else {
				let t33 = splat64(x1 as usize as u64);
				t27 = i8012ae76150c141c(l, lid0, t25, t33, x8);
			}
			let t34 = !t27;
			t26 = bsl_r(t25, t34, t26);
		}
		let t35 = live & t26;
		{
			let t36 = Z2;
			res = bsl_r(t35, t36, res);
			live = live & !t35;
		}
		if any(&live) {
			let t37: R<2> = R(core::array::from_fn(|r| vandq_u32(x8[r], vdupq_n_u32(7u32))));
			let t38: R<2>;
			let t39 = bits(&live);
			if t39.count_ones() <= 2 {
				let mut t40 = [0u32; 8];
				let mut t41 = t39;
				while t41 != 0 {
					let j = t41.trailing_zeros() as usize;
					t41 &= t41 - 1;
					let t42 = i5c98f649f3f9f57b(l, lid0, splat(u32::MAX), x0, x5);
					t40[j] = vgetq_lane_u32::<0>(t42[0]);
				}
				t38 = regs2(t40);
			} else {
				t38 = i5c98f649f3f9f57b(l, lid0, live, x0, x5);
			}
			let t43: R<2> = R(core::array::from_fn(|r| vshlq_u32(t38[r], vdupq_n_s32((8u32 & 31) as i32))));
			let t44 = t37 | t43;
			let t45 = splat(1u32);
			let t46 = t44 + t45;
			res = bsl_r(live, t46, res);
			live = live & !live;
		}
	}
	res
}

/// `delta_touch`.
#[inline]
pub(super) unsafe fn ieed7a9f8320a919b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1 = live & t0;
	{
		let t2 = splat(x1);
		let t3 = i1e5b5188ef48fa5e(l, lid0, t1, x0, t2);
	}
}

/// `consolidate_passes_items_n`.
pub(super) unsafe fn ief1e61236c7f4f8c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, x6_44);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i87c56e5e4d20cdae(l, lid0, live, x7_0, 12u32, x6_44);
	return res;
}

/// `clif_col_at`.
pub(super) unsafe fn ief37e0268e2e6fe0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u64 = 0;
	let mut x15: u64 = 0;
	let mut x16: u64 = 0;
	let mut x17: u64 = 0;
	let mut x18: u64 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = (x0.wrapping_add((x4 as u64) as usize) as *const u32).read_unaligned();
	x8 = x5;
	x9 = x6 as u64;
	x10 = x9.wrapping_shr(((x8 & 63u32) as u64) as u32);
	x11 = x10.wrapping_add(1u64);
	x12 = i99da79998611ed9f(l, lid0, live, x11);
	x13 = 63u32.wrapping_sub(x12);
	x14 = 1u64;
	x15 = x14.wrapping_shl(((x13 & 63u32) as u64) as u32);
	x16 = x15.wrapping_add(18446744073709551615u64);
	x17 = x16.wrapping_shl(((x8 & 63u32) as u64) as u32);
	x18 = x9.wrapping_sub(x17);
	x19 = x8.wrapping_add(x13);
	x20 = x19.wrapping_add(18446744073709551614u64 as u32);
	x21 = x18.wrapping_shr(((x20 & 63u32) as u64) as u32) as u32;
	let t0: u32;
	if ((2u32) < (32u32)) {
		t0 = x13.wrapping_shl(2u32 as u32);
	} else {
		t0 = 0u32;
	}
	x22 = t0;
	x23 = x22.wrapping_add(x21);
	let t1: u32;
	if ((((x20) & (63u32))) < (32u32)) {
		t1 = (x14 as u32).wrapping_shl((x20 & 31u32) as u32);
	} else {
		t1 = 0u32;
	}
	x24 = t1;
	x25 = x24.wrapping_add(18446744073709551615u64 as u32);
	x26 = (x18 as u32) & x25;
	let t2: u32;
	if ((3u32) < (32u32)) {
		t2 = x23.wrapping_shl(3u32 as u32);
	} else {
		t2 = 0u32;
	}
	x27 = t2;
	x28 = x4.wrapping_add(x27);
	x29 = (x0.wrapping_add((x28.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	x30 = x4.wrapping_add(x29);
	x31 = x7;
	x32 = x26.wrapping_mul(x31);
	x33 = x30.wrapping_add(x32);
	res = x33;
	return res;
}

/// `state_get`.
#[inline]
pub(super) unsafe fn ief3ff78d03e8ad29(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i75e24929c3064415(l, lid0, live, x0, x1, x2);
	let t1 = i88b2b371ef6be234(l, lid0, live, x0, t0);
	res = i28cd41d04e698da9(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `own_live`.
pub(super) unsafe fn ief4f91ae39486cbc(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3b: *const u8, x3i: u32, x4: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i97aba4e36655b56f(l, lid0, live, x3b, x3i, x4);
	let t1 = !t0;
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x5 = i3ce62223eb65716c(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5 = cne_r(x6, x2);
			t4 = t4 & t5;
			if !any(&t4) { break; }
			let t6 = ic82fd22c545d7b01(l, lid0, t4, x0, x6);
			let t7 = i6462ef23ed64044e(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3b, x3i, x5, x4);
			let t8 = t4 & t7;
			{
				let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t8, t9, res);
				live = live & !t8;
			}
			let t10 = t4 & live;
			if any(&t10) {
				let t11 = iota(0u32);
				let t12 = ix_on(t10, t11);
				x6 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t12, 80);
			}
			let t13 = t4 & live;
			t4 = t4 & live;
		}
		if any(&live) {
			let t14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t14, res);
			live = live & !live;
		}
	}
	res
}

/// `wv_outputs`.
pub(super) unsafe fn ief797fc8fc2a002f(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: R<2>, x10: u32, x11: R<4>, x12: R<2>) -> R<2> {
    let a0: *const u8 = (x6.wrapping_add(24usize) as *const *const u8).read_unaligned();
	let mut x14: u32 = 0;
	let [mut x13, mut x16, mut x17, mut x19, mut x20, mut x21, mut x22, mut x24, mut x25, mut x26] = [Z2; 10];
	let [mut x15, mut x18, mut x23] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = i57573a10148c7564(l, lid0, live, t0, x9);
	let t2 = i9bf1d2051ef4eca5(l, lid0, live, t1);
	let t3 = live & t2;
	if any(&t3) {
		let t4 = ne64(x11, splat64(0u64));
		let t5 = t4 & t3;
		if any(&t5) {
			let t6 = bits(&t3);
			if t6.count_ones() <= 2 {
				let t7 = words4(x11);
				let t8 = words2(x12);
				let mut t9 = t6;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					i801f0b8e448c8dac(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, t8[j], 1i32, 4294967295u32, 0u32);
				}
			} else {
				let t10 = splat64(x7 as usize as u64);
				let t11 = iota(x8);
				let t12 = splat(1i32 as u32);
				let t13 = splat(4294967295u32);
				let t14 = Z2;
				i3256699002eb6545(l, lid0, t3, t10, t11, x11, x12, t12, t13, t14);
			}
		}
		let t15 = splat(1u32);
		res = bsl_r(t3, t15, res);
		live = live & !t3;
	}
	if any(&live) {
		let t16: R<2>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let mut t18 = [0u32; 8];
			let mut t19 = t17;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 0u32);
				t18[j] = t20;
			}
			t16 = regs2(t18);
		} else {
			let t21 = splat64(x7 as usize as u64);
			let t22 = iota(x8);
			let t23 = Z2;
			t16 = i3440cf059c1b5924(l, lid0, live, t21, t22, t23);
		}
		let t24 = ix_on(live, t16);
		let t25 = ld_u32(x7 as *const u8, t24, 1);
		let t26: R<2>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let t28 = words2(t25);
			let mut t29 = [0u32; 8];
			let mut t30 = t27;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = ic9e63fa5ddec24e2(l, lid0, splat(u32::MAX), x1, t28[j]);
				t29[j] = t31;
			}
			t26 = regs2(t29);
		} else {
			t26 = i5ea6efd146c1e7fe(l, lid0, live, x1, t25);
		}
		let t32 = Z2;
		let t33 = cne_r(t26, t32);
		let t34 = live & t33;
		if any(&t34) {
			let t35 = splat64(x4 as usize as u64);
			let t36 = iota(x8);
			let t37 = ic62722e6e7455203(l, lid0, t34, arg0, x1, t35, x7, t36, x6);
			let t38 = id500c28021a45ff1(l, lid0, t34, t37.as_ptr() as *const u8, 0u32, x5, x9, x11, x12);
			res = bsl_r(t34, t38, res);
			live = live & !t34;
		}
		if any(&live) {
			let t39: R<2>;
			let t40 = bits(&live);
			if t40.count_ones() <= 2 {
				let mut t41 = [0u32; 8];
				let mut t42 = t40;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 1u32);
					t41[j] = t43;
				}
				t39 = regs2(t41);
			} else {
				let t44 = splat64(x7 as usize as u64);
				let t45 = iota(x8);
				let t46 = splat(1u32);
				t39 = i3440cf059c1b5924(l, lid0, live, t44, t45, t46);
			}
			let t47 = ix_on(live, t39);
			x13 = ld_u32(x7 as *const u8, t47, 1);
			let t48 = i340d0c9cdf78bee2(l, lid0, live, arg0, x2, x13, x3, a0);
			let t49: R<4>;
			let t50 = bits(&live);
			if t50.count_ones() <= 2 {
				let t51 = words2(x13);
				let mut t52 = [0u32; 16];
				let mut t53 = t50;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = i3fb2d955a343f832(l, lid0, splat(u32::MAX), x2, t51[j]);
					let t55: u64 = t54 as u64;
					t52[j] = t55 as u32;
					t52[8 + j] = (t55 >> 32) as u32;
				}
				t49 = regs4(t52);
			} else {
				t49 = i0f38248479890c42(l, lid0, live, x2, x13);
			}
			x15 = t49;
			x16 = t32;
			let mut t56: bool = x10 == 1u32;
			if !t56 {
				t56 = x10 == 2u32;
			}
			if t56 {
				let t57: R<2>;
				let t58 = bits(&live);
				if t58.count_ones() <= 2 {
					let t59 = words2(x9);
					let mut t60 = [0u32; 8];
					let mut t61 = t58;
					while t61 != 0 {
						let j = t61.trailing_zeros() as usize;
						t61 &= t61 - 1;
						let t62 = ia8c1ceacce0f0c69(l, lid0, splat(u32::MAX), x1, t59[j]);
						t60[j] = t62;
					}
					t57 = regs2(t60);
				} else {
					let t63 = splat64(x1 as usize as u64);
					t57 = ic0feac778f5355a9(l, lid0, live, t63, x9);
				}
				x17 = t57;
				let t64: R<4>;
				let t65 = bits(&live);
				if t65.count_ones() <= 2 {
					let t66 = words4(x15);
					let t67 = words2(x9);
					let mut t68 = [0u32; 16];
					let mut t69 = t65;
					while t69 != 0 {
						let j = t69.trailing_zeros() as usize;
						t69 &= t69 - 1;
						let t70: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
						let t71 = i06b1e04fb978e758(l, lid0, x1, t70, ((t66[8 + j] as u64) << 32 | t66[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t67[j]);
						t68[j] = vgetq_lane_u32::<0>(t71[0]);
						t68[8 + j] = vgetq_lane_u32::<0>(t71[2]);
					}
					t64 = regs4(t68);
				} else {
					let t72 = iota(0u32);
					let t73: R<2> = R(core::array::from_fn(|r| vmulq_u32(t72[r], vdupq_n_u32(176))));
					let t74: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t72[r], vdupq_n_u32(176))));
					let t75 = cat_w(lo(t73), lo(t74));
					let t76 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t75;
					let t77 = cat_w(lo(t76), hi(t76));
					t64 = ic2abbc6f3f2bd250(l, lid0, live, x1, t77, x15, x7, x8, x9);
				}
				x18 = t64;
				x19 = lo(x18);
				let t78 = shr64(x18, 32u64 as u32);
				x20 = lo(t78);
				let t79: R<2>;
				let t80 = bits(&live);
				if t80.count_ones() <= 2 {
					let t81 = words2(x20);
					let t82 = words2(x19);
					let mut t83 = [0u32; 8];
					let mut t84 = t80;
					while t84 != 0 {
						let j = t84.trailing_zeros() as usize;
						t84 &= t84 - 1;
						let t85: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
						let t86 = i1ec0ee397c863d8b(l, lid0, splat(u32::MAX), t85, t81[j], t82[j]);
						t83[j] = vgetq_lane_u32::<0>(t86[0]);
					}
					t79 = regs2(t83);
				} else {
					t79 = i52ad3dd8484a4ae0(l, lid0, live, t48.as_ptr() as *const u8, 0u32, x20, x19);
				}
				x21 = t79;
				let mut t87 = live;
				loop {
					let t88 = splat(4294967295u32);
					let t89 = cne_r(x21, t88);
					t87 = t87 & t89;
					if !any(&t87) { break; }
					let t90: R<2>;
					let t91 = bits(&t87);
					if t91.count_ones() <= 2 {
						let t92 = words4(x15);
						let t93 = words2(x9);
						let t94 = words2(x21);
						let mut t95 = [0u32; 8];
						let mut t96 = t91;
						while t96 != 0 {
							let j = t96.trailing_zeros() as usize;
							t96 &= t96 - 1;
							let t97: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t98 = i9d9c3623d2e545e8(l, lid0, x1, t97, ((t92[8 + j] as u64) << 32 | t92[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t93[j], t94[j]);
							t95[j] = vgetq_lane_u32::<0>(t98[0]);
						}
						t90 = regs2(t95);
					} else {
						let t99 = iota(0u32);
						let t100: R<2> = R(core::array::from_fn(|r| vmulq_u32(t99[r], vdupq_n_u32(176))));
						let t101: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t99[r], vdupq_n_u32(176))));
						let t102 = cat_w(lo(t100), lo(t101));
						let t103 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t102;
						let t104 = cat_w(lo(t103), hi(t103));
						t90 = i8dd689732523d8ca(l, lid0, t87, x1, t104, x15, x7, x8, x9, x21);
					}
					let t105 = t87 & t90;
					{
						let t106 = ne64(x11, splat64(0u64));
						let t107 = t106 & t105;
						if any(&t107) {
							let t108 = x12 + x16;
							let t109 = bits(&t105);
							if t109.count_ones() <= 2 {
								let t110 = words4(x11);
								let t111 = words2(t108);
								let t112 = words2(x17);
								let t113 = words2(x21);
								let mut t114 = t109;
								while t114 != 0 {
									let j = t114.trailing_zeros() as usize;
									t114 &= t114 - 1;
									i801f0b8e448c8dac(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t110[8 + j] as u64) << 32 | t110[j] as u64) as usize as *const u8, t111[j], 1i32, t112[j], t113[j]);
								}
							} else {
								let t115 = splat64(x7 as usize as u64);
								let t116 = iota(x8);
								let t117 = splat(1i32 as u32);
								i3256699002eb6545(l, lid0, t105, t115, t116, x11, t108, t117, x17, x21);
							}
						}
						let t118 = x16;
						x16 = x16 - t105;
					}
					let t119 = t87 & live;
					let t120: R<2>;
					let t121 = bits(&t119);
					if t121.count_ones() <= 2 {
						let t122 = words2(x20);
						let t123 = words2(x19);
						let t124 = words2(x21);
						let mut t125 = [0u32; 8];
						let mut t126 = t121;
						while t126 != 0 {
							let j = t126.trailing_zeros() as usize;
							t126 &= t126 - 1;
							let t127: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t128 = i7a45d6160835bfb9(l, lid0, splat(u32::MAX), t127, t122[j], t123[j], t124[j]);
							t125[j] = vgetq_lane_u32::<0>(t128[0]);
						}
						t120 = regs2(t125);
					} else {
						let t129 = iota(0u32);
						let t130: R<2> = R(core::array::from_fn(|r| vmulq_u32(t129[r], vdupq_n_u32(176))));
						let t131: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t129[r], vdupq_n_u32(176))));
						let t132 = cat_w(lo(t130), lo(t131));
						let t133 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t132;
						let t134 = cat_w(lo(t133), hi(t133));
						t120 = ic6695213fc4b67a3(l, lid0, t119, t134, x20, x19, x21);
					}
					x21 = t120;
				}
				res = bsl_r(live, x16, res);
				live = live & !live;
			}
			if any(&live) {
				if ((x10) == (3u32)) {
					x22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					let t135: R<4>;
					let t136 = bits(&live);
					if t136.count_ones() <= 2 {
						let t137 = words4(x15);
						let t138 = words2(x9);
						let mut t139 = [0u32; 16];
						let mut t140 = t136;
						while t140 != 0 {
							let j = t140.trailing_zeros() as usize;
							t140 &= t140 - 1;
							let t141: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t142 = i06b1e04fb978e758(l, lid0, x1, t141, ((t137[8 + j] as u64) << 32 | t137[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t138[j]);
							t139[j] = vgetq_lane_u32::<0>(t142[0]);
							t139[8 + j] = vgetq_lane_u32::<0>(t142[2]);
						}
						t135 = regs4(t139);
					} else {
						let t143 = iota(0u32);
						let t144: R<2> = R(core::array::from_fn(|r| vmulq_u32(t143[r], vdupq_n_u32(176))));
						let t145: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t143[r], vdupq_n_u32(176))));
						let t146 = cat_w(lo(t144), lo(t145));
						let t147 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t146;
						let t148 = cat_w(lo(t147), hi(t147));
						t135 = ic2abbc6f3f2bd250(l, lid0, live, x1, t148, x15, x7, x8, x9);
					}
					x23 = t135;
					x24 = lo(x23);
					let t149 = shr64(x23, 32u64 as u32);
					x25 = lo(t149);
					let t150: R<2>;
					let t151 = bits(&live);
					if t151.count_ones() <= 2 {
						let t152 = words2(x25);
						let t153 = words2(x24);
						let mut t154 = [0u32; 8];
						let mut t155 = t151;
						while t155 != 0 {
							let j = t155.trailing_zeros() as usize;
							t155 &= t155 - 1;
							let t156: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t157 = i1ec0ee397c863d8b(l, lid0, splat(u32::MAX), t156, t152[j], t153[j]);
							t154[j] = vgetq_lane_u32::<0>(t157[0]);
						}
						t150 = regs2(t154);
					} else {
						t150 = i52ad3dd8484a4ae0(l, lid0, live, t48.as_ptr() as *const u8, 0u32, x25, x24);
					}
					x26 = t150;
					let mut t158 = live;
					let mut t159 = Z2;
					loop {
						let t160 = splat(4294967295u32);
						let t161 = cne_r(x26, t160);
						t158 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t158[r], t159[r]), t161[r])));
						if !any(&t158) { break; }
						let t162: R<2>;
						let t163 = bits(&t158);
						if t163.count_ones() <= 2 {
							let t164 = words4(x15);
							let t165 = words2(x9);
							let t166 = words2(x26);
							let mut t167 = [0u32; 8];
							let mut t168 = t163;
							while t168 != 0 {
								let j = t168.trailing_zeros() as usize;
								t168 &= t168 - 1;
								let t169: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
								let t170 = i9d9c3623d2e545e8(l, lid0, x1, t169, ((t164[8 + j] as u64) << 32 | t164[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t165[j], t166[j]);
								t167[j] = vgetq_lane_u32::<0>(t170[0]);
							}
							t162 = regs2(t167);
						} else {
							let t171 = iota(0u32);
							let t172: R<2> = R(core::array::from_fn(|r| vmulq_u32(t171[r], vdupq_n_u32(176))));
							let t173: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t171[r], vdupq_n_u32(176))));
							let t174 = cat_w(lo(t172), lo(t173));
							let t175 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t174;
							let t176 = cat_w(lo(t175), hi(t175));
							t162 = i8dd689732523d8ca(l, lid0, t158, x1, t176, x15, x7, x8, x9, x26);
						}
						let t177 = t158 & t162;
						if any(&t177) {
							let t178 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x22 = bsl_r(t177, t178, x22);
							t159 = t159 | t177;
						}
						let t179: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t158[r], live[r]), t159[r])));
						let t180: R<2>;
						let t181 = bits(&t179);
						if t181.count_ones() <= 2 {
							let t182 = words2(x25);
							let t183 = words2(x24);
							let t184 = words2(x26);
							let mut t185 = [0u32; 8];
							let mut t186 = t181;
							while t186 != 0 {
								let j = t186.trailing_zeros() as usize;
								t186 &= t186 - 1;
								let t187: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
								let t188 = i7a45d6160835bfb9(l, lid0, splat(u32::MAX), t187, t182[j], t183[j], t184[j]);
								t185[j] = vgetq_lane_u32::<0>(t188[0]);
							}
							t180 = regs2(t185);
						} else {
							let t189 = iota(0u32);
							let t190: R<2> = R(core::array::from_fn(|r| vmulq_u32(t189[r], vdupq_n_u32(176))));
							let t191: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t189[r], vdupq_n_u32(176))));
							let t192 = cat_w(lo(t190), lo(t191));
							let t193 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t192;
							let t194 = cat_w(lo(t193), hi(t193));
							t180 = ic6695213fc4b67a3(l, lid0, t179, t194, x25, x24, x26);
						}
						x26 = t180;
					}
					let t195: R<2>;
					let t196 = bits(&live);
					if t196.count_ones() <= 2 {
						let t197 = words2(x9);
						let mut t198 = [0u32; 8];
						let mut t199 = t196;
						while t199 != 0 {
							let j = t199.trailing_zeros() as usize;
							t199 &= t199 - 1;
							let t200 = ia5d73a627542e81d(l, lid0, splat(u32::MAX), x1, t197[j]);
							t198[j] = if t200 { u32::MAX } else { 0 };
						}
						t195 = regs2(t198);
					} else {
						let t201 = splat64(x1 as usize as u64);
						t195 = i263e13c2604cb973(l, lid0, live, t201, x9);
					}
					let t202: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x22[r])));
					let t203: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t195[r])));
					let t204 = cne_r(t202, t203);
					let mut t205 = Z2;
					let t206 = live & t204;
					let t207 = live & !t204;
					{
						let t208 = splat(1u32);
						t205 = bsl_r(t206, t208, t205);
					}
					{
						t205 = bsl_r(t207, t32, t205);
					}
					x16 = t205;
				} else {
					let t209: R<2>;
					let t210 = bits(&live);
					if t210.count_ones() <= 2 {
						let t211 = words4(x15);
						let t212 = words2(x9);
						let mut t213 = [0u32; 8];
						let mut t214 = t210;
						while t214 != 0 {
							let j = t214.trailing_zeros() as usize;
							t214 &= t214 - 1;
							let t215: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t216 = i1d10ed3a7a32ecb6(l, lid0, x1, t215, ((t211[8 + j] as u64) << 32 | t211[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t212[j]);
							t213[j] = vgetq_lane_u32::<0>(t216[0]);
						}
						t209 = regs2(t213);
					} else {
						let t217 = iota(0u32);
						let t218: R<2> = R(core::array::from_fn(|r| vmulq_u32(t217[r], vdupq_n_u32(176))));
						let t219: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t217[r], vdupq_n_u32(176))));
						let t220 = cat_w(lo(t218), lo(t219));
						let t221 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t220;
						let t222 = cat_w(lo(t221), hi(t221));
						t209 = i12618ba0677d5b99(l, lid0, live, x1, t222, x15, x7, x8, x9);
					}
					let mut t223 = Z2;
					let t224 = live & t209;
					let t225 = live & !t209;
					{
						let t226 = splat(1u32);
						t223 = bsl_r(t224, t226, t223);
					}
					{
						t223 = bsl_r(t225, t32, t223);
					}
					x16 = t223;
				}
				let t227 = splat(1u32);
				let t228 = ceq_r(x16, t227);
				let t229 = ne64(x11, splat64(0u64));
				let t230 = t228 & t229;
				let t231 = live & t230;
				{
					let t232 = bits(&t231);
					if t232.count_ones() <= 2 {
						let t233 = words4(x11);
						let t234 = words2(x12);
						let mut t235 = t232;
						while t235 != 0 {
							let j = t235.trailing_zeros() as usize;
							t235 &= t235 - 1;
							i801f0b8e448c8dac(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t233[8 + j] as u64) << 32 | t233[j] as u64) as usize as *const u8, t234[j], 1i32, 4294967295u32, 0u32);
						}
					} else {
						let t236 = splat64(x7 as usize as u64);
						let t237 = iota(x8);
						let t238 = splat(1i32 as u32);
						let t239 = splat(4294967295u32);
						i3256699002eb6545(l, lid0, t231, t236, t237, x11, x12, t238, t239, t32);
					}
				}
				res = bsl_r(live, x16, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `clif_f16_end`.
pub(super) unsafe fn ief8c10e3a5df0f8b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = id421588afdbe737e(l, lid0, live, x0, x1, x2);
	let t0 = ia56642b7aee7f135(l, lid0, live, x0, x1, x2);
	let t1 = i5e81ecd502428075(l, lid0, live, t0, x3);
	let t2 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t3 = lda_u32(t2, live);
	res = if09668606600aa7b(l, lid0, live, t1, t3);
	return res;
}

/// `merge_seal_items_n`.
#[inline]
pub(super) unsafe fn iefa17ee6a8d06f1b(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_writes`.
pub(super) unsafe fn ieff45cb2eb5b3c2b(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x0, t0);
	let t2 = splat(4294967294u32);
	let t3 = cne_r(x0, t2);
	let t4 = t1 & t3;
	let t5 = splat(4294967293u32);
	let t6 = cne_r(x0, t5);
	let t7 = t4 & t6;
	let t8 = splat(4294967292u32);
	let t9 = cne_r(x0, t8);
	res = t7 & t9;
	return res;
}

/// `clif_f16_end_of`.
#[inline]
pub(super) unsafe fn if01c0561c98fa0d0(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i35bc10ea8643afa1(l, lid0, live, x0, x1, x2);
	res = i82fb0a6a0a57f8c2(l, lid0, live, x0, x1, x2, t0);
	return res;
}

/// `wv_of_stratum`.
pub(super) unsafe fn if025995964fe273d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> bool {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x3 = (x1.wrapping_add(328usize) as *const u32).read_unaligned();
	let mut t0: bool = x3 == 4294967295u32;
	if !t0 {
		let t1 = i62155d9512bf46fa(l, lid0, live, x0, x2);
		t0 = (x0.wrapping_add((t1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() == x3;
	}
	res = t0;
	return res;
}

/// `xt_of`.
#[inline]
pub(super) unsafe fn if03b506574829c4e(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: R<4>, x3: *const u8, x4: R<2>, x5: *const u8) -> [u8; 120] {
	let mut live = k;
	let mut res: [u8; 120] = [0u8; 120];
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat64(x1 as usize as u64);
	let t2 = splat64(x3 as usize as u64);
	let t3 = splat(4294967295u32);
	let t4 = Z2;
	let t5 = i11b64f7c5f571f7b(l, lid0, live, t0, t1, x2, t2, x4, x5, t3, t3, t4, t4, t4, t3);
	res = (t5.as_ptr() as *const [u8; 120]).read_unaligned();
	return res;
}

/// `src_cmp`.
pub(super) unsafe fn if06aaa78f10bec1e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let [mut x6, mut x7] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = 0u32;
	x4 = i2d0516deba327b22(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		let t1 = splat(x3);
		let t2 = clt_r(t1, x4);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t0, t3);
		let t5 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t4, 48);
		let t6 = t5 + splat64(48u32.wrapping_add(x3) as u64);
		x5 = lda_u8(t6, t0);
		x6 = i11ada322d8ad9d5c(l, lid0, t0, x0b, x0i, x1, x5);
		x7 = i11ada322d8ad9d5c(l, lid0, t0, x0b, x0i, x2, x5);
		let t7 = ne64(x6, x7);
		let t8 = t0 & t7;
		{
			let t9 = lt64s(x6, x7);
			let mut t10 = Z2;
			let t11 = t8 & t9;
			let t12 = t8 & !t9;
			{
				let t13 = splat((-1i32) as u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				let t14 = splat(1i32 as u32);
				t10 = bsl_r(t12, t14, t10);
			}
			res = bsl_r(t8, t10, res);
			live = live & !t8;
		}
		let t15 = t0 & live;
		let t16 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t17 = splat(0i32 as u32);
		res = bsl_r(live, t17, res);
		live = live & !live;
	}
	res
}

/// `ch_perm`.
pub(super) unsafe fn if076ab38a54b64c7(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(2u32);
	let t1 = clt_r(x0, t0);
	let t2 = x1 & t1;
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = splat(1u32);
		let t7 = t6 - x0;
		t3 = bsl_r(t4, t7, t3);
	}
	{
		t3 = bsl_r(t5, x0, t3);
	}
	res = t3;
	return res;
}

/// `ukl_min`.
pub(super) unsafe fn if09668606600aa7b(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = clt_r(x0, x1);
	let mut t1 = Z2;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		t1 = bsl_r(t2, x0, t1);
	}
	{
		t1 = bsl_r(t3, x1, t1);
	}
	res = t1;
	return res;
}

/// `st_op`.
#[inline]
pub(super) unsafe fn if0a5a4c89b79c623(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `layer_entries`.
pub(super) unsafe fn if0d8b5b59f0be40f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = Z2;
		t4 = bsl_r(t5, t7, t4);
	}
	if any(&t6) {
		let t8 = ix_on(t6, t0);
		let t9 = ld_u64(x0b as *const u8, t8, 80);
		let t10 = t9 + splat64(36u64);
		let t11 = lda_u32(t10, t6);
		t4 = bsl_r(t6, t11, t4);
	}
	res = t4;
	return res;
}

/// `seq_line`.
pub(super) unsafe fn if0f246f94cd13376(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>) -> [[u8; 32]; 8] {
	let mut x4_28: u32 = 0;
	let [mut x4_0, mut x4_4, mut x4_8, mut x4_12, mut x4_16, mut x4_20, mut x4_24] = [Z2; 7];
	let mut live = k;
	let mut res: [[u8; 32]; 8] = [[0u8; 32]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t1, 192);
	let t3 = clt_r(x1, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = Z2;
		t4 = bsl_r(t5, t7, t4);
	}
	if any(&t6) {
		let t8 = ix_on(t6, t0);
		let t9 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t8, 192);
		let t10 = ix_on(t6, t0);
		let t11 = ld_u32(x0b.wrapping_add(80u64 as usize) as *const u8, t10, 192);
		let t12 = t9 + t11;
		let t13 = clt_r(x1, t12);
		let mut t14 = Z2;
		let t15 = t6 & t13;
		let t16 = t6 & !t13;
		{
			let t17 = splat(1u32);
			t14 = bsl_r(t15, t17, t14);
		}
		{
			let t18 = splat(2u32);
			t14 = bsl_r(t16, t18, t14);
		}
		t4 = bsl_r(t6, t14, t4);
	}
	x4_0 = t4;
	x4_4 = x1;
	x4_8 = x2;
	let t19 = ix_on(live, t0);
	let t20 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t19, 192);
	let t21 = clt_r(x1, t20);
	let mut t22 = Z2;
	let t23 = live & t21;
	let t24 = live & !t21;
	{
		let t25 = Z2;
		t22 = bsl_r(t23, t25, t22);
	}
	if any(&t24) {
		let t26 = ix_on(t24, t0);
		let t27 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t26, 192);
		let t28 = ix_on(t24, t0);
		let t29 = ld_u32(x0b.wrapping_add(80u64 as usize) as *const u8, t28, 192);
		let t30 = t27 + t29;
		let t31 = clt_r(x1, t30);
		let mut t32 = Z2;
		let t33 = t24 & t31;
		let t34 = t24 & !t31;
		if any(&t33) {
			let t35 = ix_on(t33, t0);
			let t36 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t35, 192);
			let t37 = x1 - t36;
			t32 = bsl_r(t33, t37, t32);
		}
		if any(&t34) {
			let t38 = ix_on(t34, t0);
			let t39 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t38, 192);
			let t40 = x1 - t39;
			let t41 = ix_on(t34, t0);
			let t42 = ld_u32(x0b.wrapping_add(80u64 as usize) as *const u8, t41, 192);
			let t43 = t40 - t42;
			t32 = bsl_r(t34, t43, t32);
		}
		t22 = bsl_r(t24, t32, t22);
	}
	x4_12 = t22;
	let t44 = ix_on(live, t0);
	let t45 = ld_u32(x0b.wrapping_add(72u64 as usize) as *const u8, t44, 192);
	let t46 = splat(2u32);
	let t47 = ceq_r(t45, t46);
	let mut t48 = Z2;
	let t49 = live & t47;
	let t50 = live & !t47;
	{
		let t51: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32((12u32 & 31) as i32))));
		t48 = bsl_r(t49, t51, t48);
	}
	{
		let t52 = Z2;
		t48 = bsl_r(t50, t52, t48);
	}
	x4_16 = t48;
	let t53 = ix_on(live, t0);
	let t54 = ld_u32(x0b.wrapping_add(72u64 as usize) as *const u8, t53, 192);
	let t55 = ceq_r(t54, t46);
	let mut t56 = Z2;
	let t57 = live & t55;
	let t58 = live & !t55;
	if any(&t57) {
		let t59 = ix_on(t57, t0);
		let t60 = ld_u32(x0b.wrapping_add(64u64 as usize) as *const u8, t59, 192);
		let t61 = t60 - x4_16;
		let t62: R<2>;
		let t63 = bits(&t57);
		if t63.count_ones() <= 2 {
			let t64 = words2(t61);
			let mut t65 = [0u32; 8];
			let mut t66 = t63;
			while t66 != 0 {
				let j = t66.trailing_zeros() as usize;
				t66 &= t66 - 1;
				let t67 = i5448c2ef59dd0f74(l, lid0, splat(u32::MAX), 4096u32, t64[j]);
				t65[j] = t67;
			}
			t62 = regs2(t65);
		} else {
			let t68 = splat(4096u32);
			t62 = i3fbb7c903d16894b(l, lid0, t57, t68, t61);
		}
		t56 = bsl_r(t57, t62, t56);
	}
	if any(&t58) {
		let t69 = ix_on(t58, t0);
		let t70 = ld_u32(x0b.wrapping_add(64u64 as usize) as *const u8, t69, 192);
		t56 = bsl_r(t58, t70, t56);
	}
	x4_20 = t56;
	let t71: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4_16[r], vdupq_n_s32(-7))));
	x4_24 = i4bda9d76e9432d3a(l, lid0, live, x0b, x0i, x1, t71, x2);
	x4_28 = 384u32;
	let mut t72 = [[0u8; 32]; 8];
	let t73 = words2(x4_0);
	let t74 = words2(x4_4);
	let t75 = words2(x4_8);
	let t76 = words2(x4_12);
	let t77 = words2(x4_16);
	let t78 = words2(x4_20);
	let t79 = words2(x4_24);
	for j in 0..8 { (t72[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t73[j]); (t72[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t74[j]); (t72[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t75[j]); (t72[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t76[j]); (t72[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t77[j]); (t72[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t78[j]); (t72[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t79[j]); (t72[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); }
	for j in 0..8 { { res[j] = (((t72.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
	return res;
}

/// `wv_end`.
pub(super) unsafe fn if13544873f84bf1e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<2>, x4: u32, x5: u32) -> R<2> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x2 as usize as u64);
	let t1 = Z2;
	let t2 = i3440cf059c1b5924(l, lid0, live, t0, x3, t1);
	let t3 = ix_on(live, t2);
	x6 = ld_u32(x2 as *const u8, t3, 1);
	let t4 = splat64(x0 as usize as u64);
	let t5 = splat(x4);
	x7 = i72803df6c5acb82f(l, lid0, live, t4, x6, t5);
	let t6 = splat64(x0 as usize as u64);
	let t7 = i57573a10148c7564(l, lid0, live, t6, x7);
	let t8 = i9bf1d2051ef4eca5(l, lid0, live, t7);
	let t9 = !t8;
	let t10 = live & t9;
	{
		let t11 = splat(4294967295u32);
		res = bsl_r(t10, t11, res);
		live = live & !t10;
	}
	if any(&live) {
		let t12: R<2>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = words2(x7);
			let mut t15 = [0u32; 8];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = if0a5a4c89b79c623(l, lid0, splat(u32::MAX), x0, t14[j]);
				t15[j] = t17;
			}
			t12 = regs2(t15);
		} else {
			let t18 = splat64(x0 as usize as u64);
			t12 = i57573a10148c7564(l, lid0, live, t18, x7);
		}
		let t19 = splat(8u32);
		let t20 = ceq_r(t12, t19);
		let t21 = live & t20;
		{
			let t22 = splat(4294967294u32);
			res = bsl_r(t21, t22, res);
			live = live & !t21;
		}
		if any(&live) {
			let t23 = splat(4294967295u32);
			x9 = t23;
			let t24: R<2>;
			let t25 = bits(&live);
			if t25.count_ones() <= 2 {
				let t26 = words2(x6);
				let mut t27 = [0u32; 8];
				let mut t28 = t25;
				while t28 != 0 {
					let j = t28.trailing_zeros() as usize;
					t28 &= t28 - 1;
					let t29 = ic9e63fa5ddec24e2(l, lid0, splat(u32::MAX), x0, t26[j]);
					t27[j] = t29;
				}
				t24 = regs2(t27);
			} else {
				t24 = i5ea6efd146c1e7fe(l, lid0, live, x0, x6);
			}
			let t30 = ceq_r(t24, t1);
			let t31 = live & t30;
			if any(&t31) {
				let t32: R<2>;
				let t33 = bits(&t31);
				if t33.count_ones() <= 2 {
					let t34 = words2(x6);
					let mut t35 = [0u32; 8];
					let mut t36 = t33;
					while t36 != 0 {
						let j = t36.trailing_zeros() as usize;
						t36 &= t36 - 1;
						let t37 = i62155d9512bf46fa(l, lid0, splat(u32::MAX), x0, t34[j]);
						t35[j] = t37;
					}
					t32 = regs2(t35);
				} else {
					let t38 = splat64(x0 as usize as u64);
					t32 = i3235ebf0dfd9f4aa(l, lid0, t31, t38, x6);
				}
				let t39 = splat(44u32);
				let t40 = t32 + t39;
				let t41 = ix_on(t31, t40);
				let t42 = ld_u32(x0 as *const u8, t41, 1);
				x8 = bsl_r(t31, t42, x8);
			}
			let t43 = live & !t30;
			if any(&t43) {
				let t44: R<2>;
				let t45 = bits(&t43);
				if t45.count_ones() <= 2 {
					let t46 = words2(x7);
					let mut t47 = [0u32; 8];
					let mut t48 = t45;
					while t48 != 0 {
						let j = t48.trailing_zeros() as usize;
						t48 &= t48 - 1;
						let t49 = i363b06b5ed58c25c(l, lid0, splat(u32::MAX), x0, t46[j]);
						t47[j] = t49;
					}
					t44 = regs2(t47);
				} else {
					let t50 = splat64(x0 as usize as u64);
					t44 = id903ea0259d66032(l, lid0, t43, t50, x7);
				}
				let t51: R<2>;
				let t52 = bits(&t43);
				if t52.count_ones() <= 2 {
					let t53 = words2(t44);
					let mut t54 = [0u32; 8];
					let mut t55 = t52;
					while t55 != 0 {
						let j = t55.trailing_zeros() as usize;
						t55 &= t55 - 1;
						let t56 = i2b9699e1792e407b(l, lid0, splat(u32::MAX), x1, t53[j]);
						t54[j] = vgetq_lane_u32::<0>(t56[0]);
					}
					t51 = regs2(t54);
				} else {
					let t57 = splat64(x1 as usize as u64);
					t51 = i1a46d011370c78c3(l, lid0, t43, t57, t44);
				}
				x9 = bsl_r(t43, t51, x9);
				let t58 = ceq_r(x9, t23);
				let t59 = t43 & !t58;
				let mut t60: R<2> = t58;
				if any(&t59) {
					let t61: R<2>;
					let t62 = bits(&t59);
					if t62.count_ones() <= 2 {
						let t63 = words2(x9);
						let mut t64 = [0u32; 8];
						let mut t65 = t62;
						while t65 != 0 {
							let j = t65.trailing_zeros() as usize;
							t65 &= t65 - 1;
							let t66 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x1, t63[j], 4u32);
							t64[j] = t66;
						}
						t61 = regs2(t64);
					} else {
						let t67 = splat64(x1 as usize as u64);
						t61 = iac98e9ce7091c25a(l, lid0, t59, t67, x9, 4u32);
					}
					let t68 = ceq_r(t61, t23);
					t60 = bsl_r(t59, t68, t60);
				}
				let t69 = t43 & t60;
				{
					let t70 = splat(4294967293u32);
					res = bsl_r(t69, t70, res);
					live = live & !t69;
				}
				let t71 = t43 & live;
				if any(&t71) {
					let t72: R<2>;
					let t73 = bits(&t71);
					if t73.count_ones() <= 2 {
						let t74 = words2(x9);
						let mut t75 = [0u32; 8];
						let mut t76 = t73;
						while t76 != 0 {
							let j = t76.trailing_zeros() as usize;
							t76 &= t76 - 1;
							let t77 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x1, t74[j], 4u32);
							t75[j] = t77;
						}
						t72 = regs2(t75);
					} else {
						let t78 = splat64(x1 as usize as u64);
						t72 = iac98e9ce7091c25a(l, lid0, t71, t78, x9, 4u32);
					}
					x8 = bsl_r(t71, t72, x8);
				}
			}
			if any(&live) {
				let t79 = ceq_r(x8, t23);
				let t80: R<2> = R(core::array::from_fn(|r| vshlq_u32(x8[r], vdupq_n_s32(-3))));
				let t81 = splat(x5);
				let t82 = cne_r(t80, t81);
				let t83 = t79 | t82;
				let t84 = live & t83;
				{
					res = bsl_r(t84, t23, res);
					live = live & !t84;
				}
				if any(&live) {
					let t85 = cne_r(x9, t23);
					let t86 = live & t85;
					let mut t87: R<2> = t85;
					if any(&t86) {
						let t88: R<2>;
						let t89 = bits(&t86);
						if t89.count_ones() <= 2 {
							let t90 = words2(x7);
							let mut t91 = [0u32; 8];
							let mut t92 = t89;
							while t92 != 0 {
								let j = t92.trailing_zeros() as usize;
								t92 &= t92 - 1;
								let t93 = i6e4935fbf878fea9(l, lid0, splat(u32::MAX), x0, t90[j]);
								t91[j] = if t93 { u32::MAX } else { 0 };
							}
							t88 = regs2(t91);
						} else {
							let t94 = splat64(x0 as usize as u64);
							t88 = ib20786128e90e4c4(l, lid0, t86, t94, x7);
						}
						t87 = bsl_r(t86, t88, t87);
					}
					let t95 = live & t87;
					if any(&t95) {
						let t96: R<2>;
						let t97 = bits(&t95);
						if t97.count_ones() <= 2 {
							let t98 = words2(x9);
							let mut t99 = [0u32; 8];
							let mut t100 = t97;
							while t100 != 0 {
								let j = t100.trailing_zeros() as usize;
								t100 &= t100 - 1;
								let t101 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x1, t98[j], 7u32);
								t99[j] = t101;
							}
							t96 = regs2(t99);
						} else {
							let t102 = splat64(x1 as usize as u64);
							t96 = iac98e9ce7091c25a(l, lid0, t95, t102, x9, 7u32);
						}
						x10 = t96;
						let t103 = ceq_r(x10, t23);
						let mut t104 = Z2;
						let t105 = t95 & t103;
						let t106 = t95 & !t103;
						{
							t104 = bsl_r(t105, t23, t104);
						}
						if any(&t106) {
							let t107: R<2>;
							let t108 = bits(&t106);
							if t108.count_ones() <= 2 {
								let t109 = words2(x10);
								let mut t110 = [0u32; 8];
								let mut t111 = t108;
								while t111 != 0 {
									let j = t111.trailing_zeros() as usize;
									t111 &= t111 - 1;
									let t112 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x1, t109[j], 4u32);
									t110[j] = t112;
								}
								t107 = regs2(t110);
							} else {
								let t113 = splat64(x1 as usize as u64);
								t107 = iac98e9ce7091c25a(l, lid0, t106, t113, x10, 4u32);
							}
							t104 = bsl_r(t106, t107, t104);
						}
						x11 = t104;
						let t114 = ceq_r(x11, t23);
						let t115: R<2> = R(core::array::from_fn(|r| vshlq_u32(x11[r], vdupq_n_s32(-3))));
						let t116 = splat(x5);
						let t117 = cne_r(t115, t116);
						let t118 = t114 | t117;
						let t119 = t95 & t118;
						{
							let t120 = splat(4294967292u32);
							res = bsl_r(t119, t120, res);
							live = live & !t119;
						}
					}
					if any(&live) {
						let t121: R<2> = R(core::array::from_fn(|r| vandq_u32(x8[r], vdupq_n_u32(7u32))));
						res = bsl_r(live, t121, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `sk_bucket`.
#[inline]
pub(super) unsafe fn if13626cb31185d47(l: &Launch, lid0: u32, k: R<2>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = (x0.wrapping_shr(8u64 as u32) & 255u64) as u32;
	return res;
}

/// `text_in`.
pub(super) unsafe fn if138a9e8bc7a086d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) -> [[u8; 24]; 8] {
	let mut x3_0: *const u8 = core::ptr::null();
	let mut x3_16: bool = false;
	let mut x3_17: u8 = 0;
	let mut x3_18: u16 = 0;
	let mut x3_20: u32 = 0;
	let [mut x3_8, mut x3_12] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	x3_0 = 0usize as *const u8;
	let t0 = Z2;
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
	let mut t1 = [[0u8; 24]; 8];
	let t2 = words2(x3_8);
	let t3 = words2(x3_12);
	for j in 0..8 { (t1[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x3_0); (t1[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t2[j]); (t1[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t3[j]); (t1[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x3_16); (t1[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x3_17); (t1[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x3_18); (t1[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x3_20); }
	for j in 0..8 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `fx_removing`.
pub(super) unsafe fn if16236dec3605959(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(52u64 as usize) as *const u8, t1, 120);
	let t3 = splat(2u32);
	let t4 = ceq_r(t2, t3);
	let t5 = live & t4;
	let mut t6: R<2> = t4;
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t7, 120);
		let t9 = splat(1u32);
		let t10 = ceq_r(t8, t9);
		t6 = bsl_r(t5, t10, t6);
	}
	let t11 = live & t6;
	let mut t12: R<2> = t6;
	if any(&t11) {
		let t13 = ix_on(t11, t0);
		let t14 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t13, 120);
		let t15 = Z2;
		let t16 = cne_r(t14, t15);
		t12 = bsl_r(t11, t16, t12);
	}
	res = t12;
	return res;
}

/// `consolidate_xpasses_items_inner`.
pub(super) unsafe fn if192fb9d4f5709b4(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					ie526d3dee86cc62b(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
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
							let t24 = ie4f9c64b44fae902(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie4f9c64b44fae902(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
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

/// `text_next`.
pub(super) unsafe fn if1a329d55dbcbb82(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: &mut R<2>, x2: &mut R<2>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: bool = (x0.wrapping_add(16usize) as *const bool).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t0);
	let t2 = t1 & live;
	if any(&t2) {
		res = Z2;
		return res;
	}
	let t3 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
	let t4 = splat(1u32);
	let t5 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t4;
	(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t5, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
	let t6 = ix_on(live, t3);
	x3 = ld_u8(a1 as *const u8, t6, 1);
	let t7 = splat(92u32);
	let t8 = cne_r(x3, t7);
	let t9: R<2> = R(core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if !a2 { u32::MAX } else { 0 }), t8[r])));
	let t10 = t9 & live;
	if any(&t10) {
		let t11 = splat(128u32);
		let t12 = clt_r(x3, t11);
		let mut t13 = Z2;
		let t14 = live & t12;
		let t15 = live & !t12;
		{
			t13 = bsl_r(t14, t4, t13);
		}
		{
			let t16 = splat(224u32);
			let t17 = clt_r(x3, t16);
			let mut t18 = Z2;
			let t19 = t15 & t17;
			let t20 = t15 & !t17;
			{
				let t21 = splat(2u32);
				t18 = bsl_r(t19, t21, t18);
			}
			{
				let t22 = splat(240u32);
				let t23 = clt_r(x3, t22);
				let mut t24 = Z2;
				let t25 = t20 & t23;
				let t26 = t20 & !t23;
				{
					let t27 = splat(3u32);
					t24 = bsl_r(t25, t27, t24);
				}
				{
					let t28 = splat(4u32);
					t24 = bsl_r(t26, t28, t24);
				}
				t18 = bsl_r(t20, t24, t18);
			}
			t13 = bsl_r(t15, t18, t13);
		}
		x4 = t13;
		(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(live, x3, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
		x5 = 1u32;
		loop {
			let t29 = splat(x5);
			let t30 = clt_r(t29, x4);
			let t31 = live & t30;
			let mut t32: R<2> = t30;
			if any(&t31) {
				let t33 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t0);
				t32 = bsl_r(t31, t33, t32);
			}
			let t34 = t32 & live;
			if !any(&t34) { break; }
			let t35 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
			let t36 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t4;
			(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t36, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
			let t37 = ix_on(live, t35);
			let t38 = ld_u8(a1 as *const u8, t37, 1);
			let t39: R<2> = R(core::array::from_fn(|r| vshlq_u32(t38[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))));
			let t40 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] | t39;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(live, t40, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			let t41 = x5;
			x5 = x5.wrapping_add(1u32);
		}
		res = x4;
		return res;
	}
	let t42 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t0);
	let t43 = t42 & live;
	if any(&t43) {
		let t44 = ic7522f5274724e6c(l, lid0, live, t7, &mut (*x2));
		res = splat(t44);
		return res;
	}
	let t45 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
	let t46 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t4;
	(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t46, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
	let t47 = ix_on(live, t45);
	x6 = ld_u8(a1 as *const u8, t47, 1);
	let t48 = R([vdupq_n_u32(6), vdupq_n_u32(6)]);
	let t49: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t48[r])));
	let t50: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t49[r])));
	let t51: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t50[r])));
	let t52: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t51[r])));
	let t53: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t52[r])));
	let t54: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t53[r])));
	let t55 = t54;
	't56: {
		let t57: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t55[r], Z))));
		if any(&t57) {
			let t58 = splat(34u32);
			let t59 = ic7522f5274724e6c(l, lid0, t57, t58, &mut (*x2));
			let t60 = splat(t59);
			res = bsl_r(t57, t60, res);
			live = live & !t57;
		}
		let t61: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t55[r], vdupq_n_u32(1)))));
		if any(&t61) {
			let t62 = ic7522f5274724e6c(l, lid0, t61, t7, &mut (*x2));
			let t63 = splat(t62);
			res = bsl_r(t61, t63, res);
			live = live & !t61;
		}
		let t64: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t55[r], vdupq_n_u32(2)))));
		if any(&t64) {
			let t65 = splat(10u32);
			let t66 = ic7522f5274724e6c(l, lid0, t64, t65, &mut (*x2));
			let t67 = splat(t66);
			res = bsl_r(t64, t67, res);
			live = live & !t64;
		}
		let t68: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t55[r], vdupq_n_u32(3)))));
		if any(&t68) {
			let t69 = splat(9u32);
			let t70 = ic7522f5274724e6c(l, lid0, t68, t69, &mut (*x2));
			let t71 = splat(t70);
			res = bsl_r(t68, t71, res);
			live = live & !t68;
		}
		let t72: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t55[r], vdupq_n_u32(4)))));
		if any(&t72) {
			let t73 = splat(13u32);
			let t74 = ic7522f5274724e6c(l, lid0, t72, t73, &mut (*x2));
			let t75 = splat(t74);
			res = bsl_r(t72, t75, res);
			live = live & !t72;
		}
		let t76: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t55[r], vdupq_n_u32(5)))));
		if any(&t76) {
			let t77 = i63a5ccf33a1edaa1(l, lid0, t76, x0, &mut (*x1));
			x7 = bsl_r(t76, t77, x7);
			let t78 = splat(4294967295u32);
			let t79 = ceq_r(x7, t78);
			let mut t80 = Z2;
			let t81 = t76 & t79;
			let t82 = t76 & !t79;
			{
				t80 = bsl_r(t81, t78, t80);
			}
			if any(&t82) {
				let t83 = ic7522f5274724e6c(l, lid0, t82, x7, &mut (*x2));
				let t84 = splat(t83);
				t80 = bsl_r(t82, t84, t80);
			}
			res = bsl_r(t76, t80, res);
			live = live & !t76;
		}
		let t85: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t55[r], vdupq_n_u32(6)))));
		if any(&t85) {
			let t86 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
			let t87 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] - t4;
			(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t85, t87, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
			let t88 = ic7522f5274724e6c(l, lid0, t85, t7, &mut (*x2));
			let t89 = splat(t88);
			res = bsl_r(t85, t89, res);
			live = live & !t85;
		}
	}
	res
}

/// `po_subset`.
pub(super) unsafe fn if1cf36945f8fbd4c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u64) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	loop {
		if !(x5 < x2) { break; }
		if (((((x3).wrapping_shr(((((((x0.wrapping_add(((((x1).wrapping_add(114688u32)).wrapping_add(x5)) as u64) as usize) as *const u8).read_unaligned()) as u32)) as u64)) as u32)) & (1u64))) != (0u64)) {
			x4 = x4 | 1u32.wrapping_shl(x5 as u32);
		}
		let t0 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `wv_xv`.
pub(super) unsafe fn if1ddc77d0b8daa84(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32) -> R<4> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(x2);
	x3 = ia1359a0fdae0f49b(l, lid0, live, x1, t0);
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	let t3 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 120);
	let t4: R<2> = lo(x3);
	let t5 = t3 + cat_w(t4, Z2);
	let t6 = lda_u32(t5, live);
	let t7 = splat(1u32);
	let t8 = ceq_r(t6, t7);
	let t9 = live & t8;
	if any(&t9) {
		let t10 = ix_on(t9, t1);
		let t11 = ld_u64(x0b as *const u8, t10, 120);
		let t12 = ix_on(t9, t1);
		let t13 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t12, 120);
		let t14 = ix_on(t9, t1);
		let t15 = ld_u32(x0b.wrapping_add(104u64 as usize) as *const u8, t14, 120);
		let t16 = ix_on(t9, t1);
		let t17 = ld_u32(x0b.wrapping_add(108u64 as usize) as *const u8, t16, 120);
		let t18 = ix_on(t9, t1);
		let t19 = ld_u32(x0b.wrapping_add(112u64 as usize) as *const u8, t18, 120);
		let t20: R<2>;
		let t21 = bits(&t9);
		if t21.count_ones() <= 2 {
			let mut t22 = [0u32; 8];
			let mut t23 = t21;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i4a4c198a407b641c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), x2);
				t22[j] = vgetq_lane_u32::<0>(t24[0]);
			}
			t20 = regs2(t22);
		} else {
			t20 = i6e86329bec2987ea(l, lid0, t9, x0b, x0i, x2);
		}
		let t25 = ia67d20369d5c0b98(l, lid0, t9, t11, t13, t15, t17, t19, t20);
		res = bsl_w(t9, t25, res);
		live = live & !t9;
	}
	if any(&live) {
		let t26 = ib1b6c33306a322c0(l, lid0, live, x0b, x0i, x3);
		res = bsl_w(live, t26, res);
		live = live & !live;
	}
	res
}

/// `sk_label_slot`.
pub(super) unsafe fn if1e07663626b592f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: i64) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = ((x0.wrapping_add(48usize) as *const u64).read_unaligned() as u32).wrapping_sub(1u32);
	let t0 = i82d5e9f9a24ae36f(l, lid0, live, x1);
	x3 = (t0 as u32) & x2;
	loop {
		let mut t1: bool = (x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
		if t1 {
			t1 = (x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != x1;
		}
		if !t1 { break; }
		x3 = x3.wrapping_add(1u32) & x2;
	}
	res = x3;
	return res;
}

/// `member_kills`.
pub(super) unsafe fn if1ec18b7a096dad7(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = i99de6788ab3190e5(l, lid0, t5, x0b, x0i, x1b, x1i, x3);
		let t8 = splat(0i32 as u32);
		let t9: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t7[r]), vreinterpretq_s32_u32(t8[r]))));
		let t10: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t9[r])));
		t4 = bsl_r(t5, t10, t4);
	}
	if any(&t6) {
		let t11 = i2479ca07a84346ca(l, lid0, t6, x0b, x0i, x2, x3);
		let t12: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t11[r])));
		t4 = bsl_r(t6, t12, t4);
	}
	res = tst_r(t4, t4);
	return res;
}

/// `po_waits_on`.
pub(super) unsafe fn if21f5b6f961d2bdc(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<4>, x4: bool, x5: R<2>, x6: R<4>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9 = Z2;
	let mut x10 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x7 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x1i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t2, 64);
		let t4 = splat(x7);
		let t5 = clt_r(t4, t3);
		t0 = t0 & t5;
		if !any(&t0) { break; }
		let mut t6 = Z2;
		let t7 = splat(x7);
		let t8 = ceq_r(t7, x2);
		let t9 = shr64(x3, (x7 as u64) as u32);
		let t10 = splat(1u32);
		let t11 = lo(t9) & t10;
		let t12 = eq64(cat_w(t11, Z2), splat64(0u64));
		let t13: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x4 { u32::MAX } else { 0 }), t12[r])));
		let t14 = t8 | t13;
		let t15 = t0 & !t14;
		let mut t16: R<2> = t14;
		if any(&t15) {
			let t17 = splat(x7);
			let t18 = iddd8c05f07b42186(l, lid0, t15, x0, x1b, x1i, t17);
			let t19 = !t18;
			t16 = bsl_r(t15, t19, t16);
		}
		let t20 = t0 & t16;
		if any(&t20) {
			t6 = t6 | t20;
		}
		let t21: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t6[r])));
		if any(&t21) {
			let t22 = t21 & x5;
			if any(&t22) {
				let t23 = splat(x7);
				let t24 = i272f524f3a644cb4(l, lid0, t22, x0, x1b, x1i, t23);
				let t25 = eq64(t24, x6);
				let t26 = t22 & t25;
				{
					let t27 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t26, t27, res);
					live = live & !t26;
				}
				let t28: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t22[r], live[r]), t6[r])));
				if any(&t28) {
					t6 = t6 | t28;
				}
			}
			let t29: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t21[r], live[r]), t6[r])));
			if any(&t29) {
				x8 = 0u32;
				let t30 = splat(x7);
				x9 = id7807d52205fa905(l, lid0, t29, x0, x1b, x1i, t30);
				let mut t31 = t29;
				loop {
					let t32 = splat(x8);
					let t33 = clt_r(t32, x9);
					t31 = t31 & t33;
					if !any(&t31) { break; }
					let t34 = splat(x7);
					let t35 = i5fa93626591b6e89(l, lid0, t31, x0, x1b, x1i, t34, x8, &mut x10);
					let t36 = ceq_r(t35, t10);
					let t37 = eq64(x10, x6);
					let t38 = t36 & t37;
					let t39 = t31 & t38;
					{
						let t40 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t39, t40, res);
						live = live & !t39;
					}
					let t41 = t31 & live;
					let t42 = x8;
					x8 = x8.wrapping_add(1u32);
					t31 = t31 & live;
				}
			}
		}
		let t43 = t0 & live;
		let t44 = x7;
		x7 = x7.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t45 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t45, res);
		live = live & !live;
	}
	res
}

/// `po_cost`.
#[inline]
pub(super) unsafe fn if221452dd2da9702(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u64 {
    let a0: u64 = (x0 as *const u64).read_unaligned();
    let a1: u64 = (x0.wrapping_add(8usize) as *const u64).read_unaligned();
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	let t0 = ie97479e23b5acb05(l, lid0, live, a0, 65536u64);
	res = i3945503ec1602e5e(l, lid0, live, t0, a1);
	return res;
}

/// `wave_head_header_items_n`.
#[inline]
pub(super) unsafe fn if23ca973d757a213(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_level`.
pub(super) unsafe fn if27a2b0cf703e0c8(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: u32) -> R<4> {
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x11, mut x12, mut x13, mut x14] = [Z2; 6];
	let [mut x9, mut x15, mut x16] = [Z4; 3];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat64(x4 as usize as u64);
	let t1 = iota(x5);
	let t2 = Z2;
	let t3 = i3440cf059c1b5924(l, lid0, live, t0, t1, t2);
	let t4 = ix_on(live, t3);
	x6 = ld_u32(x4 as *const u8, t4, 1);
	let t5 = splat64(x1 as usize as u64);
	let t6 = i3235ebf0dfd9f4aa(l, lid0, live, t5, x6);
	let t7 = splat(24u32);
	let t8 = t6 + t7;
	let t9 = ix_on(live, t8);
	x7 = ld_u32(x1 as *const u8, t9, 1);
	let t10 = splat64(x2 as usize as u64);
	let t11 = ic62722e6e7455203(l, lid0, live, arg0, x1, t10, x4, t1, x3);
	x9 = splat64(0i64 as u64);
	x10 = 0u32;
	let mut t12 = live;
	let mut t13 = Z2;
	loop {
		let t14 = splat(x10);
		let t15 = clt_r(t14, x7);
		t12 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t12[r], t13[r]), t15[r])));
		if !any(&t12) { break; }
		let mut t16 = Z2;
		let t17: R<2>;
		let t18 = bits(&t12);
		if t18.count_ones() <= 2 {
			let t19 = words2(x6);
			let mut t20 = [0u32; 8];
			let mut t21 = t18;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = ice037572c33bfb1c(l, lid0, splat(u32::MAX), x1, t19[j], x10);
				t20[j] = t22;
			}
			t17 = regs2(t20);
		} else {
			let t23 = splat64(x1 as usize as u64);
			let t24 = splat(x10);
			t17 = i72803df6c5acb82f(l, lid0, t12, t23, x6, t24);
		}
		x11 = t17;
		let t25: R<2>;
		let t26 = bits(&t12);
		if t26.count_ones() <= 2 {
			let t27 = words2(x11);
			let mut t28 = [0u32; 8];
			let mut t29 = t26;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = if0a5a4c89b79c623(l, lid0, splat(u32::MAX), x1, t27[j]);
				t28[j] = t30;
			}
			t25 = regs2(t28);
		} else {
			let t31 = splat64(x1 as usize as u64);
			t25 = i57573a10148c7564(l, lid0, t12, t31, x11);
		}
		let t32: R<2>;
		let t33 = bits(&t12);
		if t33.count_ones() <= 2 {
			let t34 = words2(t25);
			let mut t35 = [0u32; 8];
			let mut t36 = t33;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				let t37 = i3abc32d4dd4c7f9e(l, lid0, splat(u32::MAX), t34[j]);
				t35[j] = if t37 { u32::MAX } else { 0 };
			}
			t32 = regs2(t35);
		} else {
			t32 = i9bf1d2051ef4eca5(l, lid0, t12, t25);
		}
		let t38 = t12 & t32;
		if any(&t38) {
			t13 = t13 | t38;
		}
		let t39: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t12[r], live[r]), t13[r]), t16[r])));
		if any(&t39) {
			let t40: R<2>;
			let t41 = bits(&t39);
			if t41.count_ones() <= 2 {
				let t42 = words2(x11);
				let mut t43 = [0u32; 8];
				let mut t44 = t41;
				while t44 != 0 {
					let j = t44.trailing_zeros() as usize;
					t44 &= t44 - 1;
					let t45 = ia8c1ceacce0f0c69(l, lid0, splat(u32::MAX), x1, t42[j]);
					t43[j] = t45;
				}
				t40 = regs2(t43);
			} else {
				let t46 = splat64(x1 as usize as u64);
				t40 = ic0feac778f5355a9(l, lid0, t39, t46, x11);
			}
			let t47 = splat(4294967295u32);
			let t48 = ceq_r(t40, t47);
			let t49 = t39 & !t48;
			let mut t50: R<2> = t48;
			if any(&t49) {
				let t51: R<2>;
				let t52 = bits(&t49);
				if t52.count_ones() <= 2 {
					let t53 = words2(x11);
					let mut t54 = [0u32; 8];
					let mut t55 = t52;
					while t55 != 0 {
						let j = t55.trailing_zeros() as usize;
						t55 &= t55 - 1;
						let t56 = ifb066e14d7cc12e7(l, lid0, splat(u32::MAX), x1, t53[j]);
						t54[j] = t56;
					}
					t51 = regs2(t54);
				} else {
					let t57 = splat64(x1 as usize as u64);
					t51 = i64766a7a4af7cd88(l, lid0, t49, t57, x11);
				}
				let t58 = splat(255u32);
				let t59 = cne_r(t51, t58);
				t50 = bsl_r(t49, t59, t50);
			}
			let t60 = t39 & !t50;
			let mut t61: R<2> = t50;
			if any(&t60) {
				let t62: R<2>;
				let t63 = bits(&t60);
				if t63.count_ones() <= 2 {
					let t64 = words2(x11);
					let mut t65 = [0u32; 8];
					let mut t66 = t63;
					while t66 != 0 {
						let j = t66.trailing_zeros() as usize;
						t66 &= t66 - 1;
						let t67 = if0a5a4c89b79c623(l, lid0, splat(u32::MAX), x1, t64[j]);
						t65[j] = t67;
					}
					t62 = regs2(t65);
				} else {
					let t68 = splat64(x1 as usize as u64);
					t62 = i57573a10148c7564(l, lid0, t60, t68, x11);
				}
				let t69 = splat(7u32);
				let t70 = ceq_r(t62, t69);
				t61 = bsl_r(t60, t70, t61);
			}
			let t71 = t39 & t61;
			if any(&t71) {
				t16 = t16 | t71;
			}
			let t72: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t39[r], live[r]), t13[r]), t16[r])));
			if any(&t72) {
				let t73: R<2>;
				let t74 = bits(&t72);
				if t74.count_ones() <= 2 {
					let t75 = words2(x11);
					let mut t76 = [0u32; 8];
					let mut t77 = t74;
					while t77 != 0 {
						let j = t77.trailing_zeros() as usize;
						t77 &= t77 - 1;
						let t78 = i363b06b5ed58c25c(l, lid0, splat(u32::MAX), x1, t75[j]);
						t76[j] = t78;
					}
					t73 = regs2(t76);
				} else {
					let t79 = splat64(x1 as usize as u64);
					t73 = id903ea0259d66032(l, lid0, t72, t79, x11);
				}
				let t80: R<2>;
				let t81 = bits(&t72);
				if t81.count_ones() <= 2 {
					let t82 = words2(t73);
					let mut t83 = [0u32; 8];
					let mut t84 = t81;
					while t84 != 0 {
						let j = t84.trailing_zeros() as usize;
						t84 &= t84 - 1;
						let t85 = i2b9699e1792e407b(l, lid0, splat(u32::MAX), x2, t82[j]);
						t83[j] = vgetq_lane_u32::<0>(t85[0]);
					}
					t80 = regs2(t83);
				} else {
					let t86 = splat64(x2 as usize as u64);
					t80 = i1a46d011370c78c3(l, lid0, t72, t86, t73);
				}
				x12 = t80;
				let t87 = ceq_r(x12, t47);
				let t88 = t72 & !t87;
				let mut t89: R<2> = t87;
				if any(&t88) {
					let t90: R<2>;
					let t91 = bits(&t88);
					if t91.count_ones() <= 2 {
						let t92 = words2(x12);
						let mut t93 = [0u32; 8];
						let mut t94 = t91;
						while t94 != 0 {
							let j = t94.trailing_zeros() as usize;
							t94 &= t94 - 1;
							let t95 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x2, t92[j], 4u32);
							t93[j] = t95;
						}
						t90 = regs2(t93);
					} else {
						let t96 = splat64(x2 as usize as u64);
						t90 = iac98e9ce7091c25a(l, lid0, t88, t96, x12, 4u32);
					}
					let t97 = ceq_r(t90, t47);
					t89 = bsl_r(t88, t97, t89);
				}
				let t98 = t72 & !t89;
				let mut t99: R<2> = t89;
				if any(&t98) {
					let t100: R<2>;
					let t101 = bits(&t98);
					if t101.count_ones() <= 2 {
						let t102 = words2(x12);
						let mut t103 = [0u32; 8];
						let mut t104 = t101;
						while t104 != 0 {
							let j = t104.trailing_zeros() as usize;
							t104 &= t104 - 1;
							let t105 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x2, t102[j], 4u32);
							t103[j] = t105;
						}
						t100 = regs2(t103);
					} else {
						let t106 = splat64(x2 as usize as u64);
						t100 = iac98e9ce7091c25a(l, lid0, t98, t106, x12, 4u32);
					}
					let t107: R<2>;
					let t108 = bits(&t98);
					if t108.count_ones() <= 2 {
						let t109 = words2(t100);
						let mut t110 = [0u32; 8];
						let mut t111 = t108;
						while t111 != 0 {
							let j = t111.trailing_zeros() as usize;
							t111 &= t111 - 1;
							let t112 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), x2, t109[j]);
							t110[j] = if t112 { u32::MAX } else { 0 };
						}
						t107 = regs2(t110);
					} else {
						let t113 = splat64(x2 as usize as u64);
						t107 = i8012ae76150c141c(l, lid0, t98, t113, t100);
					}
					let t114 = !t107;
					t99 = bsl_r(t98, t114, t99);
				}
				let t115 = t72 & t99;
				if any(&t115) {
					t16 = t16 | t115;
				}
				let t116: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t72[r], live[r]), t13[r]), t16[r])));
				if any(&t116) {
					let t117: R<2>;
					let t118 = bits(&t116);
					if t118.count_ones() <= 2 {
						let t119 = words2(x11);
						let mut t120 = [0u32; 8];
						let mut t121 = t118;
						while t121 != 0 {
							let j = t121.trailing_zeros() as usize;
							t121 &= t121 - 1;
							let t122 = ia8c1ceacce0f0c69(l, lid0, splat(u32::MAX), x1, t119[j]);
							t120[j] = t122;
						}
						t117 = regs2(t120);
					} else {
						let t123 = splat64(x1 as usize as u64);
						t117 = ic0feac778f5355a9(l, lid0, t116, t123, x11);
					}
					let t124 = splat(4u32);
					let t125 = t124 + t117;
					let t126: R<2>;
					let t127 = bits(&t116);
					if t127.count_ones() <= 2 {
						let t128 = words2(t125);
						let mut t129 = [0u32; 8];
						let mut t130 = t127;
						while t130 != 0 {
							let j = t130.trailing_zeros() as usize;
							t130 &= t130 - 1;
							let t131 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x4, x5.wrapping_add(j as u32), t128[j]);
							t129[j] = t131;
						}
						t126 = regs2(t129);
					} else {
						let t132 = splat64(x4 as usize as u64);
						t126 = i3440cf059c1b5924(l, lid0, t116, t132, t1, t125);
					}
					let t133 = ix_on(t116, t126);
					x13 = ld_u32(x4 as *const u8, t133, 1);
					let t134: R<2>;
					let t135 = bits(&t116);
					if t135.count_ones() <= 2 {
						let t136 = words2(x11);
						let mut t137 = [0u32; 8];
						let mut t138 = t135;
						while t138 != 0 {
							let j = t138.trailing_zeros() as usize;
							t138 &= t138 - 1;
							let t139 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), x1, t136[j]);
							t137[j] = t139;
						}
						t134 = regs2(t137);
					} else {
						let t140 = splat64(x1 as usize as u64);
						t134 = i781c451ddbdf025e(l, lid0, t116, t140, x11);
					}
					let t141 = splat(2u32);
					let t142 = ceq_r(t134, t141);
					let mut t143 = Z2;
					let t144 = t116 & t142;
					let t145 = t116 & !t142;
					if any(&t144) {
						let t146: R<2>;
						let t147 = bits(&t144);
						if t147.count_ones() <= 2 {
							let t148 = words2(x12);
							let mut t149 = [0u32; 8];
							let mut t150 = t147;
							while t150 != 0 {
								let j = t150.trailing_zeros() as usize;
								t150 &= t150 - 1;
								let t151 = i32782b651db07a7e(l, lid0, splat(u32::MAX), x2, x3, t148[j]);
								t149[j] = t151;
							}
							t146 = regs2(t149);
						} else {
							let t152 = splat64(x2 as usize as u64);
							t146 = i2d64cac5f5fe05c4(l, lid0, t144, t152, x3, x12);
						}
						t143 = bsl_r(t144, t146, t143);
					}
					{
						t143 = bsl_r(t145, t47, t143);
					}
					x14 = t143;
					let t153 = ceq_r(x14, t47);
					let t154 = splat(2147483648u32);
					let t155 = x13 & t154;
					let t156 = cne_r(t155, t2);
					let t157 = t153 & t156;
					let t158 = t116 & t157;
					let mut t159: R<2> = t157;
					if any(&t158) {
						let t160: R<2>;
						let t161 = bits(&t158);
						if t161.count_ones() <= 2 {
							let t162 = words2(x12);
							let mut t163 = [0u32; 8];
							let mut t164 = t161;
							while t164 != 0 {
								let j = t164.trailing_zeros() as usize;
								t164 &= t164 - 1;
								let t165 = i71722801c4105559(l, lid0, splat(u32::MAX), x2, x3, t162[j]);
								t163[j] = t165;
							}
							t160 = regs2(t163);
						} else {
							let t166 = splat64(x2 as usize as u64);
							t160 = ic2282a990aecf9d6(l, lid0, t158, t166, x3, x12);
						}
						let t167 = cne_r(t160, t47);
						t159 = bsl_r(t158, t167, t159);
					}
					let t168 = t116 & t159;
					if any(&t168) {
						let t169: R<2>;
						let t170 = bits(&t168);
						if t170.count_ones() <= 2 {
							let t171 = words2(x12);
							let mut t172 = [0u32; 8];
							let mut t173 = t170;
							while t173 != 0 {
								let j = t173.trailing_zeros() as usize;
								t173 &= t173 - 1;
								let t174 = i71722801c4105559(l, lid0, splat(u32::MAX), x2, x3, t171[j]);
								t172[j] = t174;
							}
							t169 = regs2(t172);
						} else {
							let t175 = splat64(x2 as usize as u64);
							t169 = ic2282a990aecf9d6(l, lid0, t168, t175, x3, x12);
						}
						let t176: R<2>;
						let t177 = bits(&t168);
						if t177.count_ones() <= 2 {
							let t178 = words2(x12);
							let mut t179 = [0u32; 8];
							let mut t180 = t177;
							while t180 != 0 {
								let j = t180.trailing_zeros() as usize;
								t180 &= t180 - 1;
								let t181 = i71722801c4105559(l, lid0, splat(u32::MAX), x2, x3, t178[j]);
								t179[j] = t181;
							}
							t176 = regs2(t179);
						} else {
							let t182 = splat64(x2 as usize as u64);
							t176 = ic2282a990aecf9d6(l, lid0, t168, t182, x3, x12);
						}
						let t183: R<4>;
						let t184 = bits(&t168);
						if t184.count_ones() <= 2 {
							let t185 = words2(t176);
							let mut t186 = [0u32; 16];
							let mut t187 = t184;
							while t187 != 0 {
								let j = t187.trailing_zeros() as usize;
								t187 &= t187 - 1;
								let t188 = iec06a9e3618a3b3a(l, lid0, splat(u32::MAX), arg0, x3, t185[j]);
								let t189: u64 = t188 as usize as u64;
								t186[j] = t189 as u32;
								t186[8 + j] = (t189 >> 32) as u32;
							}
							t183 = regs4(t186);
						} else {
							let t190 = splat64(arg0 as usize as u64);
							t183 = i601f1bf88c9e30ed(l, lid0, t168, t190, x3, t176);
						}
						let t191: R<2>;
						let t192 = bits(&t168);
						if t192.count_ones() <= 2 {
							let t193 = words4(t183);
							let mut t194 = [0u32; 8];
							let mut t195 = t192;
							while t195 != 0 {
								let j = t195.trailing_zeros() as usize;
								t195 &= t195 - 1;
								let t196 = i41f7a573c6422e95(l, lid0, splat(u32::MAX), ((t193[8 + j] as u64) << 32 | t193[j] as u64) as usize as *const u8);
								t194[j] = t196;
							}
							t191 = regs2(t194);
						} else {
							t191 = i61236e0dd72aa90f(l, lid0, t168, t183);
						}
						let t197 = splat(1u32);
						let t198 = t191 - t197;
						let t199: R<4>;
						let t200 = bits(&t168);
						if t200.count_ones() <= 2 {
							let t201 = words2(t169);
							let t202 = words2(x13);
							let t203 = words2(t198);
							let mut t204 = [0u32; 16];
							let mut t205 = t200;
							while t205 != 0 {
								let j = t205.trailing_zeros() as usize;
								t205 &= t205 - 1;
								let t206 = i7e4fbc0894b0a7a0(l, lid0, splat(u32::MAX), arg0, x3, t201[j], t202[j], t203[j]);
								let t207: u64 = t206 as u64;
								t204[j] = t207 as u32;
								t204[8 + j] = (t207 >> 32) as u32;
							}
							t199 = regs4(t204);
						} else {
							let t208 = splat64(arg0 as usize as u64);
							t199 = i4da8f52c4bf75780(l, lid0, t168, t208, x3, t169, x13, t198);
						}
						x15 = bsl_w(t168, t199, x15);
					}
					let t209 = t116 & !t159;
					if any(&t209) {
						let t210 = cne_r(x14, t47);
						let t211 = t209 & t210;
						if any(&t211) {
							let t212: R<4>;
							let t213 = bits(&t211);
							if t213.count_ones() <= 2 {
								let t214 = words2(x14);
								let mut t215 = [0u32; 16];
								let mut t216 = t213;
								while t216 != 0 {
									let j = t216.trailing_zeros() as usize;
									t216 &= t216 - 1;
									let t217 = iec06a9e3618a3b3a(l, lid0, splat(u32::MAX), arg0, x3, t214[j]);
									let t218: u64 = t217 as usize as u64;
									t215[j] = t218 as u32;
									t215[8 + j] = (t218 >> 32) as u32;
								}
								t212 = regs4(t215);
							} else {
								let t219 = splat64(arg0 as usize as u64);
								t212 = i601f1bf88c9e30ed(l, lid0, t211, t219, x3, x14);
							}
							x16 = t212;
							let t220 = addrs_w(x16, t211);
							let t221: R<2>;
							let t222 = bits(&t211);
							if t222.count_ones() <= 2 {
								let t223 = words4(x16);
								let mut t224 = [0u32; 8];
								let mut t225 = t222;
								while t225 != 0 {
									let j = t225.trailing_zeros() as usize;
									t225 &= t225 - 1;
									let t226 = i41f7a573c6422e95(l, lid0, splat(u32::MAX), ((t223[8 + j] as u64) << 32 | t223[j] as u64) as usize as *const u8);
									t224[j] = t226;
								}
								t221 = regs2(t224);
							} else {
								t221 = i61236e0dd72aa90f(l, lid0, t211, x16);
							}
							let t227 = splat(1u32);
							let t228 = t221 - t227;
							let t229: R<4>;
							let t230 = bits(&t211);
							if t230.count_ones() <= 2 {
								let t231 = words4(x16);
								let t232 = words2(x13);
								let t233 = words2(t228);
								let mut t234 = [0u32; 16];
								let mut t235 = t230;
								while t235 != 0 {
									let j = t235.trailing_zeros() as usize;
									t235 &= t235 - 1;
									let t236 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t231[8 + j] as u64) << 32 | t231[j] as u64) as usize as *const u8, t232[j], t233[j]);
									let t237: u64 = t236 as u64;
									t234[j] = t237 as u32;
									t234[8 + j] = (t237 >> 32) as u32;
								}
								t229 = regs4(t234);
							} else {
								t229 = i1c5ec8f209decd30(l, lid0, t211, x16, x13, t228);
							}
							x15 = bsl_w(t211, t229, x15);
						}
						let t238 = t209 & !t210;
						if any(&t238) {
							let t239: R<2>;
							let t240 = bits(&t238);
							if t240.count_ones() <= 2 {
								let t241 = words2(x11);
								let mut t242 = [0u32; 8];
								let mut t243 = t240;
								while t243 != 0 {
									let j = t243.trailing_zeros() as usize;
									t243 &= t243 - 1;
									let t244 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), x1, t241[j]);
									t242[j] = t244;
								}
								t239 = regs2(t242);
							} else {
								let t245 = splat64(x1 as usize as u64);
								t239 = i781c451ddbdf025e(l, lid0, t238, t245, x11);
							}
							let t246: R<2>;
							let t247 = bits(&t238);
							if t247.count_ones() <= 2 {
								let mut t248 = [0u32; 8];
								let mut t249 = t247;
								while t249 != 0 {
									let j = t249.trailing_zeros() as usize;
									t249 &= t249 - 1;
									let t250 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x4, x5.wrapping_add(j as u32), 2u32);
									t248[j] = t250;
								}
								t246 = regs2(t248);
							} else {
								let t251 = splat64(x4 as usize as u64);
								t246 = i3440cf059c1b5924(l, lid0, t238, t251, t1, t141);
							}
							let t252 = ix_on(t238, t246);
							let t253 = ld_u32(x4 as *const u8, t252, 1);
							let t254: R<2>;
							let t255 = bits(&t238);
							if t255.count_ones() <= 2 {
								let t256 = words2(x12);
								let t257 = words2(t239);
								let t258 = words2(t253);
								let mut t259 = [0u32; 8];
								let mut t260 = t255;
								while t260 != 0 {
									let j = t260.trailing_zeros() as usize;
									t260 &= t260 - 1;
									let t261: *const u8 = ((t11.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120));
									let t262 = i93b0ad20c28ad0e4(l, lid0, splat(u32::MAX), t261, t256[j], t257[j], t258[j] as i32);
									t259[j] = t262;
								}
								t254 = regs2(t259);
							} else {
								t254 = i48d43dbb69230dc9(l, lid0, t238, t11.as_ptr() as *const u8, 0u32, x12, t239, t253);
							}
							let t263: R<2>;
							let t264 = bits(&t238);
							if t264.count_ones() <= 2 {
								let t265 = words2(x12);
								let mut t266 = [0u32; 8];
								let mut t267 = t264;
								while t267 != 0 {
									let j = t267.trailing_zeros() as usize;
									t267 &= t267 - 1;
									let t268 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x2, t265[j], 1u32);
									t266[j] = t268;
								}
								t263 = regs2(t266);
							} else {
								let t269 = splat64(x2 as usize as u64);
								t263 = iac98e9ce7091c25a(l, lid0, t238, t269, x12, 1u32);
							}
							let t270 = splat(1u32);
							let t271 = t263 - t270;
							let t272 = splat64(arg0 as usize as u64);
							let t273 = i6fd4fd02b9903dc0(l, lid0, t238, t272, t254, x13, t271);
							x15 = bsl_w(t238, t273, x15);
						}
					}
					let t274 = lt64s(x9, x15);
					let t275 = t116 & t274;
					{
						x9 = bsl_w(t275, x15, x9);
					}
				}
			}
		}
		let t276: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t12[r], live[r]), t13[r])));
		let t277 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	res = x9 + splat64(1i64 as u64);
	return res;
}

/// `chains_finish_items_inner`.
pub(super) unsafe fn if3096da5bddde903(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					ie526d3dee86cc62b(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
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
							let t24 = i8846ccff97e40dc3(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i8846ccff97e40dc3(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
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

/// `ch_key_step`.
pub(super) unsafe fn if325b24a298b10d1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(0i64 as u64);
	x4 = i0394297a2d3236d8(l, lid0, live, x0, x1, x2, 1i32 != 0, t0, t0);
	x5 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x5);
		let t3 = clt_r(t2, x3);
		let t4 = splat(4294967295u32);
		let t5 = cne_r(x4, t4);
		let t6 = t3 & t5;
		t1 = t1 & t6;
		if !any(&t1) { break; }
		let t7 = i1402d12c24b15e5d(l, lid0, t1, x0, x4);
		let t8 = ic73746ec1e691f71(l, lid0, t1, x0, x4);
		let t9 = i0394297a2d3236d8(l, lid0, t1, x0, x1, x2, 0i32 != 0, t7, t8);
		x4 = bsl_r(t1, t9, x4);
		let t10 = t1 & live;
		let t11 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `wv_kernel`.
pub(super) unsafe fn if32a785b3af23fd0(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) == (4u32)) {
		t0 = 3u32;
	} else {
		let t1: u32;
		if ((x0) == (7u32)) {
			t1 = 1u32;
		} else {
			let t2: u32;
			if ((x0) == (8u32)) {
				t2 = 6u32;
			} else {
				t2 = x0;
			}
			t1 = t2;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `room_of_room_of_items_inner`.
pub(super) unsafe fn if3a0b51eb78e7b04(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					ie526d3dee86cc62b(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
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
							let t24 = i6043c0ce46caf38a(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i6043c0ce46caf38a(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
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

/// `probe_id`.
pub(super) unsafe fn if3e458982472362b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(16u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(172u64);
	let t3 = lda_u32(t2, live);
	let t4 = splat(4u32);
	let t5 = t4 * x1;
	let t6 = t3 + t5;
	let t7: R<2> = lo(t6);
	let t8 = t1 + cat_w(t7, Z2);
	res = lda_u32(t8, live);
	return res;
}

/// `wv_mix`.
#[inline]
pub(super) unsafe fn if3e6ac3194b83575(l: &Launch, lid0: u32, k: R<2>, mut x0: u32, x1: i64) -> u32 {
	let mut x2: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x2 = x1 as u64;
	x0 = (x0 ^ (x2 as u32)).wrapping_mul(2246822519u32);
	res = (x0 ^ (x2.wrapping_shr(32u64 as u32) as u32)).wrapping_mul(3266489917u32);
	return res;
}

/// `clif_f16_side`.
pub(super) unsafe fn if4624b6b32bf87eb(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32, x3: R<2>) -> R<4> {
	let mut x16: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x24, mut x25, mut x26] = [Z2; 18];
	let [mut x17, mut x20, mut x21, mut x22] = [Z4; 4];
	let mut live = k;
	let mut res = Z4;
	x4 = iac9fa283c5a82b22(l, lid0, live, x0, x1, 44u32.wrapping_add(4u32.wrapping_mul(x2)));
	x5 = iac9fa283c5a82b22(l, lid0, live, x0, x1, 60u32.wrapping_add(4u32.wrapping_mul(x2)));
	x6 = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t0 = splat(4u32);
	let t1 = x6 * t0;
	let t2 = ic65a01c882b55ec6(l, lid0, live, x0, x1, x5, t1, 4u32);
	x7 = lo(t2);
	let t3 = x6 * t0;
	let t4 = t3 + t0;
	let t5 = ic65a01c882b55ec6(l, lid0, live, x0, x1, x5, t4, 4u32);
	x8 = lo(t5);
	let t6 = iac9fa283c5a82b22(l, lid0, live, x0, x1, 4u32);
	let t7 = splat(255u32);
	let t8 = t6 + t7;
	x9 = R(core::array::from_fn(|r| vshlq_u32(t8[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t9 = x6 * t0;
	let t10 = x9 - t9;
	x10 = if09668606600aa7b(l, lid0, live, t0, t10);
	let t11: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t12 = splat(3u32);
	x11 = t11 & t12;
	let t13 = Z2;
	let t14 = ceq_r(x11, t13);
	let mut t15 = Z2;
	let t16 = live & t14;
	let t17 = live & !t14;
	{
		t15 = bsl_r(t16, t13, t15);
	}
	if any(&t17) {
		let t18 = splat(1u32);
		let t19 = x11 - t18;
		let t20 = splat(2u32);
		let t21 = t20 * t19;
		let t22 = x7 + t21;
		let t23: R<2>;
		let t24 = bits(&t17);
		if t24.count_ones() <= 2 {
			let t25 = words2(t22);
			let t26 = words2(x8);
			let mut t27 = [0u32; 8];
			let mut t28 = t24;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = i27dadecff22edf84(l, lid0, splat(u32::MAX), t25[j], t26[j]);
				t27[j] = t29;
			}
			t23 = regs2(t27);
		} else {
			t23 = if09668606600aa7b(l, lid0, t17, t22, x8);
		}
		let t30: R<4>;
		let t31 = bits(&t17);
		if t31.count_ones() <= 2 {
			let t32 = words4(x0);
			let t33 = words4(x1);
			let t34 = words2(x4);
			let t35 = words2(t23);
			let mut t36 = [0u32; 16];
			let mut t37 = t31;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = id24ad362ddeee67f(l, lid0, splat(u32::MAX), ((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8, ((t33[8 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8, t34[j], t35[j], 2u32);
				let t39: u64 = t38;
				t36[j] = t39 as u32;
				t36[8 + j] = (t39 >> 32) as u32;
			}
			t30 = regs4(t36);
		} else {
			t30 = ic65a01c882b55ec6(l, lid0, t17, x0, x1, x4, t23, 2u32);
		}
		let t40: R<2> = lo(t30);
		t15 = bsl_r(t17, t40, t15);
	}
	x12 = t15;
	let t41 = splat(2u32);
	let t42 = t41 * x11;
	let t43 = x7 + t42;
	let t44 = if09668606600aa7b(l, lid0, live, t43, x8);
	let t45 = ic65a01c882b55ec6(l, lid0, live, x0, x1, x4, t44, 2u32);
	x13 = lo(t45);
	let t46 = t41 * x10;
	x14 = x7 + t46;
	x15 = x3 & t7;
	x16 = 9259542123273814144u64;
	let t47: R<2> = lo(x15);
	x17 = cat_w(t47, Z2) * splat64(72340172838076673u64);
	x18 = x12;
	x19 = x12;
	let mut t48 = live;
	loop {
		let t49 = clt_r(x19, x13);
		t48 = t48 & t49;
		if !any(&t48) { break; }
		let t50 = x14 + x19;
		let t51: R<2>;
		let t52 = bits(&t48);
		if t52.count_ones() <= 2 {
			let t53 = words2(t50);
			let t54 = words2(x8);
			let mut t55 = [0u32; 8];
			let mut t56 = t52;
			while t56 != 0 {
				let j = t56.trailing_zeros() as usize;
				t56 &= t56 - 1;
				let t57 = i27dadecff22edf84(l, lid0, splat(u32::MAX), t53[j], t54[j]);
				t55[j] = t57;
			}
			t51 = regs2(t55);
		} else {
			t51 = if09668606600aa7b(l, lid0, t48, t50, x8);
		}
		let t58: R<4>;
		let t59 = bits(&t48);
		if t59.count_ones() <= 2 {
			let t60 = words4(x0);
			let t61 = words4(x1);
			let t62 = words2(x4);
			let t63 = words2(t51);
			let mut t64 = [0u32; 16];
			let mut t65 = t59;
			while t65 != 0 {
				let j = t65.trailing_zeros() as usize;
				t65 &= t65 - 1;
				let t66 = id24ad362ddeee67f(l, lid0, splat(u32::MAX), ((t60[8 + j] as u64) << 32 | t60[j] as u64) as usize as *const u8, ((t61[8 + j] as u64) << 32 | t61[j] as u64) as usize as *const u8, t62[j], t63[j], 8u32);
				let t67: u64 = t66;
				t64[j] = t67 as u32;
				t64[8 + j] = (t67 >> 32) as u32;
			}
			t58 = regs4(t64);
		} else {
			t58 = ic65a01c882b55ec6(l, lid0, t48, x0, x1, x4, t51, 8u32);
		}
		x20 = t58;
		let t68 = x20 | splat64(x16);
		let t69 = x17 & splat64(!x16);
		x21 = t68 - t69;
		let t70: R<4> = R(core::array::from_fn(|r| vmvnq_u32(x20[r])));
		let t71 = t70 & x17;
		let t72 = x20 ^ x17;
		let t73 = !t72;
		let t74 = !x21;
		let t75 = t73 & t74;
		let t76 = t71 | t75;
		x22 = splat64(x16) & t76;
		x23 = x13 - x19;
		let t77 = splat(8u32);
		let t78 = cge_r(x23, t77);
		let mut t79 = Z4;
		let t80 = t48 & t78;
		let t81 = t48 & !t78;
		{
			t79 = bsl_w(t80, x22, t79);
		}
		{
			let t82 = t77 * x23;
			let t83: R<2> = lo(t82);
			let t84 = shlv64(splat64(1u64), t83);
			let t85 = t84 - splat64(1u64);
			let t86 = x22 & t85;
			t79 = bsl_w(t81, t86, t79);
		}
		let t87: R<2>;
		let t88 = bits(&t48);
		if t88.count_ones() <= 2 {
			let t89 = words4(t79);
			let mut t90 = [0u32; 8];
			let mut t91 = t88;
			while t91 != 0 {
				let j = t91.trailing_zeros() as usize;
				t91 &= t91 - 1;
				let t92 = i91cfb0dcbc0b2d23(l, lid0, splat(u32::MAX), (t89[8 + j] as u64) << 32 | t89[j] as u64);
				t90[j] = t92;
			}
			t87 = regs2(t90);
		} else {
			t87 = i4b09f1674e15d1ae(l, lid0, t48, t79);
		}
		let t93 = x18 + t87;
		x18 = bsl_r(t48, t93, x18);
		let t94 = t48 & live;
		x19 = x19 + t77;
	}
	x12 = x18;
	let t95 = iac9fa283c5a82b22(l, lid0, live, x0, x1, 16u32);
	let t96: R<2> = R(core::array::from_fn(|r| vshlq_u32(t95[r], vnegq_s32(vdupq_n_s32(((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) & 31) as i32)))));
	let t97 = splat(15u32);
	x24 = t96 & t97;
	let t98 = splat(1u32);
	let t99 = x10 - t98;
	let t100 = t41 * t99;
	let t101 = x7 + t100;
	let t102 = if09668606600aa7b(l, lid0, live, t101, x8);
	let t103 = ic65a01c882b55ec6(l, lid0, live, x0, x1, x4, t102, 2u32);
	x25 = lo(t103);
	let t104 = x14 + x25;
	let t105 = x12 * x24;
	let t106 = t104 + t105;
	x26 = if09668606600aa7b(l, lid0, live, t106, x8);
	let t107 = ic65a01c882b55ec6(l, lid0, live, x0, x1, x4, x26, 8u32);
	let t108 = icaf6156530ff21ea(l, lid0, live, x24);
	res = t107 & t108;
	return res;
}

/// `po_key_order`.
pub(super) unsafe fn if464055420a9151c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut x2: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x2 = 0u32;
	loop {
		if !(x2 < 64u32) { break; }
		(x0.wrapping_add((x1.wrapping_add(24u32).wrapping_add(x2) as u64) as usize) as *mut u8).write_unaligned(x2 as u8);
		(x0.wrapping_add((x1.wrapping_add(88u32).wrapping_add(x2) as u64) as usize) as *mut u8).write_unaligned(0u8);
		(x0.wrapping_add((x1.wrapping_add(152u32).wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *mut u32).write_unaligned(0u32);
		let t0 = x2;
		x2 = x2.wrapping_add(1u32);
	}
}

/// `ukl_reduce64`.
pub(super) unsafe fn if46d1f2ab5c86547(l: &Launch, lid0: u32, x0: u32, x1: u64, x2: u64) -> u64 {
	let mut x3: bool = false;
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	if ((x0) == (0u32)) {
		res = x1.wrapping_add(x2);
		return res;
	}
	x3 = (x1 as i64) < (x2 as i64);
	let t0: u64;
	if ((x0) == (1u32)) {
		let t1: u64;
		if x3 {
			t1 = x1;
		} else {
			t1 = x2;
		}
		t0 = t1;
	} else {
		let t2: u64;
		if x3 {
			t2 = x2;
		} else {
			t2 = x1;
		}
		t0 = t2;
	}
	res = t0;
	return res;
}

/// `xt_full`.
pub(super) unsafe fn if47a4e9a199dd128(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<4>, x4: R<2>, x5: *const u8, x6: R<2>, x7: R<2>, x8: R<2>, x9: R<2>, x10: R<2>, x11: R<2>) -> [[u8; 120]; 8] {
	let mut x12 = [[0u8; 120]; 8];
	let mut live = k;
	let mut res: [[u8; 120]; 8] = [[0u8; 120]; 8];
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1 = words2(t0);
	stj_u64(live, x0, |j| ((x12.as_mut_ptr() as *const u8) as *mut u8).add(t1[j] as usize * 120));
	let t2 = words2(t0);
	stj_u64(live, x1, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t2[j] as usize * 120));
	let t3 = words2(t0);
	stj_u64(live, x2, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t3[j] as usize * 120));
	let t4 = words2(t0);
	stj_u64(live, x3, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t4[j] as usize * 120));
	let t5 = words2(t0);
	stj_u32(live, x4, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t5[j] as usize * 120));
	let t6 = words2(live);
	for j in 0..8 { if t6[j] != 0 { core::ptr::copy(x5, ((x12.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120)) as *mut u8, 56); } }
	let t7 = words2(t0);
	stj_u32(live, x6, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t7[j] as usize * 120));
	let t8 = words2(t0);
	stj_u32(live, x7, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *mut u8).add(t8[j] as usize * 120));
	let t9 = words2(t0);
	stj_u32(live, x8, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t9[j] as usize * 120));
	let t10 = words2(t0);
	stj_u32(live, x9, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(108u64 as usize) as *mut u8).add(t10[j] as usize * 120));
	let t11 = words2(t0);
	stj_u32(live, x10, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t11[j] as usize * 120));
	let t12 = words2(t0);
	stj_u32(live, x11, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(116u64 as usize) as *mut u8).add(t12[j] as usize * 120));
	for j in 0..8 { { res[j] = (((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120)) as *const [u8; 120]).read_unaligned(); } }
	return res;
}

/// `text_next`.
pub(super) unsafe fn if4b01fdea6085d90(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>, x2: &mut R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 56);
	let t3 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t2);
	let t4 = live & t3;
	{
		let t5 = Z2;
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 56);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
		let t9 = splat(1u32);
		let t10 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t11: R<2> = lo(t8);
		let t12 = t7 + cat_w(t11, Z2);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 56);
		let t15: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t14[r])));
		let t16 = splat(92u32);
		let t17 = cne_r(x3, t16);
		let t18 = t15 | t17;
		let t19 = live & t18;
		if any(&t19) {
			let t20 = splat(128u32);
			let t21 = clt_r(x3, t20);
			let mut t22 = Z2;
			let t23 = t19 & t21;
			let t24 = t19 & !t21;
			{
				t22 = bsl_r(t23, t9, t22);
			}
			{
				let t25 = splat(224u32);
				let t26 = clt_r(x3, t25);
				let mut t27 = Z2;
				let t28 = t24 & t26;
				let t29 = t24 & !t26;
				{
					let t30 = splat(2u32);
					t27 = bsl_r(t28, t30, t27);
				}
				{
					let t31 = splat(240u32);
					let t32 = clt_r(x3, t31);
					let mut t33 = Z2;
					let t34 = t29 & t32;
					let t35 = t29 & !t32;
					{
						let t36 = splat(3u32);
						t33 = bsl_r(t34, t36, t33);
					}
					{
						let t37 = splat(4u32);
						t33 = bsl_r(t35, t37, t33);
					}
					t27 = bsl_r(t29, t33, t27);
				}
				t22 = bsl_r(t24, t27, t22);
			}
			x4 = t22;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t19, x3, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				let t39 = splat(x5);
				let t40 = clt_r(t39, x4);
				let t41 = t38 & t40;
				let mut t42: R<2> = t40;
				if any(&t41) {
					let t43 = ix_on(t41, t0);
					let t44 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t43, 56);
					let t45 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t44);
					t42 = bsl_r(t41, t45, t42);
				}
				t38 = t38 & t42;
				if !any(&t38) { break; }
				let t46 = ix_on(t38, t0);
				let t47 = ld_u64(x0b as *const u8, t46, 56);
				let t48 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t49 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t38, t49, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t50: R<2> = lo(t48);
				let t51 = t47 + cat_w(t50, Z2);
				let t52 = lda_u8(t51, t38);
				let t53: R<2> = R(core::array::from_fn(|r| vshlq_u32(t52[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))));
				let t54 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] | t53;
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t38, t54, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
				let t55 = t38 & live;
				let t56 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = bsl_r(t19, x4, res);
			live = live & !t19;
		}
		if any(&live) {
			let t57 = ix_on(live, t0);
			let t58 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t57, 56);
			let t59 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t58);
			let t60 = live & t59;
			if any(&t60) {
				let t61 = iccbc0c3bac0a0114(l, lid0, t60, t16, &mut (*x2));
				res = bsl_r(t60, t61, res);
				live = live & !t60;
			}
			if any(&live) {
				let t62 = ix_on(live, t0);
				let t63 = ld_u64(x0b as *const u8, t62, 56);
				let t64 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t65 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t65, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t66: R<2> = lo(t64);
				let t67 = t63 + cat_w(t66, Z2);
				x6 = lda_u8(t67, live);
				let t68 = R([vdupq_n_u32(6), vdupq_n_u32(6)]);
				let t69: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t68[r])));
				let t70: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t69[r])));
				let t71: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t70[r])));
				let t72: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t71[r])));
				let t73: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t72[r])));
				let t74: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t73[r])));
				let t75 = t74;
				't76: {
					let t77: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t75[r], Z))));
					if any(&t77) {
						let t78 = splat(34u32);
						let t79 = iccbc0c3bac0a0114(l, lid0, t77, t78, &mut (*x2));
						res = bsl_r(t77, t79, res);
						live = live & !t77;
					}
					let t80: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t75[r], vdupq_n_u32(1)))));
					if any(&t80) {
						let t81 = iccbc0c3bac0a0114(l, lid0, t80, t16, &mut (*x2));
						res = bsl_r(t80, t81, res);
						live = live & !t80;
					}
					let t82: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t75[r], vdupq_n_u32(2)))));
					if any(&t82) {
						let t83 = splat(10u32);
						let t84 = iccbc0c3bac0a0114(l, lid0, t82, t83, &mut (*x2));
						res = bsl_r(t82, t84, res);
						live = live & !t82;
					}
					let t85: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t75[r], vdupq_n_u32(3)))));
					if any(&t85) {
						let t86 = splat(9u32);
						let t87 = iccbc0c3bac0a0114(l, lid0, t85, t86, &mut (*x2));
						res = bsl_r(t85, t87, res);
						live = live & !t85;
					}
					let t88: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t75[r], vdupq_n_u32(4)))));
					if any(&t88) {
						let t89 = splat(13u32);
						let t90 = iccbc0c3bac0a0114(l, lid0, t88, t89, &mut (*x2));
						res = bsl_r(t88, t90, res);
						live = live & !t88;
					}
					let t91: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t75[r], vdupq_n_u32(5)))));
					if any(&t91) {
						let t92 = if6fdd22da1a8e9fa(l, lid0, t91, x0b, x0i, &mut (*x1));
						x7 = bsl_r(t91, t92, x7);
						let t93 = splat(4294967295u32);
						let t94 = ceq_r(x7, t93);
						let mut t95 = Z2;
						let t96 = t91 & t94;
						let t97 = t91 & !t94;
						{
							t95 = bsl_r(t96, t93, t95);
						}
						if any(&t97) {
							let t98 = iccbc0c3bac0a0114(l, lid0, t97, x7, &mut (*x2));
							t95 = bsl_r(t97, t98, t95);
						}
						res = bsl_r(t91, t95, res);
						live = live & !t91;
					}
					let t99: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t75[r], vdupq_n_u32(6)))));
					if any(&t99) {
						let t100 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
						let t101 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] - t9;
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t99, t101, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
						let t102 = iccbc0c3bac0a0114(l, lid0, t99, t16, &mut (*x2));
						res = bsl_r(t99, t102, res);
						live = live & !t99;
					}
				}
			}
		}
	}
	res
}

/// `delta_runs_end`.
pub(super) unsafe fn if4bac6e5356afdfa(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u64) -> u64 {
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	x3 = i0139c86ddb239e64(l, lid0, live, 1032u64);
	x4 = 0u32;
	loop {
		if !(x4 < x1) { break; }
		let t0: u32;
		if (((((x0.wrapping_add((((376u32).wrapping_add(x4)) as u64) as usize) as *const u8).read_unaligned()) as u32)) == (1u32)) {
			t0 = 8u32;
		} else {
			t0 = 4u32;
		}
		x3 = i0139c86ddb239e64(l, lid0, live, x3.wrapping_add((t0 as u64).wrapping_mul(x2)));
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t2 = i0139c86ddb239e64(l, lid0, live, x3.wrapping_add(4u64.wrapping_mul(x2)));
	x3 = i0139c86ddb239e64(l, lid0, live, t2.wrapping_add(4u64.wrapping_mul(x2)));
	x5 = i6a8e7296763d5c50(l, lid0, live, x2);
	let t3 = i0139c86ddb239e64(l, lid0, live, x3.wrapping_add(4u64.wrapping_mul(x5)));
	x3 = i0139c86ddb239e64(l, lid0, live, t3.wrapping_add(4u64.wrapping_mul(x5)));
	x6 = 0u32;
	loop {
		if !(x6 < x1) { break; }
		let t4 = ib70510015526e4e2(l, lid0, live, x0, x6);
		if t4 {
			let t5 = i0139c86ddb239e64(l, lid0, live, x3.wrapping_add(4u64.wrapping_mul(x5)));
			x3 = i0139c86ddb239e64(l, lid0, live, t5.wrapping_add(4u64.wrapping_mul(x2)));
		}
		let t6 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x3;
	return res;
}


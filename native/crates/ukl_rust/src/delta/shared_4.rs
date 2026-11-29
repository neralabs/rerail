//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `merge_places_items_n`.
pub(super) unsafe fn i3fd7df8e158fb239(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i964d78b74afbd34f(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = id3009ad437822de7(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = if603fa5a2cbdef92(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = id3009ad437822de7(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = i560f8a67448c17b2(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = [Z; 8];
	let t13 = and_r(live, t11);
	let t14 = bic_r(live, t11);
	{
		let t15 = [Z; 8];
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16 = ie56fccb7fd9ac568(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t17 = iab5d927c3ba020ce(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t18 = ix_on(t14, t4);
		let t19 = ld_u32((t17.as_ptr() as *const u8) as *const u8, t18, 184);
		let t20 = ib0396d47fde2d2b9(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t21 = mul_r(t19, t20);
		let t22 = ibb1e9e852539f5e6(l, lid0, t14, t16, t21);
		let t23 = iab5d927c3ba020ce(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t24 = ix_on(t14, t4);
		let t25 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t24, 184);
		let t26 = i854196951a5837b0(l, lid0, t14, t0.as_ptr() as *const u8, 0u32, x8);
		let t27 = ix_on(t14, t4);
		let t28 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t27, 200);
		let t29 = splat(1u32);
		let t30 = add_r(t28, t29);
		let t31 = mul_r(t25, t30);
		let t32: [uint32x4_t; 8];
		let t33 = bits(&t14);
		if t33.count_ones() <= 2 {
			let t34 = words8(t22);
			let t35 = words8(t31);
			let mut t36 = [0u32; 32];
			let mut t37 = t33;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = splat(t34[j]);
				let t39 = splat(t35[j]);
				let t40 = ibb1e9e852539f5e6(l, lid0, splat(u32::MAX), t38, t39);
				t36[j] = vgetq_lane_u32::<0>(t40[0]);
			}
			t32 = regs8(t36);
		} else {
			t32 = ibb1e9e852539f5e6(l, lid0, t14, t22, t31);
		}
		t12 = bsl_r(t14, t32, t12);
	}
	res = t12;
	return res;
}

/// `order_passes_again_inner`.
pub(super) unsafe fn i400c7b1e89755acf(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			't4: loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				't5: {
					x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32;
					if !t6 {
						t6 = ic1bcbe92aa148037(l, lid0, live, x9);
					}
					if t6 {
						i6527d2cd9d76a5a9(l, lid0, live, x8, x3, t1);
						break 't5;
					}
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x10 = i6e379b791c2b6c0b(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let mut t11 = [Z; 8];
					let t12 = and_r(live, x10);
					let t13 = bic_r(live, x10);
					{
						let t14 = splat(1u32);
						t11 = bsl_r(t12, t14, t11);
					}
					{
						t11 = bsl_r(t13, t1, t11);
					}
					let t15 = bits(&live);
					if t15 != 0 {
					    let j = 31 - t15.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
					}
					let t16 = and_r(x10, live);
					if any(&t16) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t17 = [Z; 8];
					let t18 = and_r(live, x10);
					let t19 = bic_r(live, x10);
					if any(&t18) {
						let t20: [uint32x4_t; 8];
						let t21 = bits(&t18);
						if t21.count_ones() <= 2 {
							let mut t22 = [0u32; 32];
							let mut t23 = t21;
							while t23 != 0 {
								let j = t23.trailing_zeros() as usize;
								t23 &= t23 - 1;
								let t24: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t25: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t26: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t27: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t28 = ie220999b638a3a8b(l, lid0, splat(u32::MAX), arg0, t24, t25, x3, t26, t27);
								t22[j] = vgetq_lane_u32::<0>(t28[0]);
							}
							t20 = regs8(t22);
						} else {
							let t29: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t30: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t31: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t32: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							t20 = ie220999b638a3a8b(l, lid0, t18, arg0, t29, t30, x3, t31, t32);
						}
						t17 = bsl_r(t18, t20, t17);
					}
					{
						t17 = bsl_r(t19, t1, t17);
					}
					i6527d2cd9d76a5a9(l, lid0, live, x8, x3, t17);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i3cc9a4d321dcce46(l, lid0, live, arg5, x3);
		}
	}
}

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn i4034fdef9a591e80(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x5, mut x6, mut x12] = [[Z; 8]; 4];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11] = [[Z; 16]; 6];
	let mut live = k;
	let mut res = [Z; 8];
	x3 = core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32))));
	x4 = if8d0af82f9993190(l, lid0, live, x0, x1, x3);
	let t0 = splat(8u32);
	x5 = mul_r(x3, t0);
	x6 = sub_r(x2, x5);
	let t1 = [Z; 8];
	let t2 = ceq_r(x6, t1);
	let t3 = and_r(live, t2);
	{
		let t4: [uint32x4_t; 8] = lo(x4);
		res = bsl_r(t3, t4, res);
		live = bic_r(live, t3);
	}
	if any(&live) {
		let t5 = ic1336bbd8cb2d6f4(l, lid0, live, x0, x1, 1u32);
		let t6 = splat(1u32);
		let t7 = ceq_r(t5, t6);
		let t8 = and_r(t7, live);
		if any(&t8) {
			let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32))));
			let t10 = i0df7a8b996293ad9(l, lid0, live, x0, x1, 2u32, t9);
			let t11 = splat(1023u32);
			let t12 = and_r(x5, t11);
			x7 = if3baf779d656b2d7(l, lid0, live, x0, x1, t10, t12, 8u32);
			let t13 = splat(7u32);
			let t14 = sub_r(t13, x6);
			let t15 = mul_r(t14, t0);
			let t16: [uint32x4_t; 8] = lo(t15);
			let t17 = shrv64(splat64(!0u64), t16);
			x8 = and_r(t17, splat64(!255u64));
			x7 = and_r(x7, x8);
			x9 = core::array::from_fn(|r| vmvnq_u32(x7[r]));
			let t18 = and_r(x9, splat64(9187201950435737471u64));
			let t19 = add64(t18, splat64(9187201950435737471u64));
			let t20 = orr_r(t19, x9);
			let t21 = mvn_r(t20);
			x10 = and_r(t21, splat64(9259542123273814144u64));
			let t22 = and_r(x10, x8);
			let t23 = eq64(t22, splat64(0u64));
			let t24 = and_r(live, t23);
			if any(&t24) {
				let t25 = and_r(x7, splat64(71777214294589695u64));
				let t26 = shr64(x7, 8u64 as u32);
				let t27 = and_r(t26, splat64(71777214294589695u64));
				let t28 = add64(t25, t27);
				x7 = bsl_w(t24, t28, x7);
				let t29 = and_r(x7, splat64(281470681808895u64));
				let t30 = shr64(x7, 16u64 as u32);
				let t31 = and_r(t30, splat64(281470681808895u64));
				let t32 = add64(t29, t31);
				x7 = bsl_w(t24, t32, x7);
				let t33 = splat(4294967295u32);
				let t34 = and_r(lo(x7), t33);
				let t35 = shr64(x7, 32u64 as u32);
				let t36 = add64(cat_w(t34, [Z; 8]), t35);
				x7 = bsl_w(t24, t36, x7);
				let t37 = add64(x4, x7);
				let t38: [uint32x4_t; 8] = lo(t37);
				res = bsl_r(t24, t38, res);
				live = bic_r(live, t24);
			}
		}
		if any(&live) {
			x11 = x4;
			x12 = add_r(x5, t6);
			let mut t39 = live;
			loop {
				let t40 = cle_r(x12, x2);
				t39 = and_r(t39, t40);
				if !any(&t39) { break; }
				let t41 = ia1f79452d99a94fd(l, lid0, t39, x0, x1, 1u32, x12);
				let t42 = add64(x11, t41);
				x11 = bsl_w(t39, t42, x11);
				let t43 = and_r(t39, live);
				let t44 = add_r(x12, t6);
				let t45 = x12;
				x12 = t44;
			}
			let t46: [uint32x4_t; 8] = lo(x11);
			res = bsl_r(live, t46, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `phase_ixplace`.
pub(super) unsafe fn i404358bd5fdb1f10(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: [uint32x4_t; 8], x4: [uint32x4_t; 8]) {
	let [mut x5, mut x6, mut x7, mut x8] = [[Z; 8]; 4];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t1, 200);
	let mut t3x = [0u32; 32];
	let mut t3y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..32 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	x5 = [vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4)), vld1q_u32(t3x.as_ptr().add(8)), vld1q_u32(t3x.as_ptr().add(12)), vld1q_u32(t3x.as_ptr().add(16)), vld1q_u32(t3x.as_ptr().add(20)), vld1q_u32(t3x.as_ptr().add(24)), vld1q_u32(t3x.as_ptr().add(28))];
	let t4 = ix_on(live, t0);
	let t5 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t4, 200);
	let mut t6x = [0u32; 32];
	let mut t6y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t6x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t6y.as_mut_ptr().add(4 * r), t5[r]); }
	for j in 0..32 { t6x[j] = (t6x[j] as u32).checked_rem(t6y[j] as u32).unwrap_or(0) as u32; }
	x6 = [vld1q_u32(t6x.as_ptr().add(0)), vld1q_u32(t6x.as_ptr().add(4)), vld1q_u32(t6x.as_ptr().add(8)), vld1q_u32(t6x.as_ptr().add(12)), vld1q_u32(t6x.as_ptr().add(16)), vld1q_u32(t6x.as_ptr().add(20)), vld1q_u32(t6x.as_ptr().add(24)), vld1q_u32(t6x.as_ptr().add(28))];
	x7 = ibec3ddd9b3b20463(l, lid0, live, x0, x2b, x2i, x5);
	let t7 = i6e57cc9e5a5058e3(l, lid0, live, x0, x2b, x2i, x5);
	let t8 = and_r(live, t7);
	{
		live = bic_r(live, t8);
	}
	if any(&live) {
		let t9 = iota(x1i);
		let t10 = ix_on(live, t9);
		let t11 = ld_u64(x1b as *const u8, t10, 40);
		let t12 = splat(4u32);
		let t13 = mul_r(t12, x4);
		let t14 = add_r(x3, t13);
		let t15: [uint32x4_t; 8] = lo(t14);
		let t16 = add64(t11, cat_w(t15, [Z; 8]));
		x8 = lda_u32(t16, live);
		let t17 = ix_on(live, t0);
		let t18 = ld_u32(x2b.wrapping_add(192u64 as usize) as *const u8, t17, 200);
		let t19 = ix_on(live, t0);
		let t20 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t19, 200);
		let mut t21x = [0u32; 32];
		let mut t21y = [0u32; 32];
		for r in 0..8 { vst1q_u32(t21x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t21y.as_mut_ptr().add(4 * r), t20[r]); }
		for j in 0..32 { t21x[j] = (t21x[j] as u32).checked_rem(t21y[j] as u32).unwrap_or(0) as u32; }
		let t22: [uint32x4_t; 8] = [vld1q_u32(t21x.as_ptr().add(0)), vld1q_u32(t21x.as_ptr().add(4)), vld1q_u32(t21x.as_ptr().add(8)), vld1q_u32(t21x.as_ptr().add(12)), vld1q_u32(t21x.as_ptr().add(16)), vld1q_u32(t21x.as_ptr().add(20)), vld1q_u32(t21x.as_ptr().add(24)), vld1q_u32(t21x.as_ptr().add(28))];
		let t23 = add_r(t18, t22);
		let t24 = splat(40u32);
		let t25 = add_r(x7, t24);
		let t26 = i6772e0ee8726ad63(l, lid0, live, x0, t25, 4u32);
		let t27 = mul_r(t12, x6);
		let t28 = add_r(t26, t27);
		let t29: [uint32x4_t; 8] = lo(t28);
		let t30 = add64(x0, cat_w(t29, [Z; 8]));
		sta_u32(t30, live, t23);
		let t31 = ix_on(live, t9);
		let t32 = ld_u64(x1b as *const u8, t31, 40);
		let t33 = ix_on(live, t9);
		let t34 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t33, 40);
		let t35 = splat(8u32);
		let t36 = mul_r(t35, x8);
		let t37 = add_r(t34, t36);
		let t38: [uint32x4_t; 8] = lo(t37);
		let t39 = add64(t32, cat_w(t38, [Z; 8]));
		let t40 = lda_u64(t39, live);
		let t41 = shr64(t40, 32u64 as u32);
		let t42: [uint32x4_t; 8] = lo(t41);
		let t43 = splat(!1u32);
		let t44 = and_r(t42, t43);
		let t45 = splat(48u32);
		let t46 = add_r(x7, t45);
		let t47 = i6772e0ee8726ad63(l, lid0, live, x0, t46, 4u32);
		let t48 = mul_r(t12, x6);
		let t49 = add_r(t47, t48);
		let t50: [uint32x4_t; 8] = lo(t49);
		let t51 = add64(x0, cat_w(t50, [Z; 8]));
		sta_u32(t51, live, t44);
	}
}

/// `rr_extra`.
#[inline]
pub(super) unsafe fn i404eaadee41f2589(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i333ba78f21395e1e(l, lid0, live, x0, x1);
	let t1 = splat(2147483648u32);
	let t2 = and_r(t0, t1);
	let t3 = [Z; 8];
	res = cne_r(t2, t3);
	return res;
}

/// `state_first`.
pub(super) unsafe fn i408611cebe3563ea(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32, x2: u32, x3: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i2aa68c041d34e609(l, lid0, live, arg0, x1, x2, x3);
	let t1 = iota(0u32);
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(112)));
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(112)));
	let t4 = cat_w(lo(t2), lo(t3));
	let t5 = add64(splat64((t0.as_ptr() as *const u8) as usize as u64), t4);
	let t6 = cat_w(lo(t5), hi(t5));
	res = i5f21ac5516a41319(l, lid0, live, t6);
	return res;
}

/// `sk_few_remove`.
pub(super) unsafe fn i423494b28258d347(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = add64(x0, splat64(16u64));
		let t2 = lda_u64(t1, t0);
		let t3 = lt64(splat64(x3 as u64), t2);
		t0 = and_r(t0, t3);
		if !any(&t0) { break; }
		let mut t4 = [Z; 8];
		let t5 = add64(x0, splat64(1360u64));
		let t6 = add64(t5, splat64((x3 as u64).wrapping_mul(16u64)));
		let t7 = add64(t6, splat64(0u64.wrapping_mul(8u64)));
		let t8 = lda_u64(t7, t0);
		let t9 = ne64(t8, x1);
		let t10 = and_r(t9, t0);
		if any(&t10) {
			t4 = orr_r(t4, t0);
		}
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t4[r]));
		if any(&t11) {
			let t12 = add64(x0, splat64(1360u64));
			let t13 = add64(t12, splat64((x3 as u64).wrapping_mul(16u64)));
			let t14 = add64(t13, splat64(1u64.wrapping_mul(8u64)));
			let t15 = lda_u64(t14, t0);
			let t16 = ge64s(splat64(0i64 as u64), t15);
			let t17 = and_r(t16, t0);
			if any(&t17) {
				let t18 = splat64(((-1i32) as i64) as u64);
				res = bsl_w(t0, t18, res);
				live = bic_r(live, t0);
			}
			let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t4[r]));
			if any(&t19) {
				let t20 = add64(x0, splat64(1360u64));
				let t21 = add64(t20, splat64((x3 as u64).wrapping_mul(16u64)));
				let t22 = add64(t21, splat64(1u64.wrapping_mul(8u64)));
				let t23 = lda_u64(t22, t0);
				let t24 = sub64(t23, x2);
				let t25 = lt64s(splat64(0i64 as u64), t24);
				let mut t26 = [Z; 16];
				let t27 = and_r(t0, t25);
				let t28 = bic_r(t0, t25);
				{
					let t29 = add64(x0, splat64(1360u64));
					let t30 = add64(t29, splat64((x3 as u64).wrapping_mul(16u64)));
					let t31 = add64(t30, splat64(1u64.wrapping_mul(8u64)));
					let t32 = lda_u64(t31, t27);
					let t33 = sub64(t32, x2);
					t26 = bsl_w(t27, t33, t26);
				}
				{
					let t34 = splat64(0i64 as u64);
					t26 = bsl_w(t28, t34, t26);
				}
				let t35 = add64(x0, splat64(1360u64));
				let t36 = add64(t35, splat64((x3 as u64).wrapping_mul(16u64)));
				let t37 = add64(t36, splat64(1u64.wrapping_mul(8u64)));
				sta_u64(t37, t0, t26);
				let t38 = add64(x0, splat64(1360u64));
				let t39 = add64(t38, splat64((x3 as u64).wrapping_mul(16u64)));
				let t40 = add64(t39, splat64(1u64.wrapping_mul(8u64)));
				let t41 = lda_u64(t40, t0);
				res = bsl_w(t0, t41, res);
				live = bic_r(live, t0);
			}
		}
		let t42 = and_r(t0, live);
		let t43 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t44 = splat64(((-1i32) as i64) as u64);
		res = bsl_w(live, t44, res);
		return res;
	}
	res
}

/// `consolidate_count_items_n`.
pub(super) unsafe fn i427fce17f69f1fce(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let [mut x7_12, mut x6_36] = [[Z; 8]; 2];
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i964d78b74afbd34f(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = id3009ad437822de7(l, lid0, live, t3, t4);
	let t6 = if603fa5a2cbdef92(l, lid0, live, t5, x6_36);
	let t7 = ix_on(live, t1);
	x7_12 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(12) as *const u8, t7, 64);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = id3009ad437822de7(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	res = x7_12;
	return res;
}

/// `clif_f16_length`.
#[inline]
pub(super) unsafe fn i42804b014d7a1266(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = ia1f79452d99a94fd(l, lid0, live, x0, x1, 2u32, x2);
	res = lo(t0);
	return res;
}

/// `rr_sym_text`.
#[inline]
pub(super) unsafe fn i42c2492dfb401238(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i2443bb40ad9ace9c(l, lid0, live, &mut (*x0), x1);
	let t1 = add64((*x0)[2], t0);
	res = lda_u32(t1, live);
	return res;
}

/// `cache_is_key`.
pub(super) unsafe fn i43abcec848c30cd3(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 8] = lo(x1);
	let t1 = add64(x0, cat_w(t0, [Z; 8]));
	let t2 = lda_u32(t1, live);
	let t3 = cne_r(t2, x2);
	let t4 = splat(4u32);
	let t5 = add_r(x1, t4);
	let t6: [uint32x4_t; 8] = lo(t5);
	let t7 = add64(x0, cat_w(t6, [Z; 8]));
	let t8 = lda_u32(t7, live);
	let t9 = cne_r(t8, x3);
	let t10 = orr_r(t3, t9);
	let t11 = and_r(live, t10);
	{
		let t12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t11, t12, res);
		live = bic_r(live, t11);
	}
	if any(&live) {
		x5 = 0u32;
		let mut t13 = live;
		loop {
			let t14 = splat(x5);
			let t15 = clt_r(t14, x3);
			t13 = and_r(t13, t15);
			if !any(&t13) { break; }
			let t16 = ic19a212d43423c5f(l, lid0, t13, x0, x1, x5);
			let t17 = add64(x4, splat64((x5 as u64).wrapping_mul(4u64)));
			let t18 = lda_u32(t17, t13);
			let t19 = cne_r(t16, t18);
			let t20 = and_r(t13, t19);
			{
				let t21 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t20, t21, res);
				live = bic_r(live, t20);
			}
			let t22 = and_r(t13, live);
			let t23 = x5;
			x5 = x5.wrapping_add(1u32);
			t13 = and_r(t13, live);
		}
		if any(&live) {
			let t24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t24, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `runs_set`.
pub(super) unsafe fn i43f870b59a4c793c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: u32, x3: [uint32x4_t; 16]) {
	let mut x4 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = add64(x0, splat64(472u32.wrapping_add(8u32.wrapping_mul(x2)) as u64));
	x4 = lda_u64(t0, live);
	let t1 = add64(x0, splat64(376u32.wrapping_add(x2) as u64));
	let t2 = lda_u8(t1, live);
	let t3 = [Z; 8];
	let t4 = cne_r(t2, t3);
	let t5 = and_r(t4, live);
	if any(&t5) {
		let t6 = splat(8u32);
		let t7 = mul_r(t6, x1);
		let t8: [uint32x4_t; 8] = lo(t7);
		let t9 = add64(x4, cat_w(t8, [Z; 8]));
		let t10 = add64(x0, t9);
		sta_u64(t10, live, x3);
	} else {
		let t11: [uint32x4_t; 8] = lo(x3);
		let t12 = splat(4u32);
		let t13 = mul_r(t12, x1);
		let t14: [uint32x4_t; 8] = lo(t13);
		let t15 = add64(x4, cat_w(t14, [Z; 8]));
		let t16 = add64(x0, t15);
		sta_u32(t16, live, t11);
	}
}

/// `text_hex`.
pub(super) unsafe fn i44c78a2b52efb36c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], mut x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = clt_r(x1, x2);
	let t1: [uint32x4_t; 8] = lo(x1);
	let t2 = add64(x0, cat_w(t1, [Z; 8]));
	let t3 = lda_u8(t2, live);
	let t4 = splat(43i32 as u32);
	let t5 = ceq_r(t3, t4);
	let t6 = and_r(t0, t5);
	let t7 = and_r(live, t6);
	{
		let t8 = x1;
		x1 = sub_r(x1, t7);
	}
	let t9 = ceq_r(x1, x2);
	let t10 = and_r(live, t9);
	{
		let t11 = splat(4294967295u32);
		res = bsl_r(t10, t11, res);
		live = bic_r(live, t10);
	}
	if any(&live) {
		x3 = splat64(0u64);
		let mut t12 = live;
		loop {
			let t13 = clt_r(x1, x2);
			t12 = and_r(t12, t13);
			if !any(&t12) { break; }
			let t14: [uint32x4_t; 8] = lo(x1);
			let t15 = add64(x0, cat_w(t14, [Z; 8]));
			x4 = lda_u8(t15, t12);
			let t16 = splat(48u32);
			let t17 = sub_r(x4, t16);
			let t18 = splat(10u32);
			let t19 = clt_r(t17, t18);
			let mut t20 = [Z; 8];
			let t21 = and_r(t12, t19);
			let t22 = bic_r(t12, t19);
			{
				let t23 = sub_r(x4, t16);
				t20 = bsl_r(t21, t23, t20);
			}
			{
				let t24 = splat(32u32);
				let t25 = orr_r(x4, t24);
				let t26 = splat(97u32);
				let t27 = sub_r(t25, t26);
				let t28 = splat(6u32);
				let t29 = clt_r(t27, t28);
				let mut t30 = [Z; 8];
				let t31 = and_r(t22, t29);
				let t32 = bic_r(t22, t29);
				{
					let t33 = orr_r(x4, t24);
					let t34 = sub_r(t33, t26);
					let t35 = add_r(t34, t18);
					t30 = bsl_r(t31, t35, t30);
				}
				{
					let t36 = splat(16u32);
					t30 = bsl_r(t32, t36, t30);
				}
				t20 = bsl_r(t22, t30, t20);
			}
			x5 = t20;
			let t37 = splat(16u32);
			let t38 = ceq_r(x5, t37);
			let t39 = and_r(t12, t38);
			{
				let t40 = splat(4294967295u32);
				res = bsl_r(t39, t40, res);
				live = bic_r(live, t39);
			}
			let t41 = and_r(t12, live);
			if any(&t41) {
				let t42 = mul64(x3, splat64(16u64));
				let t43: [uint32x4_t; 8] = lo(x5);
				let t44 = add64(t42, cat_w(t43, [Z; 8]));
				x3 = bsl_w(t41, t44, x3);
				let t45 = lt64(splat64(4294967295u64), x3);
				let t46 = and_r(t41, t45);
				{
					let t47 = splat(4294967295u32);
					res = bsl_r(t46, t47, res);
					live = bic_r(live, t46);
				}
			}
			let t48 = and_r(t12, live);
			let t49 = splat(1u32);
			let t50 = add_r(x1, t49);
			let t51 = x1;
			x1 = t50;
			t12 = and_r(t12, live);
		}
		if any(&live) {
			let t52: [uint32x4_t; 8] = lo(x3);
			res = bsl_r(live, t52, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `phase_parts`.
pub(super) unsafe fn i44d8850a1102f75b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: [uint32x4_t; 16], x4: [uint32x4_t; 8]) {
	let mut x6 = [[0u8; 48]; 32];
	let mut x7: u32 = 0;
	let [mut x5_0, mut x5_4, mut x5_8, mut x5_12, mut x5_16, mut x5_20] = [[Z; 8]; 6];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i118dd0b923f7af33(l, lid0, live, x1b, x1i, x4);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x5_0 = ld_u32((t0.as_ptr() as *const u8) as *const u8, t2, 24);
	let t3 = ix_on(live, t1);
	x5_4 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(4) as *const u8, t3, 24);
	let t4 = ix_on(live, t1);
	x5_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 24);
	let t5 = ix_on(live, t1);
	x5_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 24);
	let t6 = ix_on(live, t1);
	x5_16 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(16) as *const u8, t6, 24);
	let t7 = ix_on(live, t1);
	x5_20 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(20) as *const u8, t7, 24);
	let t8 = words8(live);
	for j in 0..32 { if t8[j] != 0 { core::ptr::write_bytes(((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
	let t9 = ic44aa8fb11d12f43(l, lid0, live, x0b, x0i, x1b, x1i, x5_0);
	let t10 = words8(t1);
	stj_u64(live, t9, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t10[j] as usize * 48));
	let t11 = if0cfaf88a002c376(l, lid0, live, x1b, x1i, x2b, x2i, x5_4);
	let t12 = if0cfaf88a002c376(l, lid0, live, x1b, x1i, x2b, x2i, x5_0);
	let t13 = sub64(t11, t12);
	let t14 = words8(t1);
	stj_u64(live, t13, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t14[j] as usize * 48));
	let t15 = cat_w(lo(x5_12), [Z; 8]);
	let t16 = words8(t1);
	stj_u64(live, t15, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t16[j] as usize * 48));
	let t17 = cat_w(lo(x5_16), [Z; 8]);
	let t18 = words8(t1);
	stj_u64(live, t17, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t18[j] as usize * 48));
	let t19 = cat_w(lo(x5_8), [Z; 8]);
	let t20 = words8(t1);
	stj_u64(live, t19, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t20[j] as usize * 48));
	let t21 = cat_w(lo(x5_20), [Z; 8]);
	let t22 = words8(t1);
	stj_u64(live, t21, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t22[j] as usize * 48));
	x7 = 0u32;
	loop {
		if !(x7 < 6u32) { break; }
		let t23 = i73c98f8400ee4390(l, lid0, live, x3);
		let t24 = ix_on(live, t1);
		let t25 = ld_u64((x6.as_mut_ptr() as *const u8).wrapping_add((x7 as u64).wrapping_mul(8u64) as usize) as *const u8, t24, 48);
		ibd93bbbb58ddf3e7(l, lid0, live, x3, t23, x4, x7, t25);
		let t26 = x7;
		x7 = x7.wrapping_add(1u32);
	}
}

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn i458ea745e9da6033(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x5, mut x6, mut x12] = [[Z; 8]; 4];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11] = [[Z; 16]; 6];
	let mut live = k;
	let mut res = [Z; 8];
	x3 = core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32))));
	x4 = if8f44ede623ac94a(l, lid0, live, x0, &mut (*x1), x3);
	let t0 = splat(8u32);
	x5 = mul_r(x3, t0);
	x6 = sub_r(x2, x5);
	let t1 = [Z; 8];
	let t2 = ceq_r(x6, t1);
	let t3 = and_r(live, t2);
	{
		let t4: [uint32x4_t; 8] = lo(x4);
		res = bsl_r(t3, t4, res);
		live = bic_r(live, t3);
	}
	if any(&live) {
		let t5 = i9071cb062d255d5f(l, lid0, live, x0, &mut (*x1), 1u32);
		let t6 = splat(1u32);
		let t7 = ceq_r(t5, t6);
		let t8 = and_r(live, t7);
		if any(&t8) {
			let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32))));
			let t10 = i88b8f65aea6959eb(l, lid0, t8, x0, &mut (*x1), 2u32, t9);
			let t11 = splat(1023u32);
			let t12 = and_r(x5, t11);
			x7 = idce874f47629a28d(l, lid0, t8, x0, &mut (*x1), t10, t12, 8u32);
			let t13 = splat(7u32);
			let t14 = sub_r(t13, x6);
			let t15 = mul_r(t14, t0);
			let t16: [uint32x4_t; 8] = lo(t15);
			let t17 = shrv64(splat64(!0u64), t16);
			x8 = and_r(t17, splat64(!255u64));
			x7 = and_r(x7, x8);
			x9 = core::array::from_fn(|r| vmvnq_u32(x7[r]));
			let t18 = and_r(x9, splat64(9187201950435737471u64));
			let t19 = add64(t18, splat64(9187201950435737471u64));
			let t20 = orr_r(t19, x9);
			let t21 = mvn_r(t20);
			x10 = and_r(t21, splat64(9259542123273814144u64));
			let t22 = and_r(x10, x8);
			let t23 = eq64(t22, splat64(0u64));
			let t24 = and_r(t8, t23);
			if any(&t24) {
				let t25 = and_r(x7, splat64(71777214294589695u64));
				let t26 = shr64(x7, 8u64 as u32);
				let t27 = and_r(t26, splat64(71777214294589695u64));
				let t28 = add64(t25, t27);
				x7 = bsl_w(t24, t28, x7);
				let t29 = and_r(x7, splat64(281470681808895u64));
				let t30 = shr64(x7, 16u64 as u32);
				let t31 = and_r(t30, splat64(281470681808895u64));
				let t32 = add64(t29, t31);
				x7 = bsl_w(t24, t32, x7);
				let t33 = splat(4294967295u32);
				let t34 = and_r(lo(x7), t33);
				let t35 = shr64(x7, 32u64 as u32);
				let t36 = add64(cat_w(t34, [Z; 8]), t35);
				x7 = bsl_w(t24, t36, x7);
				let t37 = add64(x4, x7);
				let t38: [uint32x4_t; 8] = lo(t37);
				res = bsl_r(t24, t38, res);
				live = bic_r(live, t24);
			}
		}
		if any(&live) {
			x11 = x4;
			x12 = add_r(x5, t6);
			let mut t39 = live;
			loop {
				let t40 = cle_r(x12, x2);
				t39 = and_r(t39, t40);
				if !any(&t39) { break; }
				let t41 = i00149b313a90e6ca(l, lid0, t39, x0, &mut (*x1), 1u32, x12);
				let t42 = add64(x11, t41);
				x11 = bsl_w(t39, t42, x11);
				let t43 = and_r(t39, live);
				let t44 = add_r(x12, t6);
				let t45 = x12;
				x12 = t44;
			}
			let t46: [uint32x4_t; 8] = lo(x11);
			res = bsl_r(live, t46, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `clif_f16_end_stated`.
#[inline]
pub(super) unsafe fn i45dd5caa7f1cea79(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i29ccffc0360ec9ae(l, lid0, live, x0, x1, x2);
	let t1 = i42804b014d7a1266(l, lid0, live, x0, x1, x2);
	res = add_r(t0, t1);
	return res;
}

/// `clif_t_hop`.
pub(super) unsafe fn i45f565faf3672ad2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add_r(x2, x3);
	let t1 = splat(1u32);
	let t2 = add_r(x2, t1);
	let t3 = i578e66c9c8169abb(l, lid0, live, t0, t2);
	let t4 = add64(x1, splat64((4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64)));
	let t5 = lda_u32(t4, live);
	let t6 = idbca84e620c455c9(l, lid0, live, t3, t5);
	let t7 = add_r(x2, t1);
	res = i578e66c9c8169abb(l, lid0, live, t6, t7);
	return res;
}

/// `sk_end_few`.
pub(super) unsafe fn i45f79ce75366ad16(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u64) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x4, mut x5, mut x6] = [[Z; 8]; 3];
	let mut x3 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	x3 = and_r(x1, splat64((!4096i64.wrapping_sub(1i64)) as u64));
	let t0 = add64(x0, splat64(16u64));
	let t1 = lda_u64(t0, live);
	x4 = lo(t1);
	x5 = id36c3e61f89a3aa1(l, lid0, live, x1);
	x6 = id36c3e61f89a3aa1(l, lid0, live, x1);
	x7 = 0u32;
	loop {
		let t2 = splat(x7);
		let t3 = clt_r(t2, x4);
		let t4 = and_r(t3, live);
		if !any(&t4) { break; }
		let t5 = add64(x0, splat64(1360u64));
		let t6 = add64(t5, splat64((x7 as u64).wrapping_mul(16u64)));
		let t7 = add64(t6, splat64(0u64.wrapping_mul(8u64)));
		let t8 = lda_u64(t7, live);
		let t9 = ge64s(t8, x3);
		let t10 = and_r(x5, t9);
		let t11 = add64(x0, splat64(1360u64));
		let t12 = add64(t11, splat64((x7 as u64).wrapping_mul(16u64)));
		let t13 = add64(t12, splat64(0u64.wrapping_mul(8u64)));
		let t14 = lda_u64(t13, live);
		let t15 = sub64(t14, x3);
		let t16 = lt64s(t15, splat64(4096i64 as u64));
		x5 = and_r(t10, t16);
		let t17 = and_r(live, x6);
		let mut t18: [uint32x4_t; 8] = x6;
		if any(&t17) {
			let t19 = add64(x0, splat64(1360u64));
			let t20 = add64(t19, splat64((x7 as u64).wrapping_mul(16u64)));
			let t21 = add64(t20, splat64(0u64.wrapping_mul(8u64)));
			let t22 = lda_u64(t21, t17);
			let t23 = id36c3e61f89a3aa1(l, lid0, t17, t22);
			t18 = bsl_r(t17, t23, t18);
		}
		x6 = t18;
		let t24 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let t25 = and_r(x5, live);
	if any(&t25) {
		x8 = 0u32;
		loop {
			if !(x8 < 4096u32) { break; }
			let t26 = add64(x0, splat64(2384u64));
			let t27 = add64(t26, splat64((x8 as u64).wrapping_mul(4u64)));
			let t28 = [Z; 8];
			sta_u32(t27, live, t28);
			let t29 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t30 = add64(x0, splat64(24u64));
		sta_u64(t30, live, x3);
		let t31 = add64(x0, splat64(32u64));
		let t32 = splat64(0u64);
		sta_u64(t31, live, t32);
		let t33 = add64(x0, splat64(40u64));
		sta_u64(t33, live, t32);
		x9 = 0u32;
		loop {
			let t34 = splat(x9);
			let t35 = clt_r(t34, x4);
			let t36 = and_r(t35, live);
			if !any(&t36) { break; }
			let t37 = add64(x0, splat64(32u64));
			let t38 = lda_u64(t37, live);
			let t39 = add64(x0, splat64(1360u64));
			let t40 = add64(t39, splat64((x9 as u64).wrapping_mul(16u64)));
			let t41 = add64(t40, splat64(1u64.wrapping_mul(8u64)));
			let t42 = lda_u64(t41, live);
			let t43 = lt64s(splat64(0i64 as u64), t42);
			let mut t44 = [Z; 8];
			let t45 = and_r(live, t43);
			let t46 = bic_r(live, t43);
			{
				let t47 = splat(1u32);
				t44 = bsl_r(t45, t47, t44);
			}
			{
				let t48 = [Z; 8];
				t44 = bsl_r(t46, t48, t44);
			}
			let t49: [uint32x4_t; 8] = lo(t44);
			let t50 = add64(t38, cat_w(t49, [Z; 8]));
			sta_u64(t37, live, t50);
			let t51 = add64(x0, splat64(1360u64));
			let t52 = add64(t51, splat64((x9 as u64).wrapping_mul(16u64)));
			let t53 = add64(t52, splat64(1u64.wrapping_mul(8u64)));
			let t54 = lda_u64(t53, live);
			let t55: [uint32x4_t; 8] = lo(t54);
			let t56 = add64(x0, splat64(2384u64));
			let t57 = add64(x0, splat64(1360u64));
			let t58 = add64(t57, splat64((x9 as u64).wrapping_mul(16u64)));
			let t59 = add64(t58, splat64(0u64.wrapping_mul(8u64)));
			let t60 = lda_u64(t59, live);
			let t61 = sub64(t60, x3);
			let t62: [uint32x4_t; 8] = lo(t61);
			let t63: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t62[r]));
			let t64: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t62[r]));
			let t65 = cat_w(t63, t64);
			let t66 = add64(t56, t65);
			sta_u32(t66, live, t55);
			let t67 = add64(x0, splat64(40u64));
			let t68 = lda_u64(t67, live);
			let t69 = add64(x0, splat64(1360u64));
			let t70 = add64(t69, splat64((x9 as u64).wrapping_mul(16u64)));
			let t71 = add64(t70, splat64(1u64.wrapping_mul(8u64)));
			let t72 = lda_u64(t71, live);
			let t73 = add64(x0, splat64(1360u64));
			let t74 = add64(t73, splat64((x9 as u64).wrapping_mul(16u64)));
			let t75 = add64(t74, splat64(1u64.wrapping_mul(8u64)));
			let t76 = lda_u64(t75, live);
			let t77 = mul64(t72, t76);
			let t78 = add64(t68, t77);
			sta_u64(t67, live, t78);
			let t79 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t80 = i9815d0de7ef7ea5a(l, lid0, live, x0, x1, x2);
		let t81 = add64(x0, splat64(8u64));
		let t82 = splat64(1u64);
		sta_u64(t81, live, t82);
		let t83 = add64(x0, splat64(16u64));
		let t84 = splat64(18446744073709551615u64);
		sta_u64(t83, live, t84);
	} else {
		let t85 = and_r(x6, live);
		if any(&t85) {
			id312883e2c2eff39(l, lid0, live, x0);
			x10 = 0u32;
			loop {
				let t86 = splat(x10);
				let t87 = clt_r(t86, x4);
				let t88 = and_r(t87, live);
				if !any(&t88) { break; }
				let t89 = add64(x0, splat64(1360u64));
				let t90 = add64(t89, splat64((x10 as u64).wrapping_mul(16u64)));
				let t91 = add64(t90, splat64(0u64.wrapping_mul(8u64)));
				let t92 = lda_u64(t91, live);
				let t93 = add64(x0, splat64(1360u64));
				let t94 = add64(t93, splat64((x10 as u64).wrapping_mul(16u64)));
				let t95 = add64(t94, splat64(1u64.wrapping_mul(8u64)));
				let t96 = lda_u64(t95, live);
				iecbbfb99eacc73b5(l, lid0, live, x0, t92, t96);
				let t97 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t98 = ic6827fa7b0494122(l, lid0, live, x0, x1, x2);
		} else {
			i1e1c18e6c6bcae73(l, lid0, live, x0);
			x11 = 0u32;
			loop {
				let t99 = splat(x11);
				let t100 = clt_r(t99, x4);
				let t101 = and_r(t100, live);
				if !any(&t101) { break; }
				let t102 = add64(x0, splat64(1360u64));
				let t103 = add64(t102, splat64((x11 as u64).wrapping_mul(16u64)));
				let t104 = add64(t103, splat64(0u64.wrapping_mul(8u64)));
				let t105 = lda_u64(t104, live);
				let t106 = add64(x0, splat64(1360u64));
				let t107 = add64(t106, splat64((x11 as u64).wrapping_mul(16u64)));
				let t108 = add64(t107, splat64(1u64.wrapping_mul(8u64)));
				let t109 = lda_u64(t108, live);
				i53a5787ba5fb05bb(l, lid0, live, x0, t105, t109);
				let t110 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t111 = splat64(x2);
			i53a5787ba5fb05bb(l, lid0, live, x0, x1, t111);
			i76daa2a0ebd7ada0(l, lid0, live, x0);
		}
	}
}

/// `consolidate_stats_inner`.
pub(super) unsafe fn i464e954948e0cbcf(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x11, mut x13] = [[Z; 8]; 2];
	let mut x17 = [Z; 16];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	x12 = ib511a4fd62fcbfa1(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = sub_r(t1, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = and_r(live, t3);
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = bic_r(t4, t6);
			let mut t8: [uint32x4_t; 8] = t6;
			if any(&t7) {
				let t9 = ic1bcbe92aa148037(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = [Z; 8];
			let t12 = and_r(t4, t8);
			let t13 = bic_r(t4, t8);
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t0, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	if0b0801aa195c8a5(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	if0b0801aa195c8a5(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = i964d78b74afbd34f(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = id3009ad437822de7(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t22 = if603fa5a2cbdef92(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = id3009ad437822de7(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	let t26 = splat64(arg0 as usize as u64);
	let t27 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t28 = id3009ad437822de7(l, lid0, splat(u32::MAX), t26, t27);
	let t29 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t30 = iab5d927c3ba020ce(l, lid0, splat(u32::MAX), t16.as_ptr() as *const u8, 0u32);
	let t31 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t20, 184);
	let t32 = ib0396d47fde2d2b9(l, lid0, splat(u32::MAX), t22.as_ptr() as *const u8, 0u32);
	let t33 = mul_r(t31, t32);
	let t34 = if446697f461d4b94(l, lid0, splat(u32::MAX), t28, t29, t33);
	let t35 = i37147ea1b8c0618a(l, lid0, splat(u32::MAX), t16.as_ptr() as *const u8, 0u32);
	let t36 = i76642e1212a216b0(l, lid0, splat(u32::MAX), x17, t35);
	i4bb24e3bfc2ac8ad(l, lid0, x17, t34.as_ptr() as *const u8, 0u32, t36.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `text_ascii`.
pub(super) unsafe fn i46b576eda9621f87(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: u32) -> [uint32x4_t; 8] {
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(x3);
	let t1 = add_r(x1, t0);
	x4 = idbca84e620c455c9(l, lid0, live, t1, x2);
	x5 = x1;
	let mut t2 = live;
	loop {
		let t3 = clt_r(x5, x4);
		t2 = and_r(t2, t3);
		if !any(&t2) { break; }
		let t4: [uint32x4_t; 8] = lo(x5);
		let t5 = add64(x0, cat_w(t4, [Z; 8]));
		let t6 = lda_u8(t5, t2);
		let t7 = splat(128u32);
		let t8 = cge_r(t6, t7);
		let t9 = and_r(t2, t8);
		{
			let t10 = splat(4294967295u32);
			res = bsl_r(t9, t10, res);
			live = bic_r(live, t9);
		}
		let t11 = and_r(t2, live);
		let t12 = splat(1u32);
		let t13 = add_r(x5, t12);
		let t14 = x5;
		x5 = t13;
		t2 = and_r(t2, live);
	}
	if any(&live) {
		res = bsl_r(live, x4, res);
		live = bic_r(live, live);
	}
	res
}

/// `clif_t_ld`.
pub(super) unsafe fn i46b7728c362f5ae5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: u32) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	let t0: [uint32x4_t; 8] = lo(x1);
	let t1: [uint32x4_t; 8] = lo(x2);
	let t2 = add64(cat_w(t0, [Z; 8]), cat_w(t1, [Z; 8]));
	x4 = i00686151b00288ed(l, lid0, live, x0, t2, x3);
	let t3: [uint32x4_t; 16];
	if ((x3) >= (8u32)) {
		t3 = x4;
	} else {
		let t4 = icf6c2ef9342757d1(l, lid0, live, 8u32.wrapping_mul(x3));
		t3 = and_r(x4, splat64(t4));
	}
	res = t3;
	return res;
}

/// `rr_text`.
pub(super) unsafe fn i47c4344b049cea92(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [[u8; 24]; 32] {
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [[Z; 8]; 2];
	let mut x2_0 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	if !any(&live) { return res; }
	x2_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x2_0, live);
	let t1 = [Z; 8];
	x2_8 = t1;
	x2_12 = t1;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	x2_0 = (*x0)[0];
	let t2 = addrs_w(x2_0, live);
	let t3 = (*x0)[1];
	x2_8 = i27737839abb40460(l, lid0, live, t3, &mut (*((*x0)[4..].as_mut_ptr() as *mut [[uint32x4_t; 16]; 21])), x1);
	let t4 = (*x0)[1];
	x2_12 = ib4d16ba61ec51f7d(l, lid0, live, t4, &mut (*((*x0)[4..].as_mut_ptr() as *mut [[uint32x4_t; 16]; 21])), x1);
	x2_16 = 0i32 != 0;
	let mut t5 = [[0u8; 24]; 32];
	let t6 = words16(x2_0);
	let t7 = words8(x2_8);
	let t8 = words8(x2_12);
	for j in 0..32 { (t5[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t6[32 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t8[j]); (t5[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t5[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t5[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t5[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..32 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `src_get`.
pub(super) unsafe fn i495297904a25fe2d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 40);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = and_r(live, t3);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 40);
		let t7 = i6f2b3e0d80838e58(l, lid0, t4, t6, x1, x2);
		res = bsl_w(t4, t7, res);
		live = bic_r(live, t4);
	}
	if any(&live) {
		let t8 = i8748bb9d779c85cd(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t9 = [Z; 16];
		let t10 = and_r(live, x4);
		let t11 = bic_r(live, x4);
		if any(&t10) {
			let t12 = ix_on(t10, t0);
			let t13 = ld_u64(x0b as *const u8, t12, 40);
			let t14 = ix_on(t10, t0);
			let t15 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t14, 40);
			let t16 = i8dedf607697855fa(l, lid0, t10, t13, t15, x3, x2);
			t9 = bsl_w(t10, t16, t9);
		}
		if any(&t11) {
			let t17 = i9b2dadaa0b5c03e6(l, lid0, t11, t8.as_ptr() as *const u8, 0u32, x3, x2);
			t9 = bsl_w(t11, t17, t9);
		}
		res = bsl_w(live, t9, res);
		live = bic_r(live, live);
	}
	res
}

/// `k0_pass_docs_items_n`.
#[inline]
pub(super) unsafe fn i49603b0f526519b5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i194ab0d987a8a6a5(l, lid0, live, arg0, x2);
	res = i17587a25461bf575(l, lid0, live, t0);
	return res;
}

/// `rows_init`.
pub(super) unsafe fn i499d22d86f10ce9d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: &mut [uint32x4_t; 8], x4: [uint32x4_t; 8], x5: u32) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		let t0 = splat(x6);
		let t1 = clt_r(t0, x4);
		let t2 = and_r(t1, live);
		if !any(&t2) { break; }
		let t3 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t4 = splat(255u32);
		let t5 = and_r((*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[t3], t4);
		let t6 = splat(x6.wrapping_mul(776u32));
		let t7 = add_r(x2, t6);
		let t8 = [Z; 8];
		let t9 = add_r(t7, t8);
		let t10: [uint32x4_t; 8] = lo(t9);
		let t11 = add64(x0, cat_w(t10, [Z; 8]));
		sta_u32(t11, live, t5);
		let t12 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t13 = splat(65540u32);
		let t14 = ceq_r((*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[t12], t13);
		let mut t15 = [Z; 8];
		let t16 = and_r(live, t14);
		let t17 = bic_r(live, t14);
		{
			let t18 = splat((-2147483648i32) as u32);
			t15 = bsl_r(t16, t18, t15);
		}
		{
			let t19 = splat(0i32 as u32);
			t15 = bsl_r(t17, t19, t15);
		}
		let t20 = splat(x6.wrapping_mul(776u32));
		let t21 = add_r(x2, t20);
		let t22 = splat(4u32);
		let t23 = add_r(t21, t22);
		let t24: [uint32x4_t; 8] = lo(t23);
		let t25 = add64(x0, cat_w(t24, [Z; 8]));
		sta_u32(t25, live, t15);
		let t26 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t27 = splat(8u32);
	let t28 = add_r(x1, t27);
	let t29: [uint32x4_t; 8] = lo(t28);
	let t30 = add64(x0, cat_w(t29, [Z; 8]));
	let t31 = splat(x5);
	sta_u32(t30, live, t31);
	let t32 = splat(20u32);
	let t33 = add_r(x1, t32);
	let t34: [uint32x4_t; 8] = lo(t33);
	let t35 = add64(x0, cat_w(t34, [Z; 8]));
	sta_u32(t35, live, x4);
	let t36 = splat(24u32);
	let t37 = add_r(x1, t36);
	ia2549c4e53cfee81(l, lid0, live, x0, t37, x2, x4, 8u32);
}

/// `k0_pass_place_items_n`.
pub(super) unsafe fn i4a5c203b89451891(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x9 = [Z; 8];
	let [mut x6, mut x7, mut x8] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x6 = id3009ad437822de7(l, lid0, live, t0, t1);
	let t2 = addrs_w(x6, live);
	x7 = i194ab0d987a8a6a5(l, lid0, live, arg0, x2);
	let t3 = addrs_w(x7, live);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat((x1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = id3009ad437822de7(l, lid0, live, t4, t5);
	let t6 = addrs_w(x8, live);
	x9 = i17587a25461bf575(l, lid0, live, x7);
	let t7 = add64(x6, splat64(320u64));
	let t8: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(320u64 as u64 as usize));
	let t9 = ldj_u64(|j| (t8[j] as *const u8) as *const u8);
	let t10 = ne64(t9, splat64(18446744073709551615u64));
	let mut t11 = [Z; 8];
	let t12 = and_r(live, t10);
	let t13 = bic_r(live, t10);
	{
		let t14 = [Z; 8];
		t11 = bsl_r(t12, t14, t11);
	}
	if any(&t13) {
		let t15: [uint32x4_t; 8];
		let t16 = bits(&t13);
		if t16.count_ones() <= 2 {
			let t17 = words16(x6);
			let t18 = words8(x9);
			let mut t19 = [0u32; 32];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = splat64((((t17[32 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8) as usize as u64);
				let t22 = splat(t18[j]);
				let t23 = iead9292dbfbad927(l, lid0, splat(u32::MAX), t21, t22);
				t19[j] = vgetq_lane_u32::<0>(t23[0]);
			}
			t15 = regs8(t19);
		} else {
			t15 = iead9292dbfbad927(l, lid0, t13, x6, x9);
		}
		t11 = bsl_r(t13, t15, t11);
	}
	res = t11;
	return res;
}

/// `consolidate_open_inner`.
pub(super) unsafe fn i4a95101f76af504e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x11, mut x13] = [[Z; 8]; 2];
	let mut x17 = [Z; 16];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	x12 = ib511a4fd62fcbfa1(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = sub_r(t1, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = and_r(live, t3);
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = bic_r(t4, t6);
			let mut t8: [uint32x4_t; 8] = t6;
			if any(&t7) {
				let t9 = ic1bcbe92aa148037(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = [Z; 8];
			let t12 = and_r(t4, t8);
			let t13 = bic_r(t4, t8);
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t0, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	if0b0801aa195c8a5(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	if0b0801aa195c8a5(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = i964d78b74afbd34f(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = id3009ad437822de7(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t22 = if603fa5a2cbdef92(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = id3009ad437822de7(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	i0aeae9aad65ce3a9(l, lid0, t22.as_ptr() as *const u8, 0u32, x9, x10, arg8);
	let t26 = iota(x9);
	let t27 = cne_r(t26, t0);
	let t28 = mvn_r(t27);
	let mut t29: [uint32x4_t; 8] = t27;
	if any(&t28) {
		let t30 = i560f8a67448c17b2(l, lid0, t28, t22.as_ptr() as *const u8, 0u32);
		t29 = bsl_r(t28, t30, t29);
	}
	{
		live = bic_r(live, t29);
	}
	if any(&live) {
		let t31 = splat64(arg0 as usize as u64);
		let t32 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t33 = id3009ad437822de7(l, lid0, live, t31, t32);
		let t34 = ix_on(live, t20);
		let t35 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t34, 40);
		let t36 = iab5d927c3ba020ce(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t37 = ix_on(live, t20);
		let t38 = ld_u32((t36.as_ptr() as *const u8) as *const u8, t37, 184);
		let t39 = ib0396d47fde2d2b9(l, lid0, live, t22.as_ptr() as *const u8, 0u32);
		let t40 = mul_r(t38, t39);
		let t41 = if446697f461d4b94(l, lid0, live, t33, t35, t40);
		i1a4eb139973b3b21(l, lid0, live, t16.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, x17, t41.as_ptr() as *const u8, 0u32, 3u32, arg5);
		let t42 = ic1bcbe92aa148037(l, lid0, live, arg5);
		if !(t42) {
			let t43 = i854196951a5837b0(l, lid0, live, t16.as_ptr() as *const u8, 0u32, x17);
			i18aa142c8b894293(l, lid0, live, x17, t43.as_ptr() as *const u8, 0u32, arg5);
		}
	}
}

/// `text_unicode`.
pub(super) unsafe fn i4b3b6dda770aa14e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [[Z; 8]; 7];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 24);
	let t3 = clt_r(x2, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 24);
	let t6: [uint32x4_t; 8] = lo(x2);
	let t7 = add64(t5, cat_w(t6, [Z; 8]));
	let t8 = lda_u8(t7, live);
	let t9 = splat(123i32 as u32);
	let t10 = ceq_r(t8, t9);
	let t11 = and_r(t3, t10);
	let t12 = and_r(live, t11);
	if any(&t12) {
		let t13 = splat(1u32);
		let t14 = add_r(x2, t13);
		x3 = bsl_r(t12, t14, x3);
		x4 = bsl_r(t12, x3, x4);
		let mut t15 = t12;
		loop {
			let t16 = bits(&t15);
			if t16.count_ones() <= 2 {
				let mut t17 = t16;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = words8(x4);
					let mut x4_j: u32 = t18[j];
					loop {
						let mut t19: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(24)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t19 {
							t19 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(24)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t19 { break; }
						let t20 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t21 = words8(x4);
					t21[j] = x4_j as u32;
					x4 = regs8(t21);
				}
				break;
			}
			let t22 = ix_on(t15, t0);
			let t23 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t22, 24);
			let t24 = clt_r(x4, t23);
			let t25 = ix_on(t15, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 24);
			let t27: [uint32x4_t; 8] = lo(x4);
			let t28 = add64(t26, cat_w(t27, [Z; 8]));
			let t29 = lda_u8(t28, t15);
			let t30 = splat(125i32 as u32);
			let t31 = cne_r(t29, t30);
			let t32 = and_r(t24, t31);
			t15 = and_r(t15, t32);
			if !any(&t15) { break; }
			let t33 = and_r(t15, live);
			let t34 = x4;
			x4 = sub_r(x4, t33);
		}
		let t35 = ix_on(t12, t0);
		let t36 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t35, 24);
		let t37 = clt_r(x4, t36);
		let mut t38 = [Z; 8];
		let t39 = and_r(t12, t37);
		let t40 = bic_r(t12, t37);
		{
			let t41 = add_r(x4, t13);
			t38 = bsl_r(t39, t41, t38);
		}
		{
			t38 = bsl_r(t40, x4, t38);
		}
		x5 = bsl_r(t12, t38, x5);
	}
	let t42 = bic_r(live, t11);
	if any(&t42) {
		x3 = bsl_r(t42, x2, x3);
		let t43 = ix_on(t42, t0);
		let t44 = ld_u64(x0b as *const u8, t43, 24);
		let t45 = ix_on(t42, t0);
		let t46 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t45, 24);
		let t47 = i46b576eda9621f87(l, lid0, t42, t44, x2, t46, 4u32);
		x5 = bsl_r(t42, t47, x5);
		x4 = bsl_r(t42, t47, x4);
		let t48 = splat(4294967295u32);
		let t49 = ceq_r(x4, t48);
		let t50 = and_r(t42, t49);
		{
			res = bsl_r(t50, t48, res);
			live = bic_r(live, t50);
		}
	}
	if any(&live) {
		let t51 = ix_on(live, t0);
		let t52 = ld_u64(x0b as *const u8, t51, 24);
		x6 = i44c78a2b52efb36c(l, lid0, live, t52, x3, x4);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let t53 = splat(4294967295u32);
		let t54 = ceq_r(x6, t53);
		let t55 = and_r(live, t54);
		{
			res = bsl_r(t55, t53, res);
			live = bic_r(live, t55);
		}
		if any(&live) {
			let t56 = splat(55296u32);
			let t57 = cge_r(x6, t56);
			let t58 = splat(56320u32);
			let t59 = clt_r(x6, t58);
			let t60 = and_r(t57, t59);
			let t61 = splat(1u32);
			let t62 = add_r(x5, t61);
			let t63 = ix_on(live, t0);
			let t64 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t63, 24);
			let t65 = clt_r(t62, t64);
			let t66 = and_r(t60, t65);
			let t67 = ix_on(live, t0);
			let t68 = ld_u64(x0b as *const u8, t67, 24);
			let t69: [uint32x4_t; 8] = lo(x5);
			let t70 = add64(t68, cat_w(t69, [Z; 8]));
			let t71 = lda_u8(t70, live);
			let t72 = splat(92i32 as u32);
			let t73 = ceq_r(t71, t72);
			let t74 = and_r(t66, t73);
			let t75 = ix_on(live, t0);
			let t76 = ld_u64(x0b as *const u8, t75, 24);
			let t77 = add_r(x5, t61);
			let t78: [uint32x4_t; 8] = lo(t77);
			let t79 = add64(t76, cat_w(t78, [Z; 8]));
			let t80 = lda_u8(t79, live);
			let t81 = splat(117i32 as u32);
			let t82 = ceq_r(t80, t81);
			let t83 = and_r(t74, t82);
			let t84 = and_r(live, t83);
			if any(&t84) {
				let t85 = ix_on(t84, t0);
				let t86 = ld_u64(x0b as *const u8, t85, 24);
				let t87 = splat(2u32);
				let t88 = add_r(x5, t87);
				let t89 = ix_on(t84, t0);
				let t90 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t89, 24);
				x7 = i46b576eda9621f87(l, lid0, t84, t86, t88, t90, 4u32);
				let t91 = ceq_r(x7, t53);
				let mut t92 = [Z; 8];
				let t93 = and_r(t84, t91);
				let t94 = bic_r(t84, t91);
				{
					t92 = bsl_r(t93, t53, t92);
				}
				if any(&t94) {
					let t95 = ix_on(t94, t0);
					let t96 = ld_u64(x0b as *const u8, t95, 24);
					let t97 = add_r(x5, t87);
					let t98: [uint32x4_t; 8];
					let t99 = bits(&t94);
					if t99.count_ones() <= 2 {
						let t100 = words16(t96);
						let t101 = words8(t97);
						let t102 = words8(x7);
						let mut t103 = [0u32; 32];
						let mut t104 = t99;
						while t104 != 0 {
							let j = t104.trailing_zeros() as usize;
							t104 &= t104 - 1;
							let t105 = splat64((((t100[32 + j] as u64) << 32 | t100[j] as u64) as usize as *const u8) as usize as u64);
							let t106 = splat(t101[j]);
							let t107 = splat(t102[j]);
							let t108 = i44c78a2b52efb36c(l, lid0, splat(u32::MAX), t105, t106, t107);
							t103[j] = vgetq_lane_u32::<0>(t108[0]);
						}
						t98 = regs8(t103);
					} else {
						t98 = i44c78a2b52efb36c(l, lid0, t94, t96, t97, x7);
					}
					t92 = bsl_r(t94, t98, t92);
				}
				x8 = t92;
				let t109 = cge_r(x8, t58);
				let t110 = splat(57344u32);
				let t111 = clt_r(x8, t110);
				let t112 = and_r(t109, t111);
				let t113 = and_r(t84, t112);
				if any(&t113) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t113, x7, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
					let t114 = sub_r(x6, t56);
					let t115: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t114[r], vdupq_n_s32((10u32 & 31) as i32)));
					let t116 = splat(65536u32);
					let t117 = add_r(t116, t115);
					let t118 = sub_r(x8, t58);
					let t119 = add_r(t117, t118);
					res = bsl_r(t113, t119, res);
					live = bic_r(live, t113);
				}
			}
			if any(&live) {
				let t120 = ib44fb10c6030d74e(l, lid0, live, x6);
				let mut t121 = [Z; 8];
				let t122 = and_r(live, t120);
				let t123 = bic_r(live, t120);
				{
					t121 = bsl_r(t122, x6, t121);
				}
				{
					t121 = bsl_r(t123, t53, t121);
				}
				res = bsl_r(live, t121, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `probe_open`.
pub(super) unsafe fn i4b70dd5d73480025(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) {
	let mut x2: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [[Z; 8]; 4];
	let mut x7 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = addrs_w(x0, live);
	let t1 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t2 = if51009644a07d42b(l, lid0, live, t1, x1);
	let t3 = add64(x0, splat64(8u64));
	let t4: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	let t5 = words16(t3);
	let t6 = words8(live);
	for j in 0..32 { if t6[j] != 0 { core::ptr::copy(((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)), (((t5[32 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8) as *mut u8, 64); } }
	let t7 = add64(x0, splat64(84u64));
	let t8: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(84u64 as u64 as usize));
	sta_u32(t7, live, x1);
	let t9 = iota(0u32);
	let t10 = ix_on(live, t9);
	let t11 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t10, 64);
	let t12 = add64(x0, splat64(88u64));
	let t13: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(88u64 as u64 as usize));
	sta_u32(t12, live, t11);
	let t14 = ix_on(live, t9);
	let t15 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t14, 64);
	let t16 = add64(x0, splat64(104u64));
	let t17: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(104u64 as u64 as usize));
	sta_u32(t16, live, t15);
	let t18 = ix_on(live, t9);
	let t19 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t18, 64);
	let t20 = add64(x0, splat64(108u64));
	let t21: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(108u64 as u64 as usize));
	sta_u32(t20, live, t19);
	let t22 = add64(x0, splat64(96u64));
	let t23: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(96u64 as u64 as usize));
	let t24 = splat(2u32);
	sta_u32(t22, live, t24);
	let t25 = ix_on(live, t9);
	let t26 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t25, 64);
	let t27 = ix_on(live, t9);
	let t28 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t27, 64);
	let t29 = ceq_r(t26, t28);
	let t30 = and_r(live, t29);
	{
		live = bic_r(live, t30);
	}
	if any(&live) {
		let t31 = ix_on(live, t9);
		let t32 = ld_u64((t2.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t31, 64);
		let t33 = add64(t32, splat64(0u64));
		let t34 = lda_u8(t33, live);
		let t35 = add64(x0, splat64(92u64));
		let t36: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(92u64 as u64 as usize));
		let t37 = ldj_u32(|j| (t36[j] as *const u8) as *const u8);
		let t38 = ceq_r(t34, t37);
		let t39 = and_r(live, t38);
		if any(&t39) {
			let t40 = ix_on(t39, t9);
			x3 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t40, 64);
			let t41 = ix_on(t39, t9);
			x4 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t41, 64);
			let mut t42 = t39;
			loop {
				let t43 = clt_r(x3, x4);
				t42 = and_r(t42, t43);
				if !any(&t42) { break; }
				let t44 = add_r(x3, x4);
				x5 = core::array::from_fn(|r| vshlq_u32(t44[r], vdupq_n_s32(-1)));
				let t45 = add64(x0, splat64(92u64));
				let t46: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(92u64 as u64 as usize));
				let t47 = ldj_u32(|j| (t46[j] as *const u8) as *const u8);
				let t48 = i9b2dadaa0b5c03e6(l, lid0, t42, t2.as_ptr() as *const u8, 0u32, x5, t47);
				let t49 = add64(x0, splat64(72u64));
				let t50: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(72u64 as u64 as usize));
				let t51 = ldj_u64(|j| (t50[j] as *const u8) as *const u8);
				let t52 = lt64s(t48, t51);
				let t53 = and_r(t42, t52);
				{
					let t54 = splat(1u32);
					let t55 = add_r(x5, t54);
					x3 = bsl_r(t53, t55, x3);
				}
				let t56 = bic_r(t42, t52);
				{
					x4 = bsl_r(t56, x5, x4);
				}
			}
			let t57 = add64(x0, splat64(96u64));
			let t58: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(96u64 as u64 as usize));
			let t59 = [Z; 8];
			sta_u32(t57, t39, t59);
			let t60 = add64(x0, splat64(104u64));
			let t61: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(104u64 as u64 as usize));
			sta_u32(t60, t39, x3);
			live = bic_r(live, t39);
		}
		if any(&live) {
			let t62 = add64(x0, splat64(92u64));
			let t63: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(92u64 as u64 as usize));
			let t64 = ldj_u32(|j| (t63[j] as *const u8) as *const u8);
			x6 = i537f2157eef6444c(l, lid0, live, t2.as_ptr() as *const u8, 0u32, t64);
			let t65 = splat(4294967295u32);
			let t66 = ceq_r(x6, t65);
			let t67 = and_r(live, t66);
			{
				live = bic_r(live, t67);
			}
			if any(&live) {
				let t68 = ix_on(live, t9);
				let t69 = ld_u64((t2.as_ptr() as *const u8) as *const u8, t68, 64);
				let t70 = ix_on(live, t9);
				let t71 = ld_u64((t2.as_ptr() as *const u8) as *const u8, t70, 64);
				let t72 = add64(x0, splat64(72u64));
				let t73: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(72u64 as u64 as usize));
				let t74 = ldj_u64(|j| (t73[j] as *const u8) as *const u8);
				let t75 = splat64(2611923443488327891u64);
				let t76 = iac6e7531e691d6ee(l, lid0, live, t71, 0u64, t75, t74);
				x7 = i9cf411e824a32088(l, lid0, live, t69, 0u64, x6, t76);
				let t77 = add64(x0, splat64(96u64));
				let t78: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(96u64 as u64 as usize));
				let t79 = splat(1u32);
				sta_u32(t77, live, t79);
				let t80 = add64(x0, splat64(100u64));
				let t81: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(100u64 as u64 as usize));
				sta_u32(t80, live, x6);
				let t82 = shr64(x7, 32u64 as u32);
				let t83: [uint32x4_t; 8] = lo(t82);
				let t84 = add64(x0, splat64(104u64));
				let t85: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(104u64 as u64 as usize));
				sta_u32(t84, live, t83);
				let t86 = add64(x0, splat64(104u64));
				let t87: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(104u64 as u64 as usize));
				let t88 = ldj_u32(|j| (t87[j] as *const u8) as *const u8);
				let t89: [uint32x4_t; 8] = lo(x7);
				let t90 = add_r(t88, t89);
				let t91 = add64(x0, splat64(108u64));
				let t92: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(108u64 as u64 as usize));
				sta_u32(t91, live, t90);
			}
		}
	}
}

/// `intern_scan_inner`.
pub(super) unsafe fn i4b7842ae0a90ab30(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x19: u32 = 0;
	let mut x26: *const u8 = core::ptr::null();
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x34: u32 = 0;
	let mut x48: u32 = 0;
	let mut x49: u32 = 0;
	let mut x50: u32 = 0;
	let [mut x11, mut x13, mut x18, mut x20, mut x21, mut x31, mut x32, mut x33, mut x35, mut x36, mut x42, mut x43, mut x45, mut x46, mut x47, mut x56, mut x57, mut x29_0, mut x37_0, mut x38_0, mut x29_4, mut x29_8, mut x29_12, mut x29_16, mut x29_20, mut x29_24, mut x29_25, mut x29_26, mut x29_28] = [[Z; 8]; 29];
	let [mut x17, mut x22, mut x23, mut x24, mut x25, mut x30, mut x39, mut x40, mut x41, mut x44, mut x51, mut x52, mut x53, mut x54, mut x55] = [[Z; 16]; 15];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	x12 = ib511a4fd62fcbfa1(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = sub_r(t1, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = and_r(live, t3);
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = bic_r(t4, t6);
			let mut t8: [uint32x4_t; 8] = t6;
			if any(&t7) {
				let t9 = ic1bcbe92aa148037(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = [Z; 8];
			let t12 = and_r(t4, t8);
			let t13 = bic_r(t4, t8);
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t0, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	if0b0801aa195c8a5(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	if0b0801aa195c8a5(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = i4ec2a5941beb6057(l, lid0, splat(u32::MAX), arg0, arg1, arg2);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = id3009ad437822de7(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = i543ae7f06b45c27e(l, lid0, splat(u32::MAX), t19);
	let t21 = splat64(arg0 as usize as u64);
	let t22 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = id3009ad437822de7(l, lid0, splat(u32::MAX), t21, t22);
	let t23 = addrs_w(x17, splat(u32::MAX));
	let t24 = iota(0u32);
	let t25 = ld_u64((t16.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t24, 168);
	x18 = iaa4b86f446625564(l, lid0, splat(u32::MAX), t25);
	let t26 = ld_u64((t16.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t24, 168);
	let t27 = splat(1u32);
	let t28 = sub_r(x18, t27);
	let t29 = i818e22e34af1cf2a(l, lid0, splat(u32::MAX), t26, t28);
	let t30 = i735310ba0bae4931(l, lid0, splat(u32::MAX), t29.as_ptr() as *const u8, 0u32);
	let t31 = i0883355b7418d6d3(l, lid0, splat(u32::MAX), t20.as_ptr() as *const u8, 0u32, t29.as_ptr() as *const u8, 0u32, t30);
	let t32 = splat(4294967295u32);
	let t33 = ceq_r(t31, t32);
	let mut t34 = [Z; 8];
	let t35 = mvn_r(t33);
	{
		t34 = bsl_r(t33, x18, t34);
	}
	{
		t34 = bsl_r(t35, t0, t34);
	}
	x20 = t34;
	let t36 = splat(2u32);
	let t37 = add_r(x20, t36);
	let t38 = i6519470a6d5c511b(l, lid0, splat(u32::MAX), x17);
	let t39 = mul_r(t36, t38);
	x21 = add_r(t37, t39);
	x22 = i4f5823de81406350(l, lid0, splat(u32::MAX), t20.as_ptr() as *const u8, 0u32, 0u32);
	x23 = i4f5823de81406350(l, lid0, splat(u32::MAX), t20.as_ptr() as *const u8, 0u32, 16u32);
	x24 = i4f5823de81406350(l, lid0, splat(u32::MAX), t20.as_ptr() as *const u8, 0u32, 24u32);
	let t40 = i4f5823de81406350(l, lid0, splat(u32::MAX), t20.as_ptr() as *const u8, 0u32, 48u32);
	let t41 = add64(t40, splat64(1u64));
	let t42 = splat(4u32);
	let (mut t43xl, mut t43xh, mut t43yl, mut t43yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
	vst1q_u32(t43xl.as_mut_ptr().add(0), t41[0]); vst1q_u32(t43xh.as_mut_ptr().add(0), t41[8]); vst1q_u32(t43yl.as_mut_ptr().add(0), t42[0]); vst1q_u32(t43yh.as_mut_ptr().add(0), Z);
	vst1q_u32(t43xl.as_mut_ptr().add(4), t41[1]); vst1q_u32(t43xh.as_mut_ptr().add(4), t41[9]); vst1q_u32(t43yl.as_mut_ptr().add(4), t42[1]); vst1q_u32(t43yh.as_mut_ptr().add(4), Z);
	vst1q_u32(t43xl.as_mut_ptr().add(8), t41[2]); vst1q_u32(t43xh.as_mut_ptr().add(8), t41[10]); vst1q_u32(t43yl.as_mut_ptr().add(8), t42[2]); vst1q_u32(t43yh.as_mut_ptr().add(8), Z);
	vst1q_u32(t43xl.as_mut_ptr().add(12), t41[3]); vst1q_u32(t43xh.as_mut_ptr().add(12), t41[11]); vst1q_u32(t43yl.as_mut_ptr().add(12), t42[3]); vst1q_u32(t43yh.as_mut_ptr().add(12), Z);
	vst1q_u32(t43xl.as_mut_ptr().add(16), t41[4]); vst1q_u32(t43xh.as_mut_ptr().add(16), t41[12]); vst1q_u32(t43yl.as_mut_ptr().add(16), t42[4]); vst1q_u32(t43yh.as_mut_ptr().add(16), Z);
	vst1q_u32(t43xl.as_mut_ptr().add(20), t41[5]); vst1q_u32(t43xh.as_mut_ptr().add(20), t41[13]); vst1q_u32(t43yl.as_mut_ptr().add(20), t42[5]); vst1q_u32(t43yh.as_mut_ptr().add(20), Z);
	vst1q_u32(t43xl.as_mut_ptr().add(24), t41[6]); vst1q_u32(t43xh.as_mut_ptr().add(24), t41[14]); vst1q_u32(t43yl.as_mut_ptr().add(24), t42[6]); vst1q_u32(t43yh.as_mut_ptr().add(24), Z);
	vst1q_u32(t43xl.as_mut_ptr().add(28), t41[7]); vst1q_u32(t43xh.as_mut_ptr().add(28), t41[15]); vst1q_u32(t43yl.as_mut_ptr().add(28), t42[7]); vst1q_u32(t43yh.as_mut_ptr().add(28), Z);
	for j in 0..32 { let q = (((t43xh[j] as u64) << 32 | t43xl[j] as u64) as u64).checked_div(((t43yh[j] as u64) << 32 | t43yl[j] as u64) as u64).unwrap_or(0) as u64; t43xl[j] = q as u32; t43xh[j] = (q >> 32) as u32; }
	let t44: [uint32x4_t; 8] = [vld1q_u32(t43xl.as_ptr().add(0)), vld1q_u32(t43xl.as_ptr().add(4)), vld1q_u32(t43xl.as_ptr().add(8)), vld1q_u32(t43xl.as_ptr().add(12)), vld1q_u32(t43xl.as_ptr().add(16)), vld1q_u32(t43xl.as_ptr().add(20)), vld1q_u32(t43xl.as_ptr().add(24)), vld1q_u32(t43xl.as_ptr().add(28))];
	let t45: [uint32x4_t; 8] = [vld1q_u32(t43xh.as_ptr().add(0)), vld1q_u32(t43xh.as_ptr().add(4)), vld1q_u32(t43xh.as_ptr().add(8)), vld1q_u32(t43xh.as_ptr().add(12)), vld1q_u32(t43xh.as_ptr().add(16)), vld1q_u32(t43xh.as_ptr().add(20)), vld1q_u32(t43xh.as_ptr().add(24)), vld1q_u32(t43xh.as_ptr().add(28))];
	let t46 = cat_w(t44, t45);
	x25 = mul64(t46, splat64(3u64));
	x26 = arg8_x7.wrapping_add((2u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize);
	x27 = 0u32;
	let mut t47 = live;
	loop {
		let t48 = splat(x27);
		let t49 = clt_r(t48, x21);
		t47 = and_r(t47, t49);
		if !any(&t47) { break; }
		x28 = x9.wrapping_add(x27);
		x29_24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x29_25 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x29_28 = t32;
		let t50 = iota(x28);
		let t51 = clt_r(t50, x21);
		let t52 = and_r(t47, t51);
		if any(&t52) {
			let t53: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t24[r], vdupq_n_u32(168)));
			let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t24[r], vdupq_n_u32(168)));
			let t55 = cat_w(lo(t53), lo(t54));
			let t56 = add64(splat64((t16.as_ptr() as *const u8) as usize as u64), t55);
			let t57 = cat_w(lo(t56), hi(t56));
			let t58 = ib07687cfdf1a2f72(l, lid0, t52, t57, x17, x20, t50);
			let t59 = ix_on(t52, t24);
			let t60 = ld_u32((t58.as_ptr() as *const u8) as *const u8, t59, 32);
			x29_0 = bsl_r(t52, t60, x29_0);
			let t61 = ix_on(t52, t24);
			let t62 = ld_u32((t58.as_ptr() as *const u8).wrapping_add(4) as *const u8, t61, 32);
			x29_4 = bsl_r(t52, t62, x29_4);
			let t63 = ix_on(t52, t24);
			let t64 = ld_u32((t58.as_ptr() as *const u8).wrapping_add(8) as *const u8, t63, 32);
			x29_8 = bsl_r(t52, t64, x29_8);
			let t65 = ix_on(t52, t24);
			let t66 = ld_u32((t58.as_ptr() as *const u8).wrapping_add(12) as *const u8, t65, 32);
			x29_12 = bsl_r(t52, t66, x29_12);
			let t67 = ix_on(t52, t24);
			let t68 = ld_u32((t58.as_ptr() as *const u8).wrapping_add(16) as *const u8, t67, 32);
			x29_16 = bsl_r(t52, t68, x29_16);
			let t69 = ix_on(t52, t24);
			let t70 = ld_u32((t58.as_ptr() as *const u8).wrapping_add(20) as *const u8, t69, 32);
			x29_20 = bsl_r(t52, t70, x29_20);
			let t71 = ix_on(t52, t24);
			let t72 = ld_u8((t58.as_ptr() as *const u8).wrapping_add(24) as *const u8, t71, 32);
			let t73 = tst_r(t72, t72);
			x29_24 = bsl_r(t52, t73, x29_24);
			let t74 = ix_on(t52, t24);
			let t75 = ld_u8((t58.as_ptr() as *const u8).wrapping_add(25) as *const u8, t74, 32);
			let t76 = tst_r(t75, t75);
			x29_25 = bsl_r(t52, t76, x29_25);
			let t77 = ix_on(t52, t24);
			let t78 = ld_u16((t58.as_ptr() as *const u8).wrapping_add(26) as *const u8, t77, 32);
			x29_26 = bsl_r(t52, t78, x29_26);
			let t79 = ix_on(t52, t24);
			let t80 = ld_u32((t58.as_ptr() as *const u8).wrapping_add(28) as *const u8, t79, 32);
			x29_28 = bsl_r(t52, t80, x29_28);
		}
		let mut t81 = [Z; 16];
		let t82 = and_r(t47, x29_24);
		let t83 = bic_r(t47, x29_24);
		if any(&t82) {
			let mut t84 = [[0u8; 32]; 32];
			let t85 = words8(x29_0);
			let t86 = words8(x29_4);
			let t87 = words8(x29_8);
			let t88 = words8(x29_12);
			let t89 = words8(x29_16);
			let t90 = words8(x29_20);
			let t91 = words8(x29_24);
			let t92 = words8(x29_25);
			let t93 = words8(x29_26);
			let t94 = words8(x29_28);
			for j in 0..32 { (t84[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t85[j]); (t84[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t86[j]); (t84[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t87[j]); (t84[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t88[j]); (t84[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t89[j]); (t84[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t90[j]); (t84[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t91[j] != 0); (t84[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t92[j] != 0); (t84[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t93[j] as u16); (t84[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t94[j]); }
			let t95: [uint32x4_t; 16];
			let t96 = bits(&t82);
			if t96.count_ones() <= 2 {
				let mut t97 = [0u32; 64];
				let mut t98 = t96;
				while t98 != 0 {
					let j = t98.trailing_zeros() as usize;
					t98 &= t98 - 1;
					let t99: *const u8 = ((t84.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t100 = i77c73343185bf453(l, lid0, splat(u32::MAX), t99);
					t97[j] = vgetq_lane_u32::<0>(t100[0]);
					t97[32 + j] = vgetq_lane_u32::<0>(t100[8]);
				}
				t95 = regs16(t97);
			} else {
				t95 = i3cac1e26ebfc222e(l, lid0, t82, t84.as_ptr() as *const u8, 0u32);
			}
			t81 = bsl_w(t82, t95, t81);
		}
		{
			let t101 = splat64(0u64);
			t81 = bsl_w(t83, t101, t81);
		}
		x30 = t81;
		let mut t102 = [Z; 8];
		let t103 = and_r(t47, x29_24);
		let t104 = bic_r(t47, x29_24);
		if any(&t103) {
			let mut t105 = [[0u8; 32]; 32];
			let t106 = words8(x29_0);
			let t107 = words8(x29_4);
			let t108 = words8(x29_8);
			let t109 = words8(x29_12);
			let t110 = words8(x29_16);
			let t111 = words8(x29_20);
			let t112 = words8(x29_24);
			let t113 = words8(x29_25);
			let t114 = words8(x29_26);
			let t115 = words8(x29_28);
			for j in 0..32 { (t105[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t106[j]); (t105[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t107[j]); (t105[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t108[j]); (t105[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t109[j]); (t105[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t110[j]); (t105[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t111[j]); (t105[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t112[j] != 0); (t105[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t113[j] != 0); (t105[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t114[j] as u16); (t105[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t115[j]); }
			let t116: [uint32x4_t; 8];
			let t117 = bits(&t103);
			if t117.count_ones() <= 2 {
				let t118 = words16(x30);
				let mut t119 = [0u32; 32];
				let mut t120 = t117;
				while t120 != 0 {
					let j = t120.trailing_zeros() as usize;
					t120 &= t120 - 1;
					let t121: *const u8 = ((t20.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					let t122: *const u8 = ((t105.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t123 = splat64((t118[32 + j] as u64) << 32 | t118[j] as u64);
					let t124 = ib0d84a49cf7143b0(l, lid0, splat(u32::MAX), t121, t122, t123);
					t119[j] = vgetq_lane_u32::<0>(t124[0]);
				}
				t116 = regs8(t119);
			} else {
				t116 = i721ff65ecea11212(l, lid0, t103, t20.as_ptr() as *const u8, 0u32, t105.as_ptr() as *const u8, 0u32, x30);
			}
			t102 = bsl_r(t103, t116, t102);
		}
		{
			t102 = bsl_r(t104, t32, t102);
		}
		x31 = t102;
		let t125 = and_r(x29_24, x29_25);
		let t126 = ceq_r(x31, t32);
		x32 = and_r(t125, t126);
		let mut t127 = [Z; 8];
		let t128 = and_r(t47, x32);
		let t129 = bic_r(t47, x32);
		{
			t127 = bsl_r(t128, t50, t127);
		}
		{
			t127 = bsl_r(t129, t32, t127);
		}
		if ((x9.wrapping_mul(2u32)) as u64) + 31 * ((2u32) as u64) <= u32::MAX as u64 {
			let t130 = (arg8_x7 as *mut u32).add(x9.wrapping_mul(2u32) as usize);
			let t131 = 2u32 as usize;
			stj_u32(t47, t127, |j| t130.add(j * t131) as *mut u8);
		} else {
			let t132: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(2u32)));
			let t133 = words8(t132);
			stj_u32(t47, t127, |j| (arg8_x7 as *mut u32).add(t133[j] as usize) as *mut u8);
		}
		let t134: [uint32x4_t; 8] = lo(x30);
		if ((x9.wrapping_mul(2u32).wrapping_add(1u32)) as u64) + 31 * ((2u32) as u64) <= u32::MAX as u64 {
			let t135 = (arg8_x7 as *mut u32).add(x9.wrapping_mul(2u32).wrapping_add(1u32) as usize);
			let t136 = 2u32 as usize;
			stj_u32(t47, t134, |j| t135.add(j * t136) as *mut u8);
		} else {
			let t137: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32).wrapping_add(1u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(2u32)));
			let t138 = words8(t137);
			stj_u32(t47, t134, |j| (arg8_x7 as *mut u32).add(t138[j] as usize) as *mut u8);
		}
		if0b0801aa195c8a5(l, lid0, t47);
		x33 = t32;
		x34 = 0u32;
		let mut t139 = t47;
		loop {
			let t140 = iota(x9);
			let t141 = splat(x34);
			let t142 = cgt_r(t140, t141);
			let t143 = and_r(x32, t142);
			let t144 = ceq_r(x33, t32);
			let t145 = and_r(t143, t144);
			t139 = and_r(t139, t145);
			if !any(&t139) { break; }
			let mut t146 = splat(if (arg8_x7.wrapping_add((2u32.wrapping_mul(x34) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 4294967295u32 { u32::MAX } else { 0 });
			if ((((arg8_x7.wrapping_add(((((2u32).wrapping_mul(x34)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (4294967295u32))) {
				let t147: [uint32x4_t; 8] = lo(x30);
				let t148 = splat((arg8_x7.wrapping_add((2u32.wrapping_mul(x34).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t146 = ceq_r(t148, t147);
			}
			let t149 = and_r(t139, t146);
			let mut t150: [uint32x4_t; 8] = t146;
			if any(&t149) {
				let t151: u32 = (arg8_x7.wrapping_add((2u32.wrapping_mul(x34) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				let t152: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t24[r], vdupq_n_u32(168)));
				let t153: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t24[r], vdupq_n_u32(168)));
				let t154 = cat_w(lo(t152), lo(t153));
				let t155 = add64(splat64((t16.as_ptr() as *const u8) as usize as u64), t154);
				let t156 = cat_w(lo(t155), hi(t155));
				let t157 = splat(t151);
				let t158 = ib07687cfdf1a2f72(l, lid0, t149, t156, x17, x20, t157);
				let mut t159 = [[0u8; 32]; 32];
				let t160 = words8(x29_0);
				let t161 = words8(x29_4);
				let t162 = words8(x29_8);
				let t163 = words8(x29_12);
				let t164 = words8(x29_16);
				let t165 = words8(x29_20);
				let t166 = words8(x29_24);
				let t167 = words8(x29_25);
				let t168 = words8(x29_26);
				let t169 = words8(x29_28);
				for j in 0..32 { (t159[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t160[j]); (t159[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t161[j]); (t159[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t162[j]); (t159[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t163[j]); (t159[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t164[j]); (t159[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t165[j]); (t159[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t166[j] != 0); (t159[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t167[j] != 0); (t159[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t168[j] as u16); (t159[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t169[j]); }
				let t170 = id5af8ed435b6aef8(l, lid0, t149, t158.as_ptr() as *const u8, 0u32, t159.as_ptr() as *const u8, 0u32);
				t150 = bsl_r(t149, t170, t150);
			}
			let t171 = and_r(t139, t150);
			{
				let t172 = splat(x34);
				x33 = bsl_r(t171, t172, x33);
			}
			let t173 = and_r(t139, live);
			let t174 = x34;
			x34 = x34.wrapping_add(1u32);
		}
		let t175 = ceq_r(x33, t32);
		x35 = and_r(x32, t175);
		let mut t176 = [Z; 8];
		let t177 = and_r(t47, x35);
		let t178 = bic_r(t47, x35);
		if any(&t177) {
			let mut t179 = [[0u8; 32]; 32];
			let t180 = words8(x29_0);
			let t181 = words8(x29_4);
			let t182 = words8(x29_8);
			let t183 = words8(x29_12);
			let t184 = words8(x29_16);
			let t185 = words8(x29_20);
			let t186 = words8(x29_24);
			let t187 = words8(x29_25);
			let t188 = words8(x29_26);
			let t189 = words8(x29_28);
			for j in 0..32 { (t179[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t180[j]); (t179[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t181[j]); (t179[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t182[j]); (t179[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t183[j]); (t179[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t184[j]); (t179[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t185[j]); (t179[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t186[j] != 0); (t179[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t187[j] != 0); (t179[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t188[j] as u16); (t179[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t189[j]); }
			let t190: [uint32x4_t; 8];
			let t191 = bits(&t177);
			if t191.count_ones() <= 2 {
				let mut t192 = [0u32; 32];
				let mut t193 = t191;
				while t193 != 0 {
					let j = t193.trailing_zeros() as usize;
					t193 &= t193 - 1;
					let t194: *const u8 = ((t179.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t195 = iaed5db08cce573f1(l, lid0, splat(u32::MAX), t194);
					t192[j] = vgetq_lane_u32::<0>(t195[0]);
				}
				t190 = regs8(t192);
			} else {
				t190 = i22cdd596ffa09e7e(l, lid0, t177, t179.as_ptr() as *const u8, 0u32);
			}
			t176 = bsl_r(t177, t190, t176);
		}
		{
			t176 = bsl_r(t178, t0, t176);
		}
		x36 = t176;
		let mut t196 = [Z; 8];
		let t197 = and_r(t47, x35);
		let t198 = bic_r(t47, x35);
		{
			t196 = bsl_r(t197, t27, t196);
		}
		{
			t196 = bsl_r(t198, t0, t196);
		}
		let t199 = if3c3d359972b271b(l, lid0, t47, t196, x9, x10, arg8);
		let t200 = ix_on(t47, t24);
		x37_0 = ld_u32((t199.as_ptr() as *const u8) as *const u8, t200, 8);
		let t201 = if3c3d359972b271b(l, lid0, t47, x36, x9, x10, arg8);
		let t202 = ix_on(t47, t24);
		x38_0 = ld_u32((t201.as_ptr() as *const u8) as *const u8, t202, 8);
		x39 = i4f5823de81406350(l, lid0, t47, t20.as_ptr() as *const u8, 0u32, 32u32);
		x40 = i4f5823de81406350(l, lid0, t47, t20.as_ptr() as *const u8, 0u32, 40u32);
		x41 = i4f5823de81406350(l, lid0, t47, t20.as_ptr() as *const u8, 0u32, 56u32);
		let t203: [uint32x4_t; 8] = lo(x37_0);
		let t204 = add64(x39, cat_w(t203, [Z; 8]));
		let t205 = lt64(t204, x23);
		let t206 = and_r(x35, t205);
		let t207: [uint32x4_t; 8] = lo(x38_0);
		let t208 = add64(x40, cat_w(t207, [Z; 8]));
		let t209: [uint32x4_t; 8] = lo(x36);
		let t210 = add64(t208, cat_w(t209, [Z; 8]));
		let t211 = ge64(x24, t210);
		let t212 = and_r(t206, t211);
		let t213: [uint32x4_t; 8] = lo(x37_0);
		let t214 = add64(x41, cat_w(t213, [Z; 8]));
		let t215 = lt64(t214, x25);
		x42 = and_r(t212, t215);
		x43 = t32;
		let t216 = and_r(t47, x42);
		if any(&t216) {
			let t217 = ic47ea85c887326d9(l, lid0, t216, t20.as_ptr() as *const u8, 0u32, 88u32, 1u32);
			let t218 = add64(t217, x40);
			let t219: [uint32x4_t; 8] = lo(x38_0);
			x44 = add64(t218, cat_w(t219, [Z; 8]));
			x45 = x29_8;
			let mut t220 = t216;
			loop {
				let mut t221 = [[0u8; 32]; 32];
				let t222 = words8(x29_0);
				let t223 = words8(x29_4);
				let t224 = words8(x29_8);
				let t225 = words8(x29_12);
				let t226 = words8(x29_16);
				let t227 = words8(x29_20);
				let t228 = words8(x29_24);
				let t229 = words8(x29_25);
				let t230 = words8(x29_26);
				let t231 = words8(x29_28);
				for j in 0..32 { (t221[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t222[j]); (t221[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t223[j]); (t221[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t224[j]); (t221[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t225[j]); (t221[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t226[j]); (t221[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t227[j]); (t221[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t228[j] != 0); (t221[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t229[j] != 0); (t221[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t230[j] as u16); (t221[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t231[j]); }
				let t232 = t221.as_ptr() as *const u8;
				let t233 = if4df3b10355e4e81(l, lid0, t220, t232, 0u32, &mut x45, &mut x46);
				x47 = bsl_r(t220, t233, x47);
				let t234 = cne_r(t233, t0);
				let t235 = cne_r(x47, t32);
				let t236 = and_r(t234, t235);
				t220 = and_r(t220, t236);
				if !any(&t220) { break; }
				x48 = 0u32;
				let mut t237 = t220;
				loop {
					let t238 = splat(x48);
					let t239 = clt_r(t238, x47);
					t237 = and_r(t237, t239);
					if !any(&t237) { break; }
					let t240: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x46[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x48) & 31) as i32))));
					let t241: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t240[r], vdupq_n_u32(255)));
					let t242 = ix_on(t237, t24);
					let t243 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t242, 16);
					let t244 = add64(x44, splat64(1u64));
					let t245 = x44;
					x44 = bsl_w(t237, t244, x44);
					let t246 = add64(t243, t245);
					sta_u8(t246, t237, t241);
					let t247 = and_r(t237, live);
					let t248 = x48;
					x48 = x48.wrapping_add(1u32);
				}
			}
			let t249: [uint32x4_t; 8] = lo(x38_0);
			let t250 = add64(x40, cat_w(t249, [Z; 8]));
			let t251: [uint32x4_t; 8] = lo(x36);
			let t252 = add64(t250, cat_w(t251, [Z; 8]));
			let t253 = ix_on(t216, t24);
			let t254 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t253, 16);
			let t255 = ic47ea85c887326d9(l, lid0, t216, t20.as_ptr() as *const u8, 0u32, 64u32, 8u32);
			let t256: [uint32x4_t; 8] = lo(x37_0);
			let t257 = add64(x39, cat_w(t256, [Z; 8]));
			let t258 = mul64(splat64(8u64), t257);
			let t259 = add64(t255, t258);
			let t260 = add64(t254, t259);
			sta_u64(t260, t216, t252);
			let t261 = ix_on(t216, t24);
			let t262 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t261, 16);
			let t263 = ic47ea85c887326d9(l, lid0, t216, t20.as_ptr() as *const u8, 0u32, 72u32, 8u32);
			let t264: [uint32x4_t; 8] = lo(x37_0);
			let t265 = add64(x39, cat_w(t264, [Z; 8]));
			let t266 = mul64(splat64(8u64), t265);
			let t267 = add64(t263, t266);
			let t268 = add64(t262, t267);
			sta_u64(t268, t216, x30);
			let t269 = add64(x22, x39);
			let t270: [uint32x4_t; 8] = lo(x37_0);
			let t271 = add64(t269, cat_w(t270, [Z; 8]));
			let t272: [uint32x4_t; 8] = lo(t271);
			x43 = bsl_r(t216, t272, x43);
		}
		let t273 = (x26 as *mut u32).add(x9 as usize);
		if all(&t47) {
			vst1q_u32(t273.add(0), x43[0]);
			vst1q_u32(t273.add(4), x43[1]);
			vst1q_u32(t273.add(8), x43[2]);
			vst1q_u32(t273.add(12), x43[3]);
			vst1q_u32(t273.add(16), x43[4]);
			vst1q_u32(t273.add(20), x43[5]);
			vst1q_u32(t273.add(24), x43[6]);
			vst1q_u32(t273.add(28), x43[7]);
		} else {
			stj_u32(t47, x43, |j| t273.add(j) as *mut u8);
		}
		let mut t274 = [Z; 8];
		let t275 = and_r(t47, x42);
		let t276 = bic_r(t47, x42);
		{
			t274 = bsl_r(t275, t27, t274);
		}
		{
			t274 = bsl_r(t276, t0, t274);
		}
		x49 = ie19aa9177d8b4751(l, lid0, t47, t274, x9, x10, arg8);
		let mut t277 = [Z; 8];
		let t278 = and_r(t47, x42);
		let t279 = bic_r(t47, x42);
		{
			t277 = bsl_r(t278, x36, t277);
		}
		{
			t277 = bsl_r(t279, t0, t277);
		}
		x50 = ie19aa9177d8b4751(l, lid0, t47, t277, x9, x10, arg8);
		i9d37f44b9858e842(l, lid0, t47);
		let t280 = iota(x9);
		let t281 = ceq_r(t280, t0);
		let t282 = splat(if x49 > 0u32 { u32::MAX } else { 0 });
		let t283 = and_r(t281, t282);
		let t284 = and_r(t47, t283);
		if any(&t284) {
			x51 = ic47ea85c887326d9(l, lid0, t284, t20.as_ptr() as *const u8, 0u32, 80u32, 8u32);
			x52 = i4f5823de81406350(l, lid0, t284, t20.as_ptr() as *const u8, 0u32, 48u32);
			x53 = x39;
			let mut t285 = t284;
			loop {
				let t286 = add64(x39, splat64(x49 as u64));
				let t287 = lt64(x53, t286);
				t285 = and_r(t285, t287);
				if !any(&t285) { break; }
				let t288 = ix_on(t285, t24);
				let t289 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t288, 16);
				let t290 = ic47ea85c887326d9(l, lid0, t285, t20.as_ptr() as *const u8, 0u32, 72u32, 8u32);
				let t291 = mul64(splat64(8u64), x53);
				let t292 = add64(t290, t291);
				let t293 = add64(t289, t292);
				x54 = lda_u64(t293, t285);
				x55 = and_r(x54, x52);
				loop {
					let t294 = ix_on(t285, t24);
					let t295 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t294, 16);
					let t296 = mul64(splat64(8u64), x55);
					let t297 = add64(x51, t296);
					let t298 = add64(t295, t297);
					let t299 = lda_u64(t298, t285);
					let t300 = ne64(t299, splat64(0u64));
					let t301 = and_r(t300, t285);
					if !any(&t301) { break; }
					let t302 = add64(x55, splat64(1u64));
					x55 = and_r(t302, x52);
				}
				let t303 = and_r(x54, splat64(18446744069414584320u64));
				let t304 = add64(x22, x53);
				let t305 = add64(t304, splat64(1u64));
				let t306 = orr_r(t303, t305);
				let t307 = ix_on(t285, t24);
				let t308 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t307, 16);
				let t309 = mul64(splat64(8u64), x55);
				let t310 = add64(x51, t309);
				let t311 = add64(t308, t310);
				sta_u64(t311, t285, t306);
				let t312 = and_r(t285, live);
				let t313 = add64(x53, splat64(1u64));
				let t314 = x53;
				x53 = bsl_w(t312, t313, x53);
			}
			let t315 = add64(x41, splat64(x49 as u64));
			let t316 = ix_on(t284, t24);
			let t317 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t316, 16);
			let t318 = ix_on(t284, t24);
			let t319 = ld_u64((t20.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t318, 16);
			let t320 = add64(t319, splat64(56u64));
			let t321 = add64(t317, t320);
			sta_u64(t321, t284, t315);
			let t322 = add64(x40, splat64(x50 as u64));
			let t323 = ix_on(t284, t24);
			let t324 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t323, 16);
			let t325 = ix_on(t284, t24);
			let t326 = ld_u64((t20.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t325, 16);
			let t327 = add64(t326, splat64(40u64));
			let t328 = add64(t324, t327);
			sta_u64(t328, t284, t322);
			let t329 = add64(x39, splat64(x49 as u64));
			let t330 = ix_on(t284, t24);
			let t331 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t330, 16);
			let t332 = ix_on(t284, t24);
			let t333 = ld_u64((t20.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t332, 16);
			let t334 = add64(t333, splat64(32u64));
			let t335 = add64(t331, t334);
			sta_u64(t335, t284, t329);
		}
		i9d37f44b9858e842(l, lid0, t47);
		let t336 = cne_r(x29_28, t32);
		let t337 = and_r(x29_24, t336);
		let t338 = and_r(t47, t337);
		if any(&t338) {
			x56 = x31;
			let t339 = mvn_r(x29_25);
			let t340 = ceq_r(x31, t32);
			let t341 = and_r(t339, t340);
			let t342 = and_r(t338, t341);
			if any(&t342) {
				let mut t343 = [[0u8; 32]; 32];
				let t344 = words8(x29_0);
				let t345 = words8(x29_4);
				let t346 = words8(x29_8);
				let t347 = words8(x29_12);
				let t348 = words8(x29_16);
				let t349 = words8(x29_20);
				let t350 = words8(x29_24);
				let t351 = words8(x29_25);
				let t352 = words8(x29_26);
				let t353 = words8(x29_28);
				for j in 0..32 { (t343[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t344[j]); (t343[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t345[j]); (t343[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t346[j]); (t343[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t347[j]); (t343[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t348[j]); (t343[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t349[j]); (t343[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t350[j] != 0); (t343[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t351[j] != 0); (t343[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t352[j] as u16); (t343[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t353[j]); }
				x57 = i721ff65ecea11212(l, lid0, t342, t20.as_ptr() as *const u8, 0u32, t343.as_ptr() as *const u8, 0u32, x30);
				let t354 = cne_r(x57, t32);
				let t355 = add64(x22, x39);
				let t356: [uint32x4_t; 8] = lo(x37_0);
				let t357 = add64(t355, cat_w(t356, [Z; 8]));
				let t358: [uint32x4_t; 8] = lo(x57);
				let t359 = lt64(cat_w(t358, [Z; 8]), t357);
				let t360 = and_r(t354, t359);
				let mut t361 = [Z; 8];
				let t362 = and_r(t342, t360);
				let t363 = bic_r(t342, t360);
				{
					t361 = bsl_r(t362, x57, t361);
				}
				{
					t361 = bsl_r(t363, t0, t361);
				}
				x56 = bsl_r(t342, t361, x56);
			}
			let t364 = bic_r(t338, t341);
			if any(&t364) {
				let t365 = and_r(t364, x35);
				{
					x56 = bsl_r(t365, x43, x56);
				}
				let t366 = bic_r(t364, x35);
				if any(&t366) {
					let t367 = and_r(t366, x32);
					if any(&t367) {
						let t368 = ix_on(t367, x33);
						let t369 = x26 as *const u32;
						let mut t370 = [Z; 8];
						let t371 = words8(t368);
						t370 = ldj_u32(|j| t369.add(t371[j] as usize) as *const u8);
						x56 = bsl_r(t367, t370, x56);
					}
				}
			}
			let t372: [uint32x4_t; 8] = lo(x29_28);
			let t373 = add64(x17, cat_w(t372, [Z; 8]));
			sta_u32(t373, t338, x56);
		}
		if0b0801aa195c8a5(l, lid0, t47);
		let t374 = and_r(t47, live);
		x27 = x27.wrapping_add(x10);
	}
}

/// `phase_kill`.
pub(super) unsafe fn i4b7b483fb4257258(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) {
	let [mut x3, mut x4, mut x5] = [[Z; 8]; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t3, 64);
	let t5 = splat(4u32);
	let t6 = mul_r(t5, x2);
	let t7 = add_r(t4, t6);
	let t8: [uint32x4_t; 8] = lo(t7);
	let t9 = add64(t2, cat_w(t8, [Z; 8]));
	x3 = lda_u32(t9, live);
	let t10 = iota(x0i);
	let t11 = ix_on(live, t10);
	let t12 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t11, 40);
	x4 = i720303b75c24b1b5(l, lid0, live, x0b, x0i, t12, x3);
	let t13 = ix_on(live, t0);
	let t14 = ld_u64(x1b as *const u8, t13, 64);
	let t15 = ix_on(live, t0);
	let t16 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t15, 64);
	let t17 = mul_r(t5, x2);
	let t18 = add_r(t16, t17);
	let t19: [uint32x4_t; 8] = lo(t18);
	let t20 = add64(t14, cat_w(t19, [Z; 8]));
	let t21 = lda_u32(t20, live);
	let t22 = splat(1u32);
	x5 = cne_r(t21, t22);
	let t23 = splat(4294967295u32);
	let t24 = ceq_r(x4, t23);
	let t25 = and_r(x5, t24);
	let t26 = and_r(live, t25);
	if any(&t26) {
		i650183377dc024df(l, lid0, t26, x1b, x1i, 2u32);
	}
	let t27 = mvn_r(x5);
	let t28 = cne_r(x4, t23);
	let t29 = and_r(t27, t28);
	let t30 = and_r(live, t29);
	if any(&t30) {
		i650183377dc024df(l, lid0, t30, x1b, x1i, 3u32);
	}
	let mut t31 = [Z; 8];
	let t32 = and_r(live, x5);
	let t33 = bic_r(live, x5);
	{
		t31 = bsl_r(t32, x4, t31);
	}
	{
		t31 = bsl_r(t33, t23, t31);
	}
	let t34 = ix_on(live, t0);
	let t35 = ld_u64(x1b as *const u8, t34, 64);
	let t36 = ix_on(live, t0);
	let t37 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t36, 64);
	let t38 = mul_r(t5, x2);
	let t39 = add_r(t37, t38);
	let t40: [uint32x4_t; 8] = lo(t39);
	let t41 = add64(t35, cat_w(t40, [Z; 8]));
	sta_u32(t41, live, t31);
}

/// `phase_stats`.
pub(super) unsafe fn i4bb24e3bfc2ac8ad(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: [uint32x4_t; 8], x4: u32, x5: u32, arg8_x6: *const u8) {
	let mut x7: u32 = 0;
	let [mut x8, mut x9, mut x10, mut x11, mut x12, mut x15] = [[Z; 8]; 6];
	let [mut x13, mut x14, mut x16] = [[Z; 16]; 3];
	let mut live = splat(u32::MAX);
	x7 = 0u32;
	x8 = x3;
	loop {
		let t0 = iota(x2i);
		let t1 = ld_u32(x2b.wrapping_add(12u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t0, 36);
		let t2 = ld_u32(x2b.wrapping_add(24u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t0, 36);
		let t3 = mul_r(t1, t2);
		let t4 = cge_r(x8, t3);
		if !any(&t4) { break; }
		let t5 = ld_u32(x2b.wrapping_add(12u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t0, 36);
		let t6 = ld_u32(x2b.wrapping_add(24u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t0, 36);
		let t7 = mul_r(t5, t6);
		x8 = sub_r(x8, t7);
		let t8 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let t9 = iota(x2i);
	let t10 = ld_u32(x2b.wrapping_add(24u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t9, 36);
	let mut t11x = [0u32; 32];
	let mut t11y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t11x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t11y.as_mut_ptr().add(4 * r), t10[r]); }
	for j in 0..32 { t11x[j] = (t11x[j] as u32).checked_div(t11y[j] as u32).unwrap_or(0) as u32; }
	x9 = [vld1q_u32(t11x.as_ptr().add(0)), vld1q_u32(t11x.as_ptr().add(4)), vld1q_u32(t11x.as_ptr().add(8)), vld1q_u32(t11x.as_ptr().add(12)), vld1q_u32(t11x.as_ptr().add(16)), vld1q_u32(t11x.as_ptr().add(20)), vld1q_u32(t11x.as_ptr().add(24)), vld1q_u32(t11x.as_ptr().add(28))];
	let t12 = ld_u32(x2b.wrapping_add(24u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t9, 36);
	let mut t13x = [0u32; 32];
	let mut t13y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t13x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t13y.as_mut_ptr().add(4 * r), t12[r]); }
	for j in 0..32 { t13x[j] = (t13x[j] as u32).checked_rem(t13y[j] as u32).unwrap_or(0) as u32; }
	x10 = [vld1q_u32(t13x.as_ptr().add(0)), vld1q_u32(t13x.as_ptr().add(4)), vld1q_u32(t13x.as_ptr().add(8)), vld1q_u32(t13x.as_ptr().add(12)), vld1q_u32(t13x.as_ptr().add(16)), vld1q_u32(t13x.as_ptr().add(20)), vld1q_u32(t13x.as_ptr().add(24)), vld1q_u32(t13x.as_ptr().add(28))];
	let t14 = ld_u32(x2b.wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t9, 36);
	x11 = if77a290e38ab83ec(l, lid0, splat(u32::MAX), x0, t14);
	let t15 = splat(1u32);
	let t16 = add_r(x10, t15);
	let t17 = splat(1024u32);
	let t18 = mul_r(t16, t17);
	let t19 = clt_r(t18, x11);
	let mut t20 = [Z; 8];
	let t21 = mvn_r(t19);
	{
		let t22 = add_r(x10, t15);
		let t23 = mul_r(t22, t17);
		t20 = bsl_r(t19, t23, t20);
	}
	{
		t20 = bsl_r(t21, x11, t20);
	}
	x12 = t20;
	x13 = splat64(9223372036854775807i64 as u64);
	x14 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
	let t24 = mul_r(x10, t17);
	let t25 = iota(x4);
	x15 = add_r(t24, t25);
	let mut t26 = live;
	loop {
		let t27 = clt_r(x15, x12);
		t26 = and_r(t26, t27);
		if !any(&t26) { break; }
		let t28 = ix_on(t26, t9);
		let t29 = ld_u32(x2b.wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t28, 36);
		x16 = i9700421c461e29a2(l, lid0, t26, x0, t29, x15, x9);
		let t30 = lt64s(x16, x13);
		let mut t31 = [Z; 16];
		let t32 = and_r(t26, t30);
		let t33 = bic_r(t26, t30);
		{
			t31 = bsl_w(t32, x16, t31);
		}
		{
			t31 = bsl_w(t33, x13, t31);
		}
		x13 = bsl_w(t26, t31, x13);
		let t34 = lt64s(x14, x16);
		let mut t35 = [Z; 16];
		let t36 = and_r(t26, t34);
		let t37 = bic_r(t26, t34);
		{
			t35 = bsl_w(t36, x16, t35);
		}
		{
			t35 = bsl_w(t37, x14, t35);
		}
		x14 = bsl_w(t26, t35, x14);
		let t38 = and_r(t26, live);
		let t39 = splat(x5);
		x15 = add_r(x15, t39);
	}
	x13 = i7111500f0ffa280b(l, lid0, 1u32, x13, x4, x5, arg8_x6);
	x14 = i7111500f0ffa280b(l, lid0, 2u32, x14, x4, x5, arg8_x6);
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 31))) {
		return;
	} else {
		let t40 = [Z; 8];
		let t41 = cne_r(t25, t40);
		let t42 = and_r(live, t41);
		{
			live = bic_r(live, t42);
		}
		if any(&live) {
			let t43 = iota(x1i);
			let t44 = ix_on(live, t43);
			let t45 = ld_u64(x1b as *const u8, t44, 40);
			let t46 = ix_on(live, t43);
			let t47 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t46, 40);
			let t48 = splat(16u32);
			let t49 = mul_r(t48, x3);
			let t50 = add_r(t47, t49);
			let t51: [uint32x4_t; 8] = lo(t50);
			let t52 = add64(t45, cat_w(t51, [Z; 8]));
			sta_u64(t52, live, x13);
			let t53 = ix_on(live, t43);
			let t54 = ld_u64(x1b as *const u8, t53, 40);
			let t55 = ix_on(live, t43);
			let t56 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t55, 40);
			let t57 = mul_r(t48, x3);
			let t58 = add_r(t56, t57);
			let t59 = splat(8u32);
			let t60 = add_r(t58, t59);
			let t61: [uint32x4_t; 8] = lo(t60);
			let t62 = add64(t54, cat_w(t61, [Z; 8]));
			sta_u64(t62, live, x14);
		}
	}
}

/// `blob_find`.
pub(super) unsafe fn i4bf9d855e34b1234(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32, x2: &mut [[uint32x4_t; 16]; 4], x3b: *const u8, x3i: u32) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = i2aa68c041d34e609(l, lid0, live, arg0, x1, 0u32, (*x2)[t0]);
	let t2 = iota(0u32);
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(112)));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(112)));
	let t5 = cat_w(lo(t3), lo(t4));
	let t6 = add64(splat64((t1.as_ptr() as *const u8) as usize as u64), t5);
	let t7 = cat_w(lo(t6), hi(t6));
	x5 = i5f21ac5516a41319(l, lid0, live, t7);
	let mut t8 = live;
	loop {
		let t9 = splat(4294967295u32);
		let t10 = cne_r(x5, t9);
		t8 = and_r(t8, t10);
		if !any(&t8) { break; }
		let mut t11 = [Z; 8];
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t12 = t8;
		loop {
			let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[r]));
			t12 = and_r(t12, t13);
			if !any(&t12) { break; }
			let t14 = splat64(arg0 as usize as u64);
			let t15 = splat(x1);
			let t16 = splat(x7);
			let t17 = i1e74a478dc854853(l, lid0, t12, t14, t15, x5, t16);
			let t18 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t19 = eq64(t17, (*x2)[t18]);
			x6 = bsl_r(t12, t19, x6);
			let t20 = and_r(t12, live);
			let t21 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t22 = mvn_r(x6);
		let t23 = and_r(t8, t22);
		if any(&t23) {
			t11 = orr_r(t11, t23);
		}
		let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t8[r], live[r]), t11[r]));
		if any(&t24) {
			let t25 = splat64(arg0 as usize as u64);
			let t26 = splat(x1);
			let t27 = splat(4u32);
			let t28 = i1e74a478dc854853(l, lid0, t24, t25, t26, x5, t27);
			let t29: [uint32x4_t; 8] = lo(t28);
			let t30 = iota(x3i);
			let t31 = words8(t30);
			stj_u32(t24, t29, |j| (x3b as *mut u8).add(t31[j] as usize * 24));
			let t32 = splat64(arg0 as usize as u64);
			let t33 = splat(x1);
			let t34 = splat(5u32);
			let t35 = i1e74a478dc854853(l, lid0, t24, t32, t33, x5, t34);
			let t36 = words8(t30);
			stj_u64(t24, t35, |j| (x3b.wrapping_add(8u64 as usize) as *mut u8).add(t36[j] as usize * 24));
			let t37 = splat64(arg0 as usize as u64);
			let t38 = splat(x1);
			let t39 = splat(6u32);
			let t40 = i1e74a478dc854853(l, lid0, t24, t37, t38, x5, t39);
			let t41 = words8(t30);
			stj_u64(t24, t40, |j| (x3b.wrapping_add(16u64 as usize) as *mut u8).add(t41[j] as usize * 24));
			let t42 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t24, t42, res);
			live = bic_r(live, t24);
		}
		let t43 = and_r(t8, live);
		let t44: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(112)));
		let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(112)));
		let t46 = cat_w(lo(t44), lo(t45));
		let t47 = add64(splat64((t1.as_ptr() as *const u8) as usize as u64), t46);
		let t48 = cat_w(lo(t47), hi(t47));
		let t49 = i5f21ac5516a41319(l, lid0, t43, t48);
		x5 = bsl_r(t43, t49, x5);
		t8 = and_r(t8, live);
	}
	if any(&live) {
		let t50 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t50, res);
		live = bic_r(live, live);
	}
	res
}

/// `row_before`.
pub(super) unsafe fn i4c4b68edb4f41cad(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 16], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let mut x5 = [Z; 8];
	let [mut x6, mut x7] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x0i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t2, 4160);
		let t4 = splat(x4);
		let t5 = clt_r(t4, t3);
		t0 = and_r(t0, t5);
		if !any(&t0) { break; }
		let t6 = ix_on(t0, t1);
		let t7 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t6, 4160);
		let t8 = add64(t7, splat64(x4 as u64));
		x5 = lda_u8(t8, t0);
		x6 = i77cd1352d7ddb992(l, lid0, t0, x0b, x0i, x1, x5);
		x7 = i1ba408776a89d226(l, lid0, t0, x2, x3, x5);
		let t9 = ne64(x6, x7);
		let t10 = and_r(t0, t9);
		{
			let t11 = lt64s(x6, x7);
			res = bsl_r(t10, t11, res);
			live = bic_r(live, t10);
		}
		let t12 = and_r(t0, live);
		let t13 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t14 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t14, res);
		live = bic_r(live, live);
	}
	res
}


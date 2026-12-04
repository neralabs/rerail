//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `rr_entry`.
pub(super) unsafe fn ie6b064f2456bffec(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	let t1 = i84342b91e35797ad(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<4>; 21])), x1);
	let t2 = splat(4u32);
	let t3 = t2 * t1;
	let t4 = splat(336u32);
	let t5 = t4 + t3;
	let t6: R<2> = lo(t5);
	let t7 = (*x0)[3] + cat_w(t6, Z2);
	res = lda_u32(t7, live);
	return res;
}

/// `phase_dscan`.
pub(super) unsafe fn ie6dc338a1aad12d7(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, arg8_x4: *const u8) {
	let mut x5: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x6, mut x9, mut x10_0, mut x10_8] = [Z4; 4];
	let mut live = splat(u32::MAX);
	let t0 = i09079509f58307b1(l, lid0, splat(u32::MAX), x0);
	x5 = t0.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	let t1 = splat64(0u64);
	x6 = t1;
	x7 = 0u32;
	loop {
		if !(x7 < x5) { break; }
		x8 = x2.wrapping_add(x7);
		let t2 = iota(x8);
		let t3 = splat(x5);
		let t4 = clt_r(t2, t3);
		let mut t5 = Z4;
		let t6 = !t4;
		if any(&t4) {
			let t7: R<4>;
			if (8u32) == 8u32 && ((x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned())) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t4) {
				let t8 = ((x1 as *const *const u8).read_unaligned() as *const u8).add((x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned()) as usize) * 1);
				let t9 = vld2q_u32((t8 as *const u32).add(0));
				let t10 = vld2q_u32((t8 as *const u32).add(8));
				t7 = R([t9.0, t10.0, t9.1, t10.1]);
			} else {
				let mut t11 = Z4;
				if ((x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned())) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t4) {
					let t12 = ((x1 as *const *const u8).read_unaligned() as *const u8).add((x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned()) as usize) * 1);
					let t13 = (8u32 as usize) * 1;
					t11 = ldj_u64(|j| t12.add(j * t13) as *const u8);
				} else {
					let t14: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
					let t15 = ix_on(t4, t14);
					t11 = ld_u64((x1 as *const *const u8).read_unaligned() as *const u8, t15, 1);
				}
				t7 = t11;
			}
			t5 = bsl_w(t4, t7, t5);
		}
		{
			t5 = bsl_w(t6, t1, t5);
		}
		x9 = t5;
		let t16 = i24f7515e5b43807d(l, lid0, x9, x2, x3, arg8_x4);
		let t17 = iota(0u32);
		x10_0 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t17, 16);
		x10_8 = ld_u64((t16.as_ptr() as *const u8).wrapping_add(8) as *const u8, t17, 16);
		if (((x8) as u64 + 7) <= u32::MAX as u64 && ((x8) as u64) >= ((x5) as u64)) {
		} else if ((x8) as u64 + 7) < ((x5) as u64) {
			let t18 = x6 + x10_0;
			let t19: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
			let t20 = words2(t19);
			stjf_u64(t18, |j| ((x1 as *const *const u8).read_unaligned() as *mut u8).add(t20[j] as usize * 1));
		} else {
			let t21 = splat(x5);
			let t22 = clt_r(t2, t21);
			let t23 = live & t22;
			{
				let t24 = x6 + x10_0;
				let t25: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
				let t26 = words2(t25);
				stj_u64(t23, t24, |j| ((x1 as *const *const u8).read_unaligned() as *mut u8).add(t26[j] as usize * 1));
			}
		}
		x6 = x6 + x10_8;
		x7 = x7.wrapping_add(x3);
	}
	if (((x2) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 7))) {
		return;
	} else {
		let t27 = iota(x2);
		let t28 = Z2;
		let t29 = cne_r(t27, t28);
		let t30 = live & t29;
		{
			live = live & !t30;
		}
		if any(&live) {
			let t31 = words4(x6);
			let t32 = bits(&live);
			if t32 != 0 { let j = 31 - t32.leading_zeros() as usize; ((x1 as *const *const u8).read_unaligned().wrapping_add(((x1.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(x5)) as u64) as usize) as *mut u64).write_unaligned((t31[8 + j] as u64) << 32 | t31[j] as u64); }
			let t33 = words4(x6);
			let t34 = bits(&live);
			if t34 != 0 { let j = 31 - t34.leading_zeros() as usize; ((x0 as *const *const u8).read_unaligned().wrapping_add(40usize) as *mut u64).write_unaligned((t33[8 + j] as u64) << 32 | t33[j] as u64); }
		}
	}
}

/// `chains_names_items_n`.
#[inline]
pub(super) unsafe fn ie72d2c5fae4a2480(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `clif_t_ld`.
pub(super) unsafe fn ie75edc22f2c4ec81(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u64 {
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x4 = i40f0a2e2ea178c11(l, lid0, live, x0, (x1 as u64).wrapping_add(x2 as u64), x3);
	let t0: u64;
	if ((x3) >= (8u32)) {
		t0 = x4;
	} else {
		let t1 = i344bf3fe82f86c8c(l, lid0, live, 8u32.wrapping_mul(x3));
		t0 = x4 & t1;
	}
	res = t0;
	return res;
}

/// `wv_run_key`.
pub(super) unsafe fn ie761fd6def1dae0b(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 88);
	x4 = ife986f66a3317ca9(l, lid0, live, t2, x1);
	x5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	x6 = 0u32;
	let mut t3 = live;
	loop {
		let t4 = ix_on(t3, t0);
		let t5 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t4, 88);
		let t6: R<2>;
		let t7 = bits(&t3);
		if t7.count_ones() <= 2 {
			let t8 = words4(t5);
			let t9 = words2(x1);
			let mut t10 = [0u32; 8];
			let mut t11 = t7;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j]);
				t10[j] = t12;
			}
			t6 = regs2(t10);
		} else {
			t6 = icbe997ebadc373c4(l, lid0, t3, t5, x1);
		}
		let t13 = splat(x6);
		let t14 = clt_r(t13, t6);
		let t15 = t14 & x5;
		t3 = t3 & t15;
		if !any(&t3) { break; }
		let t16: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((x6 & 31) as i32)))));
		let t17 = splat(1u32);
		let t18 = t16 & t17;
		let t19 = Z2;
		let t20 = cne_r(t18, t19);
		let t21 = t3 & t20;
		if any(&t21) {
			let t22: R<4>;
			let t23 = bits(&t21);
			if t23.count_ones() <= 2 {
				let t24 = words4(x2);
				let t25 = words2(x3);
				let mut t26 = [0u32; 16];
				let mut t27 = t23;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], x6);
					let t29: u64 = t28 as u64;
					t26[j] = t29 as u32;
					t26[8 + j] = (t29 >> 32) as u32;
				}
				t22 = regs4(t26);
			} else {
				let t30 = splat(x6);
				t22 = i1c5ec8f209decd30(l, lid0, t21, x2, x3, t30);
			}
			let t31: R<2>;
			let t32 = bits(&t21);
			if t32.count_ones() <= 2 {
				let t33 = words2(x1);
				let mut t34 = [0u32; 8];
				let mut t35 = t32;
				while t35 != 0 {
					let j = t35.trailing_zeros() as usize;
					t35 &= t35 - 1;
					let t36 = i810d499c41928af9(l, lid0, splat(u32::MAX), t33[j], x6);
					t34[j] = t36;
				}
				t31 = regs2(t34);
			} else {
				let t37 = splat(x6);
				t31 = ia1359a0fdae0f49b(l, lid0, t21, x1, t37);
			}
			let t38 = i67ca29bc64987dfa(l, lid0, t21, x0b, x0i, t31);
			let t39 = eq64(t22, t38);
			x5 = bsl_r(t21, t39, x5);
		}
		let t40 = t3 & live;
		let t41 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `wave_semi_write_items_inner`.
pub(super) unsafe fn ie7e92b99d2907283(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i61be20f1050b4d30(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i61be20f1050b4d30(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `fx_removing`.
pub(super) unsafe fn ie81b143e3568787d(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t1, 88);
	let t3 = splat(2u32);
	let t4 = ceq_r(t2, t3);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t5, 88);
	let t7 = splat(1u32);
	let t8 = ceq_r(t6, t7);
	let t9 = t4 & t8;
	let t10 = ix_on(live, t0);
	let t11 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t10, 88);
	let t12 = Z2;
	let t13 = cne_r(t11, t12);
	res = t9 & t13;
	return res;
}

/// `atom_is`.
pub(super) unsafe fn ie83aca704b3666ee(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2b: *const u8, x2i: u32) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = ib161abb0e61ee47a(l, lid0, live, x0, 88u32, 1u32);
	let t0 = Z2;
	let t1 = ceq_r(x1, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		t2 = bsl_r(t3, t0, t2);
	}
	if any(&t4) {
		let t5 = splat(1u32);
		let t6 = x1 - t5;
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = words2(t6);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i8789064763663711(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = regs2(t10);
		} else {
			t7 = i85189773dee835a0(l, lid0, t4, x0, t6);
		}
		t2 = bsl_r(t4, t7, t2);
	}
	x4 = t2;
	x5 = i85189773dee835a0(l, lid0, live, x0, x1);
	let t13 = iota(x2i);
	let t14 = ix_on(live, t13);
	x6 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t14, 32);
	let mut t15 = live;
	loop {
		let t16 = i65d3f2a85b7d1d24(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
		x8 = bsl_r(t15, t16, x8);
		let t17 = cne_r(t16, t0);
		let t18 = splat(4294967295u32);
		let t19 = cne_r(x8, t18);
		let t20 = t17 & t19;
		t15 = t15 & t20;
		if !any(&t15) { break; }
		x9 = 0u32;
		let mut t21 = t15;
		loop {
			let t22 = splat(x9);
			let t23 = clt_r(t22, x8);
			t21 = t21 & t23;
			if !any(&t21) { break; }
			let t24 = cge_r(x4, x5);
			let t25 = splat(x3);
			let t26 = t25 + x4;
			let t27 = ix_on(t21, t26);
			let t28 = ld_u8(a0 as *const u8, t27, 1);
			let t29: R<2> = R(core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))));
			let t30 = splat(255u32);
			let t31 = t29 & t30;
			let t32 = cne_r(t28, t31);
			let t33 = t24 | t32;
			let t34 = t21 & t33;
			{
				let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t34, t35, res);
				live = live & !t34;
			}
			let t36 = t21 & live;
			let t37 = x9;
			x9 = x9.wrapping_add(1u32);
			let t38 = x4;
			x4 = x4 - t36;
			t21 = t21 & live;
		}
		t15 = t15 & live;
	}
	if any(&live) {
		let t39 = ceq_r(x8, t0);
		let t40 = ceq_r(x4, x5);
		let t41 = t39 & t40;
		res = bsl_r(live, t41, res);
		live = live & !live;
	}
	res
}

/// `delta_key_next_at`.
#[inline]
pub(super) unsafe fn ie86df168e04c778f(l: &Launch, lid0: u32, k: R<2>, x0: u64, x1: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = i0139c86ddb239e64(l, lid0, live, x0.wrapping_add(4u64.wrapping_mul((x1 as u64).wrapping_add(1u64))));
	return res;
}

/// `cache_index_one`.
pub(super) unsafe fn ie883873d3317f3e4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut x5: [R<2>; 4] = [Z2; 4];
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x2 = if6cfa2182ee8fe25(l, lid0, live, x0);
	x3 = ia472937c579aa773(l, lid0, live, x0);
	x4 = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t0 = i94d9672ba2518313(l, lid0, live, x0, x1, x6);
		let t1 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t2 = splat(t0);
		x5[t1] = bsl_r(live, t2, x5[t1]);
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t4 = splat((x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned());
	let t5 = i7c18cd262a36a9ac(l, lid0, live, t4, x4, &mut x5);
	let t6 = splat(x2.wrapping_sub(1u32));
	x7 = t5 & t6;
	loop {
		let t7 = splat(4u32);
		let t8 = t7 * x7;
		let t9 = splat(x3);
		let t10 = t9 + t8;
		let t11 = ix_on(live, t10);
		let t12 = ld_u32(x0 as *const u8, t11, 1);
		let t13 = Z2;
		let t14 = cne_r(t12, t13);
		let t15 = t14 & live;
		if !any(&t15) { break; }
		let t16 = splat(1u32);
		let t17 = x7 + t16;
		let t18 = splat(x2.wrapping_sub(1u32));
		x7 = t17 & t18;
	}
	let t19 = splat(4u32);
	let t20 = t19 * x7;
	let t21 = splat(x3);
	let t22 = t21 + t20;
	let t23 = splat(x1);
	let t24 = words2(t22);
	stj_u32(live, t23, |j| (x0 as *mut u8).add(t24[j] as usize * 1));
	(x0.wrapping_add(368usize) as *mut u64).write_unaligned((x0.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(1u64));
}

/// `blooms_n`.
pub(super) unsafe fn ie887d30dd9d84611(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x1 = 0u32;
	x2 = 0u32;
	loop {
		if !(x2 < (x0.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let t0 = ic8b6703c8ebe9a0a(l, lid0, live, x0, x2);
		let t1: u32;
		if ((t0) == (16u32)) {
			t1 = 1u32;
		} else {
			t1 = 0u32;
		}
		x1 = x1.wrapping_add(t1);
		let t2 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x1;
	return res;
}

/// `k0_index_for`.
pub(super) unsafe fn ie8c4148a3aa998d1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = if6cfa2182ee8fe25(l, lid0, live, x0);
	x3 = (x0.wrapping_add(368usize) as *const u64).read_unaligned() as u32;
	let mut t0: bool = x1 == 0u32;
	if !t0 {
		t0 = 2u32.wrapping_mul(x3.wrapping_add(x1)) <= x2;
	}
	if t0 {
		res = x2;
		return res;
	}
	let t1: u32;
	if ((x2) > ((16u32).checked_div(2u32).unwrap_or(0))) {
		t1 = 2u32.wrapping_mul(x2);
	} else {
		t1 = 16u32;
	}
	x2 = t1;
	loop {
		if !(2u32.wrapping_mul(x3.wrapping_add(x1)) > x2) { break; }
		x2 = x2.wrapping_mul(2u32);
	}
	res = x2;
	return res;
}

/// `po_key_order`.
pub(super) unsafe fn ie8d03947708eac90(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) {
	let mut x2: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x2 = 0u32;
	loop {
		if !(x2 < 64u32) { break; }
		let t0 = splat(24u32);
		let t1 = x1 + t0;
		let t2 = splat(x2);
		let t3 = t1 + t2;
		let t4 = splat((x2 as u8) as u32);
		let t5 = words2(t3);
		stj_u8(live, t4, |j| (x0 as *mut u8).add(t5[j] as usize * 1));
		let t6 = splat(88u32);
		let t7 = x1 + t6;
		let t8 = splat(x2);
		let t9 = t7 + t8;
		let t10 = splat(0u8 as u32);
		let t11 = words2(t9);
		stj_u8(live, t10, |j| (x0 as *mut u8).add(t11[j] as usize * 1));
		let t12 = splat(152u32);
		let t13 = x1 + t12;
		let t14 = splat(4u32.wrapping_mul(x2));
		let t15 = t13 + t14;
		let t16 = Z2;
		let t17 = words2(t15);
		stj_u32(live, t16, |j| (x0 as *mut u8).add(t17[j] as usize * 1));
		let t18 = x2;
		x2 = x2.wrapping_add(1u32);
	}
}

/// `clif_f16_view`.
#[inline]
pub(super) unsafe fn ie952ef4b7529861b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x1.wrapping_add((x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `blooms_n`.
pub(super) unsafe fn ie97465fd132fcc5e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut x2: u32 = 0;
	let mut x1 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	x1 = t0;
	x2 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = x0 + splat64(24u64);
		let t3 = lda_u32(t2, t1);
		let t4 = splat(x2);
		let t5 = clt_r(t4, t3);
		t1 = t1 & t5;
		if !any(&t1) { break; }
		let t6: R<2>;
		let t7 = bits(&t1);
		if t7.count_ones() <= 2 {
			let t8 = words4(x0);
			let mut t9 = [0u32; 8];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = ic8b6703c8ebe9a0a(l, lid0, splat(u32::MAX), ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, x2);
				t9[j] = t11;
			}
			t6 = regs2(t9);
		} else {
			t6 = ie9863a6d6cb49d5e(l, lid0, t1, x0, x2);
		}
		let t12 = splat(16u32);
		let t13 = ceq_r(t6, t12);
		let mut t14 = Z2;
		let t15 = t1 & t13;
		let t16 = t1 & !t13;
		{
			let t17 = splat(1u32);
			t14 = bsl_r(t15, t17, t14);
		}
		{
			t14 = bsl_r(t16, t0, t14);
		}
		let t18 = x1 + t14;
		x1 = bsl_r(t1, t18, x1);
		let t19 = t1 & live;
		let t20 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x1;
	return res;
}

/// `shape_ix_kind`.
#[inline]
pub(super) unsafe fn ie9863a6d6cb49d5e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(64u32.wrapping_add(x1.wrapping_mul(16u32)) as u64);
	res = lda_u32(t0, live);
	return res;
}

/// `enc_for_reads`.
pub(super) unsafe fn ie99892aacf15e593(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [u8; 64] {
	let mut x2: u32 = 0;
	let mut x3: u64 = 0;
	let mut x4_0: u32 = 0;
	let mut x4_4: u32 = 0;
	let mut x4_8: u32 = 0;
	let mut x4_12: u32 = 0;
	let mut x4_16: u32 = 0;
	let mut x4_20: u32 = 0;
	let mut x4_24: u32 = 0;
	let mut x4_28: u32 = 0;
	let mut x4_32: u32 = 0;
	let mut x4_36: u32 = 0;
	let mut x4_40: u32 = 0;
	let mut x4_44: u32 = 0;
	let mut x4_48: u32 = 0;
	let mut x4_52: u32 = 0;
	let mut x4_56: u32 = 0;
	let mut x4_60: u32 = 0;
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	if !any(&live) { return res; }
	let t0 = ib4940f469f105292(l, lid0, live, x0, 32u32);
	x3 = i15a3dc5b36c3c512(l, lid0, live, t0.as_ptr());
	let mut t1: bool = x3 >= 2u64;
	if t1 {
		t1 = (x1 as u64) <= x3;
	}
	if t1 {
		let t2 = ie4020125c3df1afa(l, lid0, live, t0.as_ptr(), x1);
		x4_0 = (t2.as_ptr() as *const u32).read_unaligned();
		x4_4 = (t2.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
		x4_8 = (t2.as_ptr().wrapping_add(8) as *const u32).read_unaligned();
		x4_12 = (t2.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
		x4_16 = (t2.as_ptr().wrapping_add(16) as *const u32).read_unaligned();
		x4_20 = (t2.as_ptr().wrapping_add(20) as *const u32).read_unaligned();
		x4_24 = (t2.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
		x4_28 = (t2.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
		x4_32 = (t2.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
		x4_36 = (t2.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
		x4_40 = (t2.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
		x4_44 = (t2.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
		x4_48 = (t2.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
		x4_52 = (t2.as_ptr().wrapping_add(52) as *const u32).read_unaligned();
		x4_56 = (t2.as_ptr().wrapping_add(56) as *const u32).read_unaligned();
		x4_60 = (t2.as_ptr().wrapping_add(60) as *const u32).read_unaligned();
		if ((x4_0) == (5u32)) {
			let mut t3 = [0u8; 64];
			(t3.as_mut_ptr().add(0) as *mut u32).write_unaligned(x4_0);
			(t3.as_mut_ptr().add(4) as *mut u32).write_unaligned(x4_4);
			(t3.as_mut_ptr().add(8) as *mut u32).write_unaligned(x4_8);
			(t3.as_mut_ptr().add(12) as *mut u32).write_unaligned(x4_12);
			(t3.as_mut_ptr().add(16) as *mut u32).write_unaligned(x4_16);
			(t3.as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20);
			(t3.as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24);
			(t3.as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28);
			(t3.as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32);
			(t3.as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36);
			(t3.as_mut_ptr().add(40) as *mut u32).write_unaligned(x4_40);
			(t3.as_mut_ptr().add(44) as *mut u32).write_unaligned(x4_44);
			(t3.as_mut_ptr().add(48) as *mut u32).write_unaligned(x4_48);
			(t3.as_mut_ptr().add(52) as *mut u32).write_unaligned(x4_52);
			(t3.as_mut_ptr().add(56) as *mut u32).write_unaligned(x4_56);
			(t3.as_mut_ptr().add(60) as *mut u32).write_unaligned(x4_60);
			res = (t3.as_ptr() as *const [u8; 64]).read_unaligned();
			return res;
		}
	}
	let t4 = i3e465b6921b1ab87(l, lid0, live, t0.as_ptr());
	res = (t4.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `consolidate_sort_items_n`.
pub(super) unsafe fn ie9c5c3c9b405b910(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = ib0eeb4d2eb0ebbbe(l, lid0, live, t0.as_ptr(), t2.as_ptr(), x5);
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i328d74c65302bc47(l, lid0, live, (t0.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned(), t3, (x2.wrapping_add(8usize) as *const u32).read_unaligned(), x8.wrapping_add(432usize));
	res = x9;
	return res;
}

/// `span_len`.
pub(super) unsafe fn ie9d32d32f2cbad6b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	res = lda_u32(t3, live);
	return res;
}

/// `k0_atom`.
pub(super) unsafe fn ie9e0c6403afeb9c0(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>, x4: R<4>, x5: R<2>, x6: &mut R<2>) -> R<2> {
	let [mut x8, mut x9] = [Z2; 2];
	let mut x7 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		x8 = ie16778ff97bc9799(l, lid0, t0, x0b, x0i, x5, &mut x7, &mut (*x6));
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x8, t1);
		let t3 = t0 & t2;
		{
			res = bsl_r(t3, x8, res);
			live = live & !t3;
		}
		t0 = t0 & live;
		if any(&t0) {
			let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			t0 = t0 & t4;
		}
		if !any(&t0) { break; }
	}
	if any(&live) {
		let t5 = iota(x0i);
		let t6 = ix_on(live, t5);
		let t7 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t6, 200);
		let t8 = sx64(x3);
		let t9 = cat_w(lo(x2), Z2);
		i571f21e067fb231a(l, lid0, live, x1b, x1i, 1u32, t7, t9, t8, (-1i32) as i64, x4, x7);
		let t10: R<2>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = words2(x5);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i93b78ff77f687597(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t12[j], 30u32);
				t13[j] = vgetq_lane_u32::<0>(t15[0]);
			}
			t10 = regs2(t13);
		} else {
			let t16: R<2> = R(core::array::from_fn(|r| vmulq_u32(t5[r], vdupq_n_u32(200))));
			let t17: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t5[r], vdupq_n_u32(200))));
			let t18 = cat_w(lo(t16), lo(t17));
			let t19 = splat64(x0b as usize as u64) + t18;
			let t20 = cat_w(lo(t19), hi(t19));
			t10 = i7f7e7f8eb739d3e6(l, lid0, live, t20, x5, 30u32);
		}
		x9 = t10;
		let t21 = splat(4294967295u32);
		let t22 = ceq_r(x9, t21);
		let mut t23 = Z2;
		let t24 = live & t22;
		let t25 = live & !t22;
		{
			t23 = bsl_r(t24, t21, t23);
		}
		if any(&t25) {
			let t26 = i44a5b60c7a81188f(l, lid0, t25, x0b, x0i, x1b, x1i, x2, x3, x9, &mut (*x6));
			t23 = bsl_r(t25, t26, t23);
		}
		res = bsl_r(live, t23, res);
		live = live & !live;
	}
	res
}

/// `sk_clear`.
pub(super) unsafe fn iea1a89895a6ffe6b(l: &Launch, lid0: u32, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = splat(u32::MAX);
	(x0 as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(8usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(16usize) as *mut u64).write_unaligned(0u64);
	x1 = 0u32;
	loop {
		if !(x1 < 256u32) { break; }
		(x0.wrapping_add(80usize).wrapping_add((x1 as u64) as usize) as *mut u8).write_unaligned(0u8);
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	x2 = 0u32;
	loop {
		if !(x2 < 256u32) { break; }
		(x0.wrapping_add(336usize).wrapping_add((x2 as u64).wrapping_mul(4u64) as usize) as *mut i32).write_unaligned(0i32);
		let t1 = x2;
		x2 = x2.wrapping_add(1u32);
	}
}

/// `text_utf8`.
pub(super) unsafe fn iea4ea46c36fcc1b9(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if ((x0) < (128u32)) {
		(x1 as *mut u32).write_unaligned(x0);
		res = 1u32;
		return res;
	}
	if ((x0) < (2048u32)) {
		(x1 as *mut u32).write_unaligned((192u32 | x0.wrapping_shr(6u32 as u32)) | (128u32 | (x0 & 63u32)).wrapping_shl(8u32 as u32));
		res = 2u32;
		return res;
	}
	if ((x0) < (65536u32)) {
		(x1 as *mut u32).write_unaligned(((224u32 | x0.wrapping_shr(12u32 as u32)) | (128u32 | (x0.wrapping_shr(6u32 as u32) & 63u32)).wrapping_shl(8u32 as u32)) | (128u32 | (x0 & 63u32)).wrapping_shl(16u32 as u32));
		res = 3u32;
		return res;
	}
	(x1 as *mut u32).write_unaligned((((240u32 | x0.wrapping_shr(18u32 as u32)) | (128u32 | (x0.wrapping_shr(12u32 as u32) & 63u32)).wrapping_shl(8u32 as u32)) | (128u32 | (x0.wrapping_shr(6u32 as u32) & 63u32)).wrapping_shl(16u32 as u32)) | (128u32 | (x0 & 63u32)).wrapping_shl(24u32 as u32));
	res = 4u32;
	return res;
}

/// `named_blocks_named_blocks_items_n`.
#[inline]
pub(super) unsafe fn iea504be7be73463c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `src_item`.
pub(super) unsafe fn iea6fa43b7b742426(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, mut x1: R<2>, x2: &mut R<2>, x3: &mut R<2>) -> [u8; 80] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut x4 = [0u8; 80];
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: [u8; 80] = [0u8; 80];
	if !any(&live) { return res; }
	let t0 = i73e42819266dde6d(l, lid0, live, a0, a1);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 80); }
	x5 = 0u32;
	't1: loop {
		if !true { break; }
		x6 = ((x4.as_mut_ptr() as *const u8).wrapping_add(48usize) as *const u32).read_unaligned().wrapping_sub(((x4.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
		x7 = i90ec3571dd8c45c9(l, lid0, live, x4.as_mut_ptr() as *const u8);
		let t2 = splat(x6.wrapping_add(x7));
		let t3 = clt_r(x1, t2);
		let t4 = splat(if x5.wrapping_add(1u32) == a2 { u32::MAX } else { 0 });
		let t5 = t3 | t4;
		let t6 = t5 & live;
		if any(&t6) {
			let t7 = splat(x6);
			let t8 = cge_r(x1, t7);
			(*x3) = t8;
			let mut t9 = Z2;
			let t10 = live & (*x3);
			let t11 = live & !(*x3);
			if any(&t10) {
				let t12: R<2>;
				let t13 = bits(&t10);
				if t13.count_ones() <= 2 {
					let mut t14 = [0u32; 8];
					let mut t15 = t13;
					while t15 != 0 {
						let j = t15.trailing_zeros() as usize;
						t15 &= t15 - 1;
						let t16: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
						let t17 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), t16);
						t14[j] = t17;
					}
					t12 = regs2(t14);
				} else {
					let t18: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
					let t19 = i155e2e3d3c310fd2(l, lid0, t10, t18);
					t12 = splat(t19);
				}
				let t20 = t12 + x1;
				let t21 = splat(x6);
				let t22 = t20 - t21;
				let t23: R<4>;
				let t24 = bits(&t10);
				if t24.count_ones() <= 2 {
					let t25 = words2(t22);
					let mut t26 = [0u32; 16];
					let mut t27 = t24;
					while t27 != 0 {
						let j = t27.trailing_zeros() as usize;
						t27 &= t27 - 1;
						let t28: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
						let t29 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), t28, t25[j], 1u32);
						t26[j] = vgetq_lane_u32::<0>(t29[0]);
						t26[8 + j] = vgetq_lane_u32::<0>(t29[2]);
					}
					t23 = regs4(t26);
				} else {
					let t30: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
					let t31 = splat64(t30 as usize as u64);
					let t32 = splat(1u32);
					t23 = i4fb7f6b3b6655369(l, lid0, t10, t31, t22, t32);
				}
				let t33: R<2> = lo(t23);
				t9 = bsl_r(t10, t33, t9);
			}
			{
				let t34 = splat(((x4.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
				let t35 = t34 + x1;
				t9 = bsl_r(t11, t35, t9);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(live, t9, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			res = ((x4.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
			return res;
		}
		let t36 = splat(x6.wrapping_add(x7));
		x1 = x1 - t36;
		let t37 = i73e42819266dde6d(l, lid0, live, a0, ((x4.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
		if any(&live) { core::ptr::copy(t37.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 80); }
		let t38 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res
}

/// `stat_max`.
#[inline]
pub(super) unsafe fn iea78971b3326b1b8(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vdupq_n_s32(-10))));
	let t1 = splat(1u32);
	let t2 = t0 + t1;
	let t3 = splat(24u32);
	res = t3 * t2;
	return res;
}

/// `po_search`.
pub(super) unsafe fn iea97a5eddc2bef0f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<4>, x3: *const u8, x4: R<2>, x5: *const u8) -> R<2> {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x20: u32 = 0;
	let mut x23: u32 = 0;
	let mut x26: u32 = 0;
	let mut x40: u32 = 0;
	let [mut x6, mut x8, mut x13, mut x14, mut x15, mut x19, mut x21, mut x22, mut x24, mut x25, mut x30, mut x31, mut x32, mut x33, mut x34, mut x36, mut x37, mut x38, mut x39] = [Z2; 19];
	let [mut x10, mut x11, mut x12, mut x16, mut x17, mut x18, mut x27, mut x28, mut x29, mut x35] = [Z4; 10];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	x6 = t0;
	x7 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = iota(x1i);
		let t3 = ix_on(t1, t2);
		let t4 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t3, 56);
		let t5 = splat(x7);
		let t6 = clt_r(t5, t4);
		t1 = t1 & t6;
		if !any(&t1) { break; }
		let mut t7 = Z2;
		let t8 = shr64(x2, (x7 as u64) as u32);
		let t9 = splat(1u32);
		let t10 = lo(t8) & t9;
		let t11 = ne64(cat_w(t10, Z2), splat64(0u64));
		let t12 = t1 & !t11;
		let mut t13: R<2> = t11;
		if any(&t12) {
			let t14 = splat(x7);
			let t15 = ibe32150a698959e2(l, lid0, t12, x0, x1b, x1i, t14);
			let t16 = !t15;
			t13 = bsl_r(t12, t16, t13);
		}
		let t17 = t1 & t13;
		if any(&t17) {
			t7 = t7 | t17;
		}
		let t18: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t1[r], live[r]), t7[r])));
		if any(&t18) {
			let t19 = splat(12u32);
			let t20 = ceq_r(x6, t19);
			let t21 = t18 & t20;
			{
				let t22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t21, t22, res);
				live = live & !t21;
			}
			let t23: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t18[r], live[r]), t7[r])));
			if any(&t23) {
				let t24 = splat(114688u32);
				let t25 = x4 + t24;
				let t26 = t25 + x6;
				let t27 = splat((x7 as u8) as u32);
				let t28 = words2(t26);
				stj_u8(t23, t27, |j| (x3 as *mut u8).add(t28[j] as usize * 1));
				let t29 = x6;
				x6 = x6 - t23;
			}
		}
		let t30 = t1 & live;
		let t31 = x7;
		x7 = x7.wrapping_add(1u32);
		t1 = t1 & live;
	}
	if any(&live) {
		let t32 = splat(2u32);
		let t33 = clt_r(x6, t32);
		let t34 = live & t33;
		{
			let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t34, t35, res);
			live = live & !t34;
		}
		if any(&live) {
			let t36 = splat(1u32);
			x8 = R(core::array::from_fn(|r| vshlq_u32(t36[r], vreinterpretq_s32_u32(vandq_u32(x6[r], vdupq_n_u32(31))))));
			x9 = 0u32;
			let mut t37 = live;
			loop {
				let t38 = splat(x9);
				let t39 = clt_r(t38, x8);
				t37 = t37 & t39;
				if !any(&t37) { break; }
				let t40 = splat(24u32.wrapping_mul(x9));
				let t41 = x4 + t40;
				let t42 = splat64(18446744073709551615u64);
				let t43 = words2(t41);
				stj_u64(t37, t42, |j| (x3 as *mut u8).add(t43[j] as usize * 1));
				let t44 = t37 & live;
				let t45 = x9;
				x9 = x9.wrapping_add(1u32);
			}
			x10 = x2;
			let t46 = splat64(0u64);
			x11 = t46;
			x12 = splat64(65536u64);
			let t47 = ia2334821b2c44f10(l, lid0, live, x0, x1b, x1i, &mut x10, &mut x11, &mut x12);
			let t48 = !t47;
			let t49 = live & t48;
			{
				let t50 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t49, t50, res);
				live = live & !t49;
			}
			if any(&live) {
				let t51: R<2>;
				let t52 = bits(&live);
				if t52.count_ones() <= 2 {
					let t53 = words2(x4);
					let t54 = words2(x6);
					let t55 = words4(x10);
					let mut t56 = [0u32; 8];
					let mut t57 = t52;
					while t57 != 0 {
						let j = t57.trailing_zeros() as usize;
						t57 &= t57 - 1;
						let t58 = if1cf36945f8fbd4c(l, lid0, splat(u32::MAX), x3, t53[j], t54[j], (t55[8 + j] as u64) << 32 | t55[j] as u64);
						t56[j] = t58;
					}
					t51 = regs2(t56);
				} else {
					t51 = i33edcec6add2c627(l, lid0, live, x3, x4, x6, x10);
				}
				x13 = t51;
				let t59 = splat(24u32);
				let t60 = t59 * x13;
				let t61 = x4 + t60;
				let t62 = words2(t61);
				stj_u64(live, x11, |j| (x3 as *mut u8).add(t62[j] as usize * 1));
				let t63 = t59 * x13;
				let t64 = x4 + t63;
				let t65 = splat(8u32);
				let t66 = t64 + t65;
				let t67 = words2(t66);
				stj_u64(live, x12, |j| (x3 as *mut u8).add(t67[j] as usize * 1));
				let t68 = t59 * x13;
				let t69 = x4 + t68;
				let t70 = splat(16u32);
				let t71 = t69 + t70;
				let t72 = words2(t71);
				stj_u64(live, x10, |j| (x3 as *mut u8).add(t72[j] as usize * 1));
				let t73 = splat(98304u32);
				let t74 = x4 + t73;
				let t75 = splat(4u32);
				let t76 = t75 * x13;
				let t77 = t74 + t76;
				let t78 = splat(4294967295u32);
				let t79 = words2(t77);
				stj_u32(live, t78, |j| (x3 as *mut u8).add(t79[j] as usize * 1));
				x14 = bsl_r(live, x13, x14);
				let mut t80 = live;
				loop {
					let t81 = clt_r(x14, x8);
					t80 = t80 & t81;
					if !any(&t80) { break; }
					let mut t82 = Z2;
					let t83 = t59 * x14;
					x15 = x4 + t83;
					let t84 = ix_on(t80, x15);
					x16 = ld_u64(x3 as *const u8, t84, 1);
					let t85 = eq64(x16, splat64(18446744073709551615u64));
					let t86 = t80 & t85;
					if any(&t86) {
						t82 = t82 | t86;
					}
					let t87: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t80[r], live[r]), t82[r])));
					if any(&t87) {
						let t88 = x15 + t65;
						let t89 = ix_on(t87, t88);
						x17 = ld_u64(x3 as *const u8, t89, 1);
						let t90 = x15 + t70;
						let t91 = ix_on(t87, t90);
						x18 = ld_u64(x3 as *const u8, t91, 1);
						x19 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x20 = 0u32;
						let mut t92 = t87;
						loop {
							let t93 = splat(x20);
							let t94 = clt_r(t93, x6);
							t92 = t92 & t94;
							if !any(&t92) { break; }
							let mut t95 = Z2;
							let t96 = splat(114688u32);
							let t97 = x4 + t96;
							let t98 = splat(x20);
							let t99 = t97 + t98;
							let t100 = ix_on(t92, t99);
							x21 = ld_u8(x3 as *const u8, t100, 1);
							let t101: R<2> = R(core::array::from_fn(|r| vshlq_u32(x14[r], vnegq_s32(vdupq_n_s32((x20 & 31) as i32)))));
							let t102 = t101 & t36;
							let t103 = cne_r(t102, t0);
							let t104: R<2> = lo(x21);
							let t105 = shrv64(x18, t104);
							let t106 = lo(t105) & t36;
							let t107 = ne64(cat_w(t106, Z2), splat64(0u64));
							let t108 = t103 | t107;
							let t109 = t92 & t108;
							if any(&t109) {
								t95 = t95 | t109;
							}
							let t110: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t92[r], live[r]), t95[r])));
							if any(&t110) {
								let t111 = i1f159347d21fb71c(l, lid0, t110, x0, x1b, x1i, x21, x18, &mut x22);
								let t112 = cne_r(t111, t0);
								let t113 = t110 & t112;
								{
									let t114 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
									x19 = bsl_r(t113, t114, x19);
								}
							}
							let t115 = t92 & live;
							let t116 = x20;
							x20 = x20.wrapping_add(1u32);
						}
						x23 = 0u32;
						let mut t117 = t87;
						loop {
							let t118 = splat(x23);
							let t119 = clt_r(t118, x6);
							t117 = t117 & t119;
							if !any(&t117) { break; }
							let mut t120 = Z2;
							let t121 = splat(114688u32);
							let t122 = x4 + t121;
							let t123 = splat(x23);
							let t124 = t122 + t123;
							let t125 = ix_on(t117, t124);
							x24 = ld_u8(x3 as *const u8, t125, 1);
							let t126: R<2> = R(core::array::from_fn(|r| vshlq_u32(x14[r], vnegq_s32(vdupq_n_s32((x23 & 31) as i32)))));
							let t127 = t126 & t36;
							let t128 = cne_r(t127, t0);
							let t129: R<2> = lo(x24);
							let t130 = shrv64(x18, t129);
							let t131 = lo(t130) & t36;
							let t132 = ne64(cat_w(t131, Z2), splat64(0u64));
							let t133 = t128 | t132;
							let t134 = t117 & t133;
							if any(&t134) {
								t120 = t120 | t134;
							}
							let t135: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t117[r], live[r]), t120[r])));
							if any(&t135) {
								let t136 = t135 & x19;
								let mut t137: R<2> = x19;
								if any(&t136) {
									let t138 = i1f159347d21fb71c(l, lid0, t136, x0, x1b, x1i, x24, x18, &mut x25);
									let t139 = ceq_r(t138, t0);
									t137 = bsl_r(t136, t139, t137);
								}
								let t140 = t135 & t137;
								if any(&t140) {
									t120 = t120 | t140;
								}
								let t141: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t135[r], live[r]), t120[r])));
								if any(&t141) {
									let t142 = i384283cb34d53c4d(l, lid0, t141, x0, x1b, x1i, x24, x18);
									let t143 = iota(0u32);
									let t144 = ix_on(t141, t143);
									let t145 = ld_u32((t142.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t144, 40);
									let t146 = ceq_r(t145, t0);
									let t147 = t141 & t146;
									{
										let t148 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
										res = bsl_r(t147, t148, res);
										live = live & !t147;
									}
									let t149: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t141[r], live[r]), t120[r])));
									if any(&t149) {
										let t150: R<4>;
										let t151 = bits(&t149);
										if t151.count_ones() <= 2 {
											let t152 = words4(x16);
											let t153 = words4(x17);
											let mut t154 = [0u32; 16];
											let mut t155 = t151;
											while t155 != 0 {
												let j = t155.trailing_zeros() as usize;
												t155 &= t155 - 1;
												let t156: *const u8 = ((t142.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
												let t157 = i42c3ac24f4c346d6(l, lid0, splat(u32::MAX), t156, (t152[8 + j] as u64) << 32 | t152[j] as u64, (t153[8 + j] as u64) << 32 | t153[j] as u64);
												let t158: u64 = t157;
												t154[j] = t158 as u32;
												t154[8 + j] = (t158 >> 32) as u32;
											}
											t150 = regs4(t154);
										} else {
											t150 = ie2c832c858e9e525(l, lid0, t149, t142.as_ptr() as *const u8, 0u32, x16, x17);
										}
										x27 = t150;
										let t159 = ix_on(t149, t143);
										let t160 = ld_u64((t142.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t159, 40);
										let t161: R<4>;
										let t162 = bits(&t149);
										if t162.count_ones() <= 2 {
											let t163 = words4(x17);
											let t164 = words4(t160);
											let mut t165 = [0u32; 16];
											let mut t166 = t162;
											while t166 != 0 {
												let j = t166.trailing_zeros() as usize;
												t166 &= t166 - 1;
												let t167 = i99c9379ce0cd9f77(l, lid0, splat(u32::MAX), (t163[8 + j] as u64) << 32 | t163[j] as u64, (t164[8 + j] as u64) << 32 | t164[j] as u64);
												let t168: u64 = t167;
												t165[j] = t168 as u32;
												t165[8 + j] = (t168 >> 32) as u32;
											}
											t161 = regs4(t165);
										} else {
											t161 = i616d0a8b86b7a04e(l, lid0, t149, x17, t160);
										}
										x28 = t161;
										let t169: R<2> = lo(x24);
										let t170 = shlv64(splat64(1u64), t169);
										x29 = x18 | t170;
										let t171 = ia2334821b2c44f10(l, lid0, t149, x0, x1b, x1i, &mut x29, &mut x27, &mut x28);
										let t172 = !t171;
										let t173 = t149 & t172;
										{
											let t174 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											res = bsl_r(t173, t174, res);
											live = live & !t173;
										}
										let t175: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t149[r], live[r]), t120[r])));
										if any(&t175) {
											let t176: R<2>;
											let t177 = bits(&t175);
											if t177.count_ones() <= 2 {
												let t178 = words2(x4);
												let t179 = words2(x6);
												let t180 = words4(x29);
												let mut t181 = [0u32; 8];
												let mut t182 = t177;
												while t182 != 0 {
													let j = t182.trailing_zeros() as usize;
													t182 &= t182 - 1;
													let t183 = if1cf36945f8fbd4c(l, lid0, splat(u32::MAX), x3, t178[j], t179[j], (t180[8 + j] as u64) << 32 | t180[j] as u64);
													t181[j] = t183;
												}
												t176 = regs2(t181);
											} else {
												t176 = i33edcec6add2c627(l, lid0, t175, x3, x4, x6, x29);
											}
											x30 = t176;
											let t184 = t59 * x30;
											x31 = x4 + t184;
											let t185 = ix_on(t175, x31);
											let t186 = ld_u64(x3 as *const u8, t185, 1);
											let t187 = lt64(x27, t186);
											let t188 = t175 & t187;
											{
												let t189 = words2(x31);
												stj_u64(t188, x27, |j| (x3 as *mut u8).add(t189[j] as usize * 1));
												let t190 = x31 + t65;
												let t191 = words2(t190);
												stj_u64(t188, x28, |j| (x3 as *mut u8).add(t191[j] as usize * 1));
												let t192 = x31 + t70;
												let t193 = words2(t192);
												stj_u64(t188, x29, |j| (x3 as *mut u8).add(t193[j] as usize * 1));
												let t194 = splat(x23.wrapping_shl(16u32 as u32));
												let t195 = x14 | t194;
												let t196 = x4 + t73;
												let t197 = t75 * x30;
												let t198 = t196 + t197;
												let t199 = words2(t198);
												stj_u32(t188, t195, |j| (x3 as *mut u8).add(t199[j] as usize * 1));
											}
										}
									}
								}
							}
							let t200 = t117 & live;
							let t201 = x23;
							x23 = x23.wrapping_add(1u32);
							t117 = t117 & live;
						}
					}
					let t202 = t80 & live;
					let t203 = x14;
					x14 = x14 - t202;
					t80 = t80 & live;
				}
				if any(&live) {
					x32 = x8 - t36;
					let t204 = t59 * x32;
					let t205 = x4 + t204;
					let t206 = ix_on(live, t205);
					let t207 = ld_u64(x3 as *const u8, t206, 1);
					let t208 = eq64(t207, splat64(18446744073709551615u64));
					let t209 = live & t208;
					{
						let t210 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t209, t210, res);
						live = live & !t209;
					}
					if any(&live) {
						x33 = bsl_r(live, t0, x33);
						x34 = bsl_r(live, x32, x34);
						let mut t211 = live;
						loop {
							let t212 = bits(&t211);
							if t212.count_ones() <= 2 {
								let mut t213 = t212;
								while t213 != 0 {
									let j = t213.trailing_zeros() as usize;
									t213 &= t213 - 1;
									let t214 = words2(x4);
									let mut x4_j: u32 = t214[j];
									let t215 = words2(x33);
									let mut x33_j: u32 = t215[j];
									let t216 = words2(x34);
									let mut x34_j: u32 = t216[j];
									loop {
										if !((x3.wrapping_add((x4_j.wrapping_add(98304u32).wrapping_add(4u32.wrapping_mul(x34_j)) as u64) as usize) as *const u32).read_unaligned() != 4294967295u32) { break; }
										let t217 = x33_j;
										x33_j = x33_j.wrapping_add(1u32);
										x34_j = (x3.wrapping_add((x4_j.wrapping_add(98304u32).wrapping_add(4u32.wrapping_mul(x34_j)) as u64) as usize) as *const u32).read_unaligned() & 65535u32;
									}
									let mut t218 = words2(x33);
									t218[j] = x33_j as u32;
									x33 = regs2(t218);
									let mut t219 = words2(x34);
									t219[j] = x34_j as u32;
									x34 = regs2(t219);
								}
								break;
							}
							let t220 = x4 + t73;
							let t221 = t75 * x34;
							let t222 = t220 + t221;
							let t223 = ix_on(t211, t222);
							let t224 = ld_u32(x3 as *const u8, t223, 1);
							let t225 = cne_r(t224, t78);
							t211 = t211 & t225;
							if !any(&t211) { break; }
							let t226 = x33;
							x33 = x33 - t211;
							let t227 = t211 & live;
							if any(&t227) {
								let t228 = x4 + t73;
								let t229 = t75 * x34;
								let t230 = t228 + t229;
								let t231 = ix_on(t227, t230);
								let t232 = ld_u32(x3 as *const u8, t231, 1);
								let t233 = splat(65535u32);
								x34 = t232 & t233;
							}
						}
						x35 = bsl_w(live, t46, x35);
						x36 = bsl_r(live, x33, x36);
						x37 = bsl_r(live, x32, x37);
						let mut t234 = live;
						loop {
							let t235 = x4 + t73;
							let t236 = t75 * x37;
							let t237 = t235 + t236;
							let t238 = ix_on(t234, t237);
							let t239 = ld_u32(x3 as *const u8, t238, 1);
							let t240 = cne_r(t239, t78);
							t234 = t234 & t240;
							if !any(&t234) { break; }
							let t241 = splat(114688u32);
							let t242 = x4 + t241;
							let t243 = x4 + t73;
							let t244 = t75 * x37;
							let t245 = t243 + t244;
							let t246 = ix_on(t234, t245);
							let t247 = ld_u32(x3 as *const u8, t246, 1);
							let t248: R<2> = R(core::array::from_fn(|r| vshlq_u32(t247[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
							let t249 = t242 + t248;
							let t250 = ix_on(t234, t249);
							x38 = ld_u8(x3 as *const u8, t250, 1);
							let t251 = x36 - t36;
							let t252 = x36;
							x36 = t251;
							let t253: R<2> = R(core::array::from_fn(|r| vandq_u32(x38[r], vdupq_n_u32(255))));
							let t254 = iota(x1i);
							let t255 = ix_on(t234, t254);
							let t256 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t255, 56);
							let t257 = t256 + t59;
							let t258 = t257 + x36;
							let t259 = words2(t258);
							stj_u8(t234, t253, |j| (x5 as *mut u8).add(t259[j] as usize * 1));
							let t260: R<2> = lo(x38);
							let t261 = shlv64(splat64(1u64), t260);
							let t262 = x35 | t261;
							x35 = bsl_w(t234, t262, x35);
							let t263 = t234 & live;
							if any(&t263) {
								let t264 = x4 + t73;
								let t265 = t75 * x37;
								let t266 = t264 + t265;
								let t267 = ix_on(t263, t266);
								let t268 = ld_u32(x3 as *const u8, t267, 1);
								let t269 = splat(65535u32);
								x37 = t268 & t269;
							}
						}
						x39 = bsl_r(live, x33, x39);
						x40 = 0u32;
						loop {
							if !(x40 < 64u32) { break; }
							let t270 = shr64(x35, (x40 as u64) as u32);
							let t271 = lo(t270) & t36;
							let t272 = eq64(cat_w(t271, Z2), splat64(0u64));
							let t273 = live & t272;
							if any(&t273) {
								let t274 = iota(x1i);
								let t275 = ix_on(t273, t274);
								let t276 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t275, 56);
								let t277 = t276 + t59;
								let t278 = t277 + x39;
								let t279 = splat((x40 as u8) as u32);
								let t280 = words2(t278);
								stj_u8(t273, t279, |j| (x5 as *mut u8).add(t280[j] as usize * 1));
								let t281 = x39;
								x39 = x39 - t273;
							}
							let t282 = x40;
							x40 = x40.wrapping_add(1u32);
						}
						let t283 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(live, t283, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `gone_rel`.
#[inline]
pub(super) unsafe fn ieae8c45a690e4b58(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(352usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `scan_item`.
pub(super) unsafe fn ieaf227dc20db10f3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<2>, mut x4: R<2>) -> [[u8; 32]; 8] {
	let mut x12 = [[0u8; 56]; 8];
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x5_26: u16 = 0;
	let [mut x8, mut x9, mut x10, mut x11, mut x5_0, mut x5_4, mut x5_8, mut x5_12, mut x5_16, mut x5_20, mut x5_24, mut x5_25, mut x5_28] = [Z2; 13];
	let mut live = k;
	let mut res: [[u8; 32]; 8] = [[0u8; 32]; 8];
	if !any(&live) { return res; }
	x5_24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	x5_25 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	let t0 = splat(4294967295u32);
	x5_28 = t0;
	let t1 = clt_r(x4, x3);
	let t2 = live & t1;
	if any(&t2) {
		let t3 = i2e3e7e94b9cf091a(l, lid0, t2, (x0.wrapping_add(24usize) as *const *const u8).read_unaligned(), x4);
		let t4 = iota(0u32);
		let t5 = ix_on(t2, t4);
		let t6 = ld_u32((t3.as_ptr() as *const u8) as *const u8, t5, 24);
		x5_0 = bsl_r(t2, t6, x5_0);
		let t7 = ix_on(t2, t4);
		let t8 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(4) as *const u8, t7, 24);
		x5_4 = bsl_r(t2, t8, x5_4);
		let t9 = ix_on(t2, t4);
		let t10 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 24);
		x5_8 = bsl_r(t2, t10, x5_8);
		let t11 = ix_on(t2, t4);
		let t12 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(12) as *const u8, t11, 24);
		x5_12 = bsl_r(t2, t12, x5_12);
		let t13 = ix_on(t2, t4);
		let t14 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(16) as *const u8, t13, 24);
		x5_16 = bsl_r(t2, t14, x5_16);
		let t15 = ix_on(t2, t4);
		let t16 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(20) as *const u8, t15, 24);
		x5_20 = bsl_r(t2, t16, x5_20);
		let mut t17 = [[0u8; 32]; 8];
		let t18 = words2(x5_0);
		let t19 = words2(x5_4);
		let t20 = words2(x5_8);
		let t21 = words2(x5_12);
		let t22 = words2(x5_16);
		let t23 = words2(x5_20);
		let t24 = words2(x5_24);
		let t25 = words2(x5_25);
		let t26 = words2(x5_28);
		for j in 0..8 { (t17[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t18[j]); (t17[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t19[j]); (t17[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t20[j]); (t17[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t21[j]); (t17[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t22[j]); (t17[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t23[j]); (t17[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t24[j] != 0); (t17[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t25[j] != 0); (t17[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x5_26); (t17[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t26[j]); }
		let t27 = words2(t2);
		for j in 0..8 { if t27[j] != 0 { res[j] = (((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
		live = live & !t2;
	}
	if any(&live) {
		x4 = x4 - x3;
		x6 = (x2.wrapping_add(320usize) as *const u32).read_unaligned();
		x7 = (x2.wrapping_add(324usize) as *const u32).read_unaligned();
		let t28 = Z2;
		let t29 = ceq_r(x4, t28);
		let t30 = live & t29;
		if any(&t30) {
			let t31 = i3fe142b93d45fd0e(l, lid0, t30, x2, 328u32, 328u32.wrapping_add(x6));
			let t32 = splat((t31.as_ptr() as *const u32).read_unaligned());
			x5_0 = bsl_r(t30, t32, x5_0);
			let t33 = splat((t31.as_ptr().wrapping_add(4) as *const u32).read_unaligned());
			x5_4 = bsl_r(t30, t33, x5_4);
			let t34 = splat((t31.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
			x5_8 = bsl_r(t30, t34, x5_8);
			let t35 = splat((t31.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
			x5_12 = bsl_r(t30, t35, x5_12);
			let t36 = splat((t31.as_ptr().wrapping_add(16) as *const u32).read_unaligned());
			x5_16 = bsl_r(t30, t36, x5_16);
			let t37 = splat((t31.as_ptr().wrapping_add(20) as *const u32).read_unaligned());
			x5_20 = bsl_r(t30, t37, x5_20);
			let t38 = splat(320u32);
			x5_28 = bsl_r(t30, t38, x5_28);
			let mut t39 = [[0u8; 32]; 8];
			let t40 = words2(x5_0);
			let t41 = words2(x5_4);
			let t42 = words2(x5_8);
			let t43 = words2(x5_12);
			let t44 = words2(x5_16);
			let t45 = words2(x5_20);
			let t46 = words2(x5_24);
			let t47 = words2(x5_25);
			let t48 = words2(x5_28);
			for j in 0..8 { (t39[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t40[j]); (t39[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t41[j]); (t39[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t42[j]); (t39[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t43[j]); (t39[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t44[j]); (t39[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t45[j]); (t39[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t46[j] != 0); (t39[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t47[j] != 0); (t39[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x5_26); (t39[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t48[j]); }
			let t49 = words2(t30);
			for j in 0..8 { if t49[j] != 0 { res[j] = (((t39.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
			live = live & !t30;
		}
		if any(&live) {
			let t50 = splat(1u32);
			let t51 = ceq_r(x4, t50);
			let t52 = live & t51;
			if any(&t52) {
				let t53 = i3fe142b93d45fd0e(l, lid0, t52, x2, 328u32.wrapping_add(x6), 328u32.wrapping_add(x6).wrapping_add(x7));
				let t54 = splat((t53.as_ptr() as *const u32).read_unaligned());
				x5_0 = bsl_r(t52, t54, x5_0);
				let t55 = splat((t53.as_ptr().wrapping_add(4) as *const u32).read_unaligned());
				x5_4 = bsl_r(t52, t55, x5_4);
				let t56 = splat((t53.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
				x5_8 = bsl_r(t52, t56, x5_8);
				let t57 = splat((t53.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
				x5_12 = bsl_r(t52, t57, x5_12);
				let t58 = splat((t53.as_ptr().wrapping_add(16) as *const u32).read_unaligned());
				x5_16 = bsl_r(t52, t58, x5_16);
				let t59 = splat((t53.as_ptr().wrapping_add(20) as *const u32).read_unaligned());
				x5_20 = bsl_r(t52, t59, x5_20);
				let t60 = splat(324u32);
				x5_28 = bsl_r(t52, t60, x5_28);
				let mut t61 = [[0u8; 32]; 8];
				let t62 = words2(x5_0);
				let t63 = words2(x5_4);
				let t64 = words2(x5_8);
				let t65 = words2(x5_12);
				let t66 = words2(x5_16);
				let t67 = words2(x5_20);
				let t68 = words2(x5_24);
				let t69 = words2(x5_25);
				let t70 = words2(x5_28);
				for j in 0..8 { (t61[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t62[j]); (t61[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t63[j]); (t61[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t64[j]); (t61[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t65[j]); (t61[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t66[j]); (t61[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t67[j]); (t61[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t68[j] != 0); (t61[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t69[j] != 0); (t61[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x5_26); (t61[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t70[j]); }
				let t71 = words2(t52);
				for j in 0..8 { if t71[j] != 0 { res[j] = (((t61.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
				live = live & !t52;
			}
			if any(&live) {
				let t72 = splat(2u32);
				let t73 = x4 - t72;
				x8 = R(core::array::from_fn(|r| vshlq_u32(t73[r], vdupq_n_s32(-1))));
				let t74: R<4>;
				let t75 = bits(&live);
				if t75.count_ones() <= 2 {
					let t76 = words2(x8);
					let mut t77 = [0u32; 16];
					let mut t78 = t75;
					while t78 != 0 {
						let j = t78.trailing_zeros() as usize;
						t78 &= t78 - 1;
						let t79 = i615bbdcd81715c06(l, lid0, splat(u32::MAX), x0, t76[j]);
						let t80: u64 = t79;
						t77[j] = t80 as u32;
						t77[8 + j] = (t80 >> 32) as u32;
					}
					t74 = regs4(t77);
				} else {
					let t81 = splat64(x0 as usize as u64);
					t74 = icfb064eb423a1332(l, lid0, live, t81, x8);
				}
				x9 = lo(t74);
				let t82 = x4 - t72;
				let t83: R<2> = R(core::array::from_fn(|r| vandq_u32(t82[r], vdupq_n_u32(1u32))));
				let t84 = splat(4u32);
				let t85 = t84 * t83;
				let t86 = x9 + t85;
				let t87 = ix_on(live, t86);
				x10 = ld_u32(x1 as *const u8, t87, 1);
				let t88 = x4 - t72;
				let t89: R<2> = R(core::array::from_fn(|r| vandq_u32(t88[r], vdupq_n_u32(1u32))));
				x11 = ceq_r(t89, t50);
				let mut t90 = Z2;
				let t91 = live & x11;
				let t92 = live & !x11;
				{
					t90 = bsl_r(t91, t84, t90);
				}
				{
					t90 = bsl_r(t92, t28, t90);
				}
				x5_28 = x9 + t90;
				let mut t93 = Z2;
				let t94 = live & x11;
				let t95 = live & !x11;
				{
					let t96 = ceq_r(x10, t0);
					let t97: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t96[r])));
					t93 = bsl_r(t94, t97, t93);
				}
				{
					let t98 = ceq_r(x10, t0);
					let t99 = splat(4294967294u32);
					let t100 = ceq_r(x10, t99);
					let t101 = t98 | t100;
					let t102: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t101[r])));
					t93 = bsl_r(t95, t102, t93);
				}
				x5_24 = tst_r(t93, t93);
				let t103 = !x5_24;
				let t104 = live & t103;
				if any(&t104) {
					let t105 = i3fe142b93d45fd0e(l, lid0, t104, x1, 0u32, 0u32);
					let t106 = splat((t105.as_ptr() as *const u32).read_unaligned());
					x5_0 = bsl_r(t104, t106, x5_0);
					let t107 = splat((t105.as_ptr().wrapping_add(4) as *const u32).read_unaligned());
					x5_4 = bsl_r(t104, t107, x5_4);
					let t108 = splat((t105.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
					x5_8 = bsl_r(t104, t108, x5_8);
					let t109 = splat((t105.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
					x5_12 = bsl_r(t104, t109, x5_12);
					let t110 = splat((t105.as_ptr().wrapping_add(16) as *const u32).read_unaligned());
					x5_16 = bsl_r(t104, t110, x5_16);
					let t111 = splat((t105.as_ptr().wrapping_add(20) as *const u32).read_unaligned());
					x5_20 = bsl_r(t104, t111, x5_20);
					let mut t112 = [[0u8; 32]; 8];
					let t113 = words2(x5_0);
					let t114 = words2(x5_4);
					let t115 = words2(x5_8);
					let t116 = words2(x5_12);
					let t117 = words2(x5_16);
					let t118 = words2(x5_20);
					let t119 = words2(x5_24);
					let t120 = words2(x5_25);
					let t121 = words2(x5_28);
					for j in 0..8 { (t112[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t113[j]); (t112[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t114[j]); (t112[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t115[j]); (t112[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t116[j]); (t112[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t117[j]); (t112[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t118[j]); (t112[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t119[j] != 0); (t112[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t120[j] != 0); (t112[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x5_26); (t112[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t121[j]); }
					let t122 = words2(t104);
					for j in 0..8 { if t122[j] != 0 { res[j] = (((t112.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
					live = live & !t104;
				}
				if any(&live) {
					let t123 = i67fda9d9118b5184(l, lid0, live, x0, x8);
					let t124 = words2(live);
					for j in 0..8 { if t124[j] != 0 { core::ptr::copy(((t123.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)), ((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *mut u8, 56); } }
					let mut t125 = Z2;
					let t126 = live & x11;
					let t127 = live & !x11;
					if any(&t126) {
						let t128 = iota(0u32);
						let t129 = ix_on(t126, t128);
						let t130 = ld_u8((x12.as_mut_ptr() as *const u8).wrapping_add(50u64 as usize) as *const u8, t129, 56);
						t125 = bsl_r(t126, t130, t125);
					}
					if any(&t127) {
						let t131 = iota(0u32);
						let t132 = ix_on(t127, t131);
						let t133 = ld_u8((x12.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t132, 56);
						t125 = bsl_r(t127, t133, t125);
					}
					x5_24 = tst_r(t125, t125);
					let t134 = ceq_r(x10, t0);
					x5_25 = x11 | t134;
					let mut t135 = Z4;
					let t136 = live & x11;
					let t137 = live & !x11;
					{
						let t138 = iota(0u32);
						let t139: R<2> = R(core::array::from_fn(|r| vmulq_u32(t138[r], vdupq_n_u32(56))));
						let t140: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t138[r], vdupq_n_u32(56))));
						let t141 = cat_w(lo(t139), lo(t140));
						let t142 = splat64((x12.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t141;
						let t143 = cat_w(lo(t142), hi(t142));
						t135 = bsl_w(t136, t143, t135);
					}
					{
						let t144 = iota(0u32);
						let t145: R<2> = R(core::array::from_fn(|r| vmulq_u32(t144[r], vdupq_n_u32(56))));
						let t146: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t144[r], vdupq_n_u32(56))));
						let t147 = cat_w(lo(t145), lo(t146));
						let t148 = splat64((x12.as_mut_ptr() as *const u8) as usize as u64) + t147;
						let t149 = cat_w(lo(t148), hi(t148));
						t135 = bsl_w(t137, t149, t135);
					}
					x5_0 = lda_u32(t135, live);
					let t150 = t135 + splat64(4u64);
					x5_4 = lda_u32(t150, live);
					let t151 = t135 + splat64(8u64);
					x5_8 = lda_u32(t151, live);
					let t152 = t135 + splat64(12u64);
					x5_12 = lda_u32(t152, live);
					let t153 = t135 + splat64(16u64);
					x5_16 = lda_u32(t153, live);
					let t154 = t135 + splat64(20u64);
					x5_20 = lda_u32(t154, live);
					let mut t155 = [[0u8; 32]; 8];
					let t156 = words2(x5_0);
					let t157 = words2(x5_4);
					let t158 = words2(x5_8);
					let t159 = words2(x5_12);
					let t160 = words2(x5_16);
					let t161 = words2(x5_20);
					let t162 = words2(x5_24);
					let t163 = words2(x5_25);
					let t164 = words2(x5_28);
					for j in 0..8 { (t155[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t156[j]); (t155[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t157[j]); (t155[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t158[j]); (t155[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t159[j]); (t155[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t160[j]); (t155[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t161[j]); (t155[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t162[j] != 0); (t155[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t163[j] != 0); (t155[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x5_26); (t155[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t164[j]); }
					let t165 = words2(live);
					for j in 0..8 { if t165[j] != 0 { res[j] = (((t155.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `wv_run_bound`.
pub(super) unsafe fn ieb270f7b3abe231a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x7] = [Z2; 4];
	let mut x6 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ie81b143e3568787d(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
	let t1 = live & t0;
	{
		let t2 = Z2;
		res = bsl_r(t1, t2, res);
		live = live & !t1;
	}
	if any(&live) {
		let t3 = Z2;
		x3 = t3;
		x4 = i72ca12f30403d7eb(l, lid0, live, x0b, x0i, x1, x2, &mut x3);
		x5 = t3;
		let t4 = splat(4294967295u32);
		let t5 = ceq_r(x4, t4);
		let t6 = live & t5;
		{
			res = bsl_r(t6, t3, res);
			live = live & !t6;
		}
		if any(&live) {
			let t7 = iota(x0i);
			let t8 = ix_on(live, t7);
			let t9 = ld_u64(x0b as *const u8, t8, 88);
			let t10: R<4>;
			let t11 = bits(&live);
			if t11.count_ones() <= 2 {
				let t12 = words4(t9);
				let t13 = words2(x2);
				let mut t14 = [0u32; 16];
				let mut t15 = t11;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t17 = i1ad727a5708afe63(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t16, t13[j]);
					let t18: u64 = t17 as usize as u64;
					t14[j] = t18 as u32;
					t14[8 + j] = (t18 >> 32) as u32;
				}
				t10 = regs4(t14);
			} else {
				t10 = ie66122626463e28e(l, lid0, live, t9, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x6 = t10;
			let t19 = addrs_w(x6, live);
			let t20 = ix_on(live, t7);
			let t21 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t20, 88);
			let t22: R<2> = lo(x4);
			let t23 = t21 + cat_w(t22, Z2);
			x7 = lda_u32(t23, live);
			let mut t24 = live;
			loop {
				let t25 = cne_r(x7, t3);
				t24 = t24 & t25;
				if !any(&t24) { break; }
				let t26 = splat(1u32);
				let t27 = x7 - t26;
				let t28 = i3b1e29f55a9ecd58(l, lid0, t24, x0b, x0i, x1, x6, t27);
				let t29 = t24 & t28;
				{
					let t30 = x5;
					x5 = x5 - t29;
				}
				let t31 = t24 & live;
				if any(&t31) {
					let t32 = ix_on(t31, t7);
					let t33 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t32, 88);
					let t34 = x7 - t26;
					let t35 = splat(4u32);
					let t36 = t35 * t34;
					let t37 = x3 + t36;
					let t38: R<2> = lo(t37);
					let t39 = t33 + cat_w(t38, Z2);
					x7 = lda_u32(t39, t31);
				}
			}
			res = bsl_r(live, x5, res);
			live = live & !live;
		}
	}
	res
}

/// `rel_continue_far`.
pub(super) unsafe fn ieb6d1902bf2cca7e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: u32, x3: u32, x4: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1 = x1 + t0;
	let t2 = splat(x4);
	let t3 = words2(t1);
	stj_u32(live, t2, |j| (x0 as *mut u8).add(t3[j] as usize * 1));
	let t4 = splat(208u32);
	let t5 = x1 + t4;
	let t6 = splat(x2);
	let t7 = words2(t5);
	stj_u32(live, t6, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
	let t8 = splat(144u32);
	let t9 = x1 + t8;
	let t10 = splat64((x3 as i64) as u64);
	let t11 = words2(t9);
	stj_u64(live, t10, |j| (x0 as *mut u8).add(t11[j] as usize * 1));
	let t12 = splat(4u32);
	let t13 = x1 + t12;
	let t14 = ix_on(live, t13);
	let t15 = ld_u32(x0 as *const u8, t14, 1);
	let t16 = splat(82u32);
	let t17 = t15 | t16;
	let t18 = words2(t13);
	stj_u32(live, t17, |j| (x0 as *mut u8).add(t18[j] as usize * 1));
}

/// `shape_ix_key`.
pub(super) unsafe fn ieb7c7d5648b11926(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: R<4>) -> R<2> {
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = 64u32.wrapping_add(x1.wrapping_mul(16u32));
	let t0 = x0 + splat64(x3.wrapping_add(4u32) as u64);
	x4 = lda_u32(t0, live);
	x5 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x5);
		let t3 = clt_r(t2, x4);
		t1 = t1 & t3;
		if !any(&t1) { break; }
		let t4 = x0 + splat64(x3.wrapping_add(8u32).wrapping_add(x5) as u64);
		let t5 = lda_u8(t4, t1);
		let t6 = x2 + splat64((x5 as u64).wrapping_mul(4u64));
		sta_u32(t6, t1, t5);
		let t7 = t1 & live;
		let t8 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `phase_ixhash`.
pub(super) unsafe fn iec45a8792d58cf15(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: u32) {
	let mut x4 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t1, 312);
	let t3 = iota(x3);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t4x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t4x.as_ptr().add(0)), vld1q_u32(t4x.as_ptr().add(4))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x2b as *const u8, t5, 312);
	let t7 = cge_r(x4, t6);
	let t8 = live & !t7;
	let mut t9: R<2> = t7;
	if any(&t8) {
		let t10: R<2>;
		let t11 = bits(&t8);
		if t11.count_ones() <= 2 {
			let t12 = words2(x4);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i484e05a42db164fa(l, lid0, splat(u32::MAX), x0, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(312)), t12[j]);
				t13[j] = if t15 { u32::MAX } else { 0 };
			}
			t10 = regs2(t13);
		} else {
			t10 = i102e6ccedea24673(l, lid0, t8, x0, x2b, x2i, x4);
		}
		t9 = bsl_r(t8, t10, t9);
	}
	let mut t16 = Z4;
	let t17 = live & t9;
	let t18 = live & !t9;
	{
		let t19 = splat64(0u64);
		t16 = bsl_w(t17, t19, t16);
	}
	if any(&t18) {
		let t20 = ix_on(t18, t0);
		let t21 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t20, 312);
		let mut t22x = [0u32; 8];
		let mut t22y = [0u32; 8];
		for r in 0..2 { vst1q_u32(t22x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t22y.as_mut_ptr().add(4 * r), t21[r]); }
		for j in 0..8 { t22x[j] = (t22x[j] as u32).checked_rem(t22y[j] as u32).unwrap_or(0) as u32; }
		let t23: R<2> = R([vld1q_u32(t22x.as_ptr().add(0)), vld1q_u32(t22x.as_ptr().add(4))]);
		let t24: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(312))));
		let t25: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(312))));
		let t26 = cat_w(lo(t24), lo(t25));
		let t27 = splat64(x2b.wrapping_add(56u64 as usize) as usize as u64) + t26;
		let t28 = cat_w(lo(t27), hi(t27));
		let t29: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x4[r])));
		let t30: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x4[r])));
		let t31 = cat_w(t29, t30);
		let t32 = t28 + t31;
		let t33: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(312))));
		let t34: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(312))));
		let t35 = cat_w(lo(t33), lo(t34));
		let t36 = splat64(x2b.wrapping_add(16u64 as usize) as usize as u64) + t35;
		let t37 = cat_w(lo(t36), hi(t36));
		let t38: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
		let t39: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
		let t40 = cat_w(t38, t39);
		let t41 = t37 + t40;
		let t42 = lda_u32(t41, t18);
		let t43 = i8cf93e21ccf202ec(l, lid0, t18, x2b.wrapping_add(232u64 as usize), x2i, t23, t32, t42);
		t16 = bsl_w(t18, t43, t16);
	}
	let t44 = iota(x1i);
	let t45 = ix_on(live, t44);
	let t46 = ld_u64(x1b as *const u8, t45, 104);
	let t47 = ix_on(live, t44);
	let t48 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t47, 104);
	let t49: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x3.wrapping_mul(8u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
	let t50 = t48 + t49;
	let t51: R<2> = lo(t50);
	let t52 = t46 + cat_w(t51, Z2);
	sta_u64(t52, live, t16);
}

/// `ch_rule_row`.
pub(super) unsafe fn iec62c99b447070c7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = splat(if a0 == 4294967295u32 { u32::MAX } else { 0 });
	if !(((a0) == (4294967295u32))) {
		let t1 = ic456bd3858f50895(l, lid0, live, a1, a0);
		let t2 = splat(t1);
		t0 = cge_r(x1, t2);
	}
	let t3 = live & !t0;
	let mut t4: R<2> = t0;
	if any(&t3) {
		let t5 = splat64(a1 as usize as u64);
		let t6 = splat(a0);
		let t7 = ifb4fe82a4a368ba3(l, lid0, t3, t5, t6, x1);
		let t8 = !t7;
		t4 = bsl_r(t3, t8, t4);
	}
	let t9 = live & t4;
	{
		let t10 = splat(4294967295u32);
		res = bsl_r(t9, t10, res);
		live = live & !t9;
	}
	if any(&live) {
		res = bsl_r(live, x1, res);
		live = live & !live;
	}
	res
}

/// `ch_view_of`.
pub(super) unsafe fn iec951196566f6949(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x3 < 7u32 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2: R<4>;
		let t3 = bits(&t0);
		if t3.count_ones() <= 2 {
			let t4 = words4(x0);
			let mut t5 = [0u32; 16];
			let mut t6 = t3;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), ((t4[8 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8, x3);
				let t8: u64 = t7 as u64;
				t5[j] = t8 as u32;
				t5[8 + j] = (t8 >> 32) as u32;
			}
			t2 = regs4(t5);
		} else {
			t2 = i655228825d41843c(l, lid0, t0, x0, x3);
		}
		let t9 = ne64(t2, splat64(0i64 as u64));
		let t10 = t0 & t9;
		let mut t11: R<2> = t9;
		if any(&t10) {
			let t12: R<4>;
			let t13 = bits(&t10);
			if t13.count_ones() <= 2 {
				let t14 = words4(x0);
				let mut t15 = [0u32; 16];
				let mut t16 = t13;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					let t17 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, x3);
					let t18: u64 = t17 as u64;
					t15[j] = t18 as u32;
					t15[8 + j] = (t18 >> 32) as u32;
				}
				t12 = regs4(t15);
			} else {
				t12 = i655228825d41843c(l, lid0, t10, x0, x3);
			}
			let t19 = eq64(t12, x1);
			t11 = bsl_r(t10, t19, t11);
		}
		let t20 = t0 & t11;
		let mut t21: R<2> = t11;
		if any(&t20) {
			let t22: R<2>;
			let t23 = bits(&t20);
			if t23.count_ones() <= 2 {
				let mut t24 = [0u32; 8];
				let mut t25 = t23;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = i513bcf6c9d7ca284(l, lid0, splat(u32::MAX), x3);
					t24[j] = t26;
				}
				t22 = regs2(t24);
			} else {
				let t27 = i513bcf6c9d7ca284(l, lid0, t20, x3);
				t22 = splat(t27);
			}
			let t28 = ceq_r(t22, x2);
			t21 = bsl_r(t20, t28, t21);
		}
		let t29 = t0 & t21;
		{
			let t30 = splat(x3);
			res = bsl_r(t29, t30, res);
			live = live & !t29;
		}
		let t31 = t0 & live;
		let t32 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t33 = splat(4294967295u32);
		res = bsl_r(live, t33, res);
		live = live & !live;
	}
	res
}

/// `sk_count`.
pub(super) unsafe fn iece433800b9eb6e9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<4>, x4: &mut R<4>) -> R<2> {
	let mut x5 = [[0u8; 24]; 8];
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x11: u64 = 0;
	let mut x16: u64 = 0;
	let mut x18: u64 = 0;
	let mut x6 = Z2;
	let [mut x9, mut x10, mut x12, mut x13, mut x14, mut x15, mut x17, mut x19, mut x20] = [Z4; 9];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1 = words2(t0);
	stj_u64(live, x0, |j| ((x5.as_mut_ptr() as *const u8) as *mut u8).add(t1[j] as usize * 24));
	let t2 = words2(t0);
	stj_u32(live, x1, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t2[j] as usize * 24));
	let t3 = words2(t0);
	stj_u32(live, x2, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize) as *mut u8).add(t3[j] as usize * 24));
	let t4 = splat(if 1i32 != 0 { 1 } else { 0 });
	let t5 = words2(t0);
	stj_u8(live, t4, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t5[j] as usize * 24));
	let t6 = i1553032534d0b7f9(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
	let t7 = splat(1u32);
	let t8 = cne_r(t6, t7);
	let t9 = live & t8;
	{
		let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t9, t10, res);
		live = live & !t9;
	}
	if any(&live) {
		x6 = i1553032534d0b7f9(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
		let t11: R<4>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 16];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t16 = i5ad7abb50c6bcaf2(l, lid0, t15);
				let t17: u64 = t16;
				t13[j] = t17 as u32;
				t13[8 + j] = (t17 >> 32) as u32;
			}
			t11 = regs4(t13);
		} else {
			t11 = i08719beb2fe0c168(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = 0u32;
		loop {
			if !(x7 < 256u32) { break; }
			let t18 = i1553032534d0b7f9(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
			let t19 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		x8 = 0u32;
		loop {
			if !(x8 < 256u32) { break; }
			let t20: R<4>;
			let t21 = bits(&live);
			if t21.count_ones() <= 2 {
				let mut t22 = [0u32; 16];
				let mut t23 = t21;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
					let t25 = i5ad7abb50c6bcaf2(l, lid0, t24);
					let t26: u64 = t25;
					t22[j] = t26 as u32;
					t22[8 + j] = (t26 >> 32) as u32;
				}
				t20 = regs4(t22);
			} else {
				t20 = i08719beb2fe0c168(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
			}
			let t27 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t28: R<4>;
		let t29 = bits(&live);
		if t29.count_ones() <= 2 {
			let mut t30 = [0u32; 16];
			let mut t31 = t29;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t33 = i5ad7abb50c6bcaf2(l, lid0, t32);
				let t34: u64 = t33;
				t30[j] = t34 as u32;
				t30[8 + j] = (t34 >> 32) as u32;
			}
			t28 = regs4(t30);
		} else {
			t28 = i08719beb2fe0c168(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
		}
		x9 = t28;
		let t35 = splat64(0u64);
		x10 = t35;
		let t36 = ix_on(live, t0);
		let t37 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t36, 24);
		let t38: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t37[r])));
		let t39 = live & t38;
		{
			let t40 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t39, t40, res);
			live = live & !t39;
		}
		if any(&live) {
			let t41 = Z2;
			let t42 = ceq_r(x6, t41);
			let t43 = live & t42;
			if any(&t43) {
				x11 = 0u64;
				let mut t44 = t43;
				loop {
					let t45 = lt64(splat64(x11), x9);
					let t46 = ix_on(t44, t0);
					let t47 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t46, 24);
					let t48 = tst_r(t47, t47);
					let t49 = t45 & t48;
					t44 = t44 & t49;
					if !any(&t44) { break; }
					let t50: R<4>;
					let t51 = bits(&t44);
					if t51.count_ones() <= 2 {
						let mut t52 = [0u32; 16];
						let mut t53 = t51;
						while t53 != 0 {
							let j = t53.trailing_zeros() as usize;
							t53 &= t53 - 1;
							let t54: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
							let t55 = i5ad7abb50c6bcaf2(l, lid0, t54);
							let t56: u64 = t55;
							t52[j] = t56 as u32;
							t52[8 + j] = (t56 >> 32) as u32;
						}
						t50 = regs4(t52);
					} else {
						t50 = i08719beb2fe0c168(l, lid0, t44, x5.as_mut_ptr() as *const u8, 0u32);
					}
					let t57: R<4>;
					let t58 = bits(&t44);
					if t58.count_ones() <= 2 {
						let t59 = words4(t50);
						let mut t60 = [0u32; 16];
						let mut t61 = t58;
						while t61 != 0 {
							let j = t61.trailing_zeros() as usize;
							t61 &= t61 - 1;
							let t62 = id27ebf0e7ff51748(l, lid0, splat(u32::MAX), (t59[8 + j] as u64) << 32 | t59[j] as u64);
							let t63: u64 = t62 as u64;
							t60[j] = t63 as u32;
							t60[8 + j] = (t63 >> 32) as u32;
						}
						t57 = regs4(t60);
					} else {
						t57 = icd685fd906a1fa87(l, lid0, t44, t50);
					}
					x12 = t57;
					let t64: R<4>;
					let t65 = bits(&t44);
					if t65.count_ones() <= 2 {
						let mut t66 = [0u32; 16];
						let mut t67 = t65;
						while t67 != 0 {
							let j = t67.trailing_zeros() as usize;
							t67 &= t67 - 1;
							let t68: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
							let t69 = i5ad7abb50c6bcaf2(l, lid0, t68);
							let t70: u64 = t69;
							t66[j] = t70 as u32;
							t66[8 + j] = (t70 >> 32) as u32;
						}
						t64 = regs4(t66);
					} else {
						t64 = i08719beb2fe0c168(l, lid0, t44, x5.as_mut_ptr() as *const u8, 0u32);
					}
					x13 = t64;
					let t71 = eq64(x12, x3);
					let t72 = t44 & t71;
					{
						x10 = bsl_w(t72, x13, x10);
					}
					let t73 = t44 & live;
					let t74 = x11;
					x11 = x11.wrapping_add(1u64);
				}
			}
			let t75 = live & !t42;
			if any(&t75) {
				let t76 = ceq_r(x6, t7);
				let t77 = t75 & t76;
				if any(&t77) {
					let t78: R<4>;
					let t79 = bits(&t77);
					if t79.count_ones() <= 2 {
						let mut t80 = [0u32; 16];
						let mut t81 = t79;
						while t81 != 0 {
							let j = t81.trailing_zeros() as usize;
							t81 &= t81 - 1;
							let t82: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
							let t83 = i5ad7abb50c6bcaf2(l, lid0, t82);
							let t84: u64 = t83;
							t80[j] = t84 as u32;
							t80[8 + j] = (t84 >> 32) as u32;
						}
						t78 = regs4(t80);
					} else {
						t78 = i08719beb2fe0c168(l, lid0, t77, x5.as_mut_ptr() as *const u8, 0u32);
					}
					let t85: R<4>;
					let t86 = bits(&t77);
					if t86.count_ones() <= 2 {
						let t87 = words4(t78);
						let mut t88 = [0u32; 16];
						let mut t89 = t86;
						while t89 != 0 {
							let j = t89.trailing_zeros() as usize;
							t89 &= t89 - 1;
							let t90 = id27ebf0e7ff51748(l, lid0, splat(u32::MAX), (t87[8 + j] as u64) << 32 | t87[j] as u64);
							let t91: u64 = t90 as u64;
							t88[j] = t91 as u32;
							t88[8 + j] = (t91 >> 32) as u32;
						}
						t85 = regs4(t88);
					} else {
						t85 = icd685fd906a1fa87(l, lid0, t77, t78);
					}
					x14 = t85;
					x15 = t35;
					x16 = 0u64;
					let mut t92 = t77;
					loop {
						let t93 = lt64(splat64(x16), x9);
						let t94 = ix_on(t92, t0);
						let t95 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t94, 24);
						let t96 = tst_r(t95, t95);
						let t97 = t93 & t96;
						t92 = t92 & t97;
						if !any(&t92) { break; }
						let t98: R<4>;
						let t99 = bits(&t92);
						if t99.count_ones() <= 2 {
							let mut t100 = [0u32; 16];
							let mut t101 = t99;
							while t101 != 0 {
								let j = t101.trailing_zeros() as usize;
								t101 &= t101 - 1;
								let t102: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
								let t103 = i5ad7abb50c6bcaf2(l, lid0, t102);
								let t104: u64 = t103;
								t100[j] = t104 as u32;
								t100[8 + j] = (t104 >> 32) as u32;
							}
							t98 = regs4(t100);
						} else {
							t98 = i08719beb2fe0c168(l, lid0, t92, x5.as_mut_ptr() as *const u8, 0u32);
						}
						x15 = x15 + t98;
						let t105: R<4>;
						let t106 = bits(&t92);
						if t106.count_ones() <= 2 {
							let mut t107 = [0u32; 16];
							let mut t108 = t106;
							while t108 != 0 {
								let j = t108.trailing_zeros() as usize;
								t108 &= t108 - 1;
								let t109: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
								let t110 = i5ad7abb50c6bcaf2(l, lid0, t109);
								let t111: u64 = t110;
								t107[j] = t111 as u32;
								t107[8 + j] = (t111 >> 32) as u32;
							}
							t105 = regs4(t107);
						} else {
							t105 = i08719beb2fe0c168(l, lid0, t92, x5.as_mut_ptr() as *const u8, 0u32);
						}
						x17 = t105;
						let t112 = x14 + x15;
						let t113 = eq64(t112, x3);
						let t114 = t92 & t113;
						{
							x10 = bsl_w(t114, x17, x10);
						}
						let t115 = t92 & live;
						let t116 = x16;
						x16 = x16.wrapping_add(1u64);
					}
				}
				let t117 = t75 & !t76;
				if any(&t117) {
					let t118 = splat(2u32);
					let t119 = ceq_r(x6, t118);
					let t120 = t117 & t119;
					if any(&t120) {
						x18 = 0u64;
						let mut t121 = t120;
						loop {
							let t122 = lt64(splat64(x18), x9);
							let t123 = ix_on(t121, t0);
							let t124 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t123, 24);
							let t125 = tst_r(t124, t124);
							let t126 = t122 & t125;
							t121 = t121 & t126;
							if !any(&t121) { break; }
							let t127: R<4>;
							let t128 = bits(&t121);
							if t128.count_ones() <= 2 {
								let mut t129 = [0u32; 16];
								let mut t130 = t128;
								while t130 != 0 {
									let j = t130.trailing_zeros() as usize;
									t130 &= t130 - 1;
									let t131: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t132 = i5ad7abb50c6bcaf2(l, lid0, t131);
									let t133: u64 = t132;
									t129[j] = t133 as u32;
									t129[8 + j] = (t133 >> 32) as u32;
								}
								t127 = regs4(t129);
							} else {
								t127 = i08719beb2fe0c168(l, lid0, t121, x5.as_mut_ptr() as *const u8, 0u32);
							}
							x19 = t127;
							let t134: R<4>;
							let t135 = bits(&t121);
							if t135.count_ones() <= 2 {
								let mut t136 = [0u32; 16];
								let mut t137 = t135;
								while t137 != 0 {
									let j = t137.trailing_zeros() as usize;
									t137 &= t137 - 1;
									let t138: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t139 = i5ad7abb50c6bcaf2(l, lid0, t138);
									let t140: u64 = t139;
									t136[j] = t140 as u32;
									t136[8 + j] = (t140 >> 32) as u32;
								}
								t134 = regs4(t136);
							} else {
								t134 = i08719beb2fe0c168(l, lid0, t121, x5.as_mut_ptr() as *const u8, 0u32);
							}
							x20 = t134;
							let t141 = eq64(x19, x3);
							let t142 = t121 & t141;
							{
								x10 = bsl_w(t142, x20, x10);
							}
							let t143 = t121 & live;
							let t144 = x18;
							x18 = x18.wrapping_add(1u64);
						}
					}
					let t145 = t117 & !t119;
					{
						let t146 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t145, t146, res);
						live = live & !t145;
					}
				}
			}
			if any(&live) {
				let t147 = ix_on(live, t0);
				let t148 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t147, 24);
				let t149: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t148[r])));
				let t150 = live & t149;
				{
					let t151 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t150, t151, res);
					live = live & !t150;
				}
				if any(&live) {
					(*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0] = bsl_w(live, x10, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
					let t152 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(live, t152, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `ch_round_chain`.
pub(super) unsafe fn iecf19dd5ebd43626(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x4 = (x0.wrapping_add((x3.wrapping_add(48u32).wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x5 = (x0.wrapping_add((x3.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	let mut t0: bool = x4 == x5;
	if !t0 {
		t0 = i165aac099f28d54b(l, lid0, live, x0, x1, x2, x4, x5);
	}
	res = t0;
	return res;
}

/// `delta_touch`.
#[inline]
pub(super) unsafe fn ied0335fec0661bcb(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut live = k;
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = i10f8f4ce6b9f29da(l, lid0, live, x0, x1);
	}
}

/// `rel_start`.
#[inline]
pub(super) unsafe fn ied1a1717c6a5b3c8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	res = lda_u32(t0, live);
	return res;
}

/// `consolidate_xpasses_again_inner`.
pub(super) unsafe fn ied7218506a40312a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			x7 = 0u32;
			't4: loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				't5: {
					x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if !((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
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
						t6 = t7;
					}
					let t12 = t6 & live;
					if any(&t12) {
						let t13 = bits(&live);
						let mut t14 = t13;
						while t14 != 0 {
							let j = t14.trailing_zeros() as usize;
							t14 &= t14 - 1;
							if86a1b14a932516f(l, lid0, x8, x3, 0u32);
						}
						break 't5;
					}
					let t15: R<2>;
					let t16 = bits(&live);
					let mut t17 = [0u32; 8];
					let mut t18 = t16;
					while t18 != 0 {
						let j = t18.trailing_zeros() as usize;
						t18 &= t18 - 1;
						let t19: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t20: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t21: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t22: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23 = iced739c792b8e4de(l, lid0, arg0, t19, t20, x3, t21, t22);
						t17[j] = if t23 { u32::MAX } else { 0 };
					}
					t15 = regs2(t17);
					x10 = t15;
					let mut t24 = Z2;
					let t25 = live & x10;
					let t26 = live & !x10;
					{
						let t27 = splat(1u32);
						t24 = bsl_r(t25, t27, t24);
					}
					{
						t24 = bsl_r(t26, t1, t24);
					}
					let t28 = bits(&live);
					if t28 != 0 {
					    let j = 31 - t28.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t24)[j]);
					}
					let t29 = x10 & live;
					if any(&t29) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t30 = Z2;
					let t31 = live & x10;
					let t32 = live & !x10;
					if any(&t31) {
						let t33: R<2>;
						let t34 = bits(&t31);
						if t34.count_ones() <= 2 {
							let mut t35 = [0u32; 8];
							let mut t36 = t34;
							while t36 != 0 {
								let j = t36.trailing_zeros() as usize;
								t36 &= t36 - 1;
								let t37: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t38: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t39: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t40: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41 = ie4f9c64b44fae902(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = regs2(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = ie4f9c64b44fae902(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
							t33 = splat(t46);
						}
						t30 = bsl_r(t31, t33, t30);
					}
					{
						t30 = bsl_r(t32, t1, t30);
					}
					let t47 = bits(&live);
					let t48 = words2(t30);
					let mut t49 = t47;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						if86a1b14a932516f(l, lid0, x8, x3, t48[j]);
					}
				}
				let t50 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t51 = bits(&live);
			let mut t52 = t51;
			while t52 != 0 {
				let j = t52.trailing_zeros() as usize;
				t52 &= t52 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `rr_entry`.
pub(super) unsafe fn ied776bcf0e71166d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ia0457a273a0244b2(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
	let t1 = splat(4u32);
	let t2 = t1 * t0;
	let t3 = splat(336u32);
	let t4 = t3 + t2;
	let t5 = ix_on(live, t4);
	res = ld_u32((x0.wrapping_add(24usize) as *const *const u8).read_unaligned() as *const u8, t5, 1);
	return res;
}

/// `phase_ixopen`.
pub(super) unsafe fn iedc95c3f66dd6381(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, arg5: *const u8) {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(220usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(216usize) as *const u32).read_unaligned();
    let a4: u32 = (x1.wrapping_add(228usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x10, mut x11, mut x12, mut x13, mut x14] = [Z2; 6];
	let mut live = k;
	if !any(&live) { return; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x3 < a0 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let mut t2 = Z2;
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let mut t5 = [0u32; 8];
			let mut t6 = t4;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = i7742afe5b101574c(l, lid0, splat(u32::MAX), x0, x1, x3);
				t5[j] = t7;
			}
			t3 = regs2(t5);
		} else {
			let t8 = i7742afe5b101574c(l, lid0, t0, x0, x1, x3);
			t3 = splat(t8);
		}
		x4 = t3;
		x5 = (x1.wrapping_add(16usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t9 = Z2;
		let t10 = x4 + t9;
		let t11 = splat(x5);
		let t12 = words2(t10);
		stj_u32(t0, t11, |j| (x0 as *mut u8).add(t12[j] as usize * 1));
		x6 = 0u32;
		loop {
			if !(x6 < x5) { break; }
			let t13 = splat(((x1.wrapping_add(56usize).wrapping_add((x3 as u64).wrapping_mul(32u64) as usize).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u16) as u32);
			let t14 = words2(x4);
			stj_u16(t0, t13, |j| (x0.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x6) as u64) as usize) as *mut u8).add(t14[j] as usize * 1));
			let t15 = x6;
			x6 = x6.wrapping_add(1u32);
		}
		if ((x3) >= (a1)) {
			x7 = (x1.wrapping_add(36usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			let t16: u32;
			if ((((x7) & (2u32))) != (0u32)) {
				t16 = a2.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
			} else {
				t16 = 0u32;
			}
			x8 = t16;
			let t17: u32;
			if ((((x7) & (4u32))) != (0u32)) {
				t17 = a2;
			} else {
				t17 = 0u32;
			}
			x9 = t17;
			x10 = i8eac44cf4742a1ab(l, lid0, t0, arg5, 1u32, 4u32.wrapping_mul(a2), 8u32);
			x11 = i8eac44cf4742a1ab(l, lid0, t0, arg5, 1u32, 8u32.wrapping_mul(x8), 8u32);
			x12 = i8eac44cf4742a1ab(l, lid0, t0, arg5, 1u32, x9, 8u32);
			let t18 = splat(4294967295u32);
			let t19 = ceq_r(x10, t18);
			let t20 = ceq_r(x11, t18);
			let t21 = t19 | t20;
			let t22 = ceq_r(x12, t18);
			let t23 = t21 | t22;
			let t24 = t0 & t23;
			{
				live = live & !t24;
			}
			let t25: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r])));
			if any(&t25) {
				let t26 = splat(4u32);
				let t27 = x4 + t26;
				let t28 = splat(2u32);
				let t29 = words2(t27);
				stj_u32(t25, t28, |j| (x0 as *mut u8).add(t29[j] as usize * 1));
				let t30 = splat(40u32);
				let t31 = x4 + t30;
				let t32 = bits(&t25);
				if t32.count_ones() <= 2 {
					let t33 = words2(t31);
					let t34 = words2(x10);
					let mut t35 = t32;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t33[j], t34[j], a2, 4u32);
					}
				} else {
					let t36 = splat(a2);
					i56bee6919b727b41(l, lid0, t25, x0, t31, x10, t36, 4u32);
				}
				let t37 = splat(56u32);
				let t38 = x4 + t37;
				let t39 = bits(&t25);
				if t39.count_ones() <= 2 {
					let t40 = words2(t38);
					let t41 = words2(x11);
					let mut t42 = t39;
					while t42 != 0 {
						let j = t42.trailing_zeros() as usize;
						t42 &= t42 - 1;
						i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t40[j], t41[j], x8, 8u32);
					}
				} else {
					let t43 = splat(x8);
					i56bee6919b727b41(l, lid0, t25, x0, t38, x11, t43, 8u32);
				}
				let t44 = splat(72u32);
				let t45 = x4 + t44;
				let t46 = bits(&t25);
				if t46.count_ones() <= 2 {
					let t47 = words2(t45);
					let t48 = words2(x12);
					let mut t49 = t46;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t47[j], t48[j], x9, 1u32);
					}
				} else {
					let t50 = splat(x9);
					i56bee6919b727b41(l, lid0, t25, x0, t45, x12, t50, 1u32);
				}
				t2 = t2 | t25;
			}
		}
		let t51: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r])));
		if any(&t51) {
			let mut t52: bool = x5 == 1u32;
			if t52 {
				t52 = (x0.wrapping_add((a3.wrapping_add(32u32) as u64) as usize) as *const u32).read_unaligned() == 1u32;
			}
			let mut t53: bool = t52;
			if t53 {
				t53 = ((x0.wrapping_add((a3 as u64) as usize).wrapping_add(16usize) as *const u16).read_unaligned() as u32) == (x1.wrapping_add(56usize).wrapping_add((x3 as u64).wrapping_mul(32u64) as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			}
			if t53 {
				let t54 = splat(4u32);
				let t55 = x4 + t54;
				let t56 = splat(1u32);
				let t57 = words2(t55);
				stj_u32(t51, t56, |j| (x0 as *mut u8).add(t57[j] as usize * 1));
				t2 = t2 | t51;
			}
			let t58: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t51[r], live[r]), t2[r])));
			if any(&t58) {
				x13 = i8eac44cf4742a1ab(l, lid0, t51, arg5, 1u32, 4u32.wrapping_mul(a4.wrapping_add(1u32)), 8u32);
				let t59: u32;
				if ((a2) > (1u32)) {
					t59 = a2;
				} else {
					t59 = 1u32;
				}
				x14 = i8eac44cf4742a1ab(l, lid0, t51, arg5, 1u32, 8u32.wrapping_mul(t59), 8u32);
				let t60 = splat(4294967295u32);
				let t61 = ceq_r(x13, t60);
				let t62 = ceq_r(x14, t60);
				let t63 = t61 | t62;
				let t64 = t51 & t63;
				{
					live = live & !t64;
				}
				let t65: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t51[r], live[r]), t2[r])));
				if any(&t65) {
					let t66 = splat(24u32);
					let t67 = x4 + t66;
					let t68 = splat64(a4.wrapping_sub(1u32) as u64);
					let t69 = words2(t67);
					stj_u64(t65, t68, |j| (x0 as *mut u8).add(t69[j] as usize * 1));
					let t70 = splat(32u32);
					let t71 = x4 + t70;
					let t72 = bits(&t65);
					if t72.count_ones() <= 2 {
						let t73 = words2(t71);
						let t74 = words2(x13);
						let mut t75 = t72;
						while t75 != 0 {
							let j = t75.trailing_zeros() as usize;
							t75 &= t75 - 1;
							i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t73[j], t74[j], a4.wrapping_add(1u32), 4u32);
						}
					} else {
						let t76 = splat(a4.wrapping_add(1u32));
						i56bee6919b727b41(l, lid0, t65, x0, t71, x13, t76, 4u32);
					}
					let t77 = splat(40u32);
					let t78 = x4 + t77;
					let t79 = bits(&t65);
					if t79.count_ones() <= 2 {
						let t80 = words2(t78);
						let t81 = words2(x14);
						let mut t82 = t79;
						while t82 != 0 {
							let j = t82.trailing_zeros() as usize;
							t82 &= t82 - 1;
							i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t80[j], t81[j], a2, 4u32);
						}
					} else {
						let t83 = splat(a2);
						i56bee6919b727b41(l, lid0, t65, x0, t78, x14, t83, 4u32);
					}
					let t84 = splat(48u32);
					let t85 = x4 + t84;
					let t86 = splat(4u32.wrapping_mul(a2));
					let t87 = x14 + t86;
					let t88 = bits(&t65);
					if t88.count_ones() <= 2 {
						let t89 = words2(t85);
						let t90 = words2(t87);
						let mut t91 = t88;
						while t91 != 0 {
							let j = t91.trailing_zeros() as usize;
							t91 &= t91 - 1;
							i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t89[j], t90[j], a2, 4u32);
						}
					} else {
						let t92 = splat(a2);
						i56bee6919b727b41(l, lid0, t65, x0, t85, t87, t92, 4u32);
					}
				}
			}
		}
		let t93 = t0 & live;
		let t94 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
}

/// `wv_of_stratum`.
pub(super) unsafe fn iedf2c6513a059b9b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>) -> R<2> {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = (x1.wrapping_add(328usize) as *const u32).read_unaligned();
	let mut t0 = splat(if x3 == 4294967295u32 { u32::MAX } else { 0 });
	if !(((x3) == (4294967295u32))) {
		let t1 = splat64(x0 as usize as u64);
		let t2 = i3235ebf0dfd9f4aa(l, lid0, live, t1, x2);
		let t3 = splat(12u32);
		let t4 = t2 + t3;
		let t5 = ix_on(live, t4);
		let t6 = ld_u32(x0 as *const u8, t5, 1);
		let t7 = splat(x3);
		t0 = ceq_r(t6, t7);
	}
	res = t0;
	return res;
}

/// `enc_stats`.
pub(super) unsafe fn iedf2deec86078285(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> [u8; 88] {
	let mut x2 = [0u8; 88];
	let mut live = k;
	let mut res: [u8; 88] = [0u8; 88];
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	let t1 = ld_u64(x0 as *const u8, t0, 1);
	let t2 = words4(t1);
	let t3 = bits(&live);
	if t3 != 0 { let j = 31 - t3.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8) as *mut i64).write_unaligned(((t2[8 + j] as u64) << 32 | t2[j] as u64) as i64); }
	let t4 = splat(8u32);
	let t5 = x1 + t4;
	let t6 = ix_on(live, t5);
	let t7 = ld_u64(x0 as *const u8, t6, 1);
	let t8 = words4(t7);
	let t9 = bits(&live);
	if t9 != 0 { let j = 31 - t9.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut i64).write_unaligned(((t8[8 + j] as u64) << 32 | t8[j] as u64) as i64); }
	let t10 = splat(16u32);
	let t11 = x1 + t10;
	let t12 = ix_on(live, t11);
	let t13 = ld_u64(x0 as *const u8, t12, 1);
	let t14 = words4(t13);
	let t15 = bits(&live);
	if t15 != 0 { let j = 31 - t15.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u64).write_unaligned((t14[8 + j] as u64) << 32 | t14[j] as u64); }
	let t16 = splat(24u32);
	let t17 = x1 + t16;
	let t18 = ix_on(live, t17);
	let t19 = ld_u64(x0 as *const u8, t18, 1);
	let t20 = words4(t19);
	let t21 = bits(&live);
	if t21 != 0 { let j = 31 - t21.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(40usize).wrapping_add(8usize) as *mut i64).write_unaligned(((t20[8 + j] as u64) << 32 | t20[j] as u64) as i64); }
	let t22 = splat(32u32);
	let t23 = x1 + t22;
	let t24 = ix_on(live, t23);
	let t25 = ld_u64(x0 as *const u8, t24, 1);
	let t26 = words4(t25);
	let t27 = bits(&live);
	if t27 != 0 { let j = 31 - t27.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u64).write_unaligned((t26[8 + j] as u64) << 32 | t26[j] as u64); }
	let t28 = splat(40u32);
	let t29 = x1 + t28;
	let t30 = ix_on(live, t29);
	let t31 = ld_u64(x0 as *const u8, t30, 1);
	let t32 = words4(t31);
	let t33 = bits(&live);
	if t33 != 0 { let j = 31 - t33.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add(8usize) as *mut i64).write_unaligned(((t32[8 + j] as u64) << 32 | t32[j] as u64) as i64); }
	let t34 = splat(48u32);
	let t35 = x1 + t34;
	let t36 = ix_on(live, t35);
	let t37 = ld_u64(x0 as *const u8, t36, 1);
	let t38 = words4(t37);
	let t39 = bits(&live);
	if t39 != 0 { let j = 31 - t39.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut u64).write_unaligned((t38[8 + j] as u64) << 32 | t38[j] as u64); }
	let t40 = splat(56u32);
	let t41 = x1 + t40;
	let t42 = ix_on(live, t41);
	let t43 = ld_u32(x0 as *const u8, t42, 1);
	let t44 = bits(&live);
	if t44 != 0 {
	    let j = 31 - t44.leading_zeros() as usize;
	    ((x2.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned(words2(t43)[j]);
	}
	let t45 = splat(60u32);
	let t46 = x1 + t45;
	let t47 = ix_on(live, t46);
	let t48 = ld_u32(x0 as *const u8, t47, 1);
	let t49 = bits(&live);
	if t49 != 0 {
	    let j = 31 - t49.leading_zeros() as usize;
	    ((x2.as_mut_ptr() as *const u8).wrapping_add(84usize) as *mut u32).write_unaligned(words2(t48)[j]);
	}
	let t50 = splat(64u32);
	let t51 = x1 + t50;
	let t52 = ix_on(live, t51);
	let t53 = ld_u64(x0 as *const u8, t52, 1);
	let t54 = words4(t53);
	let t55 = bits(&live);
	if t55 != 0 { let j = 31 - t55.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut i64).write_unaligned(((t54[8 + j] as u64) << 32 | t54[j] as u64) as i64); }
	let t56 = splat(72u32);
	let t57 = x1 + t56;
	let t58 = ix_on(live, t57);
	let t59 = ld_u64(x0 as *const u8, t58, 1);
	let t60 = words4(t59);
	let t61 = bits(&live);
	if t61 != 0 { let j = 31 - t61.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut i64).write_unaligned(((t60[8 + j] as u64) << 32 | t60[j] as u64) as i64); }
	let t62 = splat(80u32);
	let t63 = x1 + t62;
	let t64 = ix_on(live, t63);
	let t65 = ld_u64(x0 as *const u8, t64, 1);
	let t66 = words4(t65);
	let t67 = bits(&live);
	if t67 != 0 { let j = 31 - t67.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut i64).write_unaligned(((t66[8 + j] as u64) << 32 | t66[j] as u64) as i64); }
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 88]).read_unaligned();
	return res;
}

/// `sk_count`.
pub(super) unsafe fn iee4d143567b94949(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: i64) {
	let mut x3 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x3 = ice2ec0769c6f4f4a(l, lid0, live, x1);
	let t0 = ix_on(live, x3);
	let t1 = x0.wrapping_add(336usize) as *const u32;
	let mut t2 = Z2;
	let t3 = words2(t0);
	t2 = ldj_u32(|j| t1.add(t3[j] as usize) as *const u8);
	let t4 = i9d70ab63abee4082(l, lid0, live, x1);
	let t5 = splat(x2 as u32);
	let t6 = t4 * t5;
	let t7 = t2 + t6;
	let t8 = words2(x3);
	stj_u32(live, t7, |j| (x0.wrapping_add(336usize) as *mut u32).add(t8[j] as usize) as *mut u8);
}

/// `consolidate_enc_items_n`.
pub(super) unsafe fn iee4efeacb91cc54e(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_88: u32 = 0;
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
	let t5 = i7f6576c8cc8f6078(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_88 = (t5.as_ptr().wrapping_add(88) as *const u32).read_unaligned();
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = x9_100.wrapping_mul(x9_88);
	}
	res = t7;
	return res;
}

/// `chunk_rows`.
#[inline]
pub(super) unsafe fn iee58707c3c356a0e(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = 1u64.wrapping_shl((x1.wrapping_add(x0.checked_div(4u32).unwrap_or(0)).wrapping_sub(2u32) as u64) as u32);
	return res;
}


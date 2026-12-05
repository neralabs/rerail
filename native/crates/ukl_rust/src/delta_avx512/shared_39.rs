//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `merge_xpasses_more`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9362513f1dc6773(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: bool = false;
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = i25387e31e9d877d6(l, lid0, splat(u32::MAX), arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, splat(u32::MAX), t2.as_ptr());
	if t3 {
		res = 0i32 != 0;
		return res;
	}
	let t4 = i31094903b6b44f74(l, lid0, splat(u32::MAX), t2.as_ptr());
	x9 = i0ae9de9c8bf4cb17(l, lid0, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t4);
	let t5 = i7e18a80d14e51ea7(l, lid0, splat(u32::MAX), t0.as_ptr());
	let t6 = i7e18a80d14e51ea7(l, lid0, splat(u32::MAX), t0.as_ptr());
	let t7 = ibb398414e703c345(l, lid0, splat(u32::MAX), t2.as_ptr());
	let t8: u32 = (t5.as_ptr() as *const u32).read_unaligned().wrapping_add((t6.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t7);
	x10 = i0ae9de9c8bf4cb17(l, lid0, (t2.as_ptr() as *const *const u8).read_unaligned(), 32u32, t8);
	let mut t9: bool = x9;
	if !t9 {
		t9 = x10;
	}
	res = t9;
	return res;
}

/// `k0_pass_header_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9b2a2b6cf15b18b(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `packed_col`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9c37b461257cb30(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	let t0 = idbd574e8f70b9cd0(l, lid0, live, x0, 32u32, 8u32);
	res = x0.wrapping_add((t0 as u64) as usize).wrapping_add((x1.wrapping_mul(136u32) as u64) as usize);
	return res;
}

/// `refs_header_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9c5ec104d5cbdcc(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `uglycl_gate_run_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9d4602055362e9e(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9fc4ec42b7638b2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ic1b222a2c78a6fe2(l, lid0, live, x0, x1, x2);
	let t1 = splat64(x0 as usize as u64);
	let t2 = ibec9f87b41358bac(l, lid0, live, t1, t0);
	let t3 = splat(x2);
	let t4 = splat(x3);
	res = i034dcc8d62770ea2(l, lid0, live, t2.as_ptr() as *const u8, 0u32, t3, t4);
	return res;
}

/// `wave_semi_write_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica245970ff3bda1a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i4a95e9a6969dccb9(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i4a95e9a6969dccb9(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `replace_rows_replace_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica3ff0eca2c6c8fd(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i51499d663f91626f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i51499d663f91626f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `kill_place`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icaddf96784b4e1cc(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>, x3: R<1>, x4: R<1>, x5: u32) -> R<1> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z1; 10];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	x6 = R([vmulq_u32(x4[0], t0[0])]);
	let t1 = iota(x5);
	let mut t2x = [0u32; 16];
	let mut t2y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t2x.as_mut_ptr().add(16 * r), t1[r]); vst1q_u32(t2y.as_mut_ptr().add(16 * r), x6[r]); }
	for j in 0..16 { t2x[j] = (t2x[j] as u32).checked_div(t2y[j] as u32).unwrap_or(0) as u32; }
	let t3: R<1> = R([vld1q_u32(t2x.as_ptr().add(0))]);
	x7 = R([vmulq_u32(t3[0], x6[0])]);
	let mut t4x = [0u32; 16];
	let mut t4y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(16 * r), t1[r]); vst1q_u32(t4y.as_mut_ptr().add(16 * r), x4[r]); }
	for j in 0..16 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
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
					let t40 = core::mem::transmute::<R<1>, [u32; 16]>(t37);
					let t41 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
					let mut t42 = [0u32; 16];
					let mut t43 = t39;
					while t43 != 0 {
						let j = t43.trailing_zeros() as usize;
						t43 &= t43 - 1;
						let t44 = i77a8abf871356497(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(16)), t40[j], t41[j]);
						t42[j] = if t44 { u32::MAX } else { 0 };
					}
					t38 = core::mem::transmute::<[u32; 16], R<1>>(t42);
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

/// `sk_unzigzag`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb1710e31fa870c1(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	res = (x0.wrapping_shr(1u64 as u32) as i64) ^ ((x0 & 1u64) as i64).wrapping_neg();
	return res;
}

/// `k0_walk`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb2d5885c902d844(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>, x3: &mut R<1>) -> R<1> {
	let mut x27: u32 = 0;
	let mut x31: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x28, mut x29, mut x30, mut x32, mut x33] = [Z1; 26];
	let [mut x4, mut x8] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(272))]);
	let t2: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(272))]);
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	x4 = cat_w(lo(t4), hi(t4));
	let t5 = addrs_w(x4, live);
	let t6 = ide5a7a02dc1eb240(l, lid0, live, x0b, x0i, x2);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	if any(&t7) {
		let t8 = i2bb62fc9a0d851e9(l, lid0, t7, x0b, x0i, x1b, x1i, x2, &mut (*x3));
		res = R([vbslq_u32(t7[0], t8[0], res[0])]);
		live = R([vbicq_u32(live[0], t7[0])]);
	}
	if any(&live) {
		let t9: R<1>;
		let t10 = bits(&live);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
			let t12 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t13 = [0u32; 16];
			let mut t14 = t10;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ib2b48bcbbde461c1(l, lid0, splat(u32::MAX), ((t11[16 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j]);
				t13[j] = vgetq_lane_u32::<0>(t15[0]);
			}
			t9 = core::mem::transmute::<[u32; 16], R<1>>(t13);
		} else {
			t9 = i35bdedd5006cfd63(l, lid0, live, x4, x2);
		}
		let t16 = splat(21u32);
		let t17: R<1> = R([vcneq_u32(t9[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
		if any(&t18) {
			let mut t19 = t18;
			loop {
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t19[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
				let t20 = splat(4u32);
				res = R([vbslq_u32(t19[0], t20[0], res[0])]);
				live = R([vbicq_u32(live[0], t19[0])]);
				t19 = R([vandq_u32(t19[0], live[0])]);
				if any(&t19) {
					let t21 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t19 = R([vandq_u32(t19[0], t21[0])]);
				}
				if !any(&t19) { break; }
			}
		}
		if any(&live) {
			let t22 = splat(4294967295u32);
			x5 = t22;
			let t23 = Z1;
			x6 = t23;
			let t24: R<1>;
			let t25 = bits(&live);
			if t25.count_ones() <= 2 {
				let t26 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
				let t27 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t28 = [0u32; 16];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = id95bbf101a5f5786(l, lid0, splat(u32::MAX), ((t26[16 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j]);
					t28[j] = vgetq_lane_u32::<0>(t30[0]);
				}
				t24 = core::mem::transmute::<[u32; 16], R<1>>(t28);
			} else {
				t24 = i270dee02b6e87822(l, lid0, live, x4, x2);
			}
			x7 = t24;
			let mut t31 = live;
			loop {
				let t32: R<1> = R([vcneq_u32(x7[0], t22[0])]);
				t31 = R([vandq_u32(t31[0], t32[0])]);
				if !any(&t31) { break; }
				let t33: R<1>;
				let t34 = bits(&t31);
				if t34.count_ones() <= 2 {
					let t35 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
					let t36 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
					let mut t37 = [0u32; 16];
					let mut t38 = t34;
					while t38 != 0 {
						let j = t38.trailing_zeros() as usize;
						t38 &= t38 - 1;
						let t39 = i189c520515c550b7(l, lid0, splat(u32::MAX), ((t35[16 + j] as u64) << 32 | t35[j] as u64) as usize as *const u8, t36[j]);
						t37[j] = vgetq_lane_u32::<0>(t39[0]);
					}
					t33 = core::mem::transmute::<[u32; 16], R<1>>(t37);
				} else {
					t33 = ia45a258e9a0bef35(l, lid0, t31, x4, x7);
				}
				let t40 = splat(26u32);
				let t41: R<1> = R([vceqq_u32(t33[0], t40[0])]);
				let t42: R<1> = R([vandq_u32(t31[0], t41[0])]);
				{
					let t43: R<1> = R([vceqq_u32(x6[0], t23[0])]);
					let mut t44 = Z1;
					let t45: R<1> = R([vandq_u32(t42[0], t43[0])]);
					let t46: R<1> = R([vbicq_u32(t42[0], t43[0])]);
					{
						t44 = R([vbslq_u32(t45[0], x7[0], t44[0])]);
					}
					{
						t44 = R([vbslq_u32(t46[0], x5[0], t44[0])]);
					}
					x5 = R([vbslq_u32(t42[0], t44[0], x5[0])]);
					let t47 = x6;
					x6 = R([vsubq_u32(x6[0], t42[0])]);
				}
				let t48: R<1> = R([vandq_u32(t31[0], live[0])]);
				let t49: R<1>;
				let t50 = bits(&t48);
				if t50.count_ones() <= 2 {
					let t51 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
					let t52 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let t53 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
					let mut t54 = [0u32; 16];
					let mut t55 = t50;
					while t55 != 0 {
						let j = t55.trailing_zeros() as usize;
						t55 &= t55 - 1;
						let t56 = i3f69060f908daa37(l, lid0, splat(u32::MAX), ((t51[16 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, t52[j], t53[j]);
						t54[j] = vgetq_lane_u32::<0>(t56[0]);
					}
					t49 = core::mem::transmute::<[u32; 16], R<1>>(t54);
				} else {
					t49 = i4cd3f952feb2586f(l, lid0, t48, x4, x2, x7);
				}
				x7 = t49;
			}
			let t57 = splat(1u32);
			let t58: R<1> = R([vcneq_u32(x6[0], t57[0])]);
			let t59: R<1> = R([vandq_u32(live[0], t58[0])]);
			if any(&t59) {
				let mut t60 = t59;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t60[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
					let t61 = splat(5u32);
					res = R([vbslq_u32(t60[0], t61[0], res[0])]);
					live = R([vbicq_u32(live[0], t60[0])]);
					t60 = R([vandq_u32(t60[0], live[0])]);
					if any(&t60) {
						let t62 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t60 = R([vandq_u32(t60[0], t62[0])]);
					}
					if !any(&t60) { break; }
				}
			}
			if any(&live) {
				let t63: R<1>;
				let t64 = bits(&live);
				if t64.count_ones() <= 2 {
					let t65 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
					let t66 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
					let mut t67 = [0u32; 16];
					let mut t68 = t64;
					while t68 != 0 {
						let j = t68.trailing_zeros() as usize;
						t68 &= t68 - 1;
						let t69 = icf57b15e9e57f911(l, lid0, splat(u32::MAX), ((t65[16 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8, t66[j], 29u32);
						t67[j] = vgetq_lane_u32::<0>(t69[0]);
					}
					t63 = core::mem::transmute::<[u32; 16], R<1>>(t67);
				} else {
					t63 = i407712e04a9c783a(l, lid0, live, x4, x5, 29u32);
				}
				let t70: R<1> = R([vcneq_u32(t63[0], t22[0])]);
				let t71: R<1> = R([vandq_u32(live[0], t70[0])]);
				if any(&t71) {
					let mut t72 = t71;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t72[0], x5[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
						let t73 = splat(6u32);
						res = R([vbslq_u32(t72[0], t73[0], res[0])]);
						live = R([vbicq_u32(live[0], t72[0])]);
						t72 = R([vandq_u32(t72[0], live[0])]);
						if any(&t72) {
							let t74 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t72 = R([vandq_u32(t72[0], t74[0])]);
						}
						if !any(&t72) { break; }
					}
				}
				if any(&live) {
					let t75: R<1>;
					let t76 = bits(&live);
					if t76.count_ones() <= 2 {
						let t77 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
						let t78 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
						let mut t79 = [0u32; 16];
						let mut t80 = t76;
						while t80 != 0 {
							let j = t80.trailing_zeros() as usize;
							t80 &= t80 - 1;
							let t81 = icf57b15e9e57f911(l, lid0, splat(u32::MAX), ((t77[16 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j], 28u32);
							t79[j] = vgetq_lane_u32::<0>(t81[0]);
						}
						t75 = core::mem::transmute::<[u32; 16], R<1>>(t79);
					} else {
						t75 = i407712e04a9c783a(l, lid0, live, x4, x2, 28u32);
					}
					let t82: R<1> = R([vcneq_u32(t75[0], t22[0])]);
					let t83: R<1> = R([vandq_u32(live[0], t82[0])]);
					if any(&t83) {
						let mut t84 = t83;
						loop {
							(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t84[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
							let t85 = splat(7u32);
							res = R([vbslq_u32(t84[0], t85[0], res[0])]);
							live = R([vbicq_u32(live[0], t84[0])]);
							t84 = R([vandq_u32(t84[0], live[0])]);
							if any(&t84) {
								let t86 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								t84 = R([vandq_u32(t84[0], t86[0])]);
							}
							if !any(&t84) { break; }
						}
					}
					if any(&live) {
						let mut t87 = live;
						loop {
							x9 = i6194ff9173253194(l, lid0, t87, x0b, x0i, x5, &mut x8, &mut (*x3));
							let t88: R<1> = R([vcneq_u32(x9[0], t22[0])]);
							let t89: R<1> = R([vandq_u32(t87[0], t88[0])]);
							{
								res = R([vbslq_u32(t89[0], x9[0], res[0])]);
								live = R([vbicq_u32(live[0], t89[0])]);
							}
							t87 = R([vandq_u32(t87[0], live[0])]);
							if any(&t87) {
								let t90 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								t87 = R([vandq_u32(t87[0], t90[0])]);
							}
							if !any(&t87) { break; }
						}
						if any(&live) {
							let t91 = ix_on(live, t0);
							let t92 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t91, 272);
							let t93 = cat_w(lo(x2), Z1);
							let t94 = splat64(0i64 as u64);
							ie111cecce1a06da3(l, lid0, live, x1b, x1i, 0u32, t92, t93, x8, t94, t94, t94);
							let t95: R<1>;
							let t96 = bits(&live);
							if t96.count_ones() <= 2 {
								let t97 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
								let t98 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
								let mut t99 = [0u32; 16];
								let mut t100 = t96;
								while t100 != 0 {
									let j = t100.trailing_zeros() as usize;
									t100 &= t100 - 1;
									let t101 = icf57b15e9e57f911(l, lid0, splat(u32::MAX), ((t97[16 + j] as u64) << 32 | t97[j] as u64) as usize as *const u8, t98[j], 30u32);
									t99[j] = vgetq_lane_u32::<0>(t101[0]);
								}
								t95 = core::mem::transmute::<[u32; 16], R<1>>(t99);
							} else {
								t95 = i407712e04a9c783a(l, lid0, live, x4, x5, 30u32);
							}
							x10 = t95;
							let t102: R<1> = R([vcneq_u32(x10[0], t22[0])]);
							let t103: R<1> = R([vandq_u32(live[0], t102[0])]);
							if any(&t103) {
								let mut t104 = t103;
								loop {
									let t105 = splat((-1i32) as u32);
									x11 = ifd33ec7eada374e1(l, lid0, t104, x0b, x0i, x1b, x1i, x2, t105, x10, &mut (*x3));
									let t106: R<1> = R([vcneq_u32(x11[0], t22[0])]);
									let t107: R<1> = R([vandq_u32(t104[0], t106[0])]);
									{
										res = R([vbslq_u32(t107[0], x11[0], res[0])]);
										live = R([vbicq_u32(live[0], t107[0])]);
									}
									t104 = R([vandq_u32(t104[0], live[0])]);
									if any(&t104) {
										let t108 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
										t104 = R([vandq_u32(t104[0], t108[0])]);
									}
									if !any(&t104) { break; }
								}
							}
							if any(&live) {
								let t109: R<1>;
								let t110 = bits(&live);
								if t110.count_ones() <= 2 {
									let t111 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
									let t112 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
									let mut t113 = [0u32; 16];
									let mut t114 = t110;
									while t114 != 0 {
										let j = t114.trailing_zeros() as usize;
										t114 &= t114 - 1;
										let t115 = icf57b15e9e57f911(l, lid0, splat(u32::MAX), ((t111[16 + j] as u64) << 32 | t111[j] as u64) as usize as *const u8, t112[j], 27u32);
										t113[j] = vgetq_lane_u32::<0>(t115[0]);
									}
									t109 = core::mem::transmute::<[u32; 16], R<1>>(t113);
								} else {
									t109 = i407712e04a9c783a(l, lid0, live, x4, x2, 27u32);
								}
								x12 = t109;
								let t116: R<1> = R([vceqq_u32(x12[0], t22[0])]);
								let t117: R<1> = R([vandq_u32(live[0], t116[0])]);
								{
									res = R([vbslq_u32(t117[0], t22[0], res[0])]);
									live = R([vbicq_u32(live[0], t117[0])]);
								}
								if any(&live) {
									let t118: R<1>;
									let t119 = bits(&live);
									if t119.count_ones() <= 2 {
										let t120 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
										let t121 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
										let mut t122 = [0u32; 16];
										let mut t123 = t119;
										while t123 != 0 {
											let j = t123.trailing_zeros() as usize;
											t123 &= t123 - 1;
											let t124 = ib2b48bcbbde461c1(l, lid0, splat(u32::MAX), ((t120[16 + j] as u64) << 32 | t120[j] as u64) as usize as *const u8, t121[j]);
											t122[j] = vgetq_lane_u32::<0>(t124[0]);
										}
										t118 = core::mem::transmute::<[u32; 16], R<1>>(t122);
									} else {
										t118 = i35bdedd5006cfd63(l, lid0, live, x4, x12);
									}
									let t125 = splat(23u32);
									let t126: R<1> = R([vcneq_u32(t118[0], t125[0])]);
									let t127: R<1> = R([vandq_u32(live[0], t126[0])]);
									if any(&t127) {
										let mut t128 = t127;
										loop {
											(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t128[0], x12[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
											let t129 = splat(8u32);
											res = R([vbslq_u32(t128[0], t129[0], res[0])]);
											live = R([vbicq_u32(live[0], t128[0])]);
											t128 = R([vandq_u32(t128[0], live[0])]);
											if any(&t128) {
												let t130 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
												t128 = R([vandq_u32(t128[0], t130[0])]);
											}
											if !any(&t128) { break; }
										}
									}
									if any(&live) {
										x13 = splat(0i32 as u32);
										let t131: R<1>;
										let t132 = bits(&live);
										if t132.count_ones() <= 2 {
											let t133 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
											let t134 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
											let mut t135 = [0u32; 16];
											let mut t136 = t132;
											while t136 != 0 {
												let j = t136.trailing_zeros() as usize;
												t136 &= t136 - 1;
												let t137 = id95bbf101a5f5786(l, lid0, splat(u32::MAX), ((t133[16 + j] as u64) << 32 | t133[j] as u64) as usize as *const u8, t134[j]);
												t135[j] = vgetq_lane_u32::<0>(t137[0]);
											}
											t131 = core::mem::transmute::<[u32; 16], R<1>>(t135);
										} else {
											t131 = i270dee02b6e87822(l, lid0, live, x4, x12);
										}
										x14 = t131;
										let mut t138 = live;
										loop {
											let t139: R<1> = R([vcneq_u32(x14[0], t22[0])]);
											t138 = R([vandq_u32(t138[0], t139[0])]);
											if !any(&t138) { break; }
											let mut t140 = Z1;
											let t141: R<1>;
											let t142 = bits(&t138);
											if t142.count_ones() <= 2 {
												let t143 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
												let t144 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
												let mut t145 = [0u32; 16];
												let mut t146 = t142;
												while t146 != 0 {
													let j = t146.trailing_zeros() as usize;
													t146 &= t146 - 1;
													let t147 = i37b98ec467f6fefb(l, lid0, splat(u32::MAX), ((t143[16 + j] as u64) << 32 | t143[j] as u64) as usize as *const u8, t144[j]);
													t145[j] = vgetq_lane_u32::<0>(t147[0]);
												}
												t141 = core::mem::transmute::<[u32; 16], R<1>>(t145);
											} else {
												t141 = i51349644ca46459e(l, lid0, t138, x4, x14);
											}
											let t148: R<1> = R([vmvnq_u32(t141[0])]);
											let t149: R<1> = R([vandq_u32(t138[0], t148[0])]);
											if any(&t149) {
												t140 = R([vorrq_u32(t140[0], t149[0])]);
											}
											let t150: R<1> = R([vbicq_u32(vandq_u32(t138[0], live[0]), t140[0])]);
											if any(&t150) {
												let t151: R<1>;
												let t152 = bits(&t150);
												if t152.count_ones() <= 2 {
													let t153 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
													let t154 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
													let mut t155 = [0u32; 16];
													let mut t156 = t152;
													while t156 != 0 {
														let j = t156.trailing_zeros() as usize;
														t156 &= t156 - 1;
														let t157 = ib2b48bcbbde461c1(l, lid0, splat(u32::MAX), ((t153[16 + j] as u64) << 32 | t153[j] as u64) as usize as *const u8, t154[j]);
														t155[j] = vgetq_lane_u32::<0>(t157[0]);
													}
													t151 = core::mem::transmute::<[u32; 16], R<1>>(t155);
												} else {
													t151 = i35bdedd5006cfd63(l, lid0, t150, x4, x14);
												}
												x15 = t151;
												let t158 = splat(25u32);
												let t159: R<1> = R([vceqq_u32(x15[0], t158[0])]);
												let t160: R<1> = R([vandq_u32(t150[0], t159[0])]);
												if any(&t160) {
													let mut t161 = t160;
													loop {
														let t162 = ix_on(t161, t0);
														let t163 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t162, 272);
														x16 = ia4f2afcd1209078a(l, lid0, t161, x0b, x0i, x1b, x1i, x2, x13, t163, x14, &mut (*x3));
														let t164: R<1> = R([vcneq_u32(x16[0], t22[0])]);
														let t165: R<1> = R([vandq_u32(t161[0], t164[0])]);
														{
															res = R([vbslq_u32(t165[0], x16[0], res[0])]);
															live = R([vbicq_u32(live[0], t165[0])]);
														}
														t161 = R([vandq_u32(t161[0], live[0])]);
														if any(&t161) {
															let t166 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
															t161 = R([vandq_u32(t161[0], t166[0])]);
														}
														if !any(&t161) { break; }
													}
												}
												let t167: R<1> = R([vbicq_u32(t150[0], t159[0])]);
												if any(&t167) {
													let t168 = splat(26u32);
													let t169: R<1> = R([vceqq_u32(x15[0], t168[0])]);
													let t170: R<1> = R([vandq_u32(t167[0], t169[0])]);
													if any(&t170) {
														let t171: R<1>;
														let t172 = bits(&t170);
														if t172.count_ones() <= 2 {
															let t173 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
															let t174 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
															let mut t175 = [0u32; 16];
															let mut t176 = t172;
															while t176 != 0 {
																let j = t176.trailing_zeros() as usize;
																t176 &= t176 - 1;
																let t177 = icf57b15e9e57f911(l, lid0, splat(u32::MAX), ((t173[16 + j] as u64) << 32 | t173[j] as u64) as usize as *const u8, t174[j], 33u32);
																t175[j] = vgetq_lane_u32::<0>(t177[0]);
															}
															t171 = core::mem::transmute::<[u32; 16], R<1>>(t175);
														} else {
															t171 = i407712e04a9c783a(l, lid0, t170, x4, x14, 33u32);
														}
														x17 = t171;
														let t178: R<1> = R([vceqq_u32(x17[0], t22[0])]);
														let t179: R<1> = R([vandq_u32(t170[0], t178[0])]);
														if any(&t179) {
															let mut t180 = t179;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t180[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																let t181 = splat(9u32);
																res = R([vbslq_u32(t180[0], t181[0], res[0])]);
																live = R([vbicq_u32(live[0], t180[0])]);
																t180 = R([vandq_u32(t180[0], live[0])]);
																if any(&t180) {
																	let t182 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t180 = R([vandq_u32(t180[0], t182[0])]);
																}
																if !any(&t180) { break; }
															}
														}
														let t183: R<1> = R([vbicq_u32(vandq_u32(t170[0], live[0]), t140[0])]);
														if any(&t183) {
															let t184: R<1>;
															let t185 = bits(&t183);
															if t185.count_ones() <= 2 {
																let t186 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
																let t187 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
																let mut t188 = [0u32; 16];
																let mut t189 = t185;
																while t189 != 0 {
																	let j = t189.trailing_zeros() as usize;
																	t189 &= t189 - 1;
																	let t190 = ib2b48bcbbde461c1(l, lid0, splat(u32::MAX), ((t186[16 + j] as u64) << 32 | t186[j] as u64) as usize as *const u8, t187[j]);
																	t188[j] = vgetq_lane_u32::<0>(t190[0]);
																}
																t184 = core::mem::transmute::<[u32; 16], R<1>>(t188);
															} else {
																t184 = i35bdedd5006cfd63(l, lid0, t183, x4, x17);
															}
															let t191: R<1> = R([vcneq_u32(t184[0], t158[0])]);
															let t192: R<1> = R([vandq_u32(t183[0], t191[0])]);
															if any(&t192) {
																let mut t193 = t192;
																loop {
																	(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t193[0], x17[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																	let t194 = splat(10u32);
																	res = R([vbslq_u32(t193[0], t194[0], res[0])]);
																	live = R([vbicq_u32(live[0], t193[0])]);
																	t193 = R([vandq_u32(t193[0], live[0])]);
																	if any(&t193) {
																		let t195 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																		t193 = R([vandq_u32(t193[0], t195[0])]);
																	}
																	if !any(&t193) { break; }
																}
															}
															let t196: R<1> = R([vbicq_u32(vandq_u32(t183[0], live[0]), t140[0])]);
															if any(&t196) {
																let mut t197 = t196;
																loop {
																	let t198 = ix_on(t197, t0);
																	let t199 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t198, 272);
																	x18 = ia4f2afcd1209078a(l, lid0, t197, x0b, x0i, x1b, x1i, x2, x13, t199, x17, &mut (*x3));
																	let t200: R<1> = R([vcneq_u32(x18[0], t22[0])]);
																	let t201: R<1> = R([vandq_u32(t197[0], t200[0])]);
																	{
																		res = R([vbslq_u32(t201[0], x18[0], res[0])]);
																		live = R([vbicq_u32(live[0], t201[0])]);
																	}
																	t197 = R([vandq_u32(t197[0], live[0])]);
																	if any(&t197) {
																		let t202 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																		t197 = R([vandq_u32(t197[0], t202[0])]);
																	}
																	if !any(&t197) { break; }
																}
															}
														}
													}
													let t203: R<1> = R([vbicq_u32(t167[0], t169[0])]);
													if any(&t203) {
														let t204 = splat(27u32);
														let t205: R<1> = R([vceqq_u32(x15[0], t204[0])]);
														let t206: R<1> = R([vandq_u32(t203[0], t205[0])]);
														if any(&t206) {
															let t207: R<1>;
															let t208 = bits(&t206);
															if t208.count_ones() <= 2 {
																let t209 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
																let t210 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
																let mut t211 = [0u32; 16];
																let mut t212 = t208;
																while t212 != 0 {
																	let j = t212.trailing_zeros() as usize;
																	t212 &= t212 - 1;
																	let t213 = icf57b15e9e57f911(l, lid0, splat(u32::MAX), ((t209[16 + j] as u64) << 32 | t209[j] as u64) as usize as *const u8, t210[j], 35u32);
																	t211[j] = vgetq_lane_u32::<0>(t213[0]);
																}
																t207 = core::mem::transmute::<[u32; 16], R<1>>(t211);
															} else {
																t207 = i407712e04a9c783a(l, lid0, t206, x4, x14, 35u32);
															}
															x19 = t207;
															let t214: R<1> = R([vceqq_u32(x19[0], t22[0])]);
															let t215: R<1> = R([vandq_u32(t206[0], t214[0])]);
															if any(&t215) {
																let mut t216 = t215;
																loop {
																	(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t216[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																	let t217 = splat(11u32);
																	res = R([vbslq_u32(t216[0], t217[0], res[0])]);
																	live = R([vbicq_u32(live[0], t216[0])]);
																	t216 = R([vandq_u32(t216[0], live[0])]);
																	if any(&t216) {
																		let t218 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																		t216 = R([vandq_u32(t216[0], t218[0])]);
																	}
																	if !any(&t216) { break; }
																}
															}
															let t219: R<1> = R([vbicq_u32(vandq_u32(t206[0], live[0]), t140[0])]);
															if any(&t219) {
																let t220: R<1>;
																let t221 = bits(&t219);
																if t221.count_ones() <= 2 {
																	let t222 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
																	let t223 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
																	let mut t224 = [0u32; 16];
																	let mut t225 = t221;
																	while t225 != 0 {
																		let j = t225.trailing_zeros() as usize;
																		t225 &= t225 - 1;
																		let t226 = icf57b15e9e57f911(l, lid0, splat(u32::MAX), ((t222[16 + j] as u64) << 32 | t222[j] as u64) as usize as *const u8, t223[j], 36u32);
																		t224[j] = vgetq_lane_u32::<0>(t226[0]);
																	}
																	t220 = core::mem::transmute::<[u32; 16], R<1>>(t224);
																} else {
																	t220 = i407712e04a9c783a(l, lid0, t219, x4, x14, 36u32);
																}
																x20 = t220;
																let t227: R<1> = R([vceqq_u32(x20[0], t22[0])]);
																let mut t228 = Z1;
																let t229: R<1> = R([vandq_u32(t219[0], t227[0])]);
																let t230: R<1> = R([vbicq_u32(t219[0], t227[0])]);
																{
																	t228 = R([vbslq_u32(t229[0], t23[0], t228[0])]);
																}
																if any(&t230) {
																	let t231: R<1>;
																	let t232 = bits(&t230);
																	if t232.count_ones() <= 2 {
																		let t233 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
																		let t234 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
																		let mut t235 = [0u32; 16];
																		let mut t236 = t232;
																		while t236 != 0 {
																			let j = t236.trailing_zeros() as usize;
																			t236 &= t236 - 1;
																			let t237 = ib2b48bcbbde461c1(l, lid0, splat(u32::MAX), ((t233[16 + j] as u64) << 32 | t233[j] as u64) as usize as *const u8, t234[j]);
																			t235[j] = vgetq_lane_u32::<0>(t237[0]);
																		}
																		t231 = core::mem::transmute::<[u32; 16], R<1>>(t235);
																	} else {
																		t231 = i35bdedd5006cfd63(l, lid0, t230, x4, x20);
																	}
																	t228 = R([vbslq_u32(t230[0], t231[0], t228[0])]);
																}
																x21 = t228;
																let t238 = splat(31u32);
																let t239: R<1> = R([vceqq_u32(x21[0], t238[0])]);
																let t240 = splat(32u32);
																let t241: R<1> = R([vceqq_u32(x21[0], t240[0])]);
																let t242: R<1> = R([vorrq_u32(t239[0], t241[0])]);
																let t243: R<1> = R([vandq_u32(t219[0], t242[0])]);
																let mut t244: R<1> = t242;
																if any(&t243) {
																	let t245: R<2>;
																	let t246 = bits(&t243);
																	if t246.count_ones() <= 2 {
																		let t247 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
																		let mut t248 = [0u32; 32];
																		let mut t249 = t246;
																		while t249 != 0 {
																			let j = t249.trailing_zeros() as usize;
																			t249 &= t249 - 1;
																			let t250 = icd45087a90455ab4(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(272)), t247[j]);
																			let t251: u64 = t250 as u64;
																			t248[j] = t251 as u32;
																			t248[16 + j] = (t251 >> 32) as u32;
																		}
																		t245 = core::mem::transmute::<[u32; 32], R<2>>(t248);
																	} else {
																		let t252: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(272))]);
																		let t253: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(272))]);
																		let t254 = cat_w(lo(t252), lo(t253));
																		let t255 = splat64(x0b as usize as u64) + t254;
																		let t256 = cat_w(lo(t255), hi(t255));
																		t245 = i2e36442fbb214c05(l, lid0, t243, t256, x19);
																	}
																	let t257 = ix_on(t243, t0);
																	let t258 = ld_u64(x0b.wrapping_add(216u64 as usize) as *const u8, t257, 272);
																	let t259 = eq64(t245, t258);
																	t244 = R([vbslq_u32(t243[0], t259[0], t244[0])]);
																}
																let t260: R<1> = R([vandq_u32(t219[0], t244[0])]);
																if any(&t260) {
																	let t261: R<1>;
																	let t262 = bits(&t260);
																	if t262.count_ones() <= 2 {
																		let t263 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
																		let t264 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
																		let mut t265 = [0u32; 16];
																		let mut t266 = t262;
																		while t266 != 0 {
																			let j = t266.trailing_zeros() as usize;
																			t266 &= t266 - 1;
																			let t267 = icf57b15e9e57f911(l, lid0, splat(u32::MAX), ((t263[16 + j] as u64) << 32 | t263[j] as u64) as usize as *const u8, t264[j], 34u32);
																			t265[j] = vgetq_lane_u32::<0>(t267[0]);
																		}
																		t261 = core::mem::transmute::<[u32; 16], R<1>>(t265);
																	} else {
																		t261 = i407712e04a9c783a(l, lid0, t260, x4, x14, 34u32);
																	}
																	x22 = t261;
																	let t268: R<1> = R([vceqq_u32(x22[0], t22[0])]);
																	let t269: R<1> = R([vandq_u32(t260[0], t268[0])]);
																	if any(&t269) {
																		let mut t270 = t269;
																		loop {
																			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t270[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																			let t271 = splat(12u32);
																			res = R([vbslq_u32(t270[0], t271[0], res[0])]);
																			live = R([vbicq_u32(live[0], t270[0])]);
																			t270 = R([vandq_u32(t270[0], live[0])]);
																			if any(&t270) {
																				let t272 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																				t270 = R([vandq_u32(t270[0], t272[0])]);
																			}
																			if !any(&t270) { break; }
																		}
																	}
																	let t273: R<1> = R([vbicq_u32(vandq_u32(t260[0], live[0]), t140[0])]);
																	if any(&t273) {
																		let t274: R<1> = R([vceqq_u32(x21[0], t238[0])]);
																		let t275: R<1> = R([vandq_u32(t273[0], t274[0])]);
																		if any(&t275) {
																			let t276: R<1>;
																			let t277 = bits(&t275);
																			if t277.count_ones() <= 2 {
																				let t278 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
																				let t279 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
																				let mut t280 = [0u32; 16];
																				let mut t281 = t277;
																				while t281 != 0 {
																					let j = t281.trailing_zeros() as usize;
																					t281 &= t281 - 1;
																					let t282 = icf57b15e9e57f911(l, lid0, splat(u32::MAX), ((t278[16 + j] as u64) << 32 | t278[j] as u64) as usize as *const u8, t279[j], 39u32);
																					t280[j] = vgetq_lane_u32::<0>(t282[0]);
																				}
																				t276 = core::mem::transmute::<[u32; 16], R<1>>(t280);
																			} else {
																				t276 = i407712e04a9c783a(l, lid0, t275, x4, x20, 39u32);
																			}
																			x23 = t276;
																			let t283: R<1> = R([vceqq_u32(x23[0], t22[0])]);
																			let t284: R<1> = R([vandq_u32(t275[0], t283[0])]);
																			if any(&t284) {
																				let mut t285 = t284;
																				loop {
																					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t285[0], x20[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																					let t286 = splat(16u32);
																					res = R([vbslq_u32(t285[0], t286[0], res[0])]);
																					live = R([vbicq_u32(live[0], t285[0])]);
																					t285 = R([vandq_u32(t285[0], live[0])]);
																					if any(&t285) {
																						let t287 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																						t285 = R([vandq_u32(t285[0], t287[0])]);
																					}
																					if !any(&t285) { break; }
																				}
																			}
																			let t288: R<1> = R([vbicq_u32(vandq_u32(t275[0], live[0]), t140[0])]);
																			if any(&t288) {
																				let t289 = ix_on(t288, t0);
																				let t290 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t289, 272);
																				let t291 = sx64(x13);
																				let t292 = ix_on(t288, t0);
																				let t293 = ld_u64(x0b.wrapping_add(208u64 as usize) as *const u8, t292, 272);
																				let t294: R<2>;
																				let t295 = bits(&t288);
																				if t295.count_ones() <= 2 {
																					let t296 = core::mem::transmute::<R<1>, [u32; 16]>(x23);
																					let mut t297 = [0u32; 32];
																					let mut t298 = t295;
																					while t298 != 0 {
																						let j = t298.trailing_zeros() as usize;
																						t298 &= t298 - 1;
																						let t299 = icd45087a90455ab4(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(272)), t296[j]);
																						let t300: u64 = t299 as u64;
																						t297[j] = t300 as u32;
																						t297[16 + j] = (t300 >> 32) as u32;
																					}
																					t294 = core::mem::transmute::<[u32; 32], R<2>>(t297);
																				} else {
																					let t301: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(272))]);
																					let t302: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(272))]);
																					let t303 = cat_w(lo(t301), lo(t302));
																					let t304 = splat64(x0b as usize as u64) + t303;
																					let t305 = cat_w(lo(t304), hi(t304));
																					t294 = i2e36442fbb214c05(l, lid0, t288, t305, x23);
																				}
																				let t306 = cat_w(lo(x2), Z1);
																				let t307 = splat64(((-1i32) as i64) as u64);
																				ie111cecce1a06da3(l, lid0, t288, x1b, x1i, 1u32, t290, t306, t291, t307, t293, t294);
																				let t308: R<1>;
																				let t309 = bits(&t288);
																				if t309.count_ones() <= 2 {
																					let t310 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
																					let t311 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
																					let mut t312 = [0u32; 16];
																					let mut t313 = t309;
																					while t313 != 0 {
																						let j = t313.trailing_zeros() as usize;
																						t313 &= t313 - 1;
																						let t314 = icf57b15e9e57f911(l, lid0, splat(u32::MAX), ((t310[16 + j] as u64) << 32 | t310[j] as u64) as usize as *const u8, t311[j], 30u32);
																						t312[j] = vgetq_lane_u32::<0>(t314[0]);
																					}
																					t308 = core::mem::transmute::<[u32; 16], R<1>>(t312);
																				} else {
																					t308 = i407712e04a9c783a(l, lid0, t288, x4, x20, 30u32);
																				}
																				x24 = t308;
																				let t315: R<1> = R([vcneq_u32(x24[0], t22[0])]);
																				let t316: R<1> = R([vandq_u32(t288[0], t315[0])]);
																				if any(&t316) {
																					let mut t317 = t316;
																					loop {
																						x25 = ifd33ec7eada374e1(l, lid0, t317, x0b, x0i, x1b, x1i, x2, x13, x24, &mut (*x3));
																						let t318: R<1> = R([vcneq_u32(x25[0], t22[0])]);
																						let t319: R<1> = R([vandq_u32(t317[0], t318[0])]);
																						{
																							res = R([vbslq_u32(t319[0], x25[0], res[0])]);
																							live = R([vbicq_u32(live[0], t319[0])]);
																						}
																						t317 = R([vandq_u32(t317[0], live[0])]);
																						if any(&t317) {
																							let t320 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																							t317 = R([vandq_u32(t317[0], t320[0])]);
																						}
																						if !any(&t317) { break; }
																					}
																				}
																			}
																		}
																		let t321: R<1> = R([vbicq_u32(t273[0], t274[0])]);
																		if any(&t321) {
																			let t322: R<1>;
																			let t323 = bits(&t321);
																			if t323.count_ones() <= 2 {
																				let t324 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
																				let t325 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
																				let mut t326 = [0u32; 16];
																				let mut t327 = t323;
																				while t327 != 0 {
																					let j = t327.trailing_zeros() as usize;
																					t327 &= t327 - 1;
																					let t328 = icf57b15e9e57f911(l, lid0, splat(u32::MAX), ((t324[16 + j] as u64) << 32 | t324[j] as u64) as usize as *const u8, t325[j], 35u32);
																					t326[j] = vgetq_lane_u32::<0>(t328[0]);
																				}
																				t322 = core::mem::transmute::<[u32; 16], R<1>>(t326);
																			} else {
																				t322 = i407712e04a9c783a(l, lid0, t321, x4, x20, 35u32);
																			}
																			x26 = t322;
																			let t329: R<1> = R([vceqq_u32(x26[0], t22[0])]);
																			let t330: R<1> = R([vandq_u32(t321[0], t329[0])]);
																			if any(&t330) {
																				let mut t331 = t330;
																				loop {
																					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t331[0], x20[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																					let t332 = splat(17u32);
																					res = R([vbslq_u32(t331[0], t332[0], res[0])]);
																					live = R([vbicq_u32(live[0], t331[0])]);
																					t331 = R([vandq_u32(t331[0], live[0])]);
																					if any(&t331) {
																						let t333 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																						t331 = R([vandq_u32(t331[0], t333[0])]);
																					}
																					if !any(&t331) { break; }
																				}
																			}
																			let t334: R<1> = R([vbicq_u32(vandq_u32(t321[0], live[0]), t140[0])]);
																			if any(&t334) {
																				let t335 = ix_on(t334, t0);
																				let t336 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t335, 272);
																				let t337 = sx64(x13);
																				let t338 = ix_on(t334, t0);
																				let t339 = ld_u64(x0b.wrapping_add(208u64 as usize) as *const u8, t338, 272);
																				let t340: R<2>;
																				let t341 = bits(&t334);
																				if t341.count_ones() <= 2 {
																					let t342 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
																					let mut t343 = [0u32; 32];
																					let mut t344 = t341;
																					while t344 != 0 {
																						let j = t344.trailing_zeros() as usize;
																						t344 &= t344 - 1;
																						let t345 = icd45087a90455ab4(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(272)), t342[j]);
																						let t346: u64 = t345 as u64;
																						t343[j] = t346 as u32;
																						t343[16 + j] = (t346 >> 32) as u32;
																					}
																					t340 = core::mem::transmute::<[u32; 32], R<2>>(t343);
																				} else {
																					let t347: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(272))]);
																					let t348: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(272))]);
																					let t349 = cat_w(lo(t347), lo(t348));
																					let t350 = splat64(x0b as usize as u64) + t349;
																					let t351 = cat_w(lo(t350), hi(t350));
																					t340 = i2e36442fbb214c05(l, lid0, t334, t351, x26);
																				}
																				let t352 = cat_w(lo(x2), Z1);
																				let t353 = splat64(((-1i32) as i64) as u64);
																				ie111cecce1a06da3(l, lid0, t334, x1b, x1i, 1u32, t336, t352, t337, t353, t339, t340);
																				x27 = 0u32;
																				let mut t354 = t334;
																				loop {
																					let t355 = splat(if x27 < 2u32 { u32::MAX } else { 0 });
																					t354 = R([vandq_u32(t354[0], t355[0])]);
																					if !any(&t354) { break; }
																					let t356: u32;
																					if ((x27) == (0u32)) {
																						t356 = 34u32;
																					} else {
																						t356 = 36u32;
																					}
																					let t357: R<1>;
																					let t358 = bits(&t354);
																					if t358.count_ones() <= 2 {
																						let t359 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
																						let t360 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
																						let mut t361 = [0u32; 16];
																						let mut t362 = t358;
																						while t362 != 0 {
																							let j = t362.trailing_zeros() as usize;
																							t362 &= t362 - 1;
																							let t363 = icf57b15e9e57f911(l, lid0, splat(u32::MAX), ((t359[16 + j] as u64) << 32 | t359[j] as u64) as usize as *const u8, t360[j], t356);
																							t361[j] = vgetq_lane_u32::<0>(t363[0]);
																						}
																						t357 = core::mem::transmute::<[u32; 16], R<1>>(t361);
																					} else {
																						t357 = i407712e04a9c783a(l, lid0, t354, x4, x20, t356);
																					}
																					x28 = t357;
																					let t364: R<1> = R([vceqq_u32(x28[0], t22[0])]);
																					let t365: R<1> = R([vandq_u32(t354[0], t364[0])]);
																					if any(&t365) {
																						let mut t366 = t365;
																						loop {
																							(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t366[0], x20[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																							let t367 = splat(18u32);
																							res = R([vbslq_u32(t366[0], t367[0], res[0])]);
																							live = R([vbicq_u32(live[0], t366[0])]);
																							t366 = R([vandq_u32(t366[0], live[0])]);
																							if any(&t366) {
																								let t368 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																								t366 = R([vandq_u32(t366[0], t368[0])]);
																							}
																							if !any(&t366) { break; }
																						}
																					}
																					let t369: R<1> = R([vandq_u32(t354[0], live[0])]);
																					if any(&t369) {
																						let t370 = ix_on(t369, t0);
																						let t371 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t370, 272);
																						let t372 = sx64(x13);
																						let t373 = cat_w(lo(x2), Z1);
																						let t374 = splat64(((-1i32) as i64) as u64);
																						let t375 = splat64((x27 as i64) as u64);
																						let t376 = cat_w(lo(x28), Z1);
																						ie111cecce1a06da3(l, lid0, t369, x1b, x1i, 2u32, t371, t373, t372, t374, t375, t376);
																						let mut t377 = t369;
																						loop {
																							x29 = ibdc5f5ce9201739f(l, lid0, t377, x0b, x0i, x1b, x1i, x28, &mut (*x3));
																							let t378: R<1> = R([vcneq_u32(x29[0], t22[0])]);
																							let t379: R<1> = R([vandq_u32(t377[0], t378[0])]);
																							{
																								res = R([vbslq_u32(t379[0], x29[0], res[0])]);
																								live = R([vbicq_u32(live[0], t379[0])]);
																							}
																							t377 = R([vandq_u32(t377[0], live[0])]);
																							if any(&t377) {
																								let t380 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																								t377 = R([vandq_u32(t377[0], t380[0])]);
																							}
																							if !any(&t377) { break; }
																						}
																					}
																					let t381: R<1> = R([vandq_u32(t354[0], live[0])]);
																					let t382 = x27;
																					x27 = x27.wrapping_add(1u32);
																					t354 = R([vandq_u32(t354[0], live[0])]);
																				}
																			}
																		}
																		let t383: R<1> = R([vbicq_u32(vandq_u32(t273[0], live[0]), t140[0])]);
																		if any(&t383) {
																			let t384 = ix_on(t383, t0);
																			let t385 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t384, 272);
																			let t386 = sx64(x13);
																			let t387 = cat_w(lo(x2), Z1);
																			let t388 = splat64(((-1i32) as i64) as u64);
																			let t389 = splat64(((-1i32) as i64) as u64);
																			let t390 = cat_w(lo(x22), Z1);
																			ie111cecce1a06da3(l, lid0, t383, x1b, x1i, 2u32, t385, t387, t386, t388, t389, t390);
																			let mut t391 = t383;
																			loop {
																				x30 = ibdc5f5ce9201739f(l, lid0, t391, x0b, x0i, x1b, x1i, x22, &mut (*x3));
																				let t392: R<1> = R([vcneq_u32(x30[0], t22[0])]);
																				let t393: R<1> = R([vandq_u32(t391[0], t392[0])]);
																				{
																					res = R([vbslq_u32(t393[0], x30[0], res[0])]);
																					live = R([vbicq_u32(live[0], t393[0])]);
																				}
																				t391 = R([vandq_u32(t391[0], live[0])]);
																				if any(&t391) {
																					let t394 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																					t391 = R([vandq_u32(t391[0], t394[0])]);
																				}
																				if !any(&t391) { break; }
																			}
																			let t395: R<1> = R([vbicq_u32(vandq_u32(t383[0], live[0]), t140[0])]);
																			if any(&t395) {
																				let t396 = x13;
																				x13 = R([vsubq_u32(x13[0], t395[0])]);
																				t140 = R([vorrq_u32(t140[0], t395[0])]);
																			}
																		}
																	}
																}
																let t397: R<1> = R([vbicq_u32(vandq_u32(t219[0], live[0]), t140[0])]);
																if any(&t397) {
																	let t398 = ix_on(t397, t0);
																	let t399 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t398, 272);
																	let t400 = sx64(x13);
																	let t401 = ix_on(t397, t0);
																	let t402 = ld_u64(x0b.wrapping_add(200u64 as usize) as *const u8, t401, 272);
																	let t403: R<2>;
																	let t404 = bits(&t397);
																	if t404.count_ones() <= 2 {
																		let t405 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
																		let mut t406 = [0u32; 32];
																		let mut t407 = t404;
																		while t407 != 0 {
																			let j = t407.trailing_zeros() as usize;
																			t407 &= t407 - 1;
																			let t408 = icd45087a90455ab4(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(272)), t405[j]);
																			let t409: u64 = t408 as u64;
																			t406[j] = t409 as u32;
																			t406[16 + j] = (t409 >> 32) as u32;
																		}
																		t403 = core::mem::transmute::<[u32; 32], R<2>>(t406);
																	} else {
																		let t410: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(272))]);
																		let t411: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(272))]);
																		let t412 = cat_w(lo(t410), lo(t411));
																		let t413 = splat64(x0b as usize as u64) + t412;
																		let t414 = cat_w(lo(t413), hi(t413));
																		t403 = i2e36442fbb214c05(l, lid0, t397, t414, x19);
																	}
																	let t415 = cat_w(lo(x2), Z1);
																	let t416 = splat64(((-1i32) as i64) as u64);
																	ie111cecce1a06da3(l, lid0, t397, x1b, x1i, 1u32, t399, t415, t400, t416, t402, t403);
																	x31 = 0u32;
																	let mut t417 = t397;
																	loop {
																		let t418 = splat(if x31 < 2u32 { u32::MAX } else { 0 });
																		t417 = R([vandq_u32(t417[0], t418[0])]);
																		if !any(&t417) { break; }
																		let t419: u32;
																		if ((x31) == (0u32)) {
																			t419 = 34u32;
																		} else {
																			t419 = 36u32;
																		}
																		let t420: R<1>;
																		let t421 = bits(&t417);
																		if t421.count_ones() <= 2 {
																			let t422 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
																			let t423 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
																			let mut t424 = [0u32; 16];
																			let mut t425 = t421;
																			while t425 != 0 {
																				let j = t425.trailing_zeros() as usize;
																				t425 &= t425 - 1;
																				let t426 = icf57b15e9e57f911(l, lid0, splat(u32::MAX), ((t422[16 + j] as u64) << 32 | t422[j] as u64) as usize as *const u8, t423[j], t419);
																				t424[j] = vgetq_lane_u32::<0>(t426[0]);
																			}
																			t420 = core::mem::transmute::<[u32; 16], R<1>>(t424);
																		} else {
																			t420 = i407712e04a9c783a(l, lid0, t417, x4, x14, t419);
																		}
																		x32 = t420;
																		let t427: R<1> = R([vceqq_u32(x32[0], t22[0])]);
																		let t428: R<1> = R([vandq_u32(t417[0], t427[0])]);
																		if any(&t428) {
																			let mut t429 = t428;
																			loop {
																				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t429[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																				let t430 = splat(12u32);
																				res = R([vbslq_u32(t429[0], t430[0], res[0])]);
																				live = R([vbicq_u32(live[0], t429[0])]);
																				t429 = R([vandq_u32(t429[0], live[0])]);
																				if any(&t429) {
																					let t431 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																					t429 = R([vandq_u32(t429[0], t431[0])]);
																				}
																				if !any(&t429) { break; }
																			}
																		}
																		let t432: R<1> = R([vandq_u32(t417[0], live[0])]);
																		if any(&t432) {
																			let t433 = ix_on(t432, t0);
																			let t434 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t433, 272);
																			let t435 = sx64(x13);
																			let t436 = cat_w(lo(x2), Z1);
																			let t437 = splat64(((-1i32) as i64) as u64);
																			let t438 = splat64((x31 as i64) as u64);
																			let t439 = cat_w(lo(x32), Z1);
																			ie111cecce1a06da3(l, lid0, t432, x1b, x1i, 2u32, t434, t436, t435, t437, t438, t439);
																			let mut t440 = t432;
																			loop {
																				x33 = ibdc5f5ce9201739f(l, lid0, t440, x0b, x0i, x1b, x1i, x32, &mut (*x3));
																				let t441: R<1> = R([vcneq_u32(x33[0], t22[0])]);
																				let t442: R<1> = R([vandq_u32(t440[0], t441[0])]);
																				{
																					res = R([vbslq_u32(t442[0], x33[0], res[0])]);
																					live = R([vbicq_u32(live[0], t442[0])]);
																				}
																				t440 = R([vandq_u32(t440[0], live[0])]);
																				if any(&t440) {
																					let t443 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																					t440 = R([vandq_u32(t440[0], t443[0])]);
																				}
																				if !any(&t440) { break; }
																			}
																		}
																		let t444: R<1> = R([vandq_u32(t417[0], live[0])]);
																		let t445 = x31;
																		x31 = x31.wrapping_add(1u32);
																		t417 = R([vandq_u32(t417[0], live[0])]);
																	}
																}
															}
														}
														let t446: R<1> = R([vbicq_u32(t203[0], t205[0])]);
														if any(&t446) {
															let mut t447 = t446;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t447[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																let t448 = splat(13u32);
																res = R([vbslq_u32(t447[0], t448[0], res[0])]);
																live = R([vbicq_u32(live[0], t447[0])]);
																t447 = R([vandq_u32(t447[0], live[0])]);
																if any(&t447) {
																	let t449 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t447 = R([vandq_u32(t447[0], t449[0])]);
																}
																if !any(&t447) { break; }
															}
														}
													}
												}
												let t450: R<1> = R([vbicq_u32(vandq_u32(t150[0], live[0]), t140[0])]);
												if any(&t450) {
													let t451 = x13;
													x13 = R([vsubq_u32(x13[0], t450[0])]);
												}
											}
											let t452: R<1> = R([vandq_u32(t138[0], live[0])]);
											let t453: R<1>;
											let t454 = bits(&t452);
											if t454.count_ones() <= 2 {
												let t455 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
												let t456 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
												let t457 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
												let mut t458 = [0u32; 16];
												let mut t459 = t454;
												while t459 != 0 {
													let j = t459.trailing_zeros() as usize;
													t459 &= t459 - 1;
													let t460 = i3f69060f908daa37(l, lid0, splat(u32::MAX), ((t455[16 + j] as u64) << 32 | t455[j] as u64) as usize as *const u8, t456[j], t457[j]);
													t458[j] = vgetq_lane_u32::<0>(t460[0]);
												}
												t453 = core::mem::transmute::<[u32; 16], R<1>>(t458);
											} else {
												t453 = i4cd3f952feb2586f(l, lid0, t452, x4, x12, x14);
											}
											x14 = R([vbslq_u32(t452[0], t453[0], x14[0])]);
											t138 = R([vandq_u32(t138[0], live[0])]);
										}
										if any(&live) {
											res = R([vbslq_u32(live[0], t22[0], res[0])]);
											live = R([vbicq_u32(live[0], live[0])]);
										}
									}
								}
							}
						}
					}
				}
			}
		}
	}
	res
}

/// `k0_pass_keep_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb4d7ce10ef9570f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: *const u8 = core::ptr::null();
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: bool = false;
	let mut x34: u32 = 0;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x46: u32 = 0;
	let mut x47: u32 = 0;
	let mut x51: u32 = 0;
	let mut x52: u32 = 0;
	let [mut x19, mut x28, mut x29, mut x35, mut x36, mut x39, mut x40, mut x41, mut x42, mut x45, mut x48, mut x49, mut x50, mut x43_0, mut x44_0, mut x43_4, mut x44_4] = [Z1; 17];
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
	x15 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if (((x15.wrapping_add(320usize) as *const u64).read_unaligned()) != (18446744073709551615u64)) {
		return;
	}
	x16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
		i1524a186ede64168(l, lid0, splat(u32::MAX));
		x20 = 0u32;
		't15: loop {
			if !(x20 < 9u32) { break; }
			if (((x15.wrapping_add((((352u32).wrapping_add((4u32).wrapping_mul(x20))) as u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
				return;
			}
			let t16 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		x21 = i57debe07090db760(l, lid0, splat(u32::MAX), arg0, arg2);
		x22 = iedeb8262966b3b5c(l, lid0, splat(u32::MAX), x21);
		x23 = iec67ed22902865fc(l, lid0, splat(u32::MAX), x15, x22);
		x24 = 32u32.wrapping_add(43u32 & (!7u32));
		x25 = 0u32;
		x26 = 0u32;
		loop {
			if !(x26 < x22) { break; }
			x27 = x9.wrapping_add(x26);
			let t17 = iota(x27);
			let t18 = splat(x22);
			let t19: R<1> = R([vcltq_u32(t17[0], t18[0])]);
			let mut t20: R<1> = t19;
			if any(&t19) {
				let t21: R<2>;
				let t22 = bits(&t19);
				if t22.count_ones() <= 2 {
					let mut t23 = [0u32; 32];
					let mut t24 = t22;
					while t24 != 0 {
						let j = t24.trailing_zeros() as usize;
						t24 &= t24 - 1;
						let t25 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x21, x27.wrapping_add(j as u32));
						let t26: u64 = t25 as u64;
						t23[j] = t26 as u32;
						t23[16 + j] = (t26 >> 32) as u32;
					}
					t21 = core::mem::transmute::<[u32; 32], R<2>>(t23);
				} else {
					t21 = iad27f547e8f12d89(l, lid0, t19, x21, t17);
				}
				let t27: R<1> = R([t21[0]]);
				let t28: R<1>;
				let t29 = bits(&t19);
				if t29.count_ones() <= 2 {
					let t30 = core::mem::transmute::<R<1>, [u32; 16]>(t27);
					let mut t31 = [0u32; 16];
					let mut t32 = t29;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = ifcde96c37288530d(l, lid0, splat(u32::MAX), x16, t30[j]);
						t31[j] = t33;
					}
					t28 = core::mem::transmute::<[u32; 16], R<1>>(t31);
				} else {
					t28 = i91a10868578f1ad4(l, lid0, t19, x16, t27);
				}
				let t34 = splat(4294967295u32);
				let t35: R<1> = R([vceqq_u32(t28[0], t34[0])]);
				t20 = R([vbslq_u32(t19[0], t35[0], t20[0])]);
			}
			x28 = t20;
			let mut t36 = Z1;
			let t37: R<1> = R([vmvnq_u32(x28[0])]);
			{
				let t38 = splat(1u32);
				t36 = R([vbslq_u32(x28[0], t38[0], t36[0])]);
			}
			{
				let t39 = Z1;
				t36 = R([vbslq_u32(t37[0], t39[0], t36[0])]);
			}
			let t40 = i1900aeba042390b3(l, lid0, splat(u32::MAX), t36, x9, x10, arg8);
			x25 = x25.wrapping_add(t40);
			x26 = x26.wrapping_add(x10);
		}
		let t41 = splat(x25);
		x25 = i1f7bb67239c20698(l, lid0, splat(u32::MAX), t41, x9, arg8);
		let t42 = Z1;
		x29 = t42;
		if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
		} else {
			let t43 = iota(x9);
			let t44: R<1> = R([vceqq_u32(t43[0], t42[0])]);
			let t45: R<1> = R([vandq_u32(live[0], t44[0])]);
			{
				let t46: R<1>;
				let t47 = bits(&t45);
				let mut t48 = [0u32; 16];
				let mut t49 = t47;
				while t49 != 0 {
					let j = t49.trailing_zeros() as usize;
					t49 &= t49 - 1;
					let t50 = i1423e850b4f1c39f(l, lid0, x16, x25);
					t48[j] = t50;
				}
				t46 = core::mem::transmute::<[u32; 16], R<1>>(t48);
				x29 = R([vbslq_u32(t45[0], t46[0], x29[0])]);
			}
		}
		x30 = i1f7bb67239c20698(l, lid0, splat(u32::MAX), x29, x9, arg8);
		x31 = i882a268fddb8d7ab(l, lid0, splat(u32::MAX), x16, x25);
		let t51 = icdebbcf750390b4c(l, lid0, splat(u32::MAX), x16);
		let t52: u32;
		if ((x31) != (t51)) {
			t52 = 32u32.wrapping_add(4u32.wrapping_mul(x31));
		} else {
			t52 = 0u32;
		}
		x32 = t52;
		let t53: u64 = 384u64.wrapping_add((x16.wrapping_add(352usize) as *const u64).read_unaligned()).wrapping_add(x32 as u64).wrapping_add((x25.wrapping_sub(x30) as u64).wrapping_mul(x24 as u64));
		x33 = i13d2d51d43a9d28e(l, lid0, splat(u32::MAX), arg5, 13u32, t53);
		let t54: u32;
		if x33 {
			t54 = 1u32;
		} else {
			t54 = 0u32;
		}
		let t55 = splat(t54);
		let t56 = i84c8f47fe652d41b(l, lid0, splat(u32::MAX), t55, x9, x10, arg8);
		let t57 = splat(t56);
		let t58 = i1f7bb67239c20698(l, lid0, splat(u32::MAX), t57, x9, arg8);
		if ((t58) == (0u32)) {
			return;
		}
		if ((x32) != (0u32)) {
			i927a4c6973d7f8c3(l, lid0, splat(u32::MAX), x16, x31, x9, x10);
		}
		x34 = 384u32.wrapping_add((x16.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
		x35 = t42;
		x36 = t42;
		x37 = 0u32;
		loop {
			if !(x37 < x22) { break; }
			x38 = x9.wrapping_add(x37);
			x39 = t42;
			let t59 = splat(4294967295u32);
			x40 = t59;
			x41 = t42;
			if (((x38) as u64 + 15) <= u32::MAX as u64 && ((x38) as u64) >= ((x22) as u64)) {
			} else if ((x38) as u64 + 15) < ((x22) as u64) {
				let t60 = iota(x38);
				let t61 = iad27f547e8f12d89(l, lid0, splat(u32::MAX), x21, t60);
				x39 = R([t61[0]]);
				x40 = i91a10868578f1ad4(l, lid0, splat(u32::MAX), x16, x39);
				let t62: R<1>;
				if (4u32) == 4u32 && ((x38.wrapping_mul(4u32).wrapping_add(420u32)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 {
					let t63 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(420u32) as usize) * 1);
					t62 = R(core::array::from_fn(|r| vld1q_u32((t63 as *const u32).add(16 * r))));
				} else {
					let mut t64 = Z1;
					if ((x38.wrapping_mul(4u32).wrapping_add(420u32)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 {
						let t65 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(420u32) as usize) * 1);
						let t66 = (4u32 as usize) * 1;
						t64 = ldj_u32(|j| t65.add(j * t66) as *const u8);
					} else {
						let t67: R<1> = R([vmlaq_u32(vdupq_n_u32(x38.wrapping_mul(4u32).wrapping_add(420u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
						t64 = ld_u32(x15 as *const u8, t67, 1);
					}
					t62 = t64;
				}
				x41 = t62;
			} else {
				let t68 = iota(x38);
				let t69 = splat(x22);
				let t70: R<1> = R([vcltq_u32(t68[0], t69[0])]);
				let t71: R<1> = R([vandq_u32(live[0], t70[0])]);
				if any(&t71) {
					let t72: R<2>;
					let t73 = bits(&t71);
					if t73.count_ones() <= 2 {
						let mut t74 = [0u32; 32];
						let mut t75 = t73;
						while t75 != 0 {
							let j = t75.trailing_zeros() as usize;
							t75 &= t75 - 1;
							let t76 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x21, x38.wrapping_add(j as u32));
							let t77: u64 = t76 as u64;
							t74[j] = t77 as u32;
							t74[16 + j] = (t77 >> 32) as u32;
						}
						t72 = core::mem::transmute::<[u32; 32], R<2>>(t74);
					} else {
						t72 = iad27f547e8f12d89(l, lid0, t71, x21, t68);
					}
					let t78: R<1> = R([t72[0]]);
					x39 = R([vbslq_u32(t71[0], t78[0], x39[0])]);
					let t79: R<1>;
					let t80 = bits(&t71);
					if t80.count_ones() <= 2 {
						let t81 = core::mem::transmute::<R<1>, [u32; 16]>(x39);
						let mut t82 = [0u32; 16];
						let mut t83 = t80;
						while t83 != 0 {
							let j = t83.trailing_zeros() as usize;
							t83 &= t83 - 1;
							let t84 = ifcde96c37288530d(l, lid0, splat(u32::MAX), x16, t81[j]);
							t82[j] = t84;
						}
						t79 = core::mem::transmute::<[u32; 16], R<1>>(t82);
					} else {
						t79 = i91a10868578f1ad4(l, lid0, t71, x16, x39);
					}
					x40 = R([vbslq_u32(t71[0], t79[0], x40[0])]);
					let t85: R<1>;
					if (4u32) == 4u32 && ((x38.wrapping_mul(4u32).wrapping_add(420u32)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t71) {
						let t86 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(420u32) as usize) * 1);
						t85 = R(core::array::from_fn(|r| vld1q_u32((t86 as *const u32).add(16 * r))));
					} else {
						let mut t87 = Z1;
						if ((x38.wrapping_mul(4u32).wrapping_add(420u32)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t71) {
							let t88 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(420u32) as usize) * 1);
							let t89 = (4u32 as usize) * 1;
							t87 = ldj_u32(|j| t88.add(j * t89) as *const u8);
						} else {
							let t90: R<1> = R([vmlaq_u32(vdupq_n_u32(x38.wrapping_mul(4u32).wrapping_add(420u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
							let t91 = ix_on(t71, t90);
							t87 = ld_u32(x15 as *const u8, t91, 1);
						}
						t85 = t87;
					}
					x41 = R([vbslq_u32(t71[0], t85[0], x41[0])]);
				}
			}
			let t92: R<1> = R([vceqq_u32(x40[0], t59[0])]);
			let t93 = iota(x38);
			let t94 = splat(x22);
			let t95: R<1> = R([vcltq_u32(t93[0], t94[0])]);
			x42 = R([vandq_u32(t95[0], t92[0])]);
			let mut t96 = Z1;
			let t97: R<1> = R([vmvnq_u32(x42[0])]);
			{
				let t98 = splat(1u32);
				t96 = R([vbslq_u32(x42[0], t98[0], t96[0])]);
			}
			{
				t96 = R([vbslq_u32(t97[0], t42[0], t96[0])]);
			}
			let t99 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), t96, x9, x10, arg8);
			let t100 = iota(0u32);
			x43_0 = ld_u32((t99.as_ptr() as *const u8) as *const u8, t100, 8);
			x43_4 = ld_u32((t99.as_ptr() as *const u8).wrapping_add(4) as *const u8, t100, 8);
			let t101 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), x41, x9, x10, arg8);
			x44_0 = ld_u32((t101.as_ptr() as *const u8) as *const u8, t100, 8);
			x44_4 = ld_u32((t101.as_ptr() as *const u8).wrapping_add(4) as *const u8, t100, 8);
			let t102 = splat(x30);
			let t103: R<1> = R([vcltq_u32(x36[0], t102[0])]);
			let mut t104 = Z1;
			let t105: R<1> = R([vmvnq_u32(t103[0])]);
			{
				let t106 = splat(x30);
				let t107: R<1> = R([vsubq_u32(t106[0], x36[0])]);
				let t108: R<1> = R([vcltq_u32(t107[0], x43_4[0])]);
				let mut t109 = Z1;
				let t110: R<1> = R([vandq_u32(t103[0], t108[0])]);
				let t111: R<1> = R([vbicq_u32(t103[0], t108[0])]);
				{
					let t112 = splat(x30);
					let t113: R<1> = R([vsubq_u32(t112[0], x36[0])]);
					t109 = R([vbslq_u32(t110[0], t113[0], t109[0])]);
				}
				{
					t109 = R([vbslq_u32(t111[0], x43_4[0], t109[0])]);
				}
				t104 = R([vbslq_u32(t103[0], t109[0], t104[0])]);
			}
			{
				t104 = R([vbslq_u32(t105[0], t42[0], t104[0])]);
			}
			x45 = t104;
			if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
			} else {
				let t114 = iota(x9);
				let t115: R<1> = R([vceqq_u32(t114[0], t42[0])]);
				let t116: R<1> = R([vandq_u32(live[0], t115[0])]);
				{
					x46 = 0u32;
					let mut t117 = t116;
					loop {
						let t118 = splat(x46);
						let t119: R<1> = R([vcltq_u32(t118[0], x45[0])]);
						t117 = R([vandq_u32(t117[0], t119[0])]);
						if !any(&t117) { break; }
						x47 = (x16.wrapping_add(376usize) as *const u64).read_unaligned() as u32;
						if any(&t117) { (arg8_x7.wrapping_add((1u32.wrapping_add(x46) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x47); }
						if any(&t117) { (x16.wrapping_add(376usize) as *mut u64).write_unaligned((x16.wrapping_add((x47.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() as u64); }
						let t120: R<1> = R([vandq_u32(t117[0], live[0])]);
						let t121 = x46;
						x46 = x46.wrapping_add(1u32);
					}
				}
			}
			i1524a186ede64168(l, lid0, splat(u32::MAX));
			if (((x38) as u64 + 15) <= u32::MAX as u64 && ((x38) as u64) >= ((x22) as u64)) {
			} else if ((x38) as u64 + 15) < ((x22) as u64) {
				x48 = R([vaddq_u32(x36[0], x43_0[0])]);
				let t122: R<1> = R([vcneq_u32(x40[0], t59[0])]);
				let mut t123 = Z1;
				let t124: R<1> = R([vmvnq_u32(t122[0])]);
				{
					t123 = R([vbslq_u32(t122[0], x40[0], t123[0])]);
				}
				if any(&t124) {
					let t125 = splat(x30);
					let t126: R<1> = R([vcltq_u32(x48[0], t125[0])]);
					let mut t127 = Z1;
					let t128: R<1> = R([vandq_u32(t124[0], t126[0])]);
					let t129: R<1> = R([vbicq_u32(t124[0], t126[0])]);
					if any(&t128) {
						let t130 = splat(1u32);
						let t131: R<1> = R([vaddq_u32(t130[0], x43_0[0])]);
						let t132 = ix_on(t128, t131);
						let t133 = arg8_x7 as *const u32;
						let mut t134 = Z1;
						let t135 = words1(t132);
						t134 = ldj_u32(|j| t133.add(t135[j] as usize) as *const u8);
						t127 = R([vbslq_u32(t128[0], t134[0], t127[0])]);
					}
					{
						let t136 = splat(x30);
						let t137: R<1> = R([vsubq_u32(x48[0], t136[0])]);
						let t138 = splat(x24);
						let t139: R<1> = R([vmulq_u32(t137[0], t138[0])]);
						let t140 = splat(x34);
						let t141: R<1> = R([vaddq_u32(t140[0], t139[0])]);
						t127 = R([vbslq_u32(t129[0], t141[0], t127[0])]);
					}
					t123 = R([vbslq_u32(t124[0], t127[0], t123[0])]);
				}
				x49 = t123;
				x50 = R([vaddq_u32(x35[0], x44_0[0])]);
				let t142 = splat(4u32);
				let t143: R<1> = R([vaddq_u32(x49[0], t142[0])]);
				let t144 = words1(t143);
				stjf_u32(t42, |j| (x16 as *mut u8).add(t144[j] as usize * 1));
				x51 = 0u32;
				loop {
					if !(x51 < 4u32) { break; }
					let t145 = splat(0u16 as u32);
					let t146 = words1(x49);
					stjf_u16(t145, |j| (x16.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x51) as u64) as usize) as *mut u8).add(t146[j] as usize * 1));
					let t147 = x51;
					x51 = x51.wrapping_add(1u32);
				}
				let t148 = splat(24u32);
				let t149: R<1> = R([vaddq_u32(x49[0], t148[0])]);
				let t150 = splat(9u32);
				let t151 = words1(t149);
				stjf_u32(t150, |j| (x16 as *mut u8).add(t151[j] as usize * 1));
				let t152 = splat(28u32);
				let t153: R<1> = R([vaddq_u32(x49[0], t152[0])]);
				let t154 = words1(t153);
				stjf_u32(t42, |j| (x16 as *mut u8).add(t154[j] as usize * 1));
				x52 = 0u32;
				loop {
					if !(x52 < 9u32) { break; }
					let t155: R<1> = R([vaddq_u32(x50[0], x41[0])]);
					let t156 = i3c3d15d61c7f1a2a(l, lid0, splat(u32::MAX), x15, x22, x23, t155, x52);
					let t157 = i3c3d15d61c7f1a2a(l, lid0, splat(u32::MAX), x15, x22, x23, x50, x52);
					let t158: R<1> = R([vsubq_u32(t156[0], t157[0])]);
					let t159 = splat(32u32);
					let t160: R<1> = R([vaddq_u32(x49[0], t159[0])]);
					let t161 = splat(4u32.wrapping_mul(x52));
					let t162: R<1> = R([vaddq_u32(t160[0], t161[0])]);
					let t163 = words1(t162);
					stjf_u32(t158, |j| (x16 as *mut u8).add(t163[j] as usize * 1));
					let t164 = x52;
					x52 = x52.wrapping_add(1u32);
				}
				let t165 = words1(x49);
				stjf_u32(x39, |j| (x16 as *mut u8).add(t165[j] as usize * 1));
				if any(&x42) {
					i05da7e2a2e2a47e3(l, lid0, x42, x16, x49);
				}
			} else {
				let t166 = splat(x22);
				let t167: R<1> = R([vcltq_u32(t93[0], t166[0])]);
				let t168: R<1> = R([vandq_u32(live[0], t167[0])]);
				if any(&t168) {
					x48 = R([vaddq_u32(x36[0], x43_0[0])]);
					let t169: R<1> = R([vcneq_u32(x40[0], t59[0])]);
					let mut t170 = Z1;
					let t171: R<1> = R([vandq_u32(t168[0], t169[0])]);
					let t172: R<1> = R([vbicq_u32(t168[0], t169[0])]);
					{
						t170 = R([vbslq_u32(t171[0], x40[0], t170[0])]);
					}
					if any(&t172) {
						let t173 = splat(x30);
						let t174: R<1> = R([vcltq_u32(x48[0], t173[0])]);
						let mut t175 = Z1;
						let t176: R<1> = R([vandq_u32(t172[0], t174[0])]);
						let t177: R<1> = R([vbicq_u32(t172[0], t174[0])]);
						if any(&t176) {
							let t178 = splat(1u32);
							let t179: R<1> = R([vaddq_u32(t178[0], x43_0[0])]);
							let t180 = ix_on(t176, t179);
							let t181 = arg8_x7 as *const u32;
							let mut t182 = Z1;
							let t183 = words1(t180);
							t182 = ldj_u32(|j| t181.add(t183[j] as usize) as *const u8);
							t175 = R([vbslq_u32(t176[0], t182[0], t175[0])]);
						}
						{
							let t184 = splat(x30);
							let t185: R<1> = R([vsubq_u32(x48[0], t184[0])]);
							let t186 = splat(x24);
							let t187: R<1> = R([vmulq_u32(t185[0], t186[0])]);
							let t188 = splat(x34);
							let t189: R<1> = R([vaddq_u32(t188[0], t187[0])]);
							t175 = R([vbslq_u32(t177[0], t189[0], t175[0])]);
						}
						t170 = R([vbslq_u32(t172[0], t175[0], t170[0])]);
					}
					x49 = t170;
					x50 = R([vaddq_u32(x35[0], x44_0[0])]);
					let t190 = splat(4u32);
					let t191: R<1> = R([vaddq_u32(x49[0], t190[0])]);
					let t192 = words1(t191);
					stj_u32(t168, t42, |j| (x16 as *mut u8).add(t192[j] as usize * 1));
					x51 = 0u32;
					loop {
						if !(x51 < 4u32) { break; }
						let t193 = splat(0u16 as u32);
						let t194 = words1(x49);
						stj_u16(t168, t193, |j| (x16.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x51) as u64) as usize) as *mut u8).add(t194[j] as usize * 1));
						let t195 = x51;
						x51 = x51.wrapping_add(1u32);
					}
					let t196 = splat(24u32);
					let t197: R<1> = R([vaddq_u32(x49[0], t196[0])]);
					let t198 = splat(9u32);
					let t199 = words1(t197);
					stj_u32(t168, t198, |j| (x16 as *mut u8).add(t199[j] as usize * 1));
					let t200 = splat(28u32);
					let t201: R<1> = R([vaddq_u32(x49[0], t200[0])]);
					let t202 = words1(t201);
					stj_u32(t168, t42, |j| (x16 as *mut u8).add(t202[j] as usize * 1));
					x52 = 0u32;
					loop {
						if !(x52 < 9u32) { break; }
						let t203: R<1> = R([vaddq_u32(x50[0], x41[0])]);
						let t204: R<1>;
						let t205 = bits(&t168);
						if t205.count_ones() <= 2 {
							let t206 = core::mem::transmute::<R<1>, [u32; 16]>(t203);
							let mut t207 = [0u32; 16];
							let mut t208 = t205;
							while t208 != 0 {
								let j = t208.trailing_zeros() as usize;
								t208 &= t208 - 1;
								let t209 = i55cb477c6af1e62f(l, lid0, splat(u32::MAX), x15, x22, x23, t206[j], x52);
								t207[j] = t209;
							}
							t204 = core::mem::transmute::<[u32; 16], R<1>>(t207);
						} else {
							t204 = i3c3d15d61c7f1a2a(l, lid0, t168, x15, x22, x23, t203, x52);
						}
						let t210: R<1>;
						let t211 = bits(&t168);
						if t211.count_ones() <= 2 {
							let t212 = core::mem::transmute::<R<1>, [u32; 16]>(x50);
							let mut t213 = [0u32; 16];
							let mut t214 = t211;
							while t214 != 0 {
								let j = t214.trailing_zeros() as usize;
								t214 &= t214 - 1;
								let t215 = i55cb477c6af1e62f(l, lid0, splat(u32::MAX), x15, x22, x23, t212[j], x52);
								t213[j] = t215;
							}
							t210 = core::mem::transmute::<[u32; 16], R<1>>(t213);
						} else {
							t210 = i3c3d15d61c7f1a2a(l, lid0, t168, x15, x22, x23, x50, x52);
						}
						let t216: R<1> = R([vsubq_u32(t204[0], t210[0])]);
						let t217 = splat(32u32);
						let t218: R<1> = R([vaddq_u32(x49[0], t217[0])]);
						let t219 = splat(4u32.wrapping_mul(x52));
						let t220: R<1> = R([vaddq_u32(t218[0], t219[0])]);
						let t221 = words1(t220);
						stj_u32(t168, t216, |j| (x16 as *mut u8).add(t221[j] as usize * 1));
						let t222 = x52;
						x52 = x52.wrapping_add(1u32);
					}
					let t223 = words1(x49);
					stj_u32(t168, x39, |j| (x16 as *mut u8).add(t223[j] as usize * 1));
					let t224: R<1> = R([vandq_u32(t168[0], x42[0])]);
					if any(&t224) {
						i05da7e2a2e2a47e3(l, lid0, t224, x16, x49);
					}
				}
			}
			x36 = R([vaddq_u32(x36[0], x43_4[0])]);
			x35 = R([vaddq_u32(x35[0], x44_4[0])]);
			i1524a186ede64168(l, lid0, splat(u32::MAX));
			x37 = x37.wrapping_add(x10);
		}
		if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
		} else {
			let t225 = iota(x9);
			let t226: R<1> = R([vceqq_u32(t225[0], t42[0])]);
			let t227: R<1> = R([vandq_u32(live[0], t226[0])]);
			{
				if any(&t227) { (x16.wrapping_add(368usize) as *mut u64).write_unaligned((x16.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(x25 as u64)); }
				if ((x25) > (x30)) {
					if any(&t227) { (x16.wrapping_add(352usize) as *mut u64).write_unaligned(x34.wrapping_add(x25.wrapping_sub(x30).wrapping_mul(x24)).wrapping_sub(384u32) as u64); }
				}
			}
		}
	} else {
		let t228 = iota(x9);
		let t229 = Z1;
		let t230: R<1> = R([vceqq_u32(t228[0], t229[0])]);
		let t231: R<1> = R([vandq_u32(live[0], t230[0])]);
		if any(&t231) {
			x18 = 0u32;
			let mut t232 = t231;
			loop {
				let t233: R<1>;
				let t234 = bits(&t232);
				let mut t235 = [0u32; 16];
				let mut t236 = t234;
				while t236 != 0 {
					let j = t236.trailing_zeros() as usize;
					t236 &= t236 - 1;
					let t237 = i2f8ba3661375c634(l, lid0, x17);
					t235[j] = t237;
				}
				t233 = core::mem::transmute::<[u32; 16], R<1>>(t235);
				let t238 = splat(x18);
				let t239: R<1> = R([vcltq_u32(t238[0], t233[0])]);
				t232 = R([vandq_u32(t232[0], t239[0])]);
				if !any(&t232) { break; }
				let mut t240 = Z1;
				let t241: R<2>;
				let t242 = bits(&t232);
				let mut t243 = [0u32; 32];
				let mut t244 = t242;
				while t244 != 0 {
					let j = t244.trailing_zeros() as usize;
					t244 &= t244 - 1;
					let t245 = ic7474d6b40a5db1b(l, lid0, x17, x18);
					let t246: u64 = t245 as u64;
					t243[j] = t246 as u32;
					t243[16 + j] = (t246 >> 32) as u32;
				}
				t241 = core::mem::transmute::<[u32; 32], R<2>>(t243);
				let t247: R<1> = R([t241[0]]);
				let t248: R<1>;
				let t249 = bits(&t232);
				let t250 = core::mem::transmute::<R<1>, [u32; 16]>(t247);
				let mut t251 = [0u32; 16];
				let mut t252 = t249;
				while t252 != 0 {
					let j = t252.trailing_zeros() as usize;
					t252 &= t252 - 1;
					let t253 = i96e62f9ad7b0f2c5(l, lid0, splat(u32::MAX), x16, t250[j]);
					t251[j] = t253;
				}
				t248 = core::mem::transmute::<[u32; 16], R<1>>(t251);
				x19 = t248;
				let t254 = splat(4294967295u32);
				let t255: R<1> = R([vceqq_u32(x19[0], t254[0])]);
				let t256: R<1> = R([vandq_u32(t232[0], t255[0])]);
				if any(&t256) {
					t240 = R([vorrq_u32(t240[0], t256[0])]);
				}
				let t257: R<1> = R([vbicq_u32(vandq_u32(t232[0], live[0]), t240[0])]);
				if any(&t257) {
					let t258 = words1(x19);
					stj_u32(t257, t254, |j| (x16 as *mut u8).add(t258[j] as usize * 1));
					let t259 = splat(8u32);
					let t260: R<1> = R([vaddq_u32(x19[0], t259[0])]);
					let t261 = splat((x16.wrapping_add(376usize) as *const u64).read_unaligned() as u32);
					let t262 = words1(t260);
					stj_u32(t257, t261, |j| (x16 as *mut u8).add(t262[j] as usize * 1));
					let t263 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
					let t264 = bits(&t257);
					if t264 != 0 { let j = 31 - t264.leading_zeros() as usize; (x16.wrapping_add(376usize) as *mut u64).write_unaligned((t263[j] as usize).wrapping_mul(1) as u64); }
				}
				let t265: R<1> = R([vandq_u32(t232[0], live[0])]);
				let t266 = x18;
				x18 = x18.wrapping_add(1u32);
			}
		}
		i1524a186ede64168(l, lid0, live);
		x20 = 0u32;
		't267: loop {
			if !(x20 < 9u32) { break; }
			if (((x15.wrapping_add((((352u32).wrapping_add((4u32).wrapping_mul(x20))) as u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
				return;
			}
			let t268 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		x21 = i57debe07090db760(l, lid0, live, arg0, arg2);
		x22 = iedeb8262966b3b5c(l, lid0, live, x21);
		x23 = iec67ed22902865fc(l, lid0, live, x15, x22);
		x24 = 32u32.wrapping_add(43u32 & (!7u32));
		x25 = 0u32;
		x26 = 0u32;
		loop {
			if !(x26 < x22) { break; }
			x27 = x9.wrapping_add(x26);
			let t269 = iota(x27);
			let t270 = splat(x22);
			let t271: R<1> = R([vcltq_u32(t269[0], t270[0])]);
			let t272: R<1> = R([vandq_u32(live[0], t271[0])]);
			let mut t273: R<1> = t271;
			if any(&t272) {
				let t274: R<2>;
				let t275 = bits(&t272);
				if t275.count_ones() <= 2 {
					let mut t276 = [0u32; 32];
					let mut t277 = t275;
					while t277 != 0 {
						let j = t277.trailing_zeros() as usize;
						t277 &= t277 - 1;
						let t278 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x21, x27.wrapping_add(j as u32));
						let t279: u64 = t278 as u64;
						t276[j] = t279 as u32;
						t276[16 + j] = (t279 >> 32) as u32;
					}
					t274 = core::mem::transmute::<[u32; 32], R<2>>(t276);
				} else {
					t274 = iad27f547e8f12d89(l, lid0, t272, x21, t269);
				}
				let t280: R<1> = R([t274[0]]);
				let t281: R<1>;
				let t282 = bits(&t272);
				if t282.count_ones() <= 2 {
					let t283 = core::mem::transmute::<R<1>, [u32; 16]>(t280);
					let mut t284 = [0u32; 16];
					let mut t285 = t282;
					while t285 != 0 {
						let j = t285.trailing_zeros() as usize;
						t285 &= t285 - 1;
						let t286 = ifcde96c37288530d(l, lid0, splat(u32::MAX), x16, t283[j]);
						t284[j] = t286;
					}
					t281 = core::mem::transmute::<[u32; 16], R<1>>(t284);
				} else {
					t281 = i91a10868578f1ad4(l, lid0, t272, x16, t280);
				}
				let t287 = splat(4294967295u32);
				let t288: R<1> = R([vceqq_u32(t281[0], t287[0])]);
				t273 = R([vbslq_u32(t272[0], t288[0], t273[0])]);
			}
			x28 = t273;
			let mut t289 = Z1;
			let t290: R<1> = R([vandq_u32(live[0], x28[0])]);
			let t291: R<1> = R([vbicq_u32(live[0], x28[0])]);
			{
				let t292 = splat(1u32);
				t289 = R([vbslq_u32(t290[0], t292[0], t289[0])]);
			}
			{
				t289 = R([vbslq_u32(t291[0], t229[0], t289[0])]);
			}
			let t293 = i1900aeba042390b3(l, lid0, live, t289, x9, x10, arg8);
			x25 = x25.wrapping_add(t293);
			x26 = x26.wrapping_add(x10);
		}
		let t294 = splat(x25);
		x25 = i1f7bb67239c20698(l, lid0, live, t294, x9, arg8);
		x29 = t229;
		let t295: R<1> = R([vceqq_u32(t228[0], t229[0])]);
		let t296: R<1> = R([vandq_u32(live[0], t295[0])]);
		{
			let t297: R<1>;
			let t298 = bits(&t296);
			let mut t299 = [0u32; 16];
			let mut t300 = t298;
			while t300 != 0 {
				let j = t300.trailing_zeros() as usize;
				t300 &= t300 - 1;
				let t301 = i1423e850b4f1c39f(l, lid0, x16, x25);
				t299[j] = t301;
			}
			t297 = core::mem::transmute::<[u32; 16], R<1>>(t299);
			x29 = R([vbslq_u32(t296[0], t297[0], x29[0])]);
		}
		x30 = i1f7bb67239c20698(l, lid0, live, x29, x9, arg8);
		x31 = i882a268fddb8d7ab(l, lid0, live, x16, x25);
		let t302 = icdebbcf750390b4c(l, lid0, live, x16);
		let t303: u32;
		if ((x31) != (t302)) {
			t303 = 32u32.wrapping_add(4u32.wrapping_mul(x31));
		} else {
			t303 = 0u32;
		}
		x32 = t303;
		let t304: u64 = 384u64.wrapping_add((x16.wrapping_add(352usize) as *const u64).read_unaligned()).wrapping_add(x32 as u64).wrapping_add((x25.wrapping_sub(x30) as u64).wrapping_mul(x24 as u64));
		x33 = i13d2d51d43a9d28e(l, lid0, live, arg5, 13u32, t304);
		let t305: u32;
		if x33 {
			t305 = 1u32;
		} else {
			t305 = 0u32;
		}
		let t306 = splat(t305);
		let t307 = i84c8f47fe652d41b(l, lid0, live, t306, x9, x10, arg8);
		let t308 = splat(t307);
		let t309 = i1f7bb67239c20698(l, lid0, live, t308, x9, arg8);
		if ((t309) == (0u32)) {
			return;
		}
		if ((x32) != (0u32)) {
			i927a4c6973d7f8c3(l, lid0, live, x16, x31, x9, x10);
		}
		x34 = 384u32.wrapping_add((x16.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
		x35 = t229;
		x36 = t229;
		x37 = 0u32;
		loop {
			if !(x37 < x22) { break; }
			x38 = x9.wrapping_add(x37);
			x39 = t229;
			let t310 = splat(4294967295u32);
			x40 = t310;
			x41 = t229;
			let t311 = iota(x38);
			let t312 = splat(x22);
			let t313: R<1> = R([vcltq_u32(t311[0], t312[0])]);
			let t314: R<1> = R([vandq_u32(live[0], t313[0])]);
			if any(&t314) {
				let t315: R<2>;
				let t316 = bits(&t314);
				if t316.count_ones() <= 2 {
					let mut t317 = [0u32; 32];
					let mut t318 = t316;
					while t318 != 0 {
						let j = t318.trailing_zeros() as usize;
						t318 &= t318 - 1;
						let t319 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x21, x38.wrapping_add(j as u32));
						let t320: u64 = t319 as u64;
						t317[j] = t320 as u32;
						t317[16 + j] = (t320 >> 32) as u32;
					}
					t315 = core::mem::transmute::<[u32; 32], R<2>>(t317);
				} else {
					t315 = iad27f547e8f12d89(l, lid0, t314, x21, t311);
				}
				let t321: R<1> = R([t315[0]]);
				x39 = R([vbslq_u32(t314[0], t321[0], x39[0])]);
				let t322: R<1>;
				let t323 = bits(&t314);
				if t323.count_ones() <= 2 {
					let t324 = core::mem::transmute::<R<1>, [u32; 16]>(x39);
					let mut t325 = [0u32; 16];
					let mut t326 = t323;
					while t326 != 0 {
						let j = t326.trailing_zeros() as usize;
						t326 &= t326 - 1;
						let t327 = ifcde96c37288530d(l, lid0, splat(u32::MAX), x16, t324[j]);
						t325[j] = t327;
					}
					t322 = core::mem::transmute::<[u32; 16], R<1>>(t325);
				} else {
					t322 = i91a10868578f1ad4(l, lid0, t314, x16, x39);
				}
				x40 = R([vbslq_u32(t314[0], t322[0], x40[0])]);
				let t328: R<1>;
				if (4u32) == 4u32 && ((x38.wrapping_mul(4u32).wrapping_add(420u32)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t314) {
					let t329 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(420u32) as usize) * 1);
					t328 = R(core::array::from_fn(|r| vld1q_u32((t329 as *const u32).add(16 * r))));
				} else {
					let mut t330 = Z1;
					if ((x38.wrapping_mul(4u32).wrapping_add(420u32)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t314) {
						let t331 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(420u32) as usize) * 1);
						let t332 = (4u32 as usize) * 1;
						t330 = ldj_u32(|j| t331.add(j * t332) as *const u8);
					} else {
						let t333: R<1> = R([vmlaq_u32(vdupq_n_u32(x38.wrapping_mul(4u32).wrapping_add(420u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
						let t334 = ix_on(t314, t333);
						t330 = ld_u32(x15 as *const u8, t334, 1);
					}
					t328 = t330;
				}
				x41 = R([vbslq_u32(t314[0], t328[0], x41[0])]);
			}
			let t335: R<1> = R([vceqq_u32(x40[0], t310[0])]);
			let t336 = splat(x22);
			let t337: R<1> = R([vcltq_u32(t311[0], t336[0])]);
			x42 = R([vandq_u32(t337[0], t335[0])]);
			let mut t338 = Z1;
			let t339: R<1> = R([vandq_u32(live[0], x42[0])]);
			let t340: R<1> = R([vbicq_u32(live[0], x42[0])]);
			{
				let t341 = splat(1u32);
				t338 = R([vbslq_u32(t339[0], t341[0], t338[0])]);
			}
			{
				t338 = R([vbslq_u32(t340[0], t229[0], t338[0])]);
			}
			let t342 = ic28e8299ae6df8b2(l, lid0, live, t338, x9, x10, arg8);
			let t343 = iota(0u32);
			let t344 = ix_on(live, t343);
			x43_0 = ld_u32((t342.as_ptr() as *const u8) as *const u8, t344, 8);
			let t345 = ix_on(live, t343);
			x43_4 = ld_u32((t342.as_ptr() as *const u8).wrapping_add(4) as *const u8, t345, 8);
			let t346 = ic28e8299ae6df8b2(l, lid0, live, x41, x9, x10, arg8);
			let t347 = ix_on(live, t343);
			x44_0 = ld_u32((t346.as_ptr() as *const u8) as *const u8, t347, 8);
			let t348 = ix_on(live, t343);
			x44_4 = ld_u32((t346.as_ptr() as *const u8).wrapping_add(4) as *const u8, t348, 8);
			let t349 = splat(x30);
			let t350: R<1> = R([vcltq_u32(x36[0], t349[0])]);
			let mut t351 = Z1;
			let t352: R<1> = R([vandq_u32(live[0], t350[0])]);
			let t353: R<1> = R([vbicq_u32(live[0], t350[0])]);
			{
				let t354 = splat(x30);
				let t355: R<1> = R([vsubq_u32(t354[0], x36[0])]);
				let t356: R<1> = R([vcltq_u32(t355[0], x43_4[0])]);
				let mut t357 = Z1;
				let t358: R<1> = R([vandq_u32(t352[0], t356[0])]);
				let t359: R<1> = R([vbicq_u32(t352[0], t356[0])]);
				{
					let t360 = splat(x30);
					let t361: R<1> = R([vsubq_u32(t360[0], x36[0])]);
					t357 = R([vbslq_u32(t358[0], t361[0], t357[0])]);
				}
				{
					t357 = R([vbslq_u32(t359[0], x43_4[0], t357[0])]);
				}
				t351 = R([vbslq_u32(t352[0], t357[0], t351[0])]);
			}
			{
				t351 = R([vbslq_u32(t353[0], t229[0], t351[0])]);
			}
			x45 = t351;
			let t362: R<1> = R([vceqq_u32(t228[0], t229[0])]);
			let t363: R<1> = R([vandq_u32(live[0], t362[0])]);
			{
				x46 = 0u32;
				let mut t364 = t363;
				loop {
					let t365 = splat(x46);
					let t366: R<1> = R([vcltq_u32(t365[0], x45[0])]);
					t364 = R([vandq_u32(t364[0], t366[0])]);
					if !any(&t364) { break; }
					x47 = (x16.wrapping_add(376usize) as *const u64).read_unaligned() as u32;
					if any(&t364) { (arg8_x7.wrapping_add((1u32.wrapping_add(x46) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x47); }
					if any(&t364) { (x16.wrapping_add(376usize) as *mut u64).write_unaligned((x16.wrapping_add((x47.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() as u64); }
					let t367: R<1> = R([vandq_u32(t364[0], live[0])]);
					let t368 = x46;
					x46 = x46.wrapping_add(1u32);
				}
			}
			i1524a186ede64168(l, lid0, live);
			let t369 = splat(x22);
			let t370: R<1> = R([vcltq_u32(t311[0], t369[0])]);
			let t371: R<1> = R([vandq_u32(live[0], t370[0])]);
			if any(&t371) {
				x48 = R([vaddq_u32(x36[0], x43_0[0])]);
				let t372: R<1> = R([vcneq_u32(x40[0], t310[0])]);
				let mut t373 = Z1;
				let t374: R<1> = R([vandq_u32(t371[0], t372[0])]);
				let t375: R<1> = R([vbicq_u32(t371[0], t372[0])]);
				{
					t373 = R([vbslq_u32(t374[0], x40[0], t373[0])]);
				}
				if any(&t375) {
					let t376 = splat(x30);
					let t377: R<1> = R([vcltq_u32(x48[0], t376[0])]);
					let mut t378 = Z1;
					let t379: R<1> = R([vandq_u32(t375[0], t377[0])]);
					let t380: R<1> = R([vbicq_u32(t375[0], t377[0])]);
					if any(&t379) {
						let t381 = splat(1u32);
						let t382: R<1> = R([vaddq_u32(t381[0], x43_0[0])]);
						let t383 = ix_on(t379, t382);
						let t384 = arg8_x7 as *const u32;
						let mut t385 = Z1;
						let t386 = words1(t383);
						t385 = ldj_u32(|j| t384.add(t386[j] as usize) as *const u8);
						t378 = R([vbslq_u32(t379[0], t385[0], t378[0])]);
					}
					{
						let t387 = splat(x30);
						let t388: R<1> = R([vsubq_u32(x48[0], t387[0])]);
						let t389 = splat(x24);
						let t390: R<1> = R([vmulq_u32(t388[0], t389[0])]);
						let t391 = splat(x34);
						let t392: R<1> = R([vaddq_u32(t391[0], t390[0])]);
						t378 = R([vbslq_u32(t380[0], t392[0], t378[0])]);
					}
					t373 = R([vbslq_u32(t375[0], t378[0], t373[0])]);
				}
				x49 = t373;
				x50 = R([vaddq_u32(x35[0], x44_0[0])]);
				let t393 = splat(4u32);
				let t394: R<1> = R([vaddq_u32(x49[0], t393[0])]);
				let t395 = words1(t394);
				stj_u32(t371, t229, |j| (x16 as *mut u8).add(t395[j] as usize * 1));
				x51 = 0u32;
				loop {
					if !(x51 < 4u32) { break; }
					let t396 = splat(0u16 as u32);
					let t397 = words1(x49);
					stj_u16(t371, t396, |j| (x16.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x51) as u64) as usize) as *mut u8).add(t397[j] as usize * 1));
					let t398 = x51;
					x51 = x51.wrapping_add(1u32);
				}
				let t399 = splat(24u32);
				let t400: R<1> = R([vaddq_u32(x49[0], t399[0])]);
				let t401 = splat(9u32);
				let t402 = words1(t400);
				stj_u32(t371, t401, |j| (x16 as *mut u8).add(t402[j] as usize * 1));
				let t403 = splat(28u32);
				let t404: R<1> = R([vaddq_u32(x49[0], t403[0])]);
				let t405 = words1(t404);
				stj_u32(t371, t229, |j| (x16 as *mut u8).add(t405[j] as usize * 1));
				x52 = 0u32;
				loop {
					if !(x52 < 9u32) { break; }
					let t406: R<1> = R([vaddq_u32(x50[0], x41[0])]);
					let t407: R<1>;
					let t408 = bits(&t371);
					if t408.count_ones() <= 2 {
						let t409 = core::mem::transmute::<R<1>, [u32; 16]>(t406);
						let mut t410 = [0u32; 16];
						let mut t411 = t408;
						while t411 != 0 {
							let j = t411.trailing_zeros() as usize;
							t411 &= t411 - 1;
							let t412 = i55cb477c6af1e62f(l, lid0, splat(u32::MAX), x15, x22, x23, t409[j], x52);
							t410[j] = t412;
						}
						t407 = core::mem::transmute::<[u32; 16], R<1>>(t410);
					} else {
						t407 = i3c3d15d61c7f1a2a(l, lid0, t371, x15, x22, x23, t406, x52);
					}
					let t413: R<1>;
					let t414 = bits(&t371);
					if t414.count_ones() <= 2 {
						let t415 = core::mem::transmute::<R<1>, [u32; 16]>(x50);
						let mut t416 = [0u32; 16];
						let mut t417 = t414;
						while t417 != 0 {
							let j = t417.trailing_zeros() as usize;
							t417 &= t417 - 1;
							let t418 = i55cb477c6af1e62f(l, lid0, splat(u32::MAX), x15, x22, x23, t415[j], x52);
							t416[j] = t418;
						}
						t413 = core::mem::transmute::<[u32; 16], R<1>>(t416);
					} else {
						t413 = i3c3d15d61c7f1a2a(l, lid0, t371, x15, x22, x23, x50, x52);
					}
					let t419: R<1> = R([vsubq_u32(t407[0], t413[0])]);
					let t420 = splat(32u32);
					let t421: R<1> = R([vaddq_u32(x49[0], t420[0])]);
					let t422 = splat(4u32.wrapping_mul(x52));
					let t423: R<1> = R([vaddq_u32(t421[0], t422[0])]);
					let t424 = words1(t423);
					stj_u32(t371, t419, |j| (x16 as *mut u8).add(t424[j] as usize * 1));
					let t425 = x52;
					x52 = x52.wrapping_add(1u32);
				}
				let t426 = words1(x49);
				stj_u32(t371, x39, |j| (x16 as *mut u8).add(t426[j] as usize * 1));
				let t427: R<1> = R([vandq_u32(t371[0], x42[0])]);
				if any(&t427) {
					i05da7e2a2e2a47e3(l, lid0, t427, x16, x49);
				}
			}
			x36 = R([vaddq_u32(x36[0], x43_4[0])]);
			x35 = R([vaddq_u32(x35[0], x44_4[0])]);
			i1524a186ede64168(l, lid0, live);
			x37 = x37.wrapping_add(x10);
		}
		let t428: R<1> = R([vceqq_u32(t228[0], t229[0])]);
		let t429: R<1> = R([vandq_u32(live[0], t428[0])]);
		{
			if any(&t429) { (x16.wrapping_add(368usize) as *mut u64).write_unaligned((x16.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(x25 as u64)); }
			if ((x25) > (x30)) {
				if any(&t429) { (x16.wrapping_add(352usize) as *mut u64).write_unaligned(x34.wrapping_add(x25.wrapping_sub(x30).wrapping_mul(x24)).wrapping_sub(384u32) as u64); }
			}
		}
	}
}

/// `k0_places`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb646d0194fb55bd(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(1u32);
	let t1: R<1> = R([vaddq_u32(x0[0], t0[0])]);
	let t2 = splat(4u32);
	let t3: R<1> = R([vmulq_u32(t2[0], t1[0])]);
	let t4 = splat(420u32);
	res = R([vaddq_u32(t4[0], t3[0])]);
	return res;
}

/// `perm_span`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icba029c2629288b7(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>) -> [[u8; 8]; 16] {
	let [mut x4, mut x5_0, mut x5_4] = [Z1; 3];
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 8]; 16] = [[0u8; 8]; 16];
	if !any(&live) { return res; }
	x2 = x0 + splat64(8u64);
	let t0 = addrs_w(x2, live);
	x3 = x0 + splat64(72u64);
	let t1 = addrs_w(x3, live);
	x4 = i7f72b3d970a19051(l, lid0, live, x2, x1);
	let t2 = Z1;
	x5_0 = t2;
	x5_4 = t2;
	x5_0 = t2;
	x5_4 = t2;
	let t3 = i2e9b44fd035b876b(l, lid0, live, x2);
	let t4: R<1> = R([vcltq_u32(x4[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	let mut t6: R<1> = t4;
	if any(&t5) {
		let t7: R<2>;
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t11 = [0u32; 32];
			let mut t12 = t8;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t9[16 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
				let t14: u64 = t13 as u64;
				t11[j] = t14 as u32;
				t11[16 + j] = (t14 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 32], R<2>>(t11);
		} else {
			t7 = icfc42eae69312c46(l, lid0, t5, x2, x4);
		}
		let t15 = eq64(t7, x1);
		t6 = R([vbslq_u32(t5[0], t15[0], t6[0])]);
	}
	let t16: R<1> = R([vandq_u32(live[0], t6[0])]);
	{
		let t17: R<2>;
		let t18 = bits(&t16);
		if t18.count_ones() <= 2 {
			let t19 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
			let t20 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t21 = [0u32; 32];
			let mut t22 = t18;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t19[16 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t20[j]);
				let t24: u64 = t23 as u64;
				t21[j] = t24 as u32;
				t21[16 + j] = (t24 >> 32) as u32;
			}
			t17 = core::mem::transmute::<[u32; 32], R<2>>(t21);
		} else {
			t17 = icfc42eae69312c46(l, lid0, t16, x3, x4);
		}
		let t25: R<1> = R([t17[0]]);
		x5_0 = R([vbslq_u32(t16[0], t25[0], x5_0[0])]);
		let t26 = splat(1u32);
		let t27: R<1> = R([vaddq_u32(x4[0], t26[0])]);
		let t28: R<2>;
		let t29 = bits(&t16);
		if t29.count_ones() <= 2 {
			let t30 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
			let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t27);
			let mut t32 = [0u32; 32];
			let mut t33 = t29;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t30[16 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j]);
				let t35: u64 = t34 as u64;
				t32[j] = t35 as u32;
				t32[16 + j] = (t35 >> 32) as u32;
			}
			t28 = core::mem::transmute::<[u32; 32], R<2>>(t32);
		} else {
			t28 = icfc42eae69312c46(l, lid0, t16, x3, t27);
		}
		let t36: R<1> = R([t28[0]]);
		x5_4 = R([vbslq_u32(t16[0], t36[0], x5_4[0])]);
	}
	let mut t37 = [[0u8; 8]; 16];
	let t38 = core::mem::transmute::<R<1>, [u32; 16]>(x5_0);
	let t39 = core::mem::transmute::<R<1>, [u32; 16]>(x5_4);
	for j in 0..16 { (t37[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t38[j]); (t37[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t39[j]); }
	for j in 0..16 { { res[j] = (((t37.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}


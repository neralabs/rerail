//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_head_size_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3cc019015879edae(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_bound`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3cdfff7da009fa06(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: R<1>, x10: u32) -> R<1> {
    let a0: *const u8 = (x6.wrapping_add(24usize) as *const *const u8).read_unaligned();
	let mut x13: u32 = 0;
	let [mut x11, mut x12, mut x14, mut x15] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	x11 = ie3f59bb709e17b41(l, lid0, live, t0, x9);
	let t1 = i432ee795c44c84ee(l, lid0, live, x11);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3 = splat64(0u64);
		let t4 = Z1;
		let t5 = i905dc4e17e13f3b0(l, lid0, t2, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t3, t4);
		res = R([vbslq_u32(t2[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t6: R<1>;
		let t7 = bits(&live);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 0u32);
				t8[j] = t10;
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			let t11 = splat64(x7 as usize as u64);
			let t12 = iota(x8);
			let t13 = Z1;
			t6 = i5eb6b67aede8ef98(l, lid0, live, t11, t12, t13);
		}
		let t14 = ix_on(live, t6);
		let t15 = ld_u32(x7 as *const u8, t14, 1);
		let t16: R<1>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<1>, [u32; 16]>(t15);
			let mut t19 = [0u32; 16];
			let mut t20 = t17;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = if14f6669d904bb9c(l, lid0, splat(u32::MAX), x1, t18[j]);
				t19[j] = t21;
			}
			t16 = core::mem::transmute::<[u32; 16], R<1>>(t19);
		} else {
			t16 = icd90e39e546fe129(l, lid0, live, x1, t15);
		}
		let t22 = Z1;
		let t23: R<1> = R([vceqq_u32(t16[0], t22[0])]);
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		if any(&t24) {
			let t25 = splat(3u32);
			let t26: R<1> = R([vceqq_u32(x11[0], t25[0])]);
			let t27 = splat(4u32);
			let t28: R<1> = R([vceqq_u32(x11[0], t27[0])]);
			let t29: R<1> = R([vorrq_u32(t26[0], t28[0])]);
			let t30: R<1> = R([vandq_u32(t24[0], t29[0])]);
			{
				let t31 = splat(1u32);
				res = R([vbslq_u32(t30[0], t31[0], res[0])]);
				live = R([vbicq_u32(live[0], t30[0])]);
			}
			let t32: R<1> = R([vandq_u32(t24[0], live[0])]);
			if any(&t32) {
				let t33 = splat(1u32);
				let t34: R<1> = R([vcneq_u32(x11[0], t33[0])]);
				let t35 = splat(2u32);
				let t36: R<1> = R([vcneq_u32(x11[0], t35[0])]);
				let t37: R<1> = R([vandq_u32(t34[0], t36[0])]);
				let t38: R<1> = R([vandq_u32(t32[0], t37[0])]);
				if any(&t38) {
					let t39 = splat64(0u64);
					let t40 = i905dc4e17e13f3b0(l, lid0, t38, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t39, t22);
					res = R([vbslq_u32(t38[0], t40[0], res[0])]);
					live = R([vbicq_u32(live[0], t38[0])]);
				}
				let t41: R<1> = R([vandq_u32(t32[0], live[0])]);
				if any(&t41) {
					let t42: R<1>;
					let t43 = bits(&t41);
					if t43.count_ones() <= 2 {
						let mut t44 = [0u32; 16];
						let mut t45 = t43;
						while t45 != 0 {
							let j = t45.trailing_zeros() as usize;
							t45 &= t45 - 1;
							let t46 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 1u32);
							t44[j] = t46;
						}
						t42 = core::mem::transmute::<[u32; 16], R<1>>(t44);
					} else {
						let t47 = splat64(x7 as usize as u64);
						let t48 = iota(x8);
						t42 = i5eb6b67aede8ef98(l, lid0, t41, t47, t48, t33);
					}
					let t49 = ix_on(t41, t42);
					x12 = ld_u32(x7 as *const u8, t49, 1);
					let t50 = ib8681efe2f9a178c(l, lid0, t41, arg0, x2, x12, x3, a0);
					let t51: R<2>;
					let t52 = bits(&t41);
					if t52.count_ones() <= 2 {
						let t53 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
						let mut t54 = [0u32; 32];
						let mut t55 = t52;
						while t55 != 0 {
							let j = t55.trailing_zeros() as usize;
							t55 &= t55 - 1;
							let t56 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x2, t53[j]);
							let t57: u64 = t56 as u64;
							t54[j] = t57 as u32;
							t54[16 + j] = (t57 >> 32) as u32;
						}
						t51 = core::mem::transmute::<[u32; 32], R<2>>(t54);
					} else {
						t51 = iad27f547e8f12d89(l, lid0, t41, x2, x12);
					}
					let t58: R<1>;
					let t59 = bits(&t41);
					if t59.count_ones() <= 2 {
						let t60 = core::mem::transmute::<R<2>, [u32; 32]>(t51);
						let t61 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
						let mut t62 = [0u32; 16];
						let mut t63 = t59;
						while t63 != 0 {
							let j = t63.trailing_zeros() as usize;
							t63 &= t63 - 1;
							let t64: *const u8 = ((t50.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t65 = ib168ff0c28d84ba3(l, lid0, x1, t64, ((t60[16 + j] as u64) << 32 | t60[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t61[j]);
							t62[j] = vgetq_lane_u32::<0>(t65[0]);
						}
						t58 = core::mem::transmute::<[u32; 16], R<1>>(t62);
					} else {
						let t66 = iota(0u32);
						let t67: R<1> = R([vmulq_u32(t66[0], vdupq_n_u32(176))]);
						let t68: R<1> = R([vmulhiq_u32(t66[0], vdupq_n_u32(176))]);
						let t69 = cat_w(lo(t67), lo(t68));
						let t70 = splat64((t50.as_ptr() as *const u8) as usize as u64) + t69;
						let t71 = cat_w(lo(t70), hi(t70));
						t58 = ieb806be3982d1a17(l, lid0, t41, x1, t71, t51, x7, x8, x9);
					}
					res = R([vbslq_u32(t41[0], t58[0], res[0])]);
					live = R([vbicq_u32(live[0], t41[0])]);
				}
			}
		}
		if any(&live) {
			let t72 = splat(1u32);
			let t73: R<1> = R([vceqq_u32(x11[0], t72[0])]);
			let t74: R<1> = R([vandq_u32(live[0], t73[0])]);
			if any(&t74) {
				let t75 = splat64(x4 as usize as u64);
				let t76 = iota(x8);
				let t77 = ia5cf6af0419e359e(l, lid0, t74, arg0, x1, t75, x7, t76, x6);
				let t78 = i5265ca6bf678b8fc(l, lid0, t74, t77.as_ptr() as *const u8, 0u32, x9);
				res = R([vbslq_u32(t74[0], t78[0], res[0])]);
				live = R([vbicq_u32(live[0], t74[0])]);
			}
			if any(&live) {
				let t79 = splat(2u32);
				let t80: R<1> = R([vceqq_u32(x11[0], t79[0])]);
				let t81: R<1> = R([vandq_u32(live[0], t80[0])]);
				if any(&t81) {
					x14 = t22;
					x15 = t22;
					let t82 = splat64(x4 as usize as u64);
					let t83 = iota(x8);
					let t84 = ia5cf6af0419e359e(l, lid0, t81, arg0, x1, t82, x7, t83, x6);
					let t85 = t84.as_ptr() as *const u8;
					let t86 = i481e1d1861dc2c3e(l, lid0, t81, t85, 0u32, x9, &mut x14, &mut x15);
					res = R([vbslq_u32(t81[0], x14[0], res[0])]);
					live = R([vbicq_u32(live[0], t81[0])]);
				}
				if any(&live) {
					let t87 = splat(3u32);
					let t88: R<1> = R([vceqq_u32(x11[0], t87[0])]);
					let t89 = splat(4u32);
					let t90: R<1> = R([vceqq_u32(x11[0], t89[0])]);
					let t91: R<1> = R([vorrq_u32(t88[0], t90[0])]);
					let t92: R<1> = R([vandq_u32(live[0], t91[0])]);
					{
						res = R([vbslq_u32(t92[0], t72[0], res[0])]);
						live = R([vbicq_u32(live[0], t92[0])]);
					}
					if any(&live) {
						let t93 = splat64(0u64);
						let t94 = i905dc4e17e13f3b0(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t93, t22);
						res = R([vbslq_u32(live[0], t94[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `rel_create`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3cede4d3b72c3629(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, arg5: *const u8, x2: u32, x3: &mut [R<1>; 16], x4: u32, x5: u32, x6: u32) -> R<1> {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x8, mut x10] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x7 = 256u32.wrapping_add(x4.wrapping_add(1u32).wrapping_mul(776u32));
	x8 = i13aaad50c5777d28(l, lid0, live, arg5, x2, x7, 64u32);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x8[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		res = R([vbslq_u32(t2[0], t0[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x9 = 0u32;
		loop {
			if !(x9 < x7) { break; }
			let t3 = splat(x9);
			let t4: R<1> = R([vaddq_u32(x8[0], t3[0])]);
			let t5 = splat64(0u64);
			let t6 = words1(t4);
			stj_u64(live, t5, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
			x9 = x9.wrapping_add(8u32);
		}
		let t7 = Z1;
		let t8: R<1> = R([vaddq_u32(x8[0], t7[0])]);
		let t9 = splat(x4);
		let t10 = words1(t8);
		stj_u32(live, t9, |j| (x0 as *mut u8).add(t10[j] as usize * 1));
		let t11 = splat(208u32);
		let t12: R<1> = R([vaddq_u32(x8[0], t11[0])]);
		let t13 = words1(t12);
		stj_u32(live, t0, |j| (x0 as *mut u8).add(t13[j] as usize * 1));
		let t14: u32;
		if ((x5) == (4294967295u32)) {
			t14 = 0u32;
		} else {
			t14 = x5;
		}
		let t15 = splat((t14 as u16) as u32);
		let t16 = words1(x8);
		stj_u16(live, t15, |j| (x0.wrapping_add(16u64 as usize) as *mut u8).add(t16[j] as usize * 1));
		let t17: u32;
		if ((x5) == (4294967295u32)) {
			t17 = 0u32;
		} else {
			t17 = 1u32;
		}
		let t18 = splat(32u32);
		let t19: R<1> = R([vaddq_u32(x8[0], t18[0])]);
		let t20 = splat(t17);
		let t21 = words1(t19);
		stj_u32(live, t20, |j| (x0 as *mut u8).add(t21[j] as usize * 1));
		let t22 = splat(40u32);
		let t23: R<1> = R([vaddq_u32(x8[0], t22[0])]);
		let t24 = splat(256u32);
		let t25: R<1> = R([vaddq_u32(x8[0], t24[0])]);
		let t26: R<1>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let mut t28 = [0u32; 16];
			let mut t29 = t27;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i9e8c38cba9212e07(l, lid0, splat(u32::MAX), x6);
				t28[j] = t30;
			}
			t26 = core::mem::transmute::<[u32; 16], R<1>>(t28);
		} else {
			let t31 = i9e8c38cba9212e07(l, lid0, live, x6);
			t26 = splat(t31);
		}
		ibf1e2447e4fb47e1(l, lid0, live, x0, t23, t25, &mut (*x3), x4, t26);
		x10 = t7;
		x10 = splat(4u32);
		let t32 = splat(72u32);
		let t33: R<1> = R([vaddq_u32(x8[0], t32[0])]);
		let t34: R<1> = R([vaddq_u32(x8[0], t24[0])]);
		let t35 = splat(x4.wrapping_mul(776u32));
		let t36: R<1> = R([vaddq_u32(t34[0], t35[0])]);
		let t37 = splat(6u32);
		ie91df85af503c493(l, lid0, live, x0, t33, t36, &mut x10, 1u32, t37);
		res = R([vbslq_u32(live[0], x8[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `text_byte`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d2e7eeda0beb197(l: &Launch, lid0: u32, x0: *const u8) -> i32 {
	let mut live = splat(u32::MAX);
	let mut res: i32 = 0;
	if (((x0.wrapping_add(36usize) as *const u32).read_unaligned()) == ((x0.wrapping_add(32usize) as *const u32).read_unaligned())) {
		let t0 = i20314e11e3ac2a15(l, lid0, x0, x0.wrapping_add(24usize), x0.wrapping_add(28usize));
		(x0.wrapping_add(32usize) as *mut u32).write_unaligned(t0);
		(x0.wrapping_add(36usize) as *mut u32).write_unaligned(0u32);
		if (((x0.wrapping_add(32usize) as *const u32).read_unaligned()) == (0u32)) {
			res = -1i32;
			return res;
		}
		if (((x0.wrapping_add(32usize) as *const u32).read_unaligned()) == (4294967295u32)) {
			res = -2i32;
			return res;
		}
	}
	let t1 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	(x0.wrapping_add(36usize) as *mut u32).write_unaligned((x0.wrapping_add(36usize) as *const u32).read_unaligned().wrapping_add(1u32));
	res = ((x0.wrapping_add(28usize) as *const u32).read_unaligned().wrapping_shr(8u32.wrapping_mul(t1) as u32) & 255u32) as i32;
	return res;
}

/// `ch_pv_head_rel`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d3b04d5771dc4dc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32) -> R<2> {
	let [mut x2, mut x3] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t1, 128);
	let t3 = Z1;
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t5) {
		let t6 = ix_on(t5, t0);
		let t7 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t6, 128);
		res = R(core::array::from_fn(|r| vbslq_u32(t5[0], t7[r], res[r])));
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t8 = ix_on(live, t0);
		let t9 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t8, 128);
		let t10: R<1>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<1>, [u32; 16]>(t9);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x0, t12[j], 8u32);
				t13[j] = t15;
			}
			t10 = core::mem::transmute::<[u32; 16], R<1>>(t13);
		} else {
			let t16 = splat64(x0 as usize as u64);
			t10 = ie9dee7158312ecf0(l, lid0, live, t16, t9, 8u32);
		}
		x2 = t10;
		let t17 = ix_on(live, t0);
		let t18 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t17, 128);
		let t19: R<1>;
		let t20 = bits(&live);
		if t20.count_ones() <= 2 {
			let t21 = core::mem::transmute::<R<1>, [u32; 16]>(t18);
			let mut t22 = [0u32; 16];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x0, t21[j], 4u32);
				t22[j] = t24;
			}
			t19 = core::mem::transmute::<[u32; 16], R<1>>(t22);
		} else {
			let t25 = splat64(x0 as usize as u64);
			t19 = ie9dee7158312ecf0(l, lid0, live, t25, t18, 4u32);
		}
		x3 = t19;
		let t26 = ix_on(live, t0);
		let t27 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t26, 128);
		let t28 = splat(1u32);
		let t29: R<1> = R([vceqq_u32(t27[0], t28[0])]);
		let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
		if any(&t30) {
			let t31 = ix_on(t30, t0);
			let t32 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t31, 128);
			let t33: R<1>;
			let t34 = bits(&t30);
			if t34.count_ones() <= 2 {
				let t35 = core::mem::transmute::<R<1>, [u32; 16]>(t32);
				let t36 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t37 = [0u32; 16];
				let mut t38 = t34;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = iadde0ac8f89b6898(l, lid0, splat(u32::MAX), t35[j], t36[j], 2u32);
					t37[j] = t39;
				}
				t33 = core::mem::transmute::<[u32; 16], R<1>>(t37);
			} else {
				let t40 = splat(2u32);
				t33 = i26abf1004aef0cc2(l, lid0, t30, t32, x2, t40);
			}
			let t41 = cat_w(lo(t33), Z1);
			res = R(core::array::from_fn(|r| vbslq_u32(t30[0], t41[r], res[r])));
			live = R([vbicq_u32(live[0], t30[0])]);
		}
		if any(&live) {
			let t42 = ix_on(live, t0);
			let t43 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t42, 128);
			let t44 = splat(3u32);
			let t45: R<1> = R([vceqq_u32(x3[0], t44[0])]);
			let t46 = splat(4u32);
			let t47: R<1> = R([vceqq_u32(x3[0], t46[0])]);
			let t48: R<1> = R([vorrq_u32(t45[0], t47[0])]);
			let mut t49 = Z1;
			let t50: R<1> = R([vandq_u32(live[0], t48[0])]);
			let t51: R<1> = R([vbicq_u32(live[0], t48[0])]);
			{
				t49 = R([vbslq_u32(t50[0], t28[0], t49[0])]);
			}
			{
				t49 = R([vbslq_u32(t51[0], t3[0], t49[0])]);
			}
			let t52: R<1>;
			let t53 = bits(&live);
			if t53.count_ones() <= 2 {
				let t54 = core::mem::transmute::<R<1>, [u32; 16]>(t43);
				let t55 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let t56 = core::mem::transmute::<R<1>, [u32; 16]>(t49);
				let mut t57 = [0u32; 16];
				let mut t58 = t53;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					let t59 = iadde0ac8f89b6898(l, lid0, splat(u32::MAX), t54[j], t55[j], t56[j]);
					t57[j] = t59;
				}
				t52 = core::mem::transmute::<[u32; 16], R<1>>(t57);
			} else {
				t52 = i26abf1004aef0cc2(l, lid0, live, t43, x2, t49);
			}
			let t60 = cat_w(lo(t52), Z1);
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t60[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `state_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d50bbc1402ec244(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = i785e2817ffd84874(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4 = splat64(x0 as usize as u64);
		let t5 = i134db8613b1ab0de(l, lid0, t2, t4, x3);
		let t6 = splat64(x0 as usize as u64);
		let t7 = splat(x1);
		let t8 = splat(x2);
		let t9 = i8b3596c4c8a22e92(l, lid0, t2, t6, t7, x3, t5.as_ptr() as *const u8, 0u32, t8);
		t3 = R([vbslq_u32(t2[0], t9[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `ch_view_node_col`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d6e11819a6812e6(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) == (2u32)) {
		t0 = 3u32;
	} else {
		let t1: u32;
		if ((x0) == (3u32)) {
			t1 = 2u32;
		} else {
			let t2: u32;
			if ((x0) == (6u32)) {
				t2 = 4294967295u32;
			} else {
				t2 = 1u32;
			}
			t1 = t2;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `plan_order_order_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d6ffb44ceaa2733(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i83a5143dbfbf0cb0(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i83a5143dbfbf0cb0(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `pl_init`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d7f4ce18a0168fa(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1f: u32, x1s: u32) {
	let mut x2: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat64(0u64);
	let t1: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(0u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
	let t2 = words1(t1);
	stj_u64(live, t0, |j| (x0 as *mut u8).add(t2[j] as usize * 1));
	let t3: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(8u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
	let t4 = words1(t3);
	stj_u64(live, t0, |j| (x0 as *mut u8).add(t4[j] as usize * 1));
	let t5: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(408u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
	let t6 = words1(t5);
	stj_u64(live, t0, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
	let t7 = Z1;
	let t8: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(16u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
	let t9 = words1(t8);
	stj_u32(live, t7, |j| (x0 as *mut u8).add(t9[j] as usize * 1));
	let t10: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(20u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
	let t11 = words1(t10);
	stj_u32(live, t7, |j| (x0 as *mut u8).add(t11[j] as usize * 1));
	let t12: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(416u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
	let t13 = words1(t12);
	stj_u32(live, t7, |j| (x0 as *mut u8).add(t13[j] as usize * 1));
	let t14: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(420u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
	let t15 = words1(t14);
	stj_u32(live, t7, |j| (x0 as *mut u8).add(t15[j] as usize * 1));
	x2 = 0u32;
	loop {
		if !(x2 < 64u32) { break; }
		let t16 = splat((x2 as u8) as u32);
		let t17: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(24u32).wrapping_add(x2)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
		let t18 = words1(t17);
		stj_u8(live, t16, |j| (x0 as *mut u8).add(t18[j] as usize * 1));
		let t19 = splat(0u8 as u32);
		let t20: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(88u32).wrapping_add(x2)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
		let t21 = words1(t20);
		stj_u8(live, t19, |j| (x0 as *mut u8).add(t21[j] as usize * 1));
		let t22: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(152u32).wrapping_add(4u32.wrapping_mul(x2))), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
		let t23 = words1(t22);
		stj_u32(live, t7, |j| (x0 as *mut u8).add(t23[j] as usize * 1));
		let t24: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(424u32).wrapping_add(4u32.wrapping_mul(x2))), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
		let t25 = words1(t24);
		stj_u32(live, t7, |j| (x0 as *mut u8).add(t25[j] as usize * 1));
		let t26: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(680u32).wrapping_add(4u32.wrapping_mul(x2))), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
		let t27 = words1(t26);
		stj_u32(live, t7, |j| (x0 as *mut u8).add(t27[j] as usize * 1));
		let t28: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(936u32).wrapping_add(8u32.wrapping_mul(x2))), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
		let t29 = words1(t28);
		stj_u64(live, t0, |j| (x0 as *mut u8).add(t29[j] as usize * 1));
		let t30 = splat(4294967295u32);
		let t31: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(1448u32).wrapping_add(4u32.wrapping_mul(x2))), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
		let t32 = words1(t31);
		stj_u32(live, t30, |j| (x0 as *mut u8).add(t32[j] as usize * 1));
		let t33 = x2;
		x2 = x2.wrapping_add(1u32);
	}
}

/// `clif_rel_group`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d892b08e7df27b8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u64) -> u64 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u64 = 0;
	let mut x19: u8 = 0;
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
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
	let mut x34: u32 = 0;
	let mut x35: u64 = 0;
	let mut x36: u64 = 0;
	let mut x37: u64 = 0;
	let mut x38: u64 = 0;
	let mut x39: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x7 = 0u32;
	x8 = 0u64;
	x4 = x1;
	x5 = x2;
	x6 = x3 as u32;
	x9 = (x0.wrapping_add((x4.wrapping_add(112u32) as u64) as usize) as *const u32).read_unaligned();
	x10 = (x9 as i32) as u32;
	x11 = x4.wrapping_add(112u32);
	x12 = x11 & (18446744073709551608u64 as u32);
	x13 = x10.wrapping_mul(8u32);
	x14 = x12.wrapping_add(x13);
	x15 = x5;
	x16 = x15.wrapping_mul(120u32);
	x7 = x14.wrapping_add(x16);
	x17 = (x0.wrapping_add((x7.wrapping_add(36u32) as u64) as usize) as *const u32).read_unaligned();
	x18 = x17 as u64;
	x19 = (x18 == 0u64) as u8;
	if ((((x19) as i32)) != (0i32)) {
		x20 = 0u64;
		x21 = x20;
		x8 = x21;
	} else {
		x22 = (x0.wrapping_add((x7.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
		x23 = x6 & x22;
		x24 = (x0.wrapping_add((x7.wrapping_add(32u32) as u64) as usize) as *const u32).read_unaligned();
		x25 = (x24 as i32) as u32;
		x26 = x7.wrapping_add(32u32);
		x27 = x26 & (18446744073709551612u64 as u32);
		x28 = x25.wrapping_mul(4u32);
		x29 = x27.wrapping_add(x28);
		let t0: u32;
		if ((2u32) < (32u32)) {
			t0 = x23.wrapping_shl(2u32 as u32);
		} else {
			t0 = 0u32;
		}
		x30 = t0;
		x31 = x29.wrapping_add(x30);
		x32 = (x0.wrapping_add((x31 as u64) as usize) as *const u32).read_unaligned();
		x33 = (x0.wrapping_add((x31.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
		x34 = x33.wrapping_sub(x32);
		x35 = x32 as u64;
		x36 = x35.wrapping_shl(32u64 as u32);
		x37 = x34 as u64;
		x38 = x36 | x37;
		x39 = x38;
		x8 = x39;
	}
	res = x8;
	return res;
}

/// `probe_may`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3dba5ff9119875df(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x10: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x5, mut x7, mut x9] = [Z1; 3];
	let [mut x2, mut x3, mut x8, mut x11, mut x12] = [Z2; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 208);
	x2 = i24e21c856eda1733(l, lid0, live, t2, x1);
	let t3 = addrs_w(x2, live);
	let t4 = x2 + splat64(432u64);
	let t5: [usize; 16] = core::array::from_fn(|j| t3[j].wrapping_add(432u64 as u64 as usize));
	x3 = t4;
	let t6 = addrs_w(x3, live);
	x4 = 0u32;
	let t7 = x3 + splat64(24u64);
	let t8: [usize; 16] = core::array::from_fn(|j| t6[j].wrapping_add(24u64 as u64 as usize));
	x5 = ldj_u32(|j| (t8[j] as *const u8) as *const u8);
	let mut t9 = live;
	loop {
		let t10 = splat(x4);
		let t11: R<1> = R([vcltq_u32(t10[0], x5[0])]);
		t9 = R([vandq_u32(t9[0], t11[0])]);
		if !any(&t9) { break; }
		let mut t12 = Z1;
		x6 = 64u32.wrapping_add(x4.wrapping_mul(16u32));
		let t13 = x3 + splat64(x6.wrapping_add(4u32) as u64);
		let t14: [usize; 16] = core::array::from_fn(|j| t6[j].wrapping_add((x6.wrapping_add(4u32) as u64) as u64 as usize));
		x7 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
		let t15 = x2 + splat64(400u32.wrapping_add(8u32.wrapping_mul(x4)) as u64);
		let t16: [usize; 16] = core::array::from_fn(|j| t3[j].wrapping_add((400u32.wrapping_add(8u32.wrapping_mul(x4)) as u64) as u64 as usize));
		x8 = ldj_u64(|j| (t16[j] as *const u8) as *const u8);
		let t17 = x3 + splat64(x6 as u64);
		let t18: [usize; 16] = core::array::from_fn(|j| t6[j].wrapping_add((x6 as u64) as u64 as usize));
		let t19 = ldj_u32(|j| (t18[j] as *const u8) as *const u8);
		let t20 = splat(16u32);
		let t21: R<1> = R([vandq_u32(t19[0], t20[0])]);
		let t22 = Z1;
		let t23: R<1> = R([vcneq_u32(t21[0], t22[0])]);
		let t24 = ix_on(t9, t0);
		let t25 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t24, 208);
		let t26: R<1> = R([vceqq_u32(x7[0], t25[0])]);
		let t27: R<1> = R([vandq_u32(t23[0], t26[0])]);
		let t28 = ne64(x8, splat64(0u64));
		x9 = R([vandq_u32(t27[0], t28[0])]);
		x10 = 0u32;
		let mut t29 = t9;
		loop {
			let t30 = splat(x10);
			let t31: R<1> = R([vcltq_u32(t30[0], x7[0])]);
			let t32: R<1> = R([vandq_u32(t31[0], x9[0])]);
			t29 = R([vandq_u32(t29[0], t32[0])]);
			if !any(&t29) { break; }
			let t33 = x3 + splat64(x6.wrapping_add(8u32).wrapping_add(x10) as u64);
			let t34: [usize; 16] = core::array::from_fn(|j| t6[j].wrapping_add((x6.wrapping_add(8u32).wrapping_add(x10) as u64) as u64 as usize));
			let t35 = ldj_u8(|j| (t34[j] as *const u8) as *const u8);
			let t36: R<1>;
			let t37 = bits(&t29);
			if t37.count_ones() <= 2 {
				let mut t38 = [0u32; 16];
				let mut t39 = t37;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), x10);
					t38[j] = t40;
				}
				t36 = core::mem::transmute::<[u32; 16], R<1>>(t38);
			} else {
				let t41: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(208))]);
				let t42: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(208))]);
				let t43 = cat_w(lo(t41), lo(t42));
				let t44 = splat64(x0b as usize as u64) + t43;
				let t45 = cat_w(lo(t44), hi(t44));
				let t46 = splat(x10);
				t36 = i046cb95311d890c8(l, lid0, t29, t45, t46);
			}
			let t47: R<1> = R([vceqq_u32(t35[0], t36[0])]);
			x9 = R([vbslq_u32(t29[0], t47[0], x9[0])]);
			let t48: R<1> = R([vandq_u32(t29[0], live[0])]);
			let t49 = x10;
			x10 = x10.wrapping_add(1u32);
		}
		let t50: R<1> = R([vmvnq_u32(x9[0])]);
		let t51: R<1> = R([vandq_u32(t9[0], t50[0])]);
		if any(&t51) {
			t12 = R([vorrq_u32(t12[0], t51[0])]);
		}
		let t52: R<1> = R([vbicq_u32(vandq_u32(t9[0], live[0]), t12[0])]);
		if any(&t52) {
			let t53: R<2>;
			let t54 = bits(&t52);
			if t54.count_ones() <= 2 {
				let mut t55 = [0u32; 32];
				let mut t56 = t54;
				while t56 != 0 {
					let j = t56.trailing_zeros() as usize;
					t56 &= t56 - 1;
					let t57 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
					let t58: u64 = t57 as u64;
					t55[j] = t58 as u32;
					t55[16 + j] = (t58 >> 32) as u32;
				}
				t53 = core::mem::transmute::<[u32; 32], R<2>>(t55);
			} else {
				let t59: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(208))]);
				let t60: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(208))]);
				let t61 = cat_w(lo(t59), lo(t60));
				let t62 = splat64(x0b as usize as u64) + t61;
				let t63 = cat_w(lo(t62), hi(t62));
				t53 = ib7ea59d01a9d09cb(l, lid0, t52, t63, 0u32);
			}
			x11 = t53;
			let t64 = ix_on(t52, t0);
			let t65 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t64, 208);
			let t66 = splat(1u32);
			let t67: R<1> = R([vcgtq_u32(t65[0], t66[0])]);
			let t68: R<1> = R([vandq_u32(t52[0], t67[0])]);
			if any(&t68) {
				x12 = splat64(2611923443488327891u64);
				x13 = 0u32;
				let mut t69 = t68;
				loop {
					let t70 = ix_on(t69, t0);
					let t71 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t70, 208);
					let t72 = splat(x13);
					let t73: R<1> = R([vcltq_u32(t72[0], t71[0])]);
					t69 = R([vandq_u32(t69[0], t73[0])]);
					if !any(&t69) { break; }
					let t74: R<2>;
					let t75 = bits(&t69);
					if t75.count_ones() <= 2 {
						let mut t76 = [0u32; 32];
						let mut t77 = t75;
						while t77 != 0 {
							let j = t77.trailing_zeros() as usize;
							t77 &= t77 - 1;
							let t78 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), x13);
							let t79: u64 = t78 as u64;
							t76[j] = t79 as u32;
							t76[16 + j] = (t79 >> 32) as u32;
						}
						t74 = core::mem::transmute::<[u32; 32], R<2>>(t76);
					} else {
						let t80: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(208))]);
						let t81: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(208))]);
						let t82 = cat_w(lo(t80), lo(t81));
						let t83 = splat64(x0b as usize as u64) + t82;
						let t84 = cat_w(lo(t83), hi(t83));
						t74 = ib7ea59d01a9d09cb(l, lid0, t69, t84, x13);
					}
					let t85: R<2>;
					let t86 = bits(&t69);
					if t86.count_ones() <= 2 {
						let t87 = core::mem::transmute::<R<2>, [u32; 32]>(x12);
						let t88 = core::mem::transmute::<R<2>, [u32; 32]>(t74);
						let mut t89 = [0u32; 32];
						let mut t90 = t86;
						while t90 != 0 {
							let j = t90.trailing_zeros() as usize;
							t90 &= t90 - 1;
							let t91 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t87[16 + j] as u64) << 32 | t87[j] as u64, (t88[16 + j] as u64) << 32 | t88[j] as u64);
							let t92: u64 = t91;
							t89[j] = t92 as u32;
							t89[16 + j] = (t92 >> 32) as u32;
						}
						t85 = core::mem::transmute::<[u32; 32], R<2>>(t89);
					} else {
						let t93 = splat64(0u64);
						t85 = i9746db4fcee249a6(l, lid0, t69, t93, 0u32, x12, t74);
					}
					x12 = R(core::array::from_fn(|r| vbslq_u32(t69[0], t85[r], x12[r])));
					let t94: R<1> = R([vandq_u32(t69[0], live[0])]);
					let t95 = x13;
					x13 = x13.wrapping_add(1u32);
				}
				let t96: R<2>;
				let t97 = bits(&t68);
				if t97.count_ones() <= 2 {
					let t98 = core::mem::transmute::<R<2>, [u32; 32]>(x12);
					let mut t99 = [0u32; 32];
					let mut t100 = t97;
					while t100 != 0 {
						let j = t100.trailing_zeros() as usize;
						t100 &= t100 - 1;
						let t101 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t98[16 + j] as u64) << 32 | t98[j] as u64, 24301u64);
						let t102: u64 = t101;
						t99[j] = t102 as u32;
						t99[16 + j] = (t102 >> 32) as u32;
					}
					t96 = core::mem::transmute::<[u32; 32], R<2>>(t99);
				} else {
					let t103 = splat64(0u64);
					let t104 = splat64(24301u64);
					t96 = i9746db4fcee249a6(l, lid0, t68, t103, 0u32, x12, t104);
				}
				x11 = R(core::array::from_fn(|r| vbslq_u32(t68[0], t96[r], x11[r])));
			}
			let t105: R<1> = R([x8[0]]);
			let t106: R<2>;
			let t107 = bits(&t52);
			if t107.count_ones() <= 2 {
				let t108 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
				let mut t109 = [0u32; 32];
				let mut t110 = t107;
				while t110 != 0 {
					let j = t110.trailing_zeros() as usize;
					t110 &= t110 - 1;
					let t111 = i18bd3816eefd2f18(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t108[16 + j] as u64) << 32 | t108[j] as u64);
					let t112: u64 = t111;
					t109[j] = t112 as u32;
					t109[16 + j] = (t112 >> 32) as u32;
				}
				t106 = core::mem::transmute::<[u32; 32], R<2>>(t109);
			} else {
				t106 = i524dbc1ccc23b93c(l, lid0, t52, 0u64 as u64 as usize as *const u8, 0u32, x11);
			}
			let t113: R<1>;
			let t114 = bits(&t52);
			if t114.count_ones() <= 2 {
				let t115 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
				let t116 = core::mem::transmute::<R<1>, [u32; 16]>(t105);
				let t117 = core::mem::transmute::<R<2>, [u32; 32]>(t106);
				let mut t118 = [0u32; 16];
				let mut t119 = t114;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					let t120 = i345e5da101564836(l, lid0, splat(u32::MAX), ((t115[16 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t116[j], (t117[16 + j] as u64) << 32 | t117[j] as u64);
					t118[j] = t120;
				}
				t113 = core::mem::transmute::<[u32; 16], R<1>>(t118);
			} else {
				t113 = ia6a0434ca9039142(l, lid0, t52, x2, t105, t106);
			}
			let t121: R<1> = R([vceqq_u32(t113[0], t22[0])]);
			let t122: R<1> = R([vandq_u32(t52[0], t121[0])]);
			{
				let t123 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t122[0], t123[0], res[0])]);
				live = R([vbicq_u32(live[0], t122[0])]);
			}
		}
		let t124: R<1> = R([vandq_u32(t9[0], live[0])]);
		let t125 = x4;
		x4 = x4.wrapping_add(1u32);
		t9 = R([vandq_u32(t9[0], live[0])]);
	}
	if any(&live) {
		let t126 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t126[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `order_rank_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3dcd1e24e39d4c1e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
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
		let t11 = ic2162f4df4cdfd21(l, lid0, live, arg0, arg1, arg2);
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = ibb116806632ad0f2(l, lid0, live, t11.as_ptr());
		let t13 = i00f4e48e99fdaaa2(l, lid0, live, t11.as_ptr(), (t11.as_ptr().wrapping_add(108usize) as *const u32).read_unaligned(), x10);
		let t14 = splat(4u32);
		let t15: R<1> = R([vmulq_u32(t14[0], t13[0])]);
		let t16 = splat(t12);
		let t17: R<1> = R([vaddq_u32(t16[0], t15[0])]);
		let t18 = iota(x10.wrapping_add((t11.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned()));
		let t19 = words1(t17);
		stj_u32(live, t18, |j| (x12 as *mut u8).add(t19[j] as usize * 1));
	}
}

/// `part_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3dd03e4afb4a63c0(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 48);
	let t3 = t2 + splat64(4u64);
	x3 = lda_u32(t3, live);
	let t4 = splat(4294967295u32);
	let t5: R<1> = R([vceqq_u32(x3[0], t4[0])]);
	let mut t6 = Z2;
	let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
	{
		let t9 = splat64(0i64 as u64);
		t6 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t9[r], t6[r])));
	}
	if any(&t8) {
		let t10 = iota(x1i);
		let t11 = ix_on(t8, t10);
		let t12 = ld_u64(x1b as *const u8, t11, 64);
		let t13 = ix_on(t8, t10);
		let t14 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t13, 64);
		let t15 = splat(4u32);
		let t16: R<1> = R([vmulq_u32(t15[0], x2[0])]);
		let t17: R<1> = R([vaddq_u32(t14[0], t16[0])]);
		let t18: R<1> = R([t17[0]]);
		let t19 = t12 + cat_w(t18, Z1);
		let t20 = lda_u32(t19, t8);
		let t21 = ib63875a79549801d(l, lid0, t8, x0b, x0i, t20, x3);
		t6 = R(core::array::from_fn(|r| vbslq_u32(t8[0], t21[r], t6[r])));
	}
	res = t6;
	return res;
}

/// `own_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3de21cbadb65ab48(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3b: *const u8, x3i: u32, x4: R<1>) -> R<1> {
	let mut x7: u32 = 0;
	let mut x6 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i01a92846da842bde(l, lid0, live, x3b, x3i, x4);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x5 = i30c898074e174a9f(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5: R<1> = R([vcneq_u32(x6[0], x2[0])]);
			t4 = R([vandq_u32(t4[0], t5[0])]);
			if !any(&t4) { break; }
			let t6 = i134db8613b1ab0de(l, lid0, t4, x0, x6);
			let t7 = i80dd6bec75ba22ca(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3b, x3i, x5, x4);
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

/// `merge_ranges_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e029f4138f195a6(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i20f84c9e63179739(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = i9f1df5d194b99a0f(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ib27b4457c0149f1e(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = i54ce8d1602b191d5(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t21 = splat(8u32);
		let t22: R<1> = R([vaddq_u32(t20[0], t21[0])]);
		let t23: R<1> = R([vcltq_u32(t0[0], t22[0])]);
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		if any(&t24) {
			let t25 = i90881fc96c8a172c(l, lid0, t24, t11.as_ptr() as *const u8, 0u32, x13);
			let t26 = bits(&t24);
			if t26.count_ones() <= 2 {
				let mut t27 = t26;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28: *const u8 = ((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(104));
					let t29: *const u8 = ((t25.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120));
					if06b8ef10f4b7d90(l, lid0, x13, t28, t29, x10.wrapping_add(j as u32));
				}
			} else {
				icee7ec81af1e8c91(l, lid0, t24, x13, t19.as_ptr() as *const u8, 0u32, t25.as_ptr() as *const u8, 0u32, x10);
			}
		}
		let t30 = i73380b2fb1bbd127(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t31 = ix_on(live, t13);
		let t32 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t31, 216);
		let t33 = i73380b2fb1bbd127(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t34 = ix_on(live, t13);
		let t35 = ld_u32((t33.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t34, 216);
		let t36: R<1> = R([vaddq_u32(t32[0], t35[0])]);
		let t37 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t38: R<1> = R([vmulq_u32(t36[0], t37[0])]);
		let t39: R<1> = R([vcltq_u32(t0[0], t38[0])]);
		let t40: R<1> = R([vandq_u32(live[0], t39[0])]);
		if any(&t40) {
			let t41 = i99f166f8ee1450ae(l, lid0, t40, t11.as_ptr() as *const u8, 0u32, x13);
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
			i7fe3bd855e3da2f9(l, lid0, t40, x13, t19.as_ptr() as *const u8, 0u32, t41.as_ptr() as *const u8, 0u32, t48, x10);
		}
	}
}

/// `fx_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e0b48153e3edc2e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add((384u32.wrapping_add(8u32.wrapping_mul(x1)).wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `wv_held_before`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e55c1767a9e4508(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>, x4: R<1>, x5: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat64(x1 as usize as u64);
	let t1 = i5fc9e3d704c246fd(l, lid0, live, t0, x5, 2u32);
	res = i839886fbcd4be0ab(l, lid0, live, arg0, x2, x3, x4, t1);
	return res;
}

/// `ch_pv_head_arity`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e5793b42d4ec65c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2b: *const u8, x2i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(28u64 as usize) as *const u8, t1, 56);
	let t3 = Z1;
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t5) {
		let t6 = ix_on(t5, t0);
		let t7 = ld_u64(x2b as *const u8, t6, 56);
		let t8 = ix_on(t5, t0);
		let t9 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t8, 56);
		let t10 = splat64(((-1i32) as i64) as u64);
		let t11 = splat64(((-1i32) as i64) as u64);
		let t12 = ibecb21b3fae94846(l, lid0, t5, x0, t7, t9, t10, t11);
		res = R([vbslq_u32(t5[0], t12[0], res[0])]);
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t13 = ix_on(live, t0);
		let t14 = ld_u32(x2b.wrapping_add(28u64 as usize) as *const u8, t13, 56);
		let t15 = splat(1u32);
		let t16: R<1> = R([vceqq_u32(t14[0], t15[0])]);
		let t17: R<1> = R([vandq_u32(live[0], t16[0])]);
		if any(&t17) {
			let t18 = ix_on(t17, t0);
			let t19 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t18, 56);
			let t20: R<1>;
			let t21 = bits(&t17);
			if t21.count_ones() <= 2 {
				let t22 = core::mem::transmute::<R<1>, [u32; 16]>(t19);
				let mut t23 = [0u32; 16];
				let mut t24 = t21;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t22[j], 16u32);
					t23[j] = t25;
				}
				t20 = core::mem::transmute::<[u32; 16], R<1>>(t23);
			} else {
				let t26 = splat64(x1 as usize as u64);
				t20 = ie9dee7158312ecf0(l, lid0, t17, t26, t19, 16u32);
			}
			let t27: R<1>;
			let t28 = bits(&t17);
			if t28.count_ones() <= 2 {
				let t29 = core::mem::transmute::<R<1>, [u32; 16]>(t20);
				let mut t30 = [0u32; 16];
				let mut t31 = t28;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = idcf82539536700f9(l, lid0, splat(u32::MAX), t29[j]);
					t30[j] = t32;
				}
				t27 = core::mem::transmute::<[u32; 16], R<1>>(t30);
			} else {
				t27 = i2b891e2335a1efd6(l, lid0, t17, t20);
			}
			res = R([vbslq_u32(t17[0], t27[0], res[0])]);
			live = R([vbicq_u32(live[0], t17[0])]);
		}
		if any(&live) {
			let t33 = ix_on(live, t0);
			let t34 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t33, 56);
			let t35: R<1>;
			let t36 = bits(&live);
			if t36.count_ones() <= 2 {
				let t37 = core::mem::transmute::<R<1>, [u32; 16]>(t34);
				let mut t38 = [0u32; 16];
				let mut t39 = t36;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t37[j], 12u32);
					t38[j] = t40;
				}
				t35 = core::mem::transmute::<[u32; 16], R<1>>(t38);
			} else {
				let t41 = splat64(x1 as usize as u64);
				t35 = ie9dee7158312ecf0(l, lid0, live, t41, t34, 12u32);
			}
			let t42: R<1> = R([vaddq_u32(t35[0], t15[0])]);
			res = R([vbslq_u32(live[0], t42[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `delta_key_slot`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e5aa0d5c66006d2(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = x0 * splat64(11400714819323198485u64);
	let t1 = shr64(t0, 32u64 as u32);
	let t2: R<1> = R([t1[0]]);
	res = R([vandq_u32(t2[0], x1[0])]);
	return res;
}

/// `rr_kind`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e691a3cc1cf10fb(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 36], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ibb1ab5256856a476(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(65535u32);
	res = R([vandq_u32(t0[0], t1[0])]);
	return res;
}

/// `semi_row`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e715e16f650691c(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, arg2: *const u8, x2: bool, x3: R<1>, x4: &mut R<1>) -> R<1> {
	let mut x7: bool = false;
	let mut x5_0: u32 = 0;
	let mut x6_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x6_4: u32 = 0;
	let [mut x8, mut x9, mut x11, mut x12] = [Z1; 4];
	let mut x10 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iba981afb3b278e7a(l, lid0, live, arg2);
	x5_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x5_4 = (t0.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	let t1 = i4ecaf2ebb6448d25(l, lid0, live, arg2);
	x6_0 = (t1.as_ptr() as *const u32).read_unaligned();
	x6_4 = (t1.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	x7 = (arg2.wrapping_add(48usize) as *const u32).read_unaligned() != 0u32;
	let t2 = splat64(arg0 as usize as u64);
	let t3 = splat(x5_0);
	x8 = i86a88a7025391838(l, lid0, live, t2, t3, x3);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat(x5_4);
	x9 = i86a88a7025391838(l, lid0, live, t4, t5, x3);
	let t6: R<1> = R([vmvnq_u32(x9[0])]);
	let t7: R<1> = R([vandq_u32(x8[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	if any(&t8) {
		let t9 = splat(x5_0);
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t8[0], t9[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
		let mut t10 = splat(if !x2 { u32::MAX } else { 0 });
		if !(!(x2)) {
			let t11 = splat64(arg0 as usize as u64);
			let t12 = splat(x5_0);
			let t13 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
			let t14 = i694e1522b53c85dd(l, lid0, t8, t11, t12, x3, t13);
			let t15 = i2c33f632cdb4a661(l, lid0, t8, arg0, x6_0, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), t14);
			let t16: R<1> = R([vshrq_n_u32::<31>(t15[0])]);
			let t17 = splat((x7 as i32) as u32);
			t10 = R([vcneq_u32(t16[0], t17[0])]);
		}
		let mut t18 = Z1;
		let t19: R<1> = R([vandq_u32(t8[0], t10[0])]);
		let t20: R<1> = R([vbicq_u32(t8[0], t10[0])]);
		{
			let t21 = splat((-1i32) as u32);
			t18 = R([vbslq_u32(t19[0], t21[0], t18[0])]);
		}
		{
			let t22 = splat(0i32 as u32);
			t18 = R([vbslq_u32(t20[0], t22[0], t18[0])]);
		}
		res = R([vbslq_u32(t8[0], t18[0], res[0])]);
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t23: R<1> = R([vmvnq_u32(x8[0])]);
		let t24: R<1> = R([vandq_u32(x9[0], t23[0])]);
		let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
		if any(&t25) {
			let t26 = splat(x5_4);
			(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t25[0], t26[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
			let mut t27 = splat(if !x2 { u32::MAX } else { 0 });
			if !(!(x2)) {
				let t28 = splat64(arg0 as usize as u64);
				let t29 = splat(x5_4);
				let t30 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
				let t31 = i694e1522b53c85dd(l, lid0, t25, t28, t29, x3, t30);
				let t32 = i2c33f632cdb4a661(l, lid0, t25, arg0, x6_4, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), t31);
				let t33: R<1> = R([vshrq_n_u32::<31>(t32[0])]);
				let t34 = splat((x7 as i32) as u32);
				t27 = R([vcneq_u32(t33[0], t34[0])]);
			}
			let mut t35 = Z1;
			let t36: R<1> = R([vandq_u32(t25[0], t27[0])]);
			let t37: R<1> = R([vbicq_u32(t25[0], t27[0])]);
			{
				let t38 = splat(1i32 as u32);
				t35 = R([vbslq_u32(t36[0], t38[0], t35[0])]);
			}
			{
				let t39 = splat(0i32 as u32);
				t35 = R([vbslq_u32(t37[0], t39[0], t35[0])]);
			}
			res = R([vbslq_u32(t25[0], t35[0], res[0])]);
			live = R([vbicq_u32(live[0], t25[0])]);
		}
		if any(&live) {
			let t40: R<1> = R([vmvnq_u32(x8[0])]);
			let t41 = splat(if !x2 { u32::MAX } else { 0 });
			let t42: R<1> = R([vorrq_u32(t40[0], t41[0])]);
			let t43: R<1> = R([vandq_u32(live[0], t42[0])]);
			{
				let t44 = splat(0i32 as u32);
				res = R([vbslq_u32(t43[0], t44[0], res[0])]);
				live = R([vbicq_u32(live[0], t43[0])]);
			}
			if any(&live) {
				let t45 = splat(x5_4);
				(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t45[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
				let t46 = splat64(arg0 as usize as u64);
				let t47 = splat(x5_4);
				let t48 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
				x10 = i694e1522b53c85dd(l, lid0, live, t46, t47, x3, t48);
				x11 = i2c33f632cdb4a661(l, lid0, live, arg0, x6_0, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), x10);
				x12 = i2c33f632cdb4a661(l, lid0, live, arg0, x6_4, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), x10);
				let t49: R<1> = R([vshrq_n_u32::<31>(x12[0])]);
				let t50: R<1> = R([vshrq_n_u32::<31>(x11[0])]);
				let t51: R<1> = R([vceqq_u32(t49[0], t50[0])]);
				let t52: R<1> = R([vandq_u32(live[0], t51[0])]);
				{
					let t53 = splat(0i32 as u32);
					res = R([vbslq_u32(t52[0], t53[0], res[0])]);
					live = R([vbicq_u32(live[0], t52[0])]);
				}
				if any(&live) {
					let t54: R<1> = R([vshrq_n_u32::<31>(x12[0])]);
					let t55 = splat((x7 as i32) as u32);
					let t56: R<1> = R([vcneq_u32(t54[0], t55[0])]);
					let mut t57 = Z1;
					let t58: R<1> = R([vandq_u32(live[0], t56[0])]);
					let t59: R<1> = R([vbicq_u32(live[0], t56[0])]);
					{
						let t60 = splat(1i32 as u32);
						t57 = R([vbslq_u32(t58[0], t60[0], t57[0])]);
					}
					{
						let t61 = splat((-1i32) as u32);
						t57 = R([vbslq_u32(t59[0], t61[0], t57[0])]);
					}
					res = R([vbslq_u32(live[0], t57[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `sha_rotr`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e781e8730a8d263(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((x1 & 31) as i32)))]);
	let t1: R<1> = R([vshlq_u32(x0[0], vdupq_n_s32((32u32.wrapping_sub(x1) & 31) as i32))]);
	res = R([vorrq_u32(t0[0], t1[0])]);
	return res;
}

/// `ch_fn_word`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e91ac5fac0f36e0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(1232u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4 = splat(4u32);
	let t5: R<1> = R([vmulq_u32(t4[0], x2[0])]);
	let t6: R<1> = R([vaddq_u32(t3[0], t5[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = x0 + cat_w(t7, Z1);
	res = lda_u32(t8, live);
	return res;
}

/// `ch_pv_rel`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ebb9e04c1780d69(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2b: *const u8, x2i: u32, x3: R<1>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4294967294u32);
	let t1: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3 = iota(x2i);
		let t4 = ix_on(t2, t3);
		let t5 = ld_u32(x2b.wrapping_add(24u64 as usize) as *const u8, t4, 128);
		let t6 = ix_on(t2, t3);
		let t7 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t6, 128);
		let t8: R<1>;
		let t9 = bits(&t2);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t11 = core::mem::transmute::<R<1>, [u32; 16]>(t7);
			let mut t12 = [0u32; 16];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), ((t10[16 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, t11[j], 8u32);
				t12[j] = t14;
			}
			t8 = core::mem::transmute::<[u32; 16], R<1>>(t12);
		} else {
			t8 = ie9dee7158312ecf0(l, lid0, t2, x1, t7, 8u32);
		}
		let t15: R<1>;
		let t16 = bits(&t2);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<1>, [u32; 16]>(t5);
			let t18 = core::mem::transmute::<R<1>, [u32; 16]>(t8);
			let mut t19 = [0u32; 16];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = iadde0ac8f89b6898(l, lid0, splat(u32::MAX), t17[j], t18[j], 2u32);
				t19[j] = t21;
			}
			t15 = core::mem::transmute::<[u32; 16], R<1>>(t19);
		} else {
			let t22 = splat(2u32);
			t15 = i26abf1004aef0cc2(l, lid0, t2, t5, t8, t22);
		}
		let t23 = cat_w(lo(t15), Z1);
		res = R(core::array::from_fn(|r| vbslq_u32(t2[0], t23[r], res[r])));
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x4 = i4c6595f5d51c0e0e(l, lid0, live, x0, x1, x2b, x2i, x3);
		let t24 = splat(4294967295u32);
		let t25: R<1> = R([vcneq_u32(x4[0], t24[0])]);
		let t26: R<1> = R([vandq_u32(live[0], t25[0])]);
		if any(&t26) {
			let t27 = iota(x2i);
			let t28 = ix_on(t26, t27);
			let t29 = ld_u32(x2b.wrapping_add(24u64 as usize) as *const u8, t28, 128);
			let t30: R<1>;
			let t31 = bits(&t26);
			if t31.count_ones() <= 2 {
				let t32 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
				let t33 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let mut t34 = [0u32; 16];
				let mut t35 = t31;
				while t35 != 0 {
					let j = t35.trailing_zeros() as usize;
					t35 &= t35 - 1;
					let t36 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), ((t32[16 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8, t33[j], 8u32);
					t34[j] = t36;
				}
				t30 = core::mem::transmute::<[u32; 16], R<1>>(t34);
			} else {
				t30 = ie9dee7158312ecf0(l, lid0, t26, x1, x4, 8u32);
			}
			let t37: R<1>;
			let t38 = bits(&t26);
			if t38.count_ones() <= 2 {
				let t39 = core::mem::transmute::<R<1>, [u32; 16]>(t29);
				let t40 = core::mem::transmute::<R<1>, [u32; 16]>(t30);
				let mut t41 = [0u32; 16];
				let mut t42 = t38;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = iadde0ac8f89b6898(l, lid0, splat(u32::MAX), t39[j], t40[j], 0u32);
					t41[j] = t43;
				}
				t37 = core::mem::transmute::<[u32; 16], R<1>>(t41);
			} else {
				let t44 = Z1;
				t37 = i26abf1004aef0cc2(l, lid0, t26, t29, t30, t44);
			}
			let t45 = cat_w(lo(t37), Z1);
			res = R(core::array::from_fn(|r| vbslq_u32(t26[0], t45[r], res[r])));
			live = R([vbicq_u32(live[0], t26[0])]);
		}
		if any(&live) {
			let t46 = splat64(a0 as usize as u64);
			let t47 = splat(a1);
			let t48 = splat(5u32);
			let t49 = i35c2d45e0abb7129(l, lid0, live, t46, t47, x3, t48);
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t49[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wv_outputs`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ec192b50a160f87(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: R<1>, x10: u32, x11: R<2>, x12: R<1>) -> R<1> {
    let a0: *const u8 = (x6.wrapping_add(24usize) as *const *const u8).read_unaligned();
	let mut x14: u32 = 0;
	let [mut x13, mut x16, mut x17, mut x19, mut x20, mut x21, mut x22, mut x24, mut x25, mut x26] = [Z1; 10];
	let [mut x15, mut x18, mut x23] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = ie3f59bb709e17b41(l, lid0, live, t0, x9);
	let t2 = i432ee795c44c84ee(l, lid0, live, t1);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let t4 = ne64(x11, splat64(0u64));
		let t5: R<1> = R([vandq_u32(t3[0], t4[0])]);
		{
			let t6 = bits(&t5);
			if t6.count_ones() <= 2 {
				let t7 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
				let t8 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
				let mut t9 = t6;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					i98747490a51aa722(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t7[16 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, t8[j], 1i32, 4294967295u32, 0u32);
				}
			} else {
				let t10 = splat64(x7 as usize as u64);
				let t11 = iota(x8);
				let t12 = splat(1i32 as u32);
				let t13 = splat(4294967295u32);
				let t14 = Z1;
				i530c0a62a65041a1(l, lid0, t5, t10, t11, x11, x12, t12, t13, t14);
			}
		}
		let t15 = splat(1u32);
		res = R([vbslq_u32(t3[0], t15[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t16: R<1>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let mut t18 = [0u32; 16];
			let mut t19 = t17;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 0u32);
				t18[j] = t20;
			}
			t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
		} else {
			let t21 = splat64(x7 as usize as u64);
			let t22 = iota(x8);
			let t23 = Z1;
			t16 = i5eb6b67aede8ef98(l, lid0, live, t21, t22, t23);
		}
		let t24 = ix_on(live, t16);
		let t25 = ld_u32(x7 as *const u8, t24, 1);
		let t26: R<1>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let t28 = core::mem::transmute::<R<1>, [u32; 16]>(t25);
			let mut t29 = [0u32; 16];
			let mut t30 = t27;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = if14f6669d904bb9c(l, lid0, splat(u32::MAX), x1, t28[j]);
				t29[j] = t31;
			}
			t26 = core::mem::transmute::<[u32; 16], R<1>>(t29);
		} else {
			t26 = icd90e39e546fe129(l, lid0, live, x1, t25);
		}
		let t32 = Z1;
		let t33: R<1> = R([vcneq_u32(t26[0], t32[0])]);
		let t34: R<1> = R([vandq_u32(live[0], t33[0])]);
		if any(&t34) {
			let t35 = splat64(x4 as usize as u64);
			let t36 = iota(x8);
			let t37 = ia5cf6af0419e359e(l, lid0, t34, arg0, x1, t35, x7, t36, x6);
			let t38 = i0aaae42362add7bd(l, lid0, t34, t37.as_ptr() as *const u8, 0u32, x5, x9, x11, x12);
			res = R([vbslq_u32(t34[0], t38[0], res[0])]);
			live = R([vbicq_u32(live[0], t34[0])]);
		}
		if any(&live) {
			let t39: R<1>;
			let t40 = bits(&live);
			if t40.count_ones() <= 2 {
				let mut t41 = [0u32; 16];
				let mut t42 = t40;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 1u32);
					t41[j] = t43;
				}
				t39 = core::mem::transmute::<[u32; 16], R<1>>(t41);
			} else {
				let t44 = splat64(x7 as usize as u64);
				let t45 = iota(x8);
				let t46 = splat(1u32);
				t39 = i5eb6b67aede8ef98(l, lid0, live, t44, t45, t46);
			}
			let t47 = ix_on(live, t39);
			x13 = ld_u32(x7 as *const u8, t47, 1);
			let t48 = ib8681efe2f9a178c(l, lid0, live, arg0, x2, x13, x3, a0);
			let t49: R<2>;
			let t50 = bits(&live);
			if t50.count_ones() <= 2 {
				let t51 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
				let mut t52 = [0u32; 32];
				let mut t53 = t50;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x2, t51[j]);
					let t55: u64 = t54 as u64;
					t52[j] = t55 as u32;
					t52[16 + j] = (t55 >> 32) as u32;
				}
				t49 = core::mem::transmute::<[u32; 32], R<2>>(t52);
			} else {
				t49 = iad27f547e8f12d89(l, lid0, live, x2, x13);
			}
			x15 = t49;
			x16 = t32;
			let mut t56: bool = x10 == 1u32;
			if !t56 {
				t56 = x10 == 2u32;
			}
			if t56 {
				let t57: R<1>;
				let t58 = bits(&live);
				if t58.count_ones() <= 2 {
					let t59 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
					let mut t60 = [0u32; 16];
					let mut t61 = t58;
					while t61 != 0 {
						let j = t61.trailing_zeros() as usize;
						t61 &= t61 - 1;
						let t62 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), x1, t59[j]);
						t60[j] = t62;
					}
					t57 = core::mem::transmute::<[u32; 16], R<1>>(t60);
				} else {
					let t63 = splat64(x1 as usize as u64);
					t57 = iad5df55d7c5124bd(l, lid0, live, t63, x9);
				}
				x17 = t57;
				let t64: R<2>;
				let t65 = bits(&live);
				if t65.count_ones() <= 2 {
					let t66 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
					let t67 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
					let mut t68 = [0u32; 32];
					let mut t69 = t65;
					while t69 != 0 {
						let j = t69.trailing_zeros() as usize;
						t69 &= t69 - 1;
						let t70: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
						let t71 = i8a647a08e195b331(l, lid0, x1, t70, ((t66[16 + j] as u64) << 32 | t66[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t67[j]);
						t68[j] = vgetq_lane_u32::<0>(t71[0]);
						t68[16 + j] = vgetq_lane_u32::<0>(t71[1]);
					}
					t64 = core::mem::transmute::<[u32; 32], R<2>>(t68);
				} else {
					let t72 = iota(0u32);
					let t73: R<1> = R([vmulq_u32(t72[0], vdupq_n_u32(176))]);
					let t74: R<1> = R([vmulhiq_u32(t72[0], vdupq_n_u32(176))]);
					let t75 = cat_w(lo(t73), lo(t74));
					let t76 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t75;
					let t77 = cat_w(lo(t76), hi(t76));
					t64 = ia907a14ede8fea47(l, lid0, live, x1, t77, x15, x7, x8, x9);
				}
				x18 = t64;
				x19 = R([x18[0]]);
				let t78 = shr64(x18, 32u64 as u32);
				x20 = R([t78[0]]);
				let t79: R<1>;
				let t80 = bits(&live);
				if t80.count_ones() <= 2 {
					let t81 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
					let t82 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
					let mut t83 = [0u32; 16];
					let mut t84 = t80;
					while t84 != 0 {
						let j = t84.trailing_zeros() as usize;
						t84 &= t84 - 1;
						let t85: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
						let t86 = i5e9ed02f9de2f17a(l, lid0, splat(u32::MAX), t85, t81[j], t82[j]);
						t83[j] = vgetq_lane_u32::<0>(t86[0]);
					}
					t79 = core::mem::transmute::<[u32; 16], R<1>>(t83);
				} else {
					t79 = i4c123492375bce8f(l, lid0, live, t48.as_ptr() as *const u8, 0u32, x20, x19);
				}
				x21 = t79;
				let mut t87 = live;
				loop {
					let t88 = splat(4294967295u32);
					let t89: R<1> = R([vcneq_u32(x21[0], t88[0])]);
					t87 = R([vandq_u32(t87[0], t89[0])]);
					if !any(&t87) { break; }
					let t90: R<1>;
					let t91 = bits(&t87);
					if t91.count_ones() <= 2 {
						let t92 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
						let t93 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
						let t94 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
						let mut t95 = [0u32; 16];
						let mut t96 = t91;
						while t96 != 0 {
							let j = t96.trailing_zeros() as usize;
							t96 &= t96 - 1;
							let t97: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t98 = icedc9cfe61895f5a(l, lid0, x1, t97, ((t92[16 + j] as u64) << 32 | t92[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t93[j], t94[j]);
							t95[j] = vgetq_lane_u32::<0>(t98[0]);
						}
						t90 = core::mem::transmute::<[u32; 16], R<1>>(t95);
					} else {
						let t99 = iota(0u32);
						let t100: R<1> = R([vmulq_u32(t99[0], vdupq_n_u32(176))]);
						let t101: R<1> = R([vmulhiq_u32(t99[0], vdupq_n_u32(176))]);
						let t102 = cat_w(lo(t100), lo(t101));
						let t103 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t102;
						let t104 = cat_w(lo(t103), hi(t103));
						t90 = ife0db42f89d8e1b6(l, lid0, t87, x1, t104, x15, x7, x8, x9, x21);
					}
					let t105: R<1> = R([vandq_u32(t87[0], t90[0])]);
					{
						let t106 = ne64(x11, splat64(0u64));
						let t107: R<1> = R([vandq_u32(t105[0], t106[0])]);
						{
							let t108: R<1> = R([vaddq_u32(x12[0], x16[0])]);
							let t109 = bits(&t107);
							if t109.count_ones() <= 2 {
								let t110 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
								let t111 = core::mem::transmute::<R<1>, [u32; 16]>(t108);
								let t112 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
								let t113 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
								let mut t114 = t109;
								while t114 != 0 {
									let j = t114.trailing_zeros() as usize;
									t114 &= t114 - 1;
									i98747490a51aa722(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t110[16 + j] as u64) << 32 | t110[j] as u64) as usize as *const u8, t111[j], 1i32, t112[j], t113[j]);
								}
							} else {
								let t115 = splat64(x7 as usize as u64);
								let t116 = iota(x8);
								let t117 = splat(1i32 as u32);
								i530c0a62a65041a1(l, lid0, t107, t115, t116, x11, t108, t117, x17, x21);
							}
						}
						let t118 = x16;
						x16 = R([vsubq_u32(x16[0], t105[0])]);
					}
					let t119: R<1> = R([vandq_u32(t87[0], live[0])]);
					let t120: R<1>;
					let t121 = bits(&t119);
					if t121.count_ones() <= 2 {
						let t122 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
						let t123 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
						let t124 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
						let mut t125 = [0u32; 16];
						let mut t126 = t121;
						while t126 != 0 {
							let j = t126.trailing_zeros() as usize;
							t126 &= t126 - 1;
							let t127: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t128 = icbd7fe5bc57616cd(l, lid0, splat(u32::MAX), t127, t122[j], t123[j], t124[j]);
							t125[j] = vgetq_lane_u32::<0>(t128[0]);
						}
						t120 = core::mem::transmute::<[u32; 16], R<1>>(t125);
					} else {
						let t129 = iota(0u32);
						let t130: R<1> = R([vmulq_u32(t129[0], vdupq_n_u32(176))]);
						let t131: R<1> = R([vmulhiq_u32(t129[0], vdupq_n_u32(176))]);
						let t132 = cat_w(lo(t130), lo(t131));
						let t133 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t132;
						let t134 = cat_w(lo(t133), hi(t133));
						t120 = idb067ffc786e3db7(l, lid0, t119, t134, x20, x19, x21);
					}
					x21 = t120;
				}
				res = R([vbslq_u32(live[0], x16[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
			if any(&live) {
				if ((x10) == (3u32)) {
					x22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					let t135: R<2>;
					let t136 = bits(&live);
					if t136.count_ones() <= 2 {
						let t137 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
						let t138 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
						let mut t139 = [0u32; 32];
						let mut t140 = t136;
						while t140 != 0 {
							let j = t140.trailing_zeros() as usize;
							t140 &= t140 - 1;
							let t141: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t142 = i8a647a08e195b331(l, lid0, x1, t141, ((t137[16 + j] as u64) << 32 | t137[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t138[j]);
							t139[j] = vgetq_lane_u32::<0>(t142[0]);
							t139[16 + j] = vgetq_lane_u32::<0>(t142[1]);
						}
						t135 = core::mem::transmute::<[u32; 32], R<2>>(t139);
					} else {
						let t143 = iota(0u32);
						let t144: R<1> = R([vmulq_u32(t143[0], vdupq_n_u32(176))]);
						let t145: R<1> = R([vmulhiq_u32(t143[0], vdupq_n_u32(176))]);
						let t146 = cat_w(lo(t144), lo(t145));
						let t147 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t146;
						let t148 = cat_w(lo(t147), hi(t147));
						t135 = ia907a14ede8fea47(l, lid0, live, x1, t148, x15, x7, x8, x9);
					}
					x23 = t135;
					x24 = R([x23[0]]);
					let t149 = shr64(x23, 32u64 as u32);
					x25 = R([t149[0]]);
					let t150: R<1>;
					let t151 = bits(&live);
					if t151.count_ones() <= 2 {
						let t152 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
						let t153 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
						let mut t154 = [0u32; 16];
						let mut t155 = t151;
						while t155 != 0 {
							let j = t155.trailing_zeros() as usize;
							t155 &= t155 - 1;
							let t156: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t157 = i5e9ed02f9de2f17a(l, lid0, splat(u32::MAX), t156, t152[j], t153[j]);
							t154[j] = vgetq_lane_u32::<0>(t157[0]);
						}
						t150 = core::mem::transmute::<[u32; 16], R<1>>(t154);
					} else {
						t150 = i4c123492375bce8f(l, lid0, live, t48.as_ptr() as *const u8, 0u32, x25, x24);
					}
					x26 = t150;
					let mut t158 = live;
					let mut t159 = Z1;
					loop {
						let t160 = splat(4294967295u32);
						let t161: R<1> = R([vcneq_u32(x26[0], t160[0])]);
						t158 = R([vandq_u32(vbicq_u32(t158[0], t159[0]), t161[0])]);
						if !any(&t158) { break; }
						let t162: R<1>;
						let t163 = bits(&t158);
						if t163.count_ones() <= 2 {
							let t164 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
							let t165 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
							let t166 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
							let mut t167 = [0u32; 16];
							let mut t168 = t163;
							while t168 != 0 {
								let j = t168.trailing_zeros() as usize;
								t168 &= t168 - 1;
								let t169: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
								let t170 = icedc9cfe61895f5a(l, lid0, x1, t169, ((t164[16 + j] as u64) << 32 | t164[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t165[j], t166[j]);
								t167[j] = vgetq_lane_u32::<0>(t170[0]);
							}
							t162 = core::mem::transmute::<[u32; 16], R<1>>(t167);
						} else {
							let t171 = iota(0u32);
							let t172: R<1> = R([vmulq_u32(t171[0], vdupq_n_u32(176))]);
							let t173: R<1> = R([vmulhiq_u32(t171[0], vdupq_n_u32(176))]);
							let t174 = cat_w(lo(t172), lo(t173));
							let t175 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t174;
							let t176 = cat_w(lo(t175), hi(t175));
							t162 = ife0db42f89d8e1b6(l, lid0, t158, x1, t176, x15, x7, x8, x9, x26);
						}
						let t177: R<1> = R([vandq_u32(t158[0], t162[0])]);
						if any(&t177) {
							let t178 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x22 = R([vbslq_u32(t177[0], t178[0], x22[0])]);
							t159 = R([vorrq_u32(t159[0], t177[0])]);
						}
						let t179: R<1> = R([vbicq_u32(vandq_u32(t158[0], live[0]), t159[0])]);
						let t180: R<1>;
						let t181 = bits(&t179);
						if t181.count_ones() <= 2 {
							let t182 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
							let t183 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
							let t184 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
							let mut t185 = [0u32; 16];
							let mut t186 = t181;
							while t186 != 0 {
								let j = t186.trailing_zeros() as usize;
								t186 &= t186 - 1;
								let t187: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
								let t188 = icbd7fe5bc57616cd(l, lid0, splat(u32::MAX), t187, t182[j], t183[j], t184[j]);
								t185[j] = vgetq_lane_u32::<0>(t188[0]);
							}
							t180 = core::mem::transmute::<[u32; 16], R<1>>(t185);
						} else {
							let t189 = iota(0u32);
							let t190: R<1> = R([vmulq_u32(t189[0], vdupq_n_u32(176))]);
							let t191: R<1> = R([vmulhiq_u32(t189[0], vdupq_n_u32(176))]);
							let t192 = cat_w(lo(t190), lo(t191));
							let t193 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t192;
							let t194 = cat_w(lo(t193), hi(t193));
							t180 = idb067ffc786e3db7(l, lid0, t179, t194, x25, x24, x26);
						}
						x26 = t180;
					}
					let t195: R<1>;
					let t196 = bits(&live);
					if t196.count_ones() <= 2 {
						let t197 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
						let mut t198 = [0u32; 16];
						let mut t199 = t196;
						while t199 != 0 {
							let j = t199.trailing_zeros() as usize;
							t199 &= t199 - 1;
							let t200 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), x1, t197[j]);
							t198[j] = if t200 { u32::MAX } else { 0 };
						}
						t195 = core::mem::transmute::<[u32; 16], R<1>>(t198);
					} else {
						let t201 = splat64(x1 as usize as u64);
						t195 = i9b718872bf565273(l, lid0, live, t201, x9);
					}
					let t202: R<1> = R([vshrq_n_u32::<31>(x22[0])]);
					let t203: R<1> = R([vshrq_n_u32::<31>(t195[0])]);
					let t204: R<1> = R([vcneq_u32(t202[0], t203[0])]);
					let mut t205 = Z1;
					let t206: R<1> = R([vandq_u32(live[0], t204[0])]);
					let t207: R<1> = R([vbicq_u32(live[0], t204[0])]);
					{
						let t208 = splat(1u32);
						t205 = R([vbslq_u32(t206[0], t208[0], t205[0])]);
					}
					{
						t205 = R([vbslq_u32(t207[0], t32[0], t205[0])]);
					}
					x16 = t205;
				} else {
					let t209: R<1>;
					let t210 = bits(&live);
					if t210.count_ones() <= 2 {
						let t211 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
						let t212 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
						let mut t213 = [0u32; 16];
						let mut t214 = t210;
						while t214 != 0 {
							let j = t214.trailing_zeros() as usize;
							t214 &= t214 - 1;
							let t215: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t216 = i4358bade613c7b38(l, lid0, x1, t215, ((t211[16 + j] as u64) << 32 | t211[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t212[j]);
							t213[j] = vgetq_lane_u32::<0>(t216[0]);
						}
						t209 = core::mem::transmute::<[u32; 16], R<1>>(t213);
					} else {
						let t217 = iota(0u32);
						let t218: R<1> = R([vmulq_u32(t217[0], vdupq_n_u32(176))]);
						let t219: R<1> = R([vmulhiq_u32(t217[0], vdupq_n_u32(176))]);
						let t220 = cat_w(lo(t218), lo(t219));
						let t221 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t220;
						let t222 = cat_w(lo(t221), hi(t221));
						t209 = i9dab7b0a4c001d9a(l, lid0, live, x1, t222, x15, x7, x8, x9);
					}
					let mut t223 = Z1;
					let t224: R<1> = R([vandq_u32(live[0], t209[0])]);
					let t225: R<1> = R([vbicq_u32(live[0], t209[0])]);
					{
						let t226 = splat(1u32);
						t223 = R([vbslq_u32(t224[0], t226[0], t223[0])]);
					}
					{
						t223 = R([vbslq_u32(t225[0], t32[0], t223[0])]);
					}
					x16 = t223;
				}
				let t227 = splat(1u32);
				let t228: R<1> = R([vceqq_u32(x16[0], t227[0])]);
				let t229 = ne64(x11, splat64(0u64));
				let t230: R<1> = R([vandq_u32(t228[0], t229[0])]);
				let t231: R<1> = R([vandq_u32(live[0], t230[0])]);
				{
					let t232 = bits(&t231);
					if t232.count_ones() <= 2 {
						let t233 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
						let t234 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
						let mut t235 = t232;
						while t235 != 0 {
							let j = t235.trailing_zeros() as usize;
							t235 &= t235 - 1;
							i98747490a51aa722(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t233[16 + j] as u64) << 32 | t233[j] as u64) as usize as *const u8, t234[j], 1i32, 4294967295u32, 0u32);
						}
					} else {
						let t236 = splat64(x7 as usize as u64);
						let t237 = iota(x8);
						let t238 = splat(1i32 as u32);
						let t239 = splat(4294967295u32);
						i530c0a62a65041a1(l, lid0, t231, t236, t237, x11, x12, t238, t239, t32);
					}
				}
				res = R([vbslq_u32(live[0], x16[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `wv_xemit`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ec39ff1abd81295(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>, x4: R<2>, x5: R<1>, x6: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ne64(x4, splat64(0u64));
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	if any(&t1) {
		let t2 = iota(x0i);
		let t3 = ix_on(t1, t2);
		let t4 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 120);
		let t5 = ix_on(t1, t2);
		let t6 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t5, 120);
		let t7: R<1> = R([vaddq_u32(x5[0], x6[0])]);
		let t8 = ix_on(t1, t2);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 120);
		let t10: R<1>;
		let t11 = bits(&t1);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(t9);
			let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t14 = [0u32; 16];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j]);
				t14[j] = t16;
			}
			t10 = core::mem::transmute::<[u32; 16], R<1>>(t14);
		} else {
			t10 = iad5df55d7c5124bd(l, lid0, t1, t9, x1);
		}
		let t17 = bits(&t1);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<2>, [u32; 32]>(t4);
			let t19 = core::mem::transmute::<R<1>, [u32; 16]>(t6);
			let t20 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
			let t21 = core::mem::transmute::<R<1>, [u32; 16]>(t7);
			let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let t23 = core::mem::transmute::<R<1>, [u32; 16]>(t10);
			let t24 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t25 = t17;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				i98747490a51aa722(l, lid0, splat(u32::MAX), ((t18[16 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], ((t20[16 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, t21[j], t22[j] as i32, t23[j], t24[j]);
			}
		} else {
			i530c0a62a65041a1(l, lid0, t1, t4, t6, x4, t7, x3, t10, x2);
		}
	}
	let t26 = splat(1u32);
	res = R([vaddq_u32(x6[0], t26[0])]);
	return res;
}

/// `wv_chain_at`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3efa102eeb2d1d20(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(520u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(4u32);
	let t3: R<1> = R([vmulq_u32(t2[0], x1[0])]);
	let t4: R<1> = R([vaddq_u32(t1[0], t3[0])]);
	let t5: R<1> = R([t4[0]]);
	let t6 = x0 + cat_w(t5, Z1);
	res = lda_u32(t6, live);
	return res;
}

/// `rel_own_len`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f17f166ad8bc938(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2 = Z1;
	let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = x0 + cat_w(t4, Z1);
	res = lda_u32(t5, live);
	return res;
}

/// `rr_string`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f3d0f5a6222a72b(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: *const u8) -> R<1> {
	let mut x4_16: bool = false;
	let mut x4_17: u8 = 0;
	let mut x4_18: u16 = 0;
	let mut x4_20: u32 = 0;
	let [mut x3_8, mut x4_8, mut x3_12, mut x4_12] = [Z1; 4];
	let [mut x3_0, mut x4_0] = [Z2; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	let t0 = if25b9c76dd020968(l, lid0, splat(u32::MAX), x0, x1);
	let t1 = iota(0u32);
	x3_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t1, 24);
	let t2 = addrs_w(x3_0, splat(u32::MAX));
	x3_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t1, 24);
	x3_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t1, 24);
	let t3 = ib2b48bcbbde461c1(l, lid0, splat(u32::MAX), x0, x1);
	let t4 = splat(46u32);
	let t5: R<1> = R([vcneq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vsubq_u32(x3_12[0], x3_8[0])]);
	let t7 = splat(2u32);
	let t8: R<1> = R([vcltq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vorrq_u32(t5[0], t8[0])]);
	let t10: R<1> = R([x3_8[0]]);
	let t11 = x3_0 + cat_w(t10, Z1);
	let t12 = lda_u8(t11, splat(u32::MAX));
	let t13 = splat(34i32 as u32);
	let t14: R<1> = R([vcneq_u32(t12[0], t13[0])]);
	let t15: R<1> = R([vorrq_u32(t9[0], t14[0])]);
	let t16 = splat(1u32);
	let t17: R<1> = R([vsubq_u32(x3_12[0], t16[0])]);
	let t18: R<1> = R([t17[0]]);
	let t19 = x3_0 + cat_w(t18, Z1);
	let t20 = lda_u8(t19, splat(u32::MAX));
	let t21: R<1> = R([vcneq_u32(t20[0], t13[0])]);
	let t22: R<1> = R([vorrq_u32(t15[0], t21[0])]);
	{
		let t23 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t22[0], t23[0], res[0])]);
		live = R([vbicq_u32(live[0], t22[0])]);
	}
	if any(&live) {
		x4_0 = splat64((0usize as *const u8) as usize as u64);
		let t24 = addrs_w(x4_0, live);
		let t25 = Z1;
		x4_8 = t25;
		x4_12 = t25;
		x4_16 = false;
		x4_17 = 0u8;
		x4_18 = 0u16;
		x4_20 = 0u32;
		x4_0 = x3_0;
		let t26 = addrs_w(x4_0, live);
		x4_8 = R([vaddq_u32(x3_8[0], t16[0])]);
		x4_12 = R([vsubq_u32(x3_12[0], t16[0])]);
		x4_16 = 1i32 != 0;
		let t27 = core::mem::transmute::<R<2>, [u32; 32]>(x4_0);
		let t28 = bits(&live);
		if t28 != 0 { let j = 31 - t28.leading_zeros() as usize; (x2 as *mut *const u8).write_unaligned(((t27[16 + j] as u64) << 32 | t27[j] as u64) as usize as *const u8); }
		let t29 = bits(&live);
		if t29 != 0 {
		    let j = 31 - t29.leading_zeros() as usize;
		    (x2.wrapping_add(8) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x4_8)[j]);
		}
		let t30 = bits(&live);
		if t30 != 0 {
		    let j = 31 - t30.leading_zeros() as usize;
		    (x2.wrapping_add(12) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x4_12)[j]);
		}
		if any(&live) { (x2.wrapping_add(16) as *mut bool).write_unaligned(x4_16); }
		if any(&live) { (x2.wrapping_add(17) as *mut u8).write_unaligned(x4_17); }
		if any(&live) { (x2.wrapping_add(18) as *mut u16).write_unaligned(x4_18); }
		if any(&live) { (x2.wrapping_add(20) as *mut u32).write_unaligned(x4_20); }
		let mut t31 = [[0u8; 24]; 16];
		let t32 = core::mem::transmute::<R<2>, [u32; 32]>(x4_0);
		let t33 = core::mem::transmute::<R<1>, [u32; 16]>(x4_8);
		let t34 = core::mem::transmute::<R<1>, [u32; 16]>(x4_12);
		for j in 0..16 { (t31[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t32[16 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8); (t31[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t33[j]); (t31[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t34[j]); (t31[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x4_16); (t31[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x4_17); (t31[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x4_18); (t31[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20); }
		let t35: R<1>;
		let t36 = bits(&live);
		if t36.count_ones() <= 2 {
			let mut t37 = [0u32; 16];
			let mut t38 = t36;
			while t38 != 0 {
				let j = t38.trailing_zeros() as usize;
				t38 &= t38 - 1;
				let t39: *const u8 = ((t31.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t40 = i6e5766a3a7982b13(l, lid0, splat(u32::MAX), t39);
				t37[j] = vgetq_lane_u32::<0>(t40[0]);
			}
			t35 = core::mem::transmute::<[u32; 16], R<1>>(t37);
		} else {
			t35 = i177fc53c00029a23(l, lid0, live, t31.as_ptr() as *const u8, 0u32);
		}
		res = R([vbslq_u32(live[0], t35[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rr_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f69060f908daa37(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i85fc557365553277(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), x2);
	let t0 = i85fc557365553277(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), x1);
	let t1: R<1> = R([vcltq_u32(x3[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		t2 = R([vbslq_u32(t3[0], x3[0], t2[0])]);
	}
	{
		let t5 = splat(4294967295u32);
		t2 = R([vbslq_u32(t4[0], t5[0], t2[0])]);
	}
	res = t2;
	return res;
}

/// `clif_f16_first_child`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f6cf31972c6f5ce(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i5f0fe974c520be0a(l, lid0, live, x0, x1, x2);
	let t1 = splat(1u32);
	let t2: R<1> = R([vcgtq_u32(t0[0], t1[0])]);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		let t6: R<1> = R([vaddq_u32(x2[0], t1[0])]);
		t3 = R([vbslq_u32(t4[0], t6[0], t3[0])]);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = R([vbslq_u32(t5[0], t7[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `atom_hash`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f926715c4274649(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> R<2> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5] = [Z1; 3];
	let [mut x1, mut x2] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	x3 = splat(a0);
	x6 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = ibe52f8ac600b8d44(l, lid0, t1, x0, &mut x3, &mut x4);
		x5 = t2;
		let t3 = Z1;
		let t4: R<1> = R([vcneq_u32(t2[0], t3[0])]);
		let t5 = splat(4294967295u32);
		let t6: R<1> = R([vcneq_u32(x5[0], t5[0])]);
		let t7: R<1> = R([vandq_u32(t4[0], t6[0])]);
		t1 = R([vandq_u32(t1[0], t7[0])]);
		if !any(&t1) { break; }
		x7 = 0u32;
		loop {
			let t8 = splat(x7);
			let t9: R<1> = R([vcltq_u32(t8[0], x5[0])]);
			let t10: R<1> = R([vandq_u32(t9[0], t1[0])]);
			if !any(&t10) { break; }
			let t11: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))]);
			let t12 = splat(255u32);
			let t13: R<1> = R([vandq_u32(t11[0], t12[0])]);
			let t14: R<1> = R([t13[0]]);
			let t15 = shl64(cat_w(t14, Z1), (8u32.wrapping_mul(x6.checked_rem(8u32).unwrap_or(0)) as u64) as u32);
			let t16 = x2 | t15;
			x2 = R(core::array::from_fn(|r| vbslq_u32(t1[0], t16[r], x2[r])));
			if (((x6).checked_rem(8u32).unwrap_or(0)) == (7u32)) {
				let t17: R<2>;
				let t18 = bits(&t1);
				if t18.count_ones() <= 2 {
					let t19 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
					let t20 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
					let mut t21 = [0u32; 32];
					let mut t22 = t18;
					while t22 != 0 {
						let j = t22.trailing_zeros() as usize;
						t22 &= t22 - 1;
						let t23 = ife2bf14dc6f25c97(l, lid0, splat(u32::MAX), (t19[16 + j] as u64) << 32 | t19[j] as u64, (t20[16 + j] as u64) << 32 | t20[j] as u64);
						let t24: u64 = t23;
						t21[j] = t24 as u32;
						t21[16 + j] = (t24 >> 32) as u32;
					}
					t17 = core::mem::transmute::<[u32; 32], R<2>>(t21);
				} else {
					t17 = i611fd4470fc4c518(l, lid0, t1, x1, x2);
				}
				x1 = R(core::array::from_fn(|r| vbslq_u32(t1[0], t17[r], x1[r])));
				x2 = R(core::array::from_fn(|r| vbslq_u32(t1[0], t0[r], x2[r])));
			}
			let t25 = x7;
			x7 = x7.wrapping_add(1u32);
			let t26 = x6;
			x6 = x6.wrapping_add(1u32);
		}
	}
	if (((x6).checked_rem(8u32).unwrap_or(0)) != (0u32)) {
		x1 = i611fd4470fc4c518(l, lid0, live, x1, x2);
	}
	let t27 = splat64(x6 as u64);
	res = i611fd4470fc4c518(l, lid0, live, x1, t27);
	return res;
}

/// `ukl_ctz32`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f9dd0dc5459cb1b(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x0[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		let t5 = splat(32u32);
		t2 = R([vbslq_u32(t3[0], t5[0], t2[0])]);
	}
	{
		let t6: R<1> = R([vsubq_u32(t0[0], x0[0])]);
		let t7: R<1> = R([vandq_u32(x0[0], t6[0])]);
		let t8: R<1> = R([vclzq_u32(t7[0])]);
		let t9 = splat(31u32);
		let t10: R<1> = R([vsubq_u32(t9[0], t8[0])]);
		t2 = R([vbslq_u32(t4[0], t10[0], t2[0])]);
	}
	res = t2;
	return res;
}

/// `packed_col`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3fc027e268e943d9(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(32u32);
	let t1 = i9b1c3f4b861184ea(l, lid0, live, x0, t0, 8u32);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = splat(136u32);
	let t5: R<1> = R([vmulq_u32(x1[0], t4[0])]);
	let t6: R<1> = R([t5[0]]);
	res = t3 + cat_w(t6, Z1);
	return res;
}

/// `clif_f16_ld`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i405ef4b22f35df6b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 31], x2: R<1>, x3: R<1>, x4: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = id5de6e8fea7fc899(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `rr_child`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i407712e04a9c783a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: u32) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = i270dee02b6e87822(l, lid0, live, x0, x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<1>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t6 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t7 = [0u32; 16];
			let mut t8 = t4;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i189c520515c550b7(l, lid0, splat(u32::MAX), ((t5[16 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, t6[j]);
				t7[j] = vgetq_lane_u32::<0>(t9[0]);
			}
			t3 = core::mem::transmute::<[u32; 16], R<1>>(t7);
		} else {
			t3 = ia45a258e9a0bef35(l, lid0, t0, x0, x3);
		}
		let t10 = splat(x2);
		let t11: R<1> = R([vceqq_u32(t3[0], t10[0])]);
		let t12: R<1> = R([vandq_u32(t0[0], t11[0])]);
		{
			res = R([vbslq_u32(t12[0], x3[0], res[0])]);
			live = R([vbicq_u32(live[0], t12[0])]);
		}
		let t13: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t14: R<1>;
		let t15 = bits(&t13);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t17 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t18 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t19 = [0u32; 16];
			let mut t20 = t15;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i3f69060f908daa37(l, lid0, splat(u32::MAX), ((t16[16 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8, t17[j], t18[j]);
				t19[j] = vgetq_lane_u32::<0>(t21[0]);
			}
			t14 = core::mem::transmute::<[u32; 16], R<1>>(t19);
		} else {
			t14 = i4cd3f952feb2586f(l, lid0, t13, x0, x1, x3);
		}
		x3 = t14;
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t22 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t22[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ch_w64`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i408024fafb680a6c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t2: R<1> = R([vaddq_u32(x1[0], t1[0])]);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x0 as *const u8, t3, 1);
	let t5: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t6: R<1> = R([vaddq_u32(x1[0], t5[0])]);
	let t7: R<1> = R([vaddq_u32(t6[0], t0[0])]);
	let t8 = ix_on(live, t7);
	let t9 = ld_u32(x0 as *const u8, t8, 1);
	let t10: R<1> = R([t9[0]]);
	let t11 = shl64(cat_w(t10, Z1), 32u64 as u32);
	let t12: R<1> = R([t4[0]]);
	res = cat_w(t12, Z1) | t11;
	return res;
}

/// `rr_string`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i408db8b59087e42e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>) -> R<1> {
	let mut x4_16: bool = false;
	let mut x4_17: u8 = 0;
	let mut x4_18: u16 = 0;
	let mut x4_20: u32 = 0;
	let [mut x3_8, mut x4_8, mut x3_12, mut x4_12] = [Z1; 4];
	let [mut x3_0, mut x4_0] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i276c671bf3c0fa59(l, lid0, live, x0, x1);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x3_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t2, 24);
	let t3 = addrs_w(x3_0, live);
	let t4 = ix_on(live, t1);
	x3_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 24);
	let t5 = ix_on(live, t1);
	x3_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 24);
	let t6 = i35bdedd5006cfd63(l, lid0, live, x0, x1);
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

/// `layer_part_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4098d356b0a3da14(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t1, 80);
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
		let t10 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t9, 80);
		let t11 = i81ec57fa4bfb0930(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t11[r], t5[r])));
	}
	res = t5;
	return res;
}


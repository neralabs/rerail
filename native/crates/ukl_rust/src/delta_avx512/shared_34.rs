//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `blob_find`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia49f91c8be3258e7(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: &mut [R<2>; 4], x3: &mut [R<1>; 3]) -> R<1> {
	let mut x4 = [[0u8; 200]; 16];
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = 0i32 as usize;
	let t1 = ia81eba4c8d929ec7(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
	let t2 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t2[j] != 0 { core::ptr::copy(((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
	x5 = i22b83cefbc4407b8(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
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
			let t10 = ie3fff69b063d8af1(l, lid0, t7, x0, x1, x5, t9);
			let t11 = x7 as usize;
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
			let t19 = ie3fff69b063d8af1(l, lid0, t17, x0, x1, x5, t18);
			let t20: R<1> = R([t19[0]]);
			(*x3)[0] = R([vbslq_u32(t17[0], t20[0], (*x3)[0][0])]);
			let t21 = splat(5u32);
			let t22 = ie3fff69b063d8af1(l, lid0, t17, x0, x1, x5, t21);
			let t23: R<1> = R([t22[0]]);
			(*x3)[1] = R([vbslq_u32(t17[0], t23[0], (*x3)[1][0])]);
			let t24 = splat(6u32);
			let t25 = ie3fff69b063d8af1(l, lid0, t17, x0, x1, x5, t24);
			let t26: R<1> = R([t25[0]]);
			(*x3)[2] = R([vbslq_u32(t17[0], t26[0], (*x3)[2][0])]);
			let t27 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t17[0], t27[0], res[0])]);
			live = R([vbicq_u32(live[0], t17[0])]);
		}
		let t28: R<1> = R([vandq_u32(t3[0], live[0])]);
		let t29 = i22b83cefbc4407b8(l, lid0, t28, x4.as_mut_ptr() as *const u8, 0u32);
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

/// `delta_sort_items`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4a1ab86f8177c7b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if (((x0.wrapping_add(((x1) as u64) as usize) as *const u32).read_unaligned()) < (x2)) {
		t0 = x2;
	} else {
		t0 = 0u32;
	}
	res = t0;
	return res;
}

/// `wv_hole`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4d682d569154817(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x2 = i50f14941f585e4f8(l, lid0, live, x0);
	x3 = ida1ddee9d697f8f3(l, lid0, live, x0, x1, 0u32);
	x4 = 0u32;
	loop {
		if !(x4 < x2) { break; }
		let t0: u32;
		if ((x4) == (0u32)) {
			t0 = 4294967295u32;
		} else {
			t0 = 0u32;
		}
		(x0.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *mut u32).write_unaligned(t0);
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
	}
}

/// `fx_own`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4ee76a0e62a3888(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i5fc9e3d704c246fd(l, lid0, live, x0, x2, 4u32);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4: R<1> = R([vshlq_u32(x3[0], vdupq_n_s32(-3))]);
		let t5 = iota(x1i);
		let t6 = ix_on(t2, t5);
		let t7 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t6, 120);
		let t8: R<1> = R([vceqq_u32(t4[0], t7[0])]);
		t3 = R([vbslq_u32(t2[0], t8[0], t3[0])]);
	}
	let mut t9 = Z1;
	let t10: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t11: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		let t12: R<1> = R([vandq_u32(x3[0], vdupq_n_u32(7u32))]);
		t9 = R([vbslq_u32(t10[0], t12[0], t9[0])]);
	}
	{
		t9 = R([vbslq_u32(t11[0], t0[0], t9[0])]);
	}
	res = t9;
	return res;
}

/// `po_group_walk`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia5484625ac00dcf1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<2>, x4: R<2>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x10: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x5, mut x6, mut x11, mut x12, mut x13, mut x14, mut x17, mut x18, mut x19, mut x20] = [Z1; 10];
	let [mut x7, mut x8, mut x9, mut x16, mut x21, mut x22, mut x23, mut x24] = [Z2; 8];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x5 = iaaf37e9fb59020a7(l, lid0, live, x0, x1b, x1i, x2);
	let t0 = Z1;
	x6 = t0;
	let t1 = ie337ae52170dfd1f(l, lid0, live, x0, x1b, x1i, x2);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat64(18446744073709551615u64);
		res = R(core::array::from_fn(|r| vbslq_u32(t2[0], t3[r], res[r])));
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4: R<1> = R([x2[0]]);
		let t5 = shlv64(splat64(1u64), t4);
		x7 = x3 | t5;
		x8 = x4;
		let t6 = splat64(0u64);
		x9 = t6;
		x10 = 0u32;
		let mut t7 = live;
		loop {
			let t8 = iota(x1i);
			let t9 = ix_on(t7, t8);
			let t10 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t9, 64);
			let t11 = splat(x10);
			let t12: R<1> = R([vcltq_u32(t11[0], t10[0])]);
			t7 = R([vandq_u32(t7[0], t12[0])]);
			if !any(&t7) { break; }
			let mut t13 = Z1;
			let t14 = splat(4294967295u32);
			x11 = t14;
			x12 = t14;
			x13 = t0;
			x14 = t0;
			let t15 = splat(x10);
			let t16: R<1> = R([vceqq_u32(t15[0], x2[0])]);
			let t17 = shr64(x3, (x10 as u64) as u32);
			let t18 = splat(1u32);
			let t19: R<1> = R([vandq_u32(t17[0], t18[0])]);
			let t20 = ne64(cat_w(t19, Z1), splat64(0u64));
			let t21: R<1> = R([vorrq_u32(t16[0], t20[0])]);
			let t22: R<1> = R([vbicq_u32(t7[0], t21[0])]);
			let mut t23: R<1> = t21;
			if any(&t22) {
				let t24 = splat(x10);
				let t25 = i8153ac04bbd9cb4d(l, lid0, t22, x0, x1b, x1i, t24);
				let t26: R<1> = R([vmvnq_u32(t25[0])]);
				t23 = R([vbslq_u32(t22[0], t26[0], t23[0])]);
			}
			let t27: R<1> = R([vbicq_u32(t7[0], t23[0])]);
			let mut t28: R<1> = t23;
			if any(&t27) {
				let t29 = splat(x10);
				let t30 = ie337ae52170dfd1f(l, lid0, t27, x0, x1b, x1i, t29);
				t28 = R([vbslq_u32(t27[0], t30[0], t28[0])]);
			}
			let t31: R<1> = R([vbicq_u32(t7[0], t28[0])]);
			let mut t32: R<1> = t28;
			if any(&t31) {
				let t33 = splat(x10);
				let t34 = i7283e11475cf41d5(l, lid0, t31, x0, x1b, x1i, t33, &mut x11, &mut x12);
				let t35: R<1> = R([vceqq_u32(t34[0], t14[0])]);
				t32 = R([vbslq_u32(t31[0], t35[0], t32[0])]);
			}
			let t36: R<1> = R([vandq_u32(t7[0], t32[0])]);
			if any(&t36) {
				t13 = R([vorrq_u32(t13[0], t36[0])]);
			}
			let t37: R<1> = R([vbicq_u32(vandq_u32(t7[0], live[0]), t13[0])]);
			if any(&t37) {
				let t38 = splat(x10);
				let t39 = i70aa96b0ca7330f0(l, lid0, t37, x0, x1b, x1i, t38, x7, &mut x13);
				let t40: R<1> = R([vceqq_u32(x13[0], t0[0])]);
				let t41: R<1> = R([vandq_u32(t37[0], t40[0])]);
				if any(&t41) {
					t13 = R([vorrq_u32(t13[0], t41[0])]);
				}
				let t42: R<1> = R([vbicq_u32(vandq_u32(t37[0], live[0]), t13[0])]);
				if any(&t42) {
					x15 = 0u32;
					let mut t43 = t42;
					loop {
						let t44 = splat(x15);
						let t45: R<1> = R([vcltq_u32(t44[0], x5[0])]);
						t43 = R([vandq_u32(t43[0], t45[0])]);
						if !any(&t43) { break; }
						x16 = splat64(0i64 as u64);
						let t46 = i537ac7fdc85f3e5d(l, lid0, t43, x0, x1b, x1i, x2, x15, &mut x16);
						let t47: R<1> = R([vceqq_u32(t46[0], t18[0])]);
						let t48: R<1> = R([vandq_u32(t43[0], t47[0])]);
						let mut t49: R<1> = t47;
						if any(&t48) {
							let t50 = ifd2a5610a97f58c5(l, lid0, t48, x0, x1b, x1i, x16, x3);
							let t51: R<1> = R([vmvnq_u32(t50[0])]);
							t49 = R([vbslq_u32(t48[0], t51[0], t49[0])]);
						}
						let t52: R<1> = R([vandq_u32(t43[0], t49[0])]);
						let mut t53: R<1> = t49;
						if any(&t52) {
							let t54 = ieb02d0299832c9ac(l, lid0, t52, x0, x1b, x1i, x10, x16);
							let t55: R<1> = R([vmvnq_u32(t54[0])]);
							t53 = R([vbslq_u32(t52[0], t55[0], t53[0])]);
						}
						let t56: R<1> = R([vandq_u32(t43[0], t53[0])]);
						{
							x14 = R([vbslq_u32(t56[0], t18[0], x14[0])]);
						}
						let t57: R<1> = R([vandq_u32(t43[0], live[0])]);
						let t58 = x15;
						x15 = x15.wrapping_add(1u32);
					}
					let t59: R<1> = R([vcneq_u32(x14[0], t0[0])]);
					let t60: R<1> = R([vandq_u32(t42[0], t59[0])]);
					if any(&t60) {
						t13 = R([vorrq_u32(t13[0], t60[0])]);
					}
					let t61: R<1> = R([vbicq_u32(vandq_u32(t42[0], live[0]), t13[0])]);
					if any(&t61) {
						let t62: R<1> = R([vcneq_u32(x12[0], t14[0])]);
						let mut t63 = Z1;
						let t64: R<1> = R([vandq_u32(t61[0], t62[0])]);
						let t65: R<1> = R([vbicq_u32(t61[0], t62[0])]);
						{
							t63 = R([vbslq_u32(t64[0], x12[0], t63[0])]);
						}
						{
							t63 = R([vbslq_u32(t65[0], x11[0], t63[0])]);
						}
						x17 = t63;
						let t66: R<1> = R([vceqq_u32(x17[0], t14[0])]);
						let t67: R<1> = R([vandq_u32(t61[0], t66[0])]);
						if any(&t67) {
							t13 = R([vorrq_u32(t13[0], t67[0])]);
						}
						let t68: R<1> = R([vbicq_u32(vandq_u32(t61[0], live[0]), t13[0])]);
						if any(&t68) {
							let t69 = splat(x10);
							x18 = i70aa96b0ca7330f0(l, lid0, t68, x0, x1b, x1i, t69, x3, &mut x13);
							let t70: R<1> = R([vceqq_u32(x18[0], t0[0])]);
							let t71: R<1> = R([vandq_u32(t68[0], t70[0])]);
							if any(&t71) {
								t13 = R([vorrq_u32(t13[0], t71[0])]);
							}
							let t72: R<1> = R([vbicq_u32(vandq_u32(t68[0], live[0]), t13[0])]);
							if any(&t72) {
								x19 = t0;
								x20 = t0;
								x21 = t6;
								let t73 = splat(x10);
								let t74 = iaaf37e9fb59020a7(l, lid0, t72, x0, x1b, x1i, t73);
								x22 = i1bd796c3afc4e9c0(l, lid0, t72, t74, x18, &mut x19);
								x23 = if14a59ed93051a92(l, lid0, t72, a0, x17, x22, x19, &mut x21);
								let t75: R<2>;
								let t76 = bits(&t72);
								if t76.count_ones() <= 2 {
									let t77 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
									let mut t78 = [0u32; 32];
									let mut t79 = t76;
									while t79 != 0 {
										let j = t79.trailing_zeros() as usize;
										t79 &= t79 - 1;
										let t80 = ib64e11055bf1d23f(l, lid0, splat(u32::MAX), a0, t77[j], 0u64, 0u32);
										t78[j] = vgetq_lane_u32::<0>(t80[0]);
										t78[16 + j] = vgetq_lane_u32::<0>(t80[1]);
									}
									t75 = core::mem::transmute::<[u32; 32], R<2>>(t78);
								} else {
									t75 = id23c44b6fea2fad5(l, lid0, t72, a0, x17, t6, t0);
								}
								let t81 = splat(x10);
								x24 = iff3281b231f5aebe(l, lid0, t72, x0, x1b, x1i, t81, x17, x18, t75, &mut x20);
								let t82 = lt64(x24, x8);
								let t83: R<1> = R([vandq_u32(t72[0], t82[0])]);
								{
									x8 = R(core::array::from_fn(|r| vbslq_u32(t83[0], x24[r], x8[r])));
								}
								let t84: R<2>;
								let t85 = bits(&t72);
								if t85.count_ones() <= 2 {
									let t86 = core::mem::transmute::<R<2>, [u32; 32]>(x9);
									let t87 = core::mem::transmute::<R<2>, [u32; 32]>(x23);
									let mut t88 = [0u32; 32];
									let mut t89 = t85;
									while t89 != 0 {
										let j = t89.trailing_zeros() as usize;
										t89 &= t89 - 1;
										let t90 = ic48619a771d6bc6f(l, lid0, splat(u32::MAX), (t86[16 + j] as u64) << 32 | t86[j] as u64, (t87[16 + j] as u64) << 32 | t87[j] as u64);
										let t91: u64 = t90;
										t88[j] = t91 as u32;
										t88[16 + j] = (t91 >> 32) as u32;
									}
									t84 = core::mem::transmute::<[u32; 32], R<2>>(t88);
								} else {
									t84 = ifb0ed58d024ed8fa(l, lid0, t72, x9, x23);
								}
								x9 = R(core::array::from_fn(|r| vbslq_u32(t72[0], t84[r], x9[r])));
								x6 = R([vbslq_u32(t72[0], t18[0], x6[0])]);
							}
						}
					}
				}
			}
			let t92: R<1> = R([vandq_u32(t7[0], live[0])]);
			let t93 = x10;
			x10 = x10.wrapping_add(1u32);
		}
		let t94: R<1> = R([vcneq_u32(x6[0], t0[0])]);
		let mut t95 = Z2;
		let t96: R<1> = R([vandq_u32(live[0], t94[0])]);
		let t97: R<1> = R([vbicq_u32(live[0], t94[0])]);
		if any(&t96) {
			let t98: R<2>;
			let t99 = bits(&t96);
			if t99.count_ones() <= 2 {
				let t100 = core::mem::transmute::<R<2>, [u32; 32]>(x9);
				let mut t101 = [0u32; 32];
				let mut t102 = t99;
				while t102 != 0 {
					let j = t102.trailing_zeros() as usize;
					t102 &= t102 - 1;
					let t103 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t100[16 + j] as u64) << 32 | t100[j] as u64, 65536u64);
					let t104: u64 = t103;
					t101[j] = t104 as u32;
					t101[16 + j] = (t104 >> 32) as u32;
				}
				t98 = core::mem::transmute::<[u32; 32], R<2>>(t101);
			} else {
				let t105 = splat64(65536u64);
				t98 = i10d091c8a05d7d02(l, lid0, t96, x9, t105);
			}
			let t106: R<2>;
			let t107 = bits(&t96);
			if t107.count_ones() <= 2 {
				let t108 = core::mem::transmute::<R<2>, [u32; 32]>(x8);
				let t109 = core::mem::transmute::<R<2>, [u32; 32]>(t98);
				let mut t110 = [0u32; 32];
				let mut t111 = t107;
				while t111 != 0 {
					let j = t111.trailing_zeros() as usize;
					t111 &= t111 - 1;
					let t112 = ic48619a771d6bc6f(l, lid0, splat(u32::MAX), (t108[16 + j] as u64) << 32 | t108[j] as u64, (t109[16 + j] as u64) << 32 | t109[j] as u64);
					let t113: u64 = t112;
					t110[j] = t113 as u32;
					t110[16 + j] = (t113 >> 32) as u32;
				}
				t106 = core::mem::transmute::<[u32; 32], R<2>>(t110);
			} else {
				t106 = ifb0ed58d024ed8fa(l, lid0, t96, x8, t98);
			}
			t95 = R(core::array::from_fn(|r| vbslq_u32(t96[0], t106[r], t95[r])));
		}
		{
			let t114 = splat64(18446744073709551615u64);
			t95 = R(core::array::from_fn(|r| vbslq_u32(t97[0], t114[r], t95[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t95[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `phase_freeze`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia571b793ab55fbfc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i5d1e6755a9f85b05(l, lid0, live, x1);
	let t1 = i7e18a80d14e51ea7(l, lid0, live, x0);
	if34c62a603e7e2dc(l, lid0, live, x1, t0, (a0.wrapping_add(48usize) as *const u8).read_unaligned() as u32, (t1.as_ptr() as *const u32).read_unaligned());
	let t2 = ide03f4a4ce2de1df(l, lid0, live, x0, x1);
	let t3 = i089732c819d78a5d(l, lid0, live, t2.as_ptr());
	let t4 = i5d1e6755a9f85b05(l, lid0, live, x1);
	(x1.wrapping_add((t4.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(t3);
	let t5 = ib8f6ffb1bfcd4b89(l, lid0, live, x1);
	if34c62a603e7e2dc(l, lid0, live, x1, t5, 0u32, 0u32);
	let t6 = i5f24ed675e925d7d(l, lid0, live, x1);
	if34c62a603e7e2dc(l, lid0, live, x1, t6, 0u32, 0u32);
}

/// `ch_bound`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia571c110b6cd7139(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: i64) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = 12u32;
	't0: loop {
		if !(x4 < x2) { break; }
		x5 = (x0.wrapping_add((x1.wrapping_add(4u32.wrapping_mul(x4.wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned();
		x6 = 0u32;
		't1: loop {
			if !(x6 < x5) { break; }
			x7 = x4.wrapping_add(8u32).wrapping_add(4u32.wrapping_mul(x6));
			if ((x7) >= (x2)) {
				res = 4294967295u32;
				return res;
			}
			let mut t2: bool = (x0.wrapping_add((x1.wrapping_add(4u32.wrapping_mul(x7)) as u64) as usize) as *const u32).read_unaligned() == 1u32;
			if t2 {
				let t3 = i0adfd6447a528047(l, lid0, live, x0, x1, x7.wrapping_add(2u32));
				t2 = t3 == x3;
			}
			if t2 {
				res = x7;
				return res;
			}
			let t4 = x6;
			x6 = x6.wrapping_add(1u32);
		}
		x4 = x4.wrapping_add(8u32.wrapping_add(4u32.wrapping_mul(x5)));
	}
	res = 4294967295u32;
	return res;
}

/// `wave_filter_count_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia59ce21165bf5551(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `probe_col`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia5c16cbc3ac1a6ed(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add(112usize) as *const u64).read_unaligned().wrapping_shr((4u32.wrapping_mul(x1) as u64) as u32) as u32) & 15u32;
	return res;
}

/// `xt_of`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia5cf6af0419e359e(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: R<2>, x3: *const u8, x4: R<1>, x5: *const u8) -> [[u8; 120]; 16] {
	let mut live = k;
	let mut res: [[u8; 120]; 16] = [[0u8; 120]; 16];
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat64(x1 as usize as u64);
	let t2 = splat64(x3 as usize as u64);
	let t3 = splat(4294967295u32);
	let t4 = Z1;
	let t5 = i8aac5f208faec6ea(l, lid0, live, t0, t1, x2, t2, x4, x5, t3, t3, t4, t4, t4, t3);
	for j in 0..16 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120)) as *const [u8; 120]).read_unaligned(); } }
	return res;
}

/// `wave_semi_scan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia5eb8720aefcce22(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i4a55b97627a9cbaa(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i4a55b97627a9cbaa(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ix_entry`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia5efe7b374f5c47b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
    let a0: u32 = (x1.wrapping_add(216usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idbd574e8f70b9cd0(l, lid0, live, x0, a0.wrapping_add(112u32), 8u32);
	res = t0.wrapping_add(x2.wrapping_mul(120u32));
	return res;
}

/// `rx_name_byte`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia5f8ce5fe30c96c7(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 64);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i3d2e7eeda0beb197(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(64)));
				t8[j] = t10 as u32;
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			let t11: R<1> = R([vshlq_n_u32::<6>(t0[0])]);
			let t12: R<1> = R([vshrq_n_u32::<26>(t0[0])]);
			let t13 = cat_w(t11, t12);
			let t14 = splat64(x0b as usize as u64) + t13;
			let t15 = cat_w(lo(t14), hi(t14));
			t6 = i9181f6d703cbdfc6(l, lid0, t4, t15);
		}
		let t16: R<1> = R([vceqq_u32(t6[0], x1[0])]);
		t5 = R([vbslq_u32(t4[0], t16[0], t5[0])]);
	}
	let t17: R<1> = R([vshrq_n_u32::<31>(t5[0])]);
	let t18 = words1(t0);
	stj_u8(live, t17, |j| (x0b.wrapping_add(56u64 as usize) as *mut u8).add(t18[j] as usize * 64));
}

/// `rr_leaf`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia608377546c19acd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x0 as usize as u64);
	let t1 = ic8561217ef64f226(l, lid0, live, t0, x1);
	let t2: R<1> = R([vmvnq_u32(t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t8 = [0u32; 16];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i83c2795d7adc6a05(l, lid0, splat(u32::MAX), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), t7[j]);
				t8[j] = vgetq_lane_u32::<0>(t10[0]);
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			let t11 = splat64((x0.wrapping_add(8usize) as *const *const u8).read_unaligned() as usize as u64);
			let t12 = splat64(x0.wrapping_add(40usize) as usize as u64);
			t5 = i3f6cf31972c6f5ce(l, lid0, t3, t11, t12, x1);
		}
		let t13 = splat(4294967295u32);
		let t14: R<1> = R([vceqq_u32(t5[0], t13[0])]);
		t4 = R([vbslq_u32(t3[0], t14[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `k0_item`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia64c402ab6c45a91(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: R<1>, x4b: *const u8, x4i: u32, x5: &mut R<1>) -> R<1> {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i57debe07090db760(l, lid0, live, arg0, arg2);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = iedeb8262966b3b5c(l, lid0, live, x7);
	let t0 = i794954fa85863b28(l, lid0, live, x9);
	let t1 = ib1eeaabb4e1a2d3f(l, lid0, live, x6, x9);
	let t2 = splat(2u32);
	let t3: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t4 = Z1;
	let t5: R<1> = R([vaddq_u32(t3[0], t4[0])]);
	let t6 = splat(4u32);
	let t7: R<1> = R([vmulq_u32(t6[0], t5[0])]);
	let t8 = splat(t0.wrapping_add(36u32.wrapping_mul(t1)));
	let t9: R<1> = R([vaddq_u32(t8[0], t7[0])]);
	let t10 = ix_on(live, t9);
	let t11 = ld_u32(x6 as *const u8, t10, 1);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t11[0], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0].0[0])]);
	let t12 = ib9ef2fe30722fb3a(l, lid0, live, arg0, x7, x8, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
	let t13 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t13[j] != 0 { core::ptr::copy(((t12.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176)), (x4b as *const u8).wrapping_add((x4i.wrapping_add(j as u32) as usize).wrapping_mul(296)) as *mut u8, 176); } }
	let t14 = iad27f547e8f12d89(l, lid0, live, x7, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
	let t15 = iota(x4i);
	let t16 = words1(t15);
	stj_u64(live, t14, |j| (x4b.wrapping_add(176u64 as usize) as *mut u8).add(t16[j] as usize * 296));
	let t17 = splat64(((x6.wrapping_add(388usize) as *const u32).read_unaligned() as i64) as u64);
	let t18 = words1(t15);
	stj_u64(live, t17, |j| (x4b.wrapping_add(184u64 as usize) as *mut u8).add(t18[j] as usize * 296));
	let t19 = splat64(((x6.wrapping_add(392usize) as *const u32).read_unaligned() as i64) as u64);
	let t20 = words1(t15);
	stj_u64(live, t19, |j| (x4b.wrapping_add(192u64 as usize) as *mut u8).add(t20[j] as usize * 296));
	let t21 = splat64(((x6.wrapping_add(396usize) as *const u32).read_unaligned() as i64) as u64);
	let t22 = words1(t15);
	stj_u64(live, t21, |j| (x4b.wrapping_add(200u64 as usize) as *mut u8).add(t22[j] as usize * 296));
	let t23 = splat64(((x6.wrapping_add(412usize) as *const u32).read_unaligned() as i64) as u64);
	let t24 = words1(t15);
	stj_u64(live, t23, |j| (x4b.wrapping_add(208u64 as usize) as *mut u8).add(t24[j] as usize * 296));
	let t25 = splat64(((x6.wrapping_add(416usize) as *const u32).read_unaligned() as i64) as u64);
	let t26 = words1(t15);
	stj_u64(live, t25, |j| (x4b.wrapping_add(216u64 as usize) as *mut u8).add(t26[j] as usize * 296));
	let t27 = splat64(((x6.wrapping_add(400usize) as *const u32).read_unaligned() as i64) as u64);
	let t28 = words1(t15);
	stj_u64(live, t27, |j| (x4b.wrapping_add(224u64 as usize) as *mut u8).add(t28[j] as usize * 296));
	let t29 = splat64(((x6.wrapping_add(404usize) as *const u32).read_unaligned() as i64) as u64);
	let t30 = words1(t15);
	stj_u64(live, t29, |j| (x4b.wrapping_add(232u64 as usize) as *mut u8).add(t30[j] as usize * 296));
	let t31 = splat64(((x6.wrapping_add(408usize) as *const u32).read_unaligned() as i64) as u64);
	let t32 = words1(t15);
	stj_u64(live, t31, |j| (x4b.wrapping_add(240u64 as usize) as *mut u8).add(t32[j] as usize * 296));
	let t33 = splat64(((x6.wrapping_add(420usize) as *const u32).read_unaligned() as i64) as u64);
	let t34 = words1(t15);
	stj_u64(live, t33, |j| (x4b.wrapping_add(248u64 as usize) as *mut u8).add(t34[j] as usize * 296));
	let t35 = splat64(((x6.wrapping_add(424usize) as *const u32).read_unaligned() as i64) as u64);
	let t36 = words1(t15);
	stj_u64(live, t35, |j| (x4b.wrapping_add(256u64 as usize) as *mut u8).add(t36[j] as usize * 296));
	let t37 = splat64(((x6.wrapping_add(428usize) as *const u32).read_unaligned() as i64) as u64);
	let t38 = words1(t15);
	stj_u64(live, t37, |j| (x4b.wrapping_add(264u64 as usize) as *mut u8).add(t38[j] as usize * 296));
	let t39 = splat64(x6 as usize as u64);
	let t40 = words1(t15);
	stj_u64(live, t39, |j| (x4b.wrapping_add(272u64 as usize) as *mut u8).add(t40[j] as usize * 296));
	let t41 = splat(x9);
	let t42 = words1(t15);
	stj_u32(live, t41, |j| (x4b.wrapping_add(280u64 as usize) as *mut u8).add(t42[j] as usize * 296));
	let t43 = words1(t15);
	stj_u32(live, x3, |j| (x4b.wrapping_add(284u64 as usize) as *mut u8).add(t43[j] as usize * 296));
	let t44 = words1(t15);
	stj_u32(live, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0], |j| (x4b.wrapping_add(288u64 as usize) as *mut u8).add(t44[j] as usize * 296));
	let t45 = i794954fa85863b28(l, lid0, live, x9);
	let t46 = ib1eeaabb4e1a2d3f(l, lid0, live, x6, x9);
	let t47: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t48 = splat(1u32);
	let t49: R<1> = R([vaddq_u32(t47[0], t48[0])]);
	let t50: R<1> = R([vmulq_u32(t6[0], t49[0])]);
	let t51 = splat(t45.wrapping_add(36u32.wrapping_mul(t46)));
	let t52: R<1> = R([vaddq_u32(t51[0], t50[0])]);
	let t53 = ix_on(live, t52);
	res = ld_u32(x6 as *const u8, t53, 1);
	return res;
}

/// `src_item`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia66d6ef2c1d76293(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, mut x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> [[u8; 80]; 16] {
	let mut x4 = [[0u8; 80]; 16];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 16] = [[0u8; 80]; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 312);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t3, 312);
	let t5 = ibec9f87b41358bac(l, lid0, live, t2, t4);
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
		let t22: R<1> = R([vbicq_u32(t7[0], t21[0])]);
		let mut t23: R<1> = t21;
		if any(&t22) {
			let t24 = ix_on(t22, t0);
			let t25 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t24, 312);
			let t26 = splat(x5.wrapping_add(1u32));
			let t27: R<1> = R([vceqq_u32(t26[0], t25[0])]);
			t23 = R([vbslq_u32(t22[0], t27[0], t23[0])]);
		}
		let t28: R<1> = R([vandq_u32(t7[0], t23[0])]);
		if any(&t28) {
			let t29: R<1> = R([vcgeq_u32(x1[0], x6[0])]);
			(*x3) = R([vbslq_u32(t28[0], t29[0], (*x3)[0])]);
			let mut t30 = Z1;
			let t31: R<1> = R([vandq_u32(t28[0], (*x3)[0])]);
			let t32: R<1> = R([vbicq_u32(t28[0], (*x3)[0])]);
			if any(&t31) {
				let t33 = ix_on(t31, t9);
				let t34 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t33, 80);
				let t35 = ix_on(t31, t9);
				let t36 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t35, 80);
				let t37: R<1>;
				let t38 = bits(&t31);
				if t38.count_ones() <= 2 {
					let t39 = core::mem::transmute::<R<2>, [u32; 32]>(t36);
					let mut t40 = [0u32; 16];
					let mut t41 = t38;
					while t41 != 0 {
						let j = t41.trailing_zeros() as usize;
						t41 &= t41 - 1;
						let t42 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t39[16 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8);
						t40[j] = t42;
					}
					t37 = core::mem::transmute::<[u32; 16], R<1>>(t40);
				} else {
					t37 = i802454d4e888592b(l, lid0, t31, t36);
				}
				let t43: R<1> = R([vaddq_u32(t37[0], x1[0])]);
				let t44: R<1> = R([vsubq_u32(t43[0], x6[0])]);
				let t45: R<2>;
				let t46 = bits(&t31);
				if t46.count_ones() <= 2 {
					let t47 = core::mem::transmute::<R<2>, [u32; 32]>(t34);
					let t48 = core::mem::transmute::<R<1>, [u32; 16]>(t44);
					let mut t49 = [0u32; 32];
					let mut t50 = t46;
					while t50 != 0 {
						let j = t50.trailing_zeros() as usize;
						t50 &= t50 - 1;
						let t51 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t47[16 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8, t48[j], 1u32);
						t49[j] = vgetq_lane_u32::<0>(t51[0]);
						t49[16 + j] = vgetq_lane_u32::<0>(t51[1]);
					}
					t45 = core::mem::transmute::<[u32; 32], R<2>>(t49);
				} else {
					let t52 = splat(1u32);
					t45 = ifcc406ae282bdf4e(l, lid0, t31, t34, t44, t52);
				}
				let t53: R<1> = R([t45[0]]);
				t30 = R([vbslq_u32(t31[0], t53[0], t30[0])]);
			}
			if any(&t32) {
				let t54 = ix_on(t32, t9);
				let t55 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t54, 80);
				let t56: R<1> = R([vaddq_u32(t55[0], x1[0])]);
				t30 = R([vbslq_u32(t32[0], t56[0], t30[0])]);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t28[0], t30[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			let t57 = core::mem::transmute::<R<1>, [u32; 16]>(t28);
			for j in 0..16 { if t57[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t28[0])]);
		}
		let t58: R<1> = R([vandq_u32(t7[0], live[0])]);
		if any(&t58) {
			let t59: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x1 = R([vsubq_u32(x1[0], t59[0])]);
			let t60 = ix_on(t58, t0);
			let t61 = ld_u64(x0b as *const u8, t60, 312);
			let t62 = ix_on(t58, t9);
			let t63 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t62, 80);
			let t64 = ibec9f87b41358bac(l, lid0, t58, t61, t63);
			let t65 = core::mem::transmute::<R<1>, [u32; 16]>(t58);
			for j in 0..16 { if t65[j] != 0 { core::ptr::copy(((t64.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t66: R<1> = R([vandq_u32(t7[0], live[0])]);
		let t67 = x5;
		x5 = x5.wrapping_add(1u32);
		t7 = R([vandq_u32(t7[0], live[0])]);
	}
	res
}

/// `kept_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia66d790ef469eae6(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<2>, x5: R<1>, x6: *const u8, x7: R<1>, x8: *const u8, x9: R<1>, x10: u32) -> R<1> {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x11 = [[0u8; 200]; 16];
	let mut x14: u32 = 0;
	let [mut x12, mut x13] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat(a0);
	let t2 = ia81eba4c8d929ec7(l, lid0, live, t0, t1, x2, x4);
	let t3 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t3[j] != 0 { core::ptr::copy(((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x11.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
	x12 = Z1;
	x13 = i22b83cefbc4407b8(l, lid0, live, x11.as_mut_ptr() as *const u8, 0u32);
	let mut t4 = live;
	loop {
		let t5 = splat(4294967295u32);
		let t6: R<1> = R([vcneq_u32(x13[0], t5[0])]);
		t4 = R([vandq_u32(t4[0], t6[0])]);
		if !any(&t4) { break; }
		let mut t7 = Z1;
		let t8 = i64268d3b1b192fcf(l, lid0, t4, arg0, x1, x13);
		let t9: R<1> = R([vmvnq_u32(t8[0])]);
		let t10: R<1> = R([vandq_u32(t4[0], t9[0])]);
		if any(&t10) {
			t7 = R([vorrq_u32(t7[0], t10[0])]);
		}
		let t11: R<1> = R([vbicq_u32(vandq_u32(t4[0], live[0]), t7[0])]);
		if any(&t11) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x14 = 0u32;
				loop {
					if !(x14 < x3) { break; }
					let t12: R<1> = R([vaddq_u32(x7[0], x12[0])]);
					let t13 = splat64(arg0 as usize as u64);
					let t14 = splat(x14);
					let t15 = ie3fff69b063d8af1(l, lid0, t11, t13, t1, x13, t14);
					let t16 = bits(&t11);
					if t16.count_ones() <= 2 {
						let t17 = core::mem::transmute::<R<1>, [u32; 16]>(t12);
						let t18 = core::mem::transmute::<R<2>, [u32; 32]>(t15);
						let mut t19 = t16;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t17[j], x14, ((t18[16 + j] as u64) << 32 | t18[j] as u64) as i64);
						}
					} else {
						let t20 = splat64(x6 as usize as u64);
						let t21 = splat(x14);
						ib268247b768f5e80(l, lid0, t11, t20, t12, t21, t15);
					}
					let t22 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t23: R<1> = R([vaddq_u32(x7[0], x12[0])]);
				let t24 = splat64(x6 as usize as u64);
				i84f4132c5a021e4d(l, lid0, t11, t24, t23, x5);
			}
			let t25 = splat(x10);
			let t26: R<1> = R([vceqq_u32(x5[0], t25[0])]);
			let t27: R<1> = R([vandq_u32(vdupq_n_u32(if x8 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t26[0])]);
			let t28: R<1> = R([vandq_u32(t27[0], t11[0])]);
			if any(&t28) {
				let t29: R<1> = R([vaddq_u32(x9[0], x12[0])]);
				let t30 = bits(&t11);
				if t30.count_ones() <= 2 {
					let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t29);
					let t32 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
					let mut t33 = t30;
					while t33 != 0 {
						let j = t33.trailing_zeros() as usize;
						t33 &= t33 - 1;
						i80ebbc824f838156(l, lid0, splat(u32::MAX), x8, t31[j], ((t32[16 + j] as u64) << 32 | t32[j] as u64) as i64);
					}
				} else {
					idd78f41517331159(l, lid0, t11, x8, t29, x4);
				}
			}
			let t34 = x12;
			x12 = R([vsubq_u32(x12[0], t11[0])]);
		}
		let t35: R<1> = R([vandq_u32(t4[0], live[0])]);
		let t36 = i22b83cefbc4407b8(l, lid0, t35, x11.as_mut_ptr() as *const u8, 0u32);
		x13 = R([vbslq_u32(t35[0], t36[0], x13[0])]);
	}
	res = x12;
	return res;
}

/// `clif_bloom_may`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6a0434ca9039142(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>) -> R<1> {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let [mut x3, mut x6, mut x7, mut x8, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x25, mut x28, mut x29] = [Z1; 18];
	let [mut x4, mut x5, mut x22, mut x23, mut x24] = [Z2; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	x3 = t0;
	let t1 = splat64(0u64);
	x4 = t1;
	x5 = t1;
	x6 = t0;
	x3 = x1;
	x4 = x2;
	let t2 = splat(4u32);
	let t3: R<1> = R([vaddq_u32(x3[0], t2[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = x0 + cat_w(t4, Z1);
	x7 = lda_u32(t5, live);
	x5 = cat_w(lo(x7), Z1);
	let t6 = eq64(x5, splat64(0u64));
	x8 = R([vshrq_n_u32::<31>(t6[0])]);
	let t7 = splat(0i32 as u32);
	let t8: R<1> = R([vcneq_u32(x8[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	{
		x9 = 1u32;
		x10 = x9;
		let t10 = splat(x10);
		x6 = R([vbslq_u32(t9[0], t10[0], x6[0])]);
	}
	let t11: R<1> = R([vbicq_u32(live[0], t8[0])]);
	{
		let t12 = shr64(x4, 32u64 as u32);
		x11 = R([t12[0]]);
		let t13: R<1> = R([x5[0]]);
		let t14 = splat(18446744073709551615u64 as u32);
		x12 = R([vaddq_u32(t13[0], t14[0])]);
		x13 = R([vandq_u32(x11[0], x12[0])]);
		let t15: R<1> = R([x3[0]]);
		let t16 = x0 + cat_w(t15, Z1);
		x14 = lda_u32(t16, t11);
		x15 = x14;
		x16 = R([vaddq_u32(x3[0], t0[0])]);
		let t17 = splat(18446744073709551608u64 as u32);
		x17 = R([vandq_u32(x16[0], t17[0])]);
		let t18 = splat(8u32);
		x18 = R([vmulq_u32(x15[0], t18[0])]);
		x19 = R([vaddq_u32(x17[0], x18[0])]);
		let t19: R<1>;
		if ((3u32) < (32u32)) {
			t19 = R([vshlq_u32(x13[0], vdupq_n_s32((3u32 & 31) as i32))]);
		} else {
			t19 = t0;
		}
		x20 = t19;
		x21 = R([vaddq_u32(x19[0], x20[0])]);
		let t20: R<1> = R([x21[0]]);
		let t21 = x0 + cat_w(t20, Z1);
		x22 = lda_u64(t21, t11);
		let t22: R<2>;
		let t23 = bits(&t11);
		if t23.count_ones() <= 2 {
			let t24 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t25 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let t26 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
			let mut t27 = [0u32; 32];
			let mut t28 = t23;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = i1338ada4d665977c(l, lid0, splat(u32::MAX), ((t24[16 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], (t26[16 + j] as u64) << 32 | t26[j] as u64);
				let t30: u64 = t29;
				t27[j] = t30 as u32;
				t27[16 + j] = (t30 >> 32) as u32;
			}
			t22 = core::mem::transmute::<[u32; 32], R<2>>(t27);
		} else {
			t22 = i4a2018214846db0e(l, lid0, t11, x0, x3, x4);
		}
		x23 = t22;
		x24 = x22 & x23;
		let t31 = eq64(x24, x23);
		x25 = R([vshrq_n_u32::<31>(t31[0])]);
		x26 = 1u32;
		x27 = 0u32;
		let t32: R<1> = R([vcneq_u32(x25[0], t7[0])]);
		let mut t33 = Z1;
		let t34: R<1> = R([vandq_u32(t11[0], t32[0])]);
		let t35: R<1> = R([vbicq_u32(t11[0], t32[0])]);
		{
			let t36 = splat(x26);
			t33 = R([vbslq_u32(t34[0], t36[0], t33[0])]);
		}
		{
			let t37 = splat(x27);
			t33 = R([vbslq_u32(t35[0], t37[0], t33[0])]);
		}
		x28 = t33;
		x29 = x28;
		x6 = R([vbslq_u32(t11[0], x29[0], x6[0])]);
	}
	res = x6;
	return res;
}

/// `probe_open_below`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6c874b816af299b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<1> {
	let mut x11: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x14, mut x17, mut x18, mut x19, mut x20] = [Z1; 15];
	let [mut x13, mut x16] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t1, 200);
	let t3 = splat(4294967295u32);
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		let t6 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t5[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t7 = ix_on(live, t0);
		x2 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t7, 200);
		let t8 = Z1;
		x3 = t8;
		let mut t9 = live;
		loop {
			let t10: R<1> = R([vcltq_u32(x3[0], x2[0])]);
			let t11: R<1> = R([vandq_u32(t9[0], t10[0])]);
			let mut t12: R<1> = t10;
			if any(&t11) {
				let t13 = iota(x1i);
				let t14 = ix_on(t11, t13);
				let t15 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t14, 80);
				let t16: R<1> = R([vcltq_u32(x3[0], t15[0])]);
				t12 = R([vbslq_u32(t11[0], t16[0], t12[0])]);
			}
			let t17: R<1> = R([vandq_u32(t9[0], t12[0])]);
			let mut t18: R<1> = t12;
			if any(&t17) {
				let t19 = iota(x1i);
				let t20 = ix_on(t17, t19);
				let t21 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t20, 80);
				let t22: R<1> = R([x3[0]]);
				let t23 = t21 + cat_w(t22, Z1);
				let t24 = lda_u8(t23, t17);
				let t25: R<1>;
				let t26 = bits(&t17);
				if t26.count_ones() <= 2 {
					let t27 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
					let mut t28 = [0u32; 16];
					let mut t29 = t26;
					while t29 != 0 {
						let j = t29.trailing_zeros() as usize;
						t29 &= t29 - 1;
						let t30 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t27[j]);
						t28[j] = t30;
					}
					t25 = core::mem::transmute::<[u32; 16], R<1>>(t28);
				} else {
					let t31: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
					let t32: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
					let t33 = cat_w(lo(t31), lo(t32));
					let t34 = splat64(x0b as usize as u64) + t33;
					let t35 = cat_w(lo(t34), hi(t34));
					t25 = i046cb95311d890c8(l, lid0, t17, t35, x3);
				}
				let t36: R<1> = R([vceqq_u32(t24[0], t25[0])]);
				t18 = R([vbslq_u32(t17[0], t36[0], t18[0])]);
			}
			t9 = R([vandq_u32(t9[0], t18[0])]);
			if !any(&t9) { break; }
			let t37 = x3;
			x3 = R([vsubq_u32(x3[0], t9[0])]);
		}
		let t38: R<1> = R([vceqq_u32(x3[0], x2[0])]);
		let t39: R<1> = R([vandq_u32(live[0], t38[0])]);
		let mut t40: R<1> = t38;
		if any(&t39) {
			let t41 = iota(x1i);
			let t42 = ix_on(t39, t41);
			let t43 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t42, 80);
			let t44: R<1> = R([vcltq_u32(x2[0], t43[0])]);
			t40 = R([vbslq_u32(t39[0], t44[0], t40[0])]);
		}
		let t45: R<1> = R([vandq_u32(live[0], t40[0])]);
		let mut t46: R<1> = t40;
		if any(&t45) {
			let t47 = iota(x1i);
			let t48 = ix_on(t45, t47);
			let t49 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t48, 80);
			let t50: R<1> = R([x2[0]]);
			let t51 = t49 + cat_w(t50, Z1);
			let t52 = lda_u8(t51, t45);
			let t53 = ix_on(t45, t0);
			let t54 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t53, 200);
			let t55: R<1> = R([vceqq_u32(t52[0], t54[0])]);
			t46 = R([vbslq_u32(t45[0], t55[0], t46[0])]);
		}
		let t56: R<1> = R([vandq_u32(live[0], t46[0])]);
		if any(&t56) {
			let t57 = iota(x1i);
			let t58 = ix_on(t56, t57);
			x4 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t58, 80);
			let t59 = ix_on(t56, t57);
			x5 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t59, 80);
			let mut t60 = t56;
			loop {
				let t61: R<1> = R([vcltq_u32(x4[0], x5[0])]);
				t60 = R([vandq_u32(t60[0], t61[0])]);
				if !any(&t60) { break; }
				let t62: R<1> = R([vaddq_u32(x4[0], x5[0])]);
				x6 = R([vshlq_u32(t62[0], vdupq_n_s32(-1))]);
				let t63: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
				let t64: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
				let t65 = cat_w(lo(t63), lo(t64));
				let t66 = splat64(x0b as usize as u64) + t65;
				let t67 = cat_w(lo(t66), hi(t66));
				let t68 = i20874525e34f04d3(l, lid0, t60, t67, x1b, x1i, x6, x2);
				let t69 = splat(0i32 as u32);
				let t70: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t68[0]), vreinterpretq_s32_u32(t69[0]))]);
				let t71: R<1> = R([vandq_u32(t60[0], t70[0])]);
				{
					let t72 = splat(1u32);
					let t73: R<1> = R([vaddq_u32(x6[0], t72[0])]);
					x4 = R([vbslq_u32(t71[0], t73[0], x4[0])]);
				}
				let t74: R<1> = R([vbicq_u32(t60[0], t70[0])]);
				{
					x5 = R([vbslq_u32(t74[0], x6[0], x5[0])]);
				}
			}
			x7 = x4;
			let t75 = ix_on(t56, t57);
			x5 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t75, 80);
			let mut t76 = t56;
			loop {
				let t77: R<1> = R([vcltq_u32(x4[0], x5[0])]);
				t76 = R([vandq_u32(t76[0], t77[0])]);
				if !any(&t76) { break; }
				let t78: R<1> = R([vaddq_u32(x4[0], x5[0])]);
				x8 = R([vshlq_u32(t78[0], vdupq_n_s32(-1))]);
				let t79: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
				let t80: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
				let t81 = cat_w(lo(t79), lo(t80));
				let t82 = splat64(x0b as usize as u64) + t81;
				let t83 = cat_w(lo(t82), hi(t82));
				let t84 = i20874525e34f04d3(l, lid0, t76, t83, x1b, x1i, x8, x2);
				let t85 = splat(0i32 as u32);
				let t86: R<1> = R([vcleq_s32(vreinterpretq_s32_u32(t84[0]), vreinterpretq_s32_u32(t85[0]))]);
				let t87: R<1> = R([vandq_u32(t76[0], t86[0])]);
				{
					let t88 = splat(1u32);
					let t89: R<1> = R([vaddq_u32(x8[0], t88[0])]);
					x4 = R([vbslq_u32(t87[0], t89[0], x4[0])]);
				}
				let t90: R<1> = R([vbicq_u32(t76[0], t86[0])]);
				{
					x5 = R([vbslq_u32(t90[0], x8[0], x5[0])]);
				}
			}
			x9 = x4;
			x4 = x7;
			x5 = x9;
			let mut t91 = t56;
			loop {
				let t92: R<1> = R([vcltq_u32(x4[0], x5[0])]);
				t91 = R([vandq_u32(t91[0], t92[0])]);
				if !any(&t91) { break; }
				let t93: R<1> = R([vaddq_u32(x4[0], x5[0])]);
				x10 = R([vshlq_u32(t93[0], vdupq_n_s32(-1))]);
				let t94 = ix_on(t91, t0);
				let t95 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t94, 200);
				let t96 = i034dcc8d62770ea2(l, lid0, t91, x1b, x1i, x10, t95);
				let t97 = ix_on(t91, t0);
				let t98 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t97, 200);
				let t99 = lt64s(t96, t98);
				let t100: R<1> = R([vandq_u32(t91[0], t99[0])]);
				{
					let t101 = splat(1u32);
					let t102: R<1> = R([vaddq_u32(x10[0], t101[0])]);
					x4 = R([vbslq_u32(t100[0], t102[0], x4[0])]);
				}
				let t103: R<1> = R([vbicq_u32(t91[0], t99[0])]);
				{
					x5 = R([vbslq_u32(t103[0], x10[0], x5[0])]);
				}
			}
			let t104 = words1(t0);
			stj_u32(t56, t8, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t104[j] as usize * 200));
			let t105 = words1(t0);
			stj_u32(t56, x2, |j| (x0b.wrapping_add(168u64 as usize) as *mut u8).add(t105[j] as usize * 200));
			let t106 = words1(t0);
			stj_u32(t56, x7, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t106[j] as usize * 200));
			let t107 = words1(t0);
			stj_u32(t56, x4, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t107[j] as usize * 200));
			let t108 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t56[0], t108[0], res[0])]);
			live = R([vbicq_u32(live[0], t56[0])]);
		}
		if any(&live) {
			x11 = 0u32;
			let t109: R<1>;
			let t110 = bits(&live);
			if t110.count_ones() <= 2 {
				let mut t111 = [0u32; 16];
				let mut t112 = t110;
				while t112 != 0 {
					let j = t112.trailing_zeros() as usize;
					t112 &= t112 - 1;
					let t113 = id58af15ebada9a13(l, lid0, splat(u32::MAX), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(80)));
					t111[j] = t113;
				}
				t109 = core::mem::transmute::<[u32; 16], R<1>>(t111);
			} else {
				t109 = i1d154bedb7f4de09(l, lid0, live, x1b, x1i);
			}
			x12 = t109;
			let mut t114 = live;
			loop {
				let t115 = splat(x11);
				let t116: R<1> = R([vcltq_u32(t115[0], x12[0])]);
				t114 = R([vandq_u32(t114[0], t116[0])]);
				if !any(&t114) { break; }
				let mut t117 = Z1;
				let t118: R<2>;
				let t119 = bits(&t114);
				if t119.count_ones() <= 2 {
					let mut t120 = [0u32; 32];
					let mut t121 = t119;
					while t121 != 0 {
						let j = t121.trailing_zeros() as usize;
						t121 &= t121 - 1;
						let t122 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(80)), x11);
						let t123: u64 = t122 as usize as u64;
						t120[j] = t123 as u32;
						t120[16 + j] = (t123 >> 32) as u32;
					}
					t118 = core::mem::transmute::<[u32; 32], R<2>>(t120);
				} else {
					t118 = i8c672693af5a6bcf(l, lid0, t114, x1b, x1i, x11);
				}
				x13 = t118;
				let t124 = addrs_w(x13, t114);
				let t125 = x13 + splat64(4u64);
				let t126: [usize; 16] = core::array::from_fn(|j| t124[j].wrapping_add(4u64 as u64 as usize));
				let t127 = ldj_u32(|j| (t126[j] as *const u8) as *const u8);
				let t128 = splat(2u32);
				let t129: R<1> = R([vceqq_u32(t127[0], t128[0])]);
				let t130: R<1> = R([vandq_u32(t114[0], t129[0])]);
				let mut t131: R<1> = t129;
				if any(&t130) {
					let t132 = x13 + splat64(0u64);
					let t133: [usize; 16] = core::array::from_fn(|j| t124[j].wrapping_add(0u64 as u64 as usize));
					let t134 = ldj_u32(|j| (t133[j] as *const u8) as *const u8);
					let t135: R<1> = R([vcgtq_u32(t134[0], x2[0])]);
					t131 = R([vbslq_u32(t130[0], t135[0], t131[0])]);
				}
				let t136: R<1> = R([vandq_u32(t114[0], t131[0])]);
				let mut t137: R<1> = t131;
				if any(&t136) {
					let t138: R<1>;
					let t139 = bits(&t136);
					if t139.count_ones() <= 2 {
						let t140 = core::mem::transmute::<R<2>, [u32; 32]>(x13);
						let t141 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
						let mut t142 = [0u32; 16];
						let mut t143 = t139;
						while t143 != 0 {
							let j = t143.trailing_zeros() as usize;
							t143 &= t143 - 1;
							let t144 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t140[16 + j] as u64) << 32 | t140[j] as u64) as usize as *const u8, t141[j]);
							t142[j] = t144;
						}
						t138 = core::mem::transmute::<[u32; 16], R<1>>(t142);
					} else {
						t138 = i71630803d8011a34(l, lid0, t136, x13, x2);
					}
					let t145 = ix_on(t136, t0);
					let t146 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t145, 200);
					let t147: R<1> = R([vceqq_u32(t138[0], t146[0])]);
					t137 = R([vbslq_u32(t136[0], t147[0], t137[0])]);
				}
				x14 = t137;
				x15 = 0u32;
				let mut t148 = t114;
				loop {
					let t149 = splat(x15);
					let t150: R<1> = R([vcltq_u32(t149[0], x2[0])]);
					let t151: R<1> = R([vandq_u32(t150[0], x14[0])]);
					t148 = R([vandq_u32(t148[0], t151[0])]);
					if !any(&t148) { break; }
					let t152: R<1>;
					let t153 = bits(&t148);
					if t153.count_ones() <= 2 {
						let t154 = core::mem::transmute::<R<2>, [u32; 32]>(x13);
						let mut t155 = [0u32; 16];
						let mut t156 = t153;
						while t156 != 0 {
							let j = t156.trailing_zeros() as usize;
							t156 &= t156 - 1;
							let t157 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t154[16 + j] as u64) << 32 | t154[j] as u64) as usize as *const u8, x15);
							t155[j] = t157;
						}
						t152 = core::mem::transmute::<[u32; 16], R<1>>(t155);
					} else {
						let t158 = splat(x15);
						t152 = i71630803d8011a34(l, lid0, t148, x13, t158);
					}
					let t159: R<1>;
					let t160 = bits(&t148);
					if t160.count_ones() <= 2 {
						let mut t161 = [0u32; 16];
						let mut t162 = t160;
						while t162 != 0 {
							let j = t162.trailing_zeros() as usize;
							t162 &= t162 - 1;
							let t163 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x15);
							t161[j] = t163;
						}
						t159 = core::mem::transmute::<[u32; 16], R<1>>(t161);
					} else {
						let t164: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
						let t165: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
						let t166 = cat_w(lo(t164), lo(t165));
						let t167 = splat64(x0b as usize as u64) + t166;
						let t168 = cat_w(lo(t167), hi(t167));
						let t169 = splat(x15);
						t159 = i046cb95311d890c8(l, lid0, t148, t168, t169);
					}
					let t170: R<1> = R([vceqq_u32(t152[0], t159[0])]);
					x14 = R([vbslq_u32(t148[0], t170[0], x14[0])]);
					let t171: R<1> = R([vandq_u32(t148[0], live[0])]);
					let t172 = x15;
					x15 = x15.wrapping_add(1u32);
				}
				let t173: R<1> = R([vmvnq_u32(x14[0])]);
				let t174: R<1> = R([vandq_u32(t114[0], t173[0])]);
				if any(&t174) {
					t117 = R([vorrq_u32(t117[0], t174[0])]);
				}
				let t175: R<1> = R([vbicq_u32(vandq_u32(t114[0], live[0]), t117[0])]);
				if any(&t175) {
					let t176 = splat(4u32);
					let t177 = words1(t0);
					stj_u32(t175, t176, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t177[j] as usize * 200));
					let t178: R<1> = R([vcneq_u32(x2[0], t8[0])]);
					let t179: R<1> = R([vandq_u32(t175[0], t178[0])]);
					{
						let t180: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
						let t181: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
						let t182 = cat_w(lo(t180), lo(t181));
						let t183 = splat64(x0b as usize as u64) + t182;
						let t184 = cat_w(lo(t183), hi(t183));
						id00cf34b44780337(l, lid0, t179, t184, x13);
					}
					let t185: R<1> = R([vbicq_u32(t175[0], t178[0])]);
					if any(&t185) {
						let t186 = iota(x1i);
						let t187 = ix_on(t185, t186);
						x16 = ld_u64(x1b as *const u8, t187, 80);
						let t188 = addrs_w(x16, t185);
						let t189 = x13 - x16;
						let t190: u64 = 1i64 as u64;
						let t191 = splat(t190 as u32);
						let t192 = splat((t190 >> 32) as u32);
						let (mut t193xl, mut t193xh, mut t193yl, mut t193yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
						vst1q_u32(t193xl.as_mut_ptr().add(0), t189[0]); vst1q_u32(t193xh.as_mut_ptr().add(0), t189[1]); vst1q_u32(t193yl.as_mut_ptr().add(0), t191[0]); vst1q_u32(t193yh.as_mut_ptr().add(0), t192[0]);
						for j in 0..16 { let q = (((t193xh[j] as u64) << 32 | t193xl[j] as u64) as i64).checked_div(((t193yh[j] as u64) << 32 | t193yl[j] as u64) as i64).unwrap_or(0) as u64; t193xl[j] = q as u32; t193xh[j] = (q >> 32) as u32; }
						let t194: R<1> = R([vld1q_u32(t193xl.as_ptr().add(0))]);
						let t195: R<1> = R([vld1q_u32(t193xh.as_ptr().add(0))]);
						let t196 = cat_w(t194, t195);
						x17 = R([t196[0]]);
						let t197 = splat(40u32);
						let t198: R<1> = R([vaddq_u32(x17[0], t197[0])]);
						let t199: R<1>;
						let t200 = bits(&t185);
						if t200.count_ones() <= 2 {
							let t201 = core::mem::transmute::<R<2>, [u32; 32]>(x16);
							let t202 = core::mem::transmute::<R<1>, [u32; 16]>(t198);
							let mut t203 = [0u32; 16];
							let mut t204 = t200;
							while t204 != 0 {
								let j = t204.trailing_zeros() as usize;
								t204 &= t204 - 1;
								let t205 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), ((t201[16 + j] as u64) << 32 | t201[j] as u64) as usize as *const u8, t202[j], 4u32);
								t203[j] = t205;
							}
							t199 = core::mem::transmute::<[u32; 16], R<1>>(t203);
						} else {
							t199 = i9b1c3f4b861184ea(l, lid0, t185, x16, t198, 4u32);
						}
						let t206 = words1(t0);
						stj_u32(t185, t199, |j| (x0b.wrapping_add(172u64 as usize) as *mut u8).add(t206[j] as usize * 200));
						let t207 = words1(t0);
						stj_u32(t185, t8, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t207[j] as usize * 200));
						let t208: R<1> = R([vaddq_u32(x17[0], t197[0])]);
						let t209: R<1>;
						let t210 = bits(&t185);
						if t210.count_ones() <= 2 {
							let t211 = core::mem::transmute::<R<2>, [u32; 32]>(x16);
							let t212 = core::mem::transmute::<R<1>, [u32; 16]>(t208);
							let mut t213 = [0u32; 16];
							let mut t214 = t210;
							while t214 != 0 {
								let j = t214.trailing_zeros() as usize;
								t214 &= t214 - 1;
								let t215 = i6cd9c82ced3f1e84(l, lid0, splat(u32::MAX), ((t211[16 + j] as u64) << 32 | t211[j] as u64) as usize as *const u8, t212[j]);
								t213[j] = t215;
							}
							t209 = core::mem::transmute::<[u32; 16], R<1>>(t213);
						} else {
							t209 = ia794f45399d118eb(l, lid0, t185, x16, t208);
						}
						let t216 = words1(t0);
						stj_u32(t185, t209, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t216[j] as usize * 200));
					}
					let t217 = ix_on(t175, t0);
					x18 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t217, 200);
					let t218 = ix_on(t175, t0);
					x19 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t218, 200);
					let mut t219 = t175;
					loop {
						let t220: R<1> = R([vcltq_u32(x18[0], x19[0])]);
						t219 = R([vandq_u32(t219[0], t220[0])]);
						if !any(&t219) { break; }
						let t221: R<1> = R([vaddq_u32(x18[0], x19[0])]);
						x20 = R([vshlq_u32(t221[0], vdupq_n_s32(-1))]);
						let t222: R<1>;
						let t223 = bits(&t219);
						if t223.count_ones() <= 2 {
							let t224 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
							let mut t225 = [0u32; 16];
							let mut t226 = t223;
							while t226 != 0 {
								let j = t226.trailing_zeros() as usize;
								t226 &= t226 - 1;
								let t227 = i46bbd718f10b34e1(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t224[j]);
								t225[j] = t227;
							}
							t222 = core::mem::transmute::<[u32; 16], R<1>>(t225);
						} else {
							let t228: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
							let t229: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
							let t230 = cat_w(lo(t228), lo(t229));
							let t231 = splat64(x0b as usize as u64) + t230;
							let t232 = cat_w(lo(t231), hi(t231));
							t222 = i6f93f05bd9060bb2(l, lid0, t219, t232, x20);
						}
						let t233 = ix_on(t219, t0);
						let t234 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t233, 200);
						let t235 = i034dcc8d62770ea2(l, lid0, t219, x1b, x1i, t222, t234);
						let t236 = ix_on(t219, t0);
						let t237 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t236, 200);
						let t238 = lt64s(t235, t237);
						let t239: R<1> = R([vandq_u32(t219[0], t238[0])]);
						{
							let t240 = splat(1u32);
							let t241: R<1> = R([vaddq_u32(x20[0], t240[0])]);
							x18 = R([vbslq_u32(t239[0], t241[0], x18[0])]);
						}
						let t242: R<1> = R([vbicq_u32(t219[0], t238[0])]);
						{
							x19 = R([vbslq_u32(t242[0], x20[0], x19[0])]);
						}
					}
					let t243 = words1(t0);
					stj_u32(t175, x18, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t243[j] as usize * 200));
					let t244 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t175[0], t244[0], res[0])]);
					live = R([vbicq_u32(live[0], t175[0])]);
				}
				let t245: R<1> = R([vandq_u32(t114[0], live[0])]);
				let t246 = x11;
				x11 = x11.wrapping_add(1u32);
				t114 = R([vandq_u32(t114[0], live[0])]);
			}
			if any(&live) {
				let t247 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(live[0], t247[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `seq_val`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6d6b38fdc9db5a8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> i64 {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x3 = icd57e4f5d86a5fbe(l, lid0, live, x0, x1, x2);
	let t0: i64;
	if ((a0) == (0u32)) {
		let t1 = i7fef4aa81a97bba1(l, lid0, live, x0, x1, x2, a1 >= 3u32);
		t0 = iefb0112ff9c6b25b(l, lid0, live, a1, x3, t1);
	} else {
		t0 = x3;
	}
	res = t0;
	return res;
}

/// `ch_fn_state`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6d702400a789acf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<2>, x5: R<2>, x6: R<1>, x7: R<1>, x8: &mut R<1>, x9: &mut R<1>) -> R<1> {
	let mut x10: u32 = 0;
	let [mut x11, mut x13] = [Z1; 2];
	let mut x12 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	(*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t0[0], (*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0].0[0])]);
	(*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t0[0], (*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0].0[0])]);
	x10 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x10);
		let t3: R<1> = R([vcltq_u32(t2[0], x7[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let t4 = splat64(x1 as usize as u64);
		let t5 = splat(x10);
		x11 = ibfaa54d36c48b9a4(l, lid0, t1, x0, t4, x4, x5, x6, t5);
		x12 = splat64(0i64 as u64);
		let t6 = splat(4294967295u32);
		let t7: R<1> = R([vceqq_u32(x11[0], t6[0])]);
		let mut t8 = Z1;
		let t9: R<1> = R([vandq_u32(t1[0], t7[0])]);
		let t10: R<1> = R([vbicq_u32(t1[0], t7[0])]);
		{
			t8 = R([vbslq_u32(t9[0], t0[0], t8[0])]);
		}
		if any(&t10) {
			let t11 = cat_w(lo(x11), Z1);
			let t12 = i88963862ee3f2f85(l, lid0, t10, x0, x4, t11, &mut x12);
			t8 = R([vbslq_u32(t10[0], t12[0], t8[0])]);
		}
		x13 = t8;
		let t13 = splat(4u32);
		let t14: R<1> = R([vceqq_u32(x13[0], t13[0])]);
		let t15 = splat(5u32);
		let t16: R<1> = R([vceqq_u32(x13[0], t15[0])]);
		let t17: R<1> = R([vorrq_u32(t14[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(t1[0], t17[0])]);
		if any(&t18) {
			let t19 = splat(1u32.wrapping_shl(x10 as u32));
			let t20: R<1> = R([vorrq_u32((*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0].0[0], t19[0])]);
			(*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t18[0], t20[0], (*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0].0[0])]);
		}
		let t21: R<1> = R([vbicq_u32(t1[0], t17[0])]);
		if any(&t21) {
			let t22 = splat(1u32);
			let t23: R<1> = R([vceqq_u32(x13[0], t22[0])]);
			let t24: R<1> = R([vandq_u32(t21[0], t23[0])]);
			let mut t25: R<1> = t23;
			if any(&t24) {
				let t26: R<1>;
				let t27 = bits(&t24);
				if t27.count_ones() <= 2 {
					let t28 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let t29 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
					let t30 = core::mem::transmute::<R<2>, [u32; 32]>(x12);
					let mut t31 = [0u32; 16];
					let mut t32 = t27;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t28[j], t29[j], ((t30[16 + j] as u64) << 32 | t30[j] as u64) as i64);
						t31[j] = t33;
					}
					t26 = core::mem::transmute::<[u32; 16], R<1>>(t31);
				} else {
					t26 = ib4ba6d4e10d9f135(l, lid0, t24, x1, x2, x3, x12);
				}
				let t34: R<1> = R([vcneq_u32(t26[0], t6[0])]);
				t25 = R([vbslq_u32(t24[0], t34[0], t25[0])]);
			}
			let t35: R<1> = R([vandq_u32(t21[0], t25[0])]);
			if any(&t35) {
				let t36 = splat(1u32.wrapping_shl(x10 as u32));
				let t37: R<1> = R([vorrq_u32((*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0].0[0], t36[0])]);
				(*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t35[0], t37[0], (*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0].0[0])]);
			}
			let t38: R<1> = R([vbicq_u32(t21[0], t25[0])]);
			if any(&t38) {
				let t39 = splat(6u32);
				let t40: R<1> = R([vceqq_u32(x13[0], t39[0])]);
				let t41: R<1> = R([vandq_u32(t38[0], t40[0])]);
				if any(&t41) {
					let t42 = splat(1u32.wrapping_shl(x10 as u32));
					let t43: R<1> = R([vorrq_u32((*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0].0[0], t42[0])]);
					(*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t41[0], t43[0], (*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0].0[0])]);
				}
				let t44: R<1> = R([vbicq_u32(t38[0], t40[0])]);
				if any(&t44) {
					let t45: R<1> = R([vceqq_u32(x13[0], t0[0])]);
					let t46 = splat(x10.wrapping_add(1u32));
					let t47: R<1> = R([vcltq_u32(t46[0], x7[0])]);
					let t48: R<1> = R([vandq_u32(t45[0], t47[0])]);
					let t49: R<1> = R([vandq_u32(t44[0], t48[0])]);
					{
						let t50 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t49[0], t50[0], res[0])]);
						live = R([vbicq_u32(live[0], t49[0])]);
					}
				}
			}
		}
		let t51: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t52 = x10;
		x10 = x10.wrapping_add(1u32);
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	if any(&live) {
		let t53 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t53[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `probe_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7073a4280ffd25b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: u32, x3: R<2>) -> [u8; 200] {
	let mut x4 = [0u8; 200];
	let mut live = k;
	let mut res: [u8; 200] = [0u8; 200];
	if !any(&live) { return res; }
	let t0 = ieafc986142d910d9(l, lid0, live, x0, x1);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 200); }
	((x4.as_mut_ptr() as *const u8).wrapping_add(136usize) as *mut u32).write_unaligned(1u32);
	((x4.as_mut_ptr() as *const u8).wrapping_add(112usize) as *mut u64).write_unaligned(x2 as u64);
	let t1 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
	let t2 = bits(&live);
	if t2 != 0 { let j = 31 - t2.leading_zeros() as usize; ((x4.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut i64).write_unaligned(((t1[16 + j] as u64) << 32 | t1[j] as u64) as i64); }
	res = ((x4.as_mut_ptr() as *const u8) as *const [u8; 200]).read_unaligned();
	return res;
}

/// `cache_reindex`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia707db57f677e374(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i12904d9fceec0513(l, lid0, live, x0);
	if !(t0) {
		return;
	}
	let t1 = icdebbcf750390b4c(l, lid0, live, x0);
	x1 = 2u32.wrapping_mul(t1);
	x2 = 384u32.wrapping_add((x0.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
	let t2: u32;
	if ((x1) > (16u32)) {
		t2 = x1;
	} else {
		t2 = 16u32;
	}
	x1 = t2;
	(x0.wrapping_add((x2 as u64) as usize) as *mut u32).write_unaligned(0u32);
	(x0.wrapping_add((x2.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(5u32);
	x3 = 0u32;
	loop {
		if !(x3 < 4u32) { break; }
		(x0.wrapping_add((x2 as u64) as usize).wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x3) as u64) as usize) as *mut u16).write_unaligned(0u16);
		let t3 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	(x0.wrapping_add((x2.wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(x1);
	(x0.wrapping_add((x2.wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
	x4 = 0u32;
	loop {
		if !(x4 < x1) { break; }
		(x0.wrapping_add((x2.wrapping_add(32u32).wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *mut u32).write_unaligned(0u32);
		let t4 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	(x0.wrapping_add(352usize) as *mut u64).write_unaligned(x2.wrapping_add(32u32).wrapping_add(4u32.wrapping_mul(x1)).wrapping_sub(384u32) as u64);
	(x0.wrapping_add(360usize) as *mut u64).write_unaligned(x2 as u64);
	(x0.wrapping_add(368usize) as *mut u64).write_unaligned(0u64);
	x5 = 384u32;
	loop {
		if !(x5 < x2) { break; }
		let mut t5: bool = (x0.wrapping_add((x5.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() <= 4u32;
		if t5 {
			t5 = (x0.wrapping_add((x5 as u64) as usize) as *const u32).read_unaligned() != 4294967295u32;
		}
		if t5 {
			i625509923022d693(l, lid0, live, x0, x5);
		}
		x5 = icfbf9a2ce19e136f(l, lid0, live, x0, x5);
	}
}

/// `runs_net`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia71573b6ad53452b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	let t0 = i21437ad219764e5f(l, lid0, live, x0, x1);
	res = i97e47de068cd17ae(l, lid0, live, x0, t0);
	return res;
}

/// `wv_map_entry`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7181088ff837563(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2b: *const u8, x2i: u32, x3: R<1>, x4: &mut [R<2>; 16], x5: R<1>) -> R<1> {
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x10] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t1, 120);
	let t3 = t2 + splat64(360u64);
	x6 = lda_u32(t3, live);
	let t4 = Z1;
	let t5: R<1> = R([vceqq_u32(x6[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		res = R([vbslq_u32(t6[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t7 = splat(1u32);
		x7 = R([vsubq_u32(x6[0], t7[0])]);
		let t8 = i2f97b9ecdb8f40d5(l, lid0, live, x3, &mut (*x4), x5);
		x8 = R([vandq_u32(t8[0], x7[0])]);
		x9 = 0u32;
		let mut t9 = live;
		loop {
			let t10 = splat(x9);
			let t11: R<1> = R([vcleq_u32(t10[0], x7[0])]);
			t9 = R([vandq_u32(t9[0], t11[0])]);
			if !any(&t9) { break; }
			let t12 = ix_on(t9, t0);
			let t13 = ld_u64(x2b.wrapping_add(16u64 as usize) as *const u8, t12, 120);
			let t14 = splat(4u32);
			let t15: R<1> = R([vmulq_u32(t14[0], x8[0])]);
			let t16 = splat(328u32);
			let t17: R<1> = R([vaddq_u32(t16[0], t15[0])]);
			let t18: R<1> = R([t17[0]]);
			let t19 = t13 + cat_w(t18, Z1);
			x10 = lda_u32(t19, t9);
			let t20: R<1> = R([vceqq_u32(x10[0], t4[0])]);
			let t21: R<1> = R([vandq_u32(t9[0], t20[0])]);
			{
				res = R([vbslq_u32(t21[0], t4[0], res[0])]);
				live = R([vbicq_u32(live[0], t21[0])]);
			}
			let t22: R<1> = R([vandq_u32(t9[0], live[0])]);
			if any(&t22) {
				let t23: R<1> = R([vshlq_u32(x10[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
				let t24 = splat(7u32);
				let t25: R<1> = R([vandq_u32(t23[0], t24[0])]);
				let t26: R<1> = R([vceqq_u32(t25[0], x3[0])]);
				let t27: R<1> = R([vandq_u32(t22[0], t26[0])]);
				let mut t28: R<1> = t26;
				if any(&t27) {
					let t29 = i78e3c3b7ea732aec(l, lid0, t27, x0, x1, x2b, x2i, x3, x10, &mut (*x4), x5);
					t28 = R([vbslq_u32(t27[0], t29[0], t28[0])]);
				}
				let t30: R<1> = R([vandq_u32(t22[0], t28[0])]);
				{
					res = R([vbslq_u32(t30[0], x10[0], res[0])]);
					live = R([vbicq_u32(live[0], t30[0])]);
				}
				let t31: R<1> = R([vandq_u32(t22[0], live[0])]);
				if any(&t31) {
					let t32: R<1> = R([vaddq_u32(x8[0], t7[0])]);
					x8 = R([vandq_u32(t32[0], x7[0])]);
				}
			}
			let t33: R<1> = R([vandq_u32(t9[0], live[0])]);
			let t34 = x9;
			x9 = x9.wrapping_add(1u32);
			t9 = R([vandq_u32(t9[0], live[0])]);
		}
		if any(&live) {
			res = R([vbslq_u32(live[0], t4[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `ch_loc`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia74b283322bfa4b0(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = (x0 | x1.wrapping_shl(8u32 as u32)) | x2.wrapping_shl(16u32 as u32);
	return res;
}

/// `delta_begin_runs`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia76c3198d4ef67f3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64) {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut x5: u32 = 0;
	let mut x6: u64 = 0;
	let mut x7: u32 = 0;
	let mut x8: bool = false;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x2 = ic48bd467b4119623(l, lid0, live, x0, x1);
	x3 = (x0.wrapping_add(344usize) as *const u32).read_unaligned();
	(x0.wrapping_add(328usize) as *mut u32).write_unaligned(810440018u32);
	(x0.wrapping_add(332usize) as *mut u32).write_unaligned(x2);
	(x0.wrapping_add(336usize) as *mut u32).write_unaligned(0u32);
	(x0.wrapping_add(340usize) as *mut u32).write_unaligned(0u32);
	x4 = i6d83eb77cf3ec40b(l, lid0, live, 1032u64);
	x5 = 0u32;
	loop {
		if !(x5 < 16u32) { break; }
		let t0: u64;
		if ((x5) < (x3)) {
			t0 = x4;
		} else {
			t0 = 0u64;
		}
		(x0.wrapping_add((472u32.wrapping_add(8u32.wrapping_mul(x5)) as u64) as usize) as *mut u64).write_unaligned(t0);
		if ((x5) < (x3)) {
			let t1: u32;
			if (((((x0.wrapping_add((((376u32).wrapping_add(x5)) as u64) as usize) as *const u8).read_unaligned()) as u32)) == (1u32)) {
				t1 = 8u32;
			} else {
				t1 = 4u32;
			}
			x4 = i6d83eb77cf3ec40b(l, lid0, live, x4.wrapping_add((t1 as u64).wrapping_mul(x2 as u64)));
		}
		let t2 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	(x0.wrapping_add(600usize) as *mut u64).write_unaligned(x4);
	x4 = i6d83eb77cf3ec40b(l, lid0, live, x4.wrapping_add(4u64.wrapping_mul(x2 as u64)));
	(x0.wrapping_add(608usize) as *mut u64).write_unaligned(x4);
	x4 = i6d83eb77cf3ec40b(l, lid0, live, x4.wrapping_add(4u64.wrapping_mul(x2 as u64)));
	x6 = i146fdf561b41165f(l, lid0, live, x2 as u64);
	(x0.wrapping_add(616usize) as *mut u64).write_unaligned(x4);
	x4 = i6d83eb77cf3ec40b(l, lid0, live, x4.wrapping_add(4u64.wrapping_mul(x6)));
	(x0.wrapping_add(624usize) as *mut u64).write_unaligned(x4);
	x4 = i6d83eb77cf3ec40b(l, lid0, live, x4.wrapping_add(4u64.wrapping_mul(x6)));
	x7 = 0u32;
	loop {
		if !(x7 < 16u32) { break; }
		let mut t3: bool = x7 < x3;
		if t3 {
			t3 = i67207689baed5b99(l, lid0, live, x0, x7);
		}
		x8 = t3;
		let t4: u64;
		if x8 {
			t4 = x4;
		} else {
			t4 = 0u64;
		}
		(x0.wrapping_add((648u32.wrapping_add(8u32.wrapping_mul(x7)) as u64) as usize) as *mut u64).write_unaligned(t4);
		if x8 {
			let t5 = i6d83eb77cf3ec40b(l, lid0, live, x4.wrapping_add(4u64.wrapping_mul(x6)));
			x4 = i6d83eb77cf3ec40b(l, lid0, live, t5.wrapping_add(4u64.wrapping_mul(x2 as u64)));
		}
		let t6 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	(x0.wrapping_add(632usize) as *mut u32).write_unaligned(x6.wrapping_sub(1u64) as u32);
	x9 = 0u32;
	loop {
		if !(x9 < 16u32) { break; }
		(x0.wrapping_add((776u32.wrapping_add(16u32.wrapping_mul(x9)) as u64) as usize) as *mut u32).write_unaligned(4294967295u32);
		(x0.wrapping_add((776u32.wrapping_add(16u32.wrapping_mul(x9)).wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
		(x0.wrapping_add((776u32.wrapping_add(16u32.wrapping_mul(x9)).wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(4294967295u32);
		(x0.wrapping_add((776u32.wrapping_add(16u32.wrapping_mul(x9)).wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
		let t7 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	(x0.wrapping_add(636usize) as *mut u32).write_unaligned(0u32);
	(x0.wrapping_add(640usize) as *mut u32).write_unaligned(0u32);
	(x0.wrapping_add(644usize) as *mut u32).write_unaligned(0u32);
	(x0.wrapping_add(320usize) as *mut u64).write_unaligned(x4.wrapping_sub(320u64));
}

/// `span_len`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia794f45399d118eb(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	res = lda_u32(t3, live);
	return res;
}

/// `merge_rowsout_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7b4db1f88ec7dcc(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = id6527c2488aacb83(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = i9f1df5d194b99a0f(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ib27b4457c0149f1e(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = iafa774092d0910a3(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t21: R<1> = R([vcltq_u32(t0[0], t20[0])]);
		let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
		if any(&t22) {
			i3e93f71084c39c72(l, lid0, t22, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
			i81b393a1e23a1b1a(l, lid0, t22, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
		}
		let t23 = i73380b2fb1bbd127(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t24 = ix_on(live, t13);
		let t25 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t24, 216);
		let t26 = i73380b2fb1bbd127(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t13);
		let t28 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t27, 216);
		let t29: R<1> = R([vaddq_u32(t25[0], t28[0])]);
		let t30 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t31: R<1> = R([vmulq_u32(t29[0], t30[0])]);
		let t32: R<1> = R([vcltq_u32(t0[0], t31[0])]);
		let t33: R<1> = R([vandq_u32(live[0], t32[0])]);
		if any(&t33) {
			let t34 = i99f166f8ee1450ae(l, lid0, t33, t11.as_ptr() as *const u8, 0u32, x13);
			if4352c63d71c10da(l, lid0, t33, x13, t19.as_ptr() as *const u8, 0u32, t34.as_ptr() as *const u8, 0u32, x10);
		}
		let t35 = ix_on(live, t13);
		let t36 = ld_u64((t11.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t35, 48);
		let t37 = i74984a7de449e320(l, lid0, live, t36);
		let t38 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t39 = i385733f61a2e9b05(l, lid0, live, t38);
		let t40: R<1> = R([vmulq_u32(t37[0], t39[0])]);
		let t41: R<1> = R([vcltq_u32(t0[0], t40[0])]);
		let t42: R<1> = R([vandq_u32(live[0], t41[0])]);
		if any(&t42) {
			let t43 = i99f166f8ee1450ae(l, lid0, t42, t11.as_ptr() as *const u8, 0u32, x13);
			let t44 = bits(&t42);
			if t44.count_ones() <= 2 {
				let mut t45 = t44;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46: *const u8 = ((t11.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
					let t47: *const u8 = ((t43.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(312));
					ib772f7f6ddff1bdd(l, lid0, t46, x13, t47, x10.wrapping_add(j as u32));
				}
			} else {
				i791a63b696bb1918(l, lid0, t42, t11.as_ptr() as *const u8, 0u32, x13, t43.as_ptr() as *const u8, 0u32, x10);
			}
		}
	}
}

/// `st_neg`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7b8c25dc87fa410(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned().wrapping_shr(16u32 as u32) & 1u32) != 0u32;
	return res;
}

/// `state_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7bc528bb6d1a2df(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1>;
	if ((x1) == (4294967295u32)) {
		t0 = Z1;
	} else {
		let t1 = ie94ecdc45a81fa1c(l, lid0, live, x0, x1);
		let t2 = iota(0u32);
		let t3 = ix_on(live, t2);
		t0 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t3, 80);
	}
	res = t0;
	return res;
}

/// `probe_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia81eba4c8d929ec7(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: u32, x3: R<2>) -> [[u8; 200]; 16] {
	let mut x4 = [[0u8; 200]; 16];
	let mut live = k;
	let mut res: [[u8; 200]; 16] = [[0u8; 200]; 16];
	if !any(&live) { return res; }
	let t0 = ieafc986142d910d9(l, lid0, live, x0, x1);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t1[j] != 0 { core::ptr::copy(t0.as_ptr(), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
	let t2 = splat(1u32);
	let t3 = iota(0u32);
	let t4 = words1(t3);
	stj_u32(live, t2, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t4[j] as usize * 200));
	let t5 = splat64(x2 as u64);
	let t6 = words1(t3);
	stj_u64(live, t5, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t6[j] as usize * 200));
	let t7 = words1(t3);
	stj_u64(live, x3, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t7[j] as usize * 200));
	for j in 0..16 { { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `wv_mode`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia82b366a36521226(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>, x3: *const u8, x4: u32, x5: R<1>) -> R<2> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10] = [Z1; 5];
	let [mut x11, mut x12] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(x0 as usize as u64);
	x6 = i1501218a68f73c85(l, lid0, live, t0, x5);
	x7 = i603cbd761f180792(l, lid0, live, x1);
	let t1 = Z1;
	x8 = i76407ef7fb0397e1(l, lid0, live, x5, t1);
	let t2 = splat64(x0 as usize as u64);
	let t3 = i8923314ba697ade8(l, lid0, live, t2, x8);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let t8 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t9 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t11 = [0u32; 32];
			let mut t12 = t7;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i4c2228b5c5587301(l, lid0, splat(u32::MAX), x0, ((t8[16 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, ((t9[16 + j] as u64) << 32 | t9[j] as u64) as i64, x3, x4.wrapping_add(j as u32), t10[j]);
				t11[j] = vgetq_lane_u32::<0>(t13[0]);
				t11[16 + j] = vgetq_lane_u32::<0>(t13[1]);
			}
			t6 = core::mem::transmute::<[u32; 32], R<2>>(t11);
		} else {
			let t14 = iota(x4);
			t6 = ic509f2e866e503ca(l, lid0, t4, x0, x1, x2, x3, t14, x8);
		}
		let t15 = ne64(t6, x2);
		t5 = R([vbslq_u32(t4[0], t15[0], t5[0])]);
	}
	let t16: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		let t17 = splat64(0u64.wrapping_shl(32u64 as u32));
		res = R(core::array::from_fn(|r| vbslq_u32(t16[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], t16[0])]);
	}
	if any(&live) {
		let t18 = splat(6u32);
		let t19: R<1> = R([vceqq_u32(x6[0], t18[0])]);
		let t20: R<1> = R([vandq_u32(live[0], t19[0])]);
		{
			let t21 = splat64(1u64.wrapping_shl(32u64 as u32));
			res = R(core::array::from_fn(|r| vbslq_u32(t20[0], t21[r], res[r])));
			live = R([vbicq_u32(live[0], t20[0])]);
		}
		if any(&live) {
			let t22 = splat(2u32);
			let t23: R<1> = R([vceqq_u32(x6[0], t22[0])]);
			let mut t24 = Z1;
			let t25: R<1> = R([vandq_u32(live[0], t23[0])]);
			let t26: R<1> = R([vbicq_u32(live[0], t23[0])]);
			{
				let t27 = splat(3u32);
				t24 = R([vbslq_u32(t25[0], t27[0], t24[0])]);
			}
			{
				let t28 = splat(3u32);
				let t29: R<1> = R([vceqq_u32(x6[0], t28[0])]);
				let mut t30 = Z1;
				let t31: R<1> = R([vandq_u32(t26[0], t29[0])]);
				let t32: R<1> = R([vbicq_u32(t26[0], t29[0])]);
				{
					t30 = R([vbslq_u32(t31[0], t22[0], t30[0])]);
				}
				{
					let t33 = splat(1u32);
					t30 = R([vbslq_u32(t32[0], t33[0], t30[0])]);
				}
				t24 = R([vbslq_u32(t26[0], t30[0], t24[0])]);
			}
			let t34: R<1>;
			let t35 = bits(&live);
			if t35.count_ones() <= 2 {
				let t36 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let t37 = core::mem::transmute::<R<1>, [u32; 16]>(t24);
				let mut t38 = [0u32; 16];
				let mut t39 = t35;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t36[j], t37[j]);
					t38[j] = t40;
				}
				t34 = core::mem::transmute::<[u32; 16], R<1>>(t38);
			} else {
				t34 = i76407ef7fb0397e1(l, lid0, live, x5, t24);
			}
			x9 = t34;
			let t41: R<1>;
			let t42 = bits(&live);
			if t42.count_ones() <= 2 {
				let t43 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t44 = [0u32; 16];
				let mut t45 = t42;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t43[j], 1u32);
					t44[j] = t46;
				}
				t41 = core::mem::transmute::<[u32; 16], R<1>>(t44);
			} else {
				let t47 = splat(1u32);
				t41 = i76407ef7fb0397e1(l, lid0, live, x5, t47);
			}
			x10 = t41;
			let t48: R<1>;
			let t49 = bits(&live);
			if t49.count_ones() <= 2 {
				let t50 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
				let mut t51 = [0u32; 16];
				let mut t52 = t49;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = id042711a209e12bd(l, lid0, splat(u32::MAX), x0, t50[j]);
					t51[j] = if t53 { u32::MAX } else { 0 };
				}
				t48 = core::mem::transmute::<[u32; 16], R<1>>(t51);
			} else {
				let t54 = splat64(x0 as usize as u64);
				t48 = i8923314ba697ade8(l, lid0, live, t54, x9);
			}
			let t55: R<1> = R([vandq_u32(live[0], t48[0])]);
			if any(&t55) {
				let t56: R<2>;
				let t57 = bits(&t55);
				if t57.count_ones() <= 2 {
					let t58 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
					let t59 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
					let t60 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
					let mut t61 = [0u32; 32];
					let mut t62 = t57;
					while t62 != 0 {
						let j = t62.trailing_zeros() as usize;
						t62 &= t62 - 1;
						let t63 = i4c2228b5c5587301(l, lid0, splat(u32::MAX), x0, ((t58[16 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, ((t59[16 + j] as u64) << 32 | t59[j] as u64) as i64, x3, x4.wrapping_add(j as u32), t60[j]);
						t61[j] = vgetq_lane_u32::<0>(t63[0]);
						t61[16 + j] = vgetq_lane_u32::<0>(t63[1]);
					}
					t56 = core::mem::transmute::<[u32; 32], R<2>>(t61);
				} else {
					let t64 = iota(x4);
					t56 = ic509f2e866e503ca(l, lid0, t55, x0, x1, x2, x3, t64, x9);
				}
				x11 = t56;
				let t65 = lt64s(x11, splat64(0i64 as u64));
				let t66: R<1> = R([x7[0]]);
				let t67 = ge64s(x11, cat_w(t66, Z1));
				let t68: R<1> = R([vorrq_u32(t65[0], t67[0])]);
				let t69: R<1> = R([vandq_u32(t55[0], t68[0])]);
				{
					let t70 = splat64(0u64.wrapping_shl(32u64 as u32));
					res = R(core::array::from_fn(|r| vbslq_u32(t69[0], t70[r], res[r])));
					live = R([vbicq_u32(live[0], t69[0])]);
				}
				let t71: R<1> = R([vandq_u32(t55[0], live[0])]);
				if any(&t71) {
					let t72 = splat64(1u64.wrapping_shl(32u64 as u32)) | x11;
					res = R(core::array::from_fn(|r| vbslq_u32(t71[0], t72[r], res[r])));
					live = R([vbicq_u32(live[0], t71[0])]);
				}
			}
			if any(&live) {
				let t73: R<1> = R([vceqq_u32(x6[0], t22[0])]);
				let t74 = splat(3u32);
				let t75: R<1> = R([vceqq_u32(x6[0], t74[0])]);
				let t76: R<1> = R([vorrq_u32(t73[0], t75[0])]);
				let t77: R<1> = R([vandq_u32(live[0], t76[0])]);
				let mut t78: R<1> = t76;
				if any(&t77) {
					let t79: R<1>;
					let t80 = bits(&t77);
					if t80.count_ones() <= 2 {
						let t81 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
						let mut t82 = [0u32; 16];
						let mut t83 = t80;
						while t83 != 0 {
							let j = t83.trailing_zeros() as usize;
							t83 &= t83 - 1;
							let t84 = id042711a209e12bd(l, lid0, splat(u32::MAX), x0, t81[j]);
							t82[j] = if t84 { u32::MAX } else { 0 };
						}
						t79 = core::mem::transmute::<[u32; 16], R<1>>(t82);
					} else {
						let t85 = splat64(x0 as usize as u64);
						t79 = i8923314ba697ade8(l, lid0, t77, t85, x10);
					}
					t78 = R([vbslq_u32(t77[0], t79[0], t78[0])]);
				}
				let t86: R<1> = R([vandq_u32(live[0], t78[0])]);
				if any(&t86) {
					let t87: R<2>;
					let t88 = bits(&t86);
					if t88.count_ones() <= 2 {
						let t89 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
						let t90 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
						let t91 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
						let mut t92 = [0u32; 32];
						let mut t93 = t88;
						while t93 != 0 {
							let j = t93.trailing_zeros() as usize;
							t93 &= t93 - 1;
							let t94 = i4c2228b5c5587301(l, lid0, splat(u32::MAX), x0, ((t89[16 + j] as u64) << 32 | t89[j] as u64) as usize as *const u8, ((t90[16 + j] as u64) << 32 | t90[j] as u64) as i64, x3, x4.wrapping_add(j as u32), t91[j]);
							t92[j] = vgetq_lane_u32::<0>(t94[0]);
							t92[16 + j] = vgetq_lane_u32::<0>(t94[1]);
						}
						t87 = core::mem::transmute::<[u32; 32], R<2>>(t92);
					} else {
						let t95 = iota(x4);
						t87 = ic509f2e866e503ca(l, lid0, t86, x0, x1, x2, x3, t95, x10);
					}
					x12 = t87;
					let t96 = lt64s(x12, splat64(0i64 as u64));
					let t97: R<1> = R([x7[0]]);
					let t98 = ge64s(x12, cat_w(t97, Z1));
					let t99: R<1> = R([vorrq_u32(t96[0], t98[0])]);
					let t100: R<1> = R([vandq_u32(t86[0], t99[0])]);
					{
						let t101 = splat64(0u64.wrapping_shl(32u64 as u32));
						res = R(core::array::from_fn(|r| vbslq_u32(t100[0], t101[r], res[r])));
						live = R([vbicq_u32(live[0], t100[0])]);
					}
					let t102: R<1> = R([vandq_u32(t86[0], live[0])]);
					if any(&t102) {
						let t103 = splat64(2u64.wrapping_shl(32u64 as u32)) | x12;
						res = R(core::array::from_fn(|r| vbslq_u32(t102[0], t103[r], res[r])));
						live = R([vbicq_u32(live[0], t102[0])]);
					}
				}
				if any(&live) {
					let t104: R<1> = R([vceqq_u32(x7[0], t1[0])]);
					let mut t105 = Z1;
					let t106: R<1> = R([vandq_u32(live[0], t104[0])]);
					let t107: R<1> = R([vbicq_u32(live[0], t104[0])]);
					{
						t105 = R([vbslq_u32(t106[0], t1[0], t105[0])]);
					}
					{
						t105 = R([vbslq_u32(t107[0], t74[0], t105[0])]);
					}
					let t108: R<1> = R([t105[0]]);
					let t109 = shl64(cat_w(t108, Z1), 32u64 as u32);
					res = R(core::array::from_fn(|r| vbslq_u32(live[0], t109[r], res[r])));
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `text_len`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia82c3803c0b19cbe(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> R<1> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let [mut x1, mut x2, mut x3, mut x4] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x1 = splat(a0);
	let t0 = Z1;
	x4 = t0;
	let mut t1 = live;
	loop {
		let t2 = i38b0c436c82b1aa7(l, lid0, t1, x0, &mut x1, &mut x2);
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

/// `rl_find`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia84cdeba6a5c086c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if ((x1) == (0u32)) {
		res = splat(4294967295u32);
		return res;
	}
	x2 = 0u32;
	let mut t0 = live;
	loop {
		let t1: R<1>;
		let t2 = bits(&t0);
		if t2.count_ones() <= 2 {
			let mut t3 = [0u32; 16];
			let mut t4 = t2;
			while t4 != 0 {
				let j = t4.trailing_zeros() as usize;
				t4 &= t4 - 1;
				let t5 = i0b93bd43c346be7b(l, lid0, splat(u32::MAX), x0);
				t3[j] = t5;
			}
			t1 = core::mem::transmute::<[u32; 16], R<1>>(t3);
		} else {
			let t6 = i0b93bd43c346be7b(l, lid0, t0, x0);
			t1 = splat(t6);
		}
		let t7 = splat(x2);
		let t8: R<1> = R([vcltq_u32(t7[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t8[0])]);
		if !any(&t0) { break; }
		let t9: R<1>;
		let t10 = bits(&t0);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 16];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i096e30986a79374c(l, lid0, splat(u32::MAX), x0, x2, 0u32);
				t11[j] = t13;
			}
			t9 = core::mem::transmute::<[u32; 16], R<1>>(t11);
		} else {
			let t14 = i096e30986a79374c(l, lid0, t0, x0, x2, 0u32);
			t9 = splat(t14);
		}
		let t15 = splat(x1);
		let t16: R<1> = R([vceqq_u32(t9[0], t15[0])]);
		let t17: R<1> = R([vandq_u32(t0[0], t16[0])]);
		{
			let t18 = splat(x2);
			res = R([vbslq_u32(t17[0], t18[0], res[0])]);
			live = R([vbicq_u32(live[0], t17[0])]);
		}
		let t19: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t20 = x2;
		x2 = x2.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t21 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t21[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `order_passes_more`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8b2df14cf17a28e(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_108: u32 = 0;
	let mut x6_128: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = ic2162f4df4cdfd21(l, lid0, splat(u32::MAX), arg0, x1, x2);
	x6_108 = (t0.as_ptr().wrapping_add(108) as *const u32).read_unaligned();
	x6_128 = (t0.as_ptr().wrapping_add(128) as *const u32).read_unaligned();
	x7 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i0ae9de9c8bf4cb17(l, lid0, x7, x6_128, x6_108);
	return res;
}

/// `wv_value`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8fd778c861532c7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: i64, x3: *const u8, x4: u32, x5: u32) -> R<2> {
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
	res = i89096f22e781182e(l, lid0, live, x0, x1, x2, x7, x9, x8);
	return res;
}

/// `anti_rows_header_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia91b31ff3be8e1b4(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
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
		if ((((((arg2.wrapping_add(32usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg2.wrapping_add(0usize) as *const u64).read_unaligned() as u32);
			i8173ce7b6f0c2fdd(l, lid0, live, t11, t12);
			let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t14 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t13, (t14.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `blk`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia95f189b30999e5c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i6bcaf948819ca4a6(l, lid0, live, x0, x1);
	let t1 = t0 + splat64(16u64);
	res = lda_u64(t1, live);
	return res;
}

/// `docs_module`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia972730bb9d6a055(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x1).wrapping_add(0u32))) as u64) as usize) as *const u64).read_unaligned() as i64;
	return res;
}

/// `ch_reaches`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9c9c3aa8c1e0cc8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) -> bool {
	let mut x5: u32 = 0;
	let mut x6: bool = false;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: bool = false;
	let mut x11: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x5 = 0u32;
	loop {
		if !(x5 < x1) { break; }
		let t0 = i9cdb626bc38c8070(l, lid0, live, x0, x5);
		(x0.wrapping_add((2656u32.wrapping_add(16u32.wrapping_mul(x5)).wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t0 & (!4u32));
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	x6 = 1i32 != 0;
	't2: loop {
		if !x6 { break; }
		x6 = 0i32 != 0;
		x7 = 0u32;
		't3: loop {
			if !(x7 < x1) { break; }
			't4: {
				let t5 = i299a6c037b6a335b(l, lid0, live, x0, x7);
				let mut t6: bool = !t5;
				if !t6 {
					let t7 = i9cdb626bc38c8070(l, lid0, live, x0, x7);
					t6 = (t7 & 4u32) != 0u32;
				}
				if t6 {
					break 't4;
				}
				x8 = ie379a9c3103ba1c0(l, lid0, live, x0, x2, x7);
				x9 = 0u32;
				't8: loop {
					if !(x9 < x1) { break; }
					't9: {
						let t10 = i299a6c037b6a335b(l, lid0, live, x0, x9);
						let mut t11: bool = !t10;
						if !t11 {
							let t12 = ie379a9c3103ba1c0(l, lid0, live, x0, x2, x9);
							let mut t13: bool = t12 != x3;
							if t13 {
								let t14 = i9cdb626bc38c8070(l, lid0, live, x0, x9);
								t13 = (t14 & 4u32) == 0u32;
							}
							t11 = t13;
						}
						let mut t15: bool = t11;
						if !t15 {
							let t16 = ib365b1dfb67121a7(l, lid0, live, x0, x2, x9, x8);
							t15 = !t16;
						}
						if t15 {
							break 't9;
						}
						let t17 = i9cdb626bc38c8070(l, lid0, live, x0, x7);
						(x0.wrapping_add((2656u32.wrapping_add(16u32.wrapping_mul(x7)).wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t17 | 4u32);
						x6 = 1i32 != 0;
						break 't8;
					}
					let t18 = x9;
					x9 = x9.wrapping_add(1u32);
				}
			}
			let t19 = x7;
			x7 = x7.wrapping_add(1u32);
		}
	}
	x10 = 0i32 != 0;
	x11 = 0u32;
	loop {
		if !(x11 < x1) { break; }
		let t20 = i9cdb626bc38c8070(l, lid0, live, x0, x11);
		let mut t21: bool = (t20 & 4u32) != 0u32;
		if t21 {
			let t22 = ie379a9c3103ba1c0(l, lid0, live, x0, x2, x11);
			t21 = t22 == x4;
		}
		if t21 {
			x10 = 1i32 != 0;
		}
		let t23 = i9cdb626bc38c8070(l, lid0, live, x0, x11);
		(x0.wrapping_add((2656u32.wrapping_add(16u32.wrapping_mul(x11)).wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t23 & (!4u32));
		let t24 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	res = x10;
	return res;
}

/// `wv_set_row`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9eea6f7ff942b5a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = 384u32.wrapping_add(16u32.wrapping_mul((x0.wrapping_add(320usize) as *const u32).read_unaligned())).wrapping_add(8u32.wrapping_mul((x0.wrapping_add(324usize) as *const u32).read_unaligned()).wrapping_mul(x1));
	return res;
}

/// `merge_sketch_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa01a691e1dbc305(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: *const u8 = core::ptr::null();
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
	let t15 = i25387e31e9d877d6(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i9075cfc79f080433(l, lid0, t15.as_ptr(), x17, t18, x13, x9, x10, arg8, arg8_x7, arg5);
}

/// `i128_lt`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa0452b774127271(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 16);
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t4, 16);
	let t6 = lt64s(t2, t5);
	let t7: R<1> = R([vbicq_u32(live[0], t6[0])]);
	let mut t8: R<1> = t6;
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t9, 16);
		let t11 = ix_on(t7, t3);
		let t12 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t11, 16);
		let t13 = eq64(t10, t12);
		let t14 = ix_on(t7, t0);
		let t15 = ld_u64(x0b as *const u8, t14, 16);
		let t16 = ix_on(t7, t3);
		let t17 = ld_u64(x1b as *const u8, t16, 16);
		let t18 = lt64(t15, t17);
		let t19: R<1> = R([vandq_u32(t13[0], t18[0])]);
		t8 = R([vbslq_u32(t7[0], t19[0], t8[0])]);
	}
	res = t8;
	return res;
}

/// `packed_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa3e834229e71de3(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x6 = Z1;
	let [mut x3, mut x4, mut x5, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i3fc027e268e943d9(l, lid0, live, x0, x2);
	let t0 = addrs_w(x3, live);
	let t1 = x3 + splat64(4u64);
	let t2: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(4u64 as u64 as usize));
	let t3 = ldj_u32(|j| (t2[j] as *const u8) as *const u8);
	let t4 = Z1;
	let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t5[0], live[0])]);
	if any(&t6) {
		res = i5e1824d774e8fe7c(l, lid0, live, x3, x1);
		return res;
	}
	let t7 = i3fc027e268e943d9(l, lid0, live, x0, t4);
	x4 = i5e1824d774e8fe7c(l, lid0, live, t7, x1);
	let t8 = x3 + splat64(8u64);
	let t9: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x5 = ic2962ed5f06e45c9(l, lid0, live, t8, x1);
	let t10 = x3 + splat64(0u64);
	let t11: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(0u64 as u64 as usize));
	x6 = ldj_u32(|j| (t11[j] as *const u8) as *const u8);
	let t12: R<1> = R([vceqq_u32(x6[0], t4[0])]);
	let t13: R<1> = R([vandq_u32(t12[0], live[0])]);
	if any(&t13) {
		res = x5 + x4;
		return res;
	}
	let t14 = x3 + splat64(72u64);
	let t15: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(72u64 as u64 as usize));
	let t16 = ic2962ed5f06e45c9(l, lid0, live, t14, x1);
	let t17: R<1> = R([x6[0]]);
	let t18 = shlv64(splat64(1i64 as u64), t17);
	let t19 = t18 - splat64(1i64 as u64);
	let t20 = x4 & t19;
	x7 = t16 + t20;
	let t21: R<1> = R([x6[0]]);
	let t22 = sarv64(x4, t21);
	let t23 = x5 + t22;
	let t24: R<1> = R([x6[0]]);
	let t25 = shlv64(t23, t24);
	res = t25 | x7;
	return res;
}

/// `fx_inputs`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa3ef0401bca74b0(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t1, 120);
	let t3 = splat(1u32);
	let t4: R<1> = R([vcleq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t4[0])]);
	let mut t6: R<1> = t4;
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t7, 120);
		let t9 = splat(2u32);
		let t10: R<1> = R([vceqq_u32(t8[0], t9[0])]);
		t6 = R([vbslq_u32(t5[0], t10[0], t6[0])]);
	}
	res = t6;
	return res;
}

/// `wave_source_scan_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa87880ec7c1763d(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `po_arity`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaaf37e9fb59020a7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x1b.wrapping_add(32u64 as usize) as *const u8, t3, 64);
	x3 = iad54ee88b72cd3bc(l, lid0, live, x0, t2, t4, x2);
	let t5 = ix_on(live, t0);
	let t6 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t5, 64);
	let t7 = ix_on(live, t0);
	let t8 = ld_u64(x1b.wrapping_add(32u64 as usize) as *const u8, t7, 64);
	let t9 = ic7a29c5649eb8755(l, lid0, live, x0, x3);
	let t10 = i23e7bf80acfcc569(l, lid0, live, x0, x3);
	res = i2435627b751929a8(l, lid0, live, x0, t6, t8, t9, t10);
	return res;
}

/// `wave_retract_write_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab1a8b86649e58bf(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i95883d5f5c3defea(l, lid0, live, t0);
	return res;
}

/// `st_arity`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab2b78b9b400bc01(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `delta_runs_shape_like`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab393d33c61eec29(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) {
	let mut x2: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x2 = 0u32;
	loop {
		if !(x2 < 128u32.checked_div(4u32).unwrap_or(0)) { break; }
		(x0.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *mut u32).write_unaligned((x1.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned());
		let t0 = x2;
		x2 = x2.wrapping_add(1u32);
	}
}


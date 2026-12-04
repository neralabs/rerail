//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id715e510f5acaaa3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>, x4: u32, x5: u32) -> R<1> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z1; 6];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x2 as usize as u64);
	let t1 = Z1;
	let t2 = i5eb6b67aede8ef98(l, lid0, live, t0, x3, t1);
	let t3 = ix_on(live, t2);
	x6 = ld_u32(x2 as *const u8, t3, 1);
	let t4 = splat64(x0 as usize as u64);
	let t5 = splat(x4);
	x7 = iec8b658c75863f83(l, lid0, live, t4, x6, t5);
	let t6 = splat64(x0 as usize as u64);
	let t7 = ie3f59bb709e17b41(l, lid0, live, t6, x7);
	let t8 = i432ee795c44c84ee(l, lid0, live, t7);
	let t9: R<1> = R([vmvnq_u32(t8[0])]);
	let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
	{
		let t11 = splat(4294967295u32);
		res = R([vbslq_u32(t10[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], t10[0])]);
	}
	if any(&live) {
		let t12: R<1>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
			let mut t15 = [0u32; 16];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = ic848a1b9e59e9e96(l, lid0, splat(u32::MAX), x0, t14[j]);
				t15[j] = t17;
			}
			t12 = core::mem::transmute::<[u32; 16], R<1>>(t15);
		} else {
			let t18 = splat64(x0 as usize as u64);
			t12 = ie3f59bb709e17b41(l, lid0, live, t18, x7);
		}
		let t19 = splat(8u32);
		let t20: R<1> = R([vceqq_u32(t12[0], t19[0])]);
		let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
		{
			let t22 = splat(4294967294u32);
			res = R([vbslq_u32(t21[0], t22[0], res[0])]);
			live = R([vbicq_u32(live[0], t21[0])]);
		}
		if any(&live) {
			let t23 = splat(4294967295u32);
			x9 = t23;
			let t24: R<1>;
			let t25 = bits(&live);
			if t25.count_ones() <= 2 {
				let t26 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let mut t27 = [0u32; 16];
				let mut t28 = t25;
				while t28 != 0 {
					let j = t28.trailing_zeros() as usize;
					t28 &= t28 - 1;
					let t29 = i40d7fc972253f69e(l, lid0, splat(u32::MAX), x0, t26[j]);
					t27[j] = t29;
				}
				t24 = core::mem::transmute::<[u32; 16], R<1>>(t27);
			} else {
				t24 = ie87b9e27d1fb4d24(l, lid0, live, x0, x6);
			}
			let t30: R<1> = R([vceqq_u32(t24[0], t1[0])]);
			let t31: R<1> = R([vandq_u32(live[0], t30[0])]);
			if any(&t31) {
				let t32: R<1>;
				let t33 = bits(&t31);
				if t33.count_ones() <= 2 {
					let t34 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
					let mut t35 = [0u32; 16];
					let mut t36 = t33;
					while t36 != 0 {
						let j = t36.trailing_zeros() as usize;
						t36 &= t36 - 1;
						let t37 = ib46858e26e0899ab(l, lid0, splat(u32::MAX), x0, t34[j]);
						t35[j] = t37;
					}
					t32 = core::mem::transmute::<[u32; 16], R<1>>(t35);
				} else {
					let t38 = splat64(x0 as usize as u64);
					t32 = i8b008846a4031683(l, lid0, t31, t38, x6);
				}
				let t39 = splat(44u32);
				let t40: R<1> = R([vaddq_u32(t32[0], t39[0])]);
				let t41 = ix_on(t31, t40);
				let t42 = ld_u32(x0 as *const u8, t41, 1);
				x8 = R([vbslq_u32(t31[0], t42[0], x8[0])]);
			}
			let t43: R<1> = R([vbicq_u32(live[0], t30[0])]);
			if any(&t43) {
				let t44: R<1>;
				let t45 = bits(&t43);
				if t45.count_ones() <= 2 {
					let t46 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
					let mut t47 = [0u32; 16];
					let mut t48 = t45;
					while t48 != 0 {
						let j = t48.trailing_zeros() as usize;
						t48 &= t48 - 1;
						let t49 = i45f0b33370fd0a0b(l, lid0, splat(u32::MAX), x0, t46[j]);
						t47[j] = t49;
					}
					t44 = core::mem::transmute::<[u32; 16], R<1>>(t47);
				} else {
					let t50 = splat64(x0 as usize as u64);
					t44 = i7c06c1558ed043dc(l, lid0, t43, t50, x7);
				}
				let t51: R<1>;
				let t52 = bits(&t43);
				if t52.count_ones() <= 2 {
					let t53 = core::mem::transmute::<R<1>, [u32; 16]>(t44);
					let mut t54 = [0u32; 16];
					let mut t55 = t52;
					while t55 != 0 {
						let j = t55.trailing_zeros() as usize;
						t55 &= t55 - 1;
						let t56 = ia84cdeba6a5c086c(l, lid0, splat(u32::MAX), x1, t53[j]);
						t54[j] = vgetq_lane_u32::<0>(t56[0]);
					}
					t51 = core::mem::transmute::<[u32; 16], R<1>>(t54);
				} else {
					let t57 = splat64(x1 as usize as u64);
					t51 = id498eff907f92423(l, lid0, t43, t57, t44);
				}
				x9 = R([vbslq_u32(t43[0], t51[0], x9[0])]);
				let t58: R<1> = R([vceqq_u32(x9[0], t23[0])]);
				let t59: R<1> = R([vbicq_u32(t43[0], t58[0])]);
				let mut t60: R<1> = t58;
				if any(&t59) {
					let t61: R<1>;
					let t62 = bits(&t59);
					if t62.count_ones() <= 2 {
						let t63 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
						let mut t64 = [0u32; 16];
						let mut t65 = t62;
						while t65 != 0 {
							let j = t65.trailing_zeros() as usize;
							t65 &= t65 - 1;
							let t66 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t63[j], 4u32);
							t64[j] = t66;
						}
						t61 = core::mem::transmute::<[u32; 16], R<1>>(t64);
					} else {
						let t67 = splat64(x1 as usize as u64);
						t61 = i5fc9e3d704c246fd(l, lid0, t59, t67, x9, 4u32);
					}
					let t68: R<1> = R([vceqq_u32(t61[0], t23[0])]);
					t60 = R([vbslq_u32(t59[0], t68[0], t60[0])]);
				}
				let t69: R<1> = R([vandq_u32(t43[0], t60[0])]);
				{
					let t70 = splat(4294967293u32);
					res = R([vbslq_u32(t69[0], t70[0], res[0])]);
					live = R([vbicq_u32(live[0], t69[0])]);
				}
				let t71: R<1> = R([vandq_u32(t43[0], live[0])]);
				if any(&t71) {
					let t72: R<1>;
					let t73 = bits(&t71);
					if t73.count_ones() <= 2 {
						let t74 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
						let mut t75 = [0u32; 16];
						let mut t76 = t73;
						while t76 != 0 {
							let j = t76.trailing_zeros() as usize;
							t76 &= t76 - 1;
							let t77 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t74[j], 4u32);
							t75[j] = t77;
						}
						t72 = core::mem::transmute::<[u32; 16], R<1>>(t75);
					} else {
						let t78 = splat64(x1 as usize as u64);
						t72 = i5fc9e3d704c246fd(l, lid0, t71, t78, x9, 4u32);
					}
					x8 = R([vbslq_u32(t71[0], t72[0], x8[0])]);
				}
			}
			if any(&live) {
				let t79: R<1> = R([vceqq_u32(x8[0], t23[0])]);
				let t80: R<1> = R([vshlq_u32(x8[0], vdupq_n_s32(-3))]);
				let t81 = splat(x5);
				let t82: R<1> = R([vcneq_u32(t80[0], t81[0])]);
				let t83: R<1> = R([vorrq_u32(t79[0], t82[0])]);
				let t84: R<1> = R([vandq_u32(live[0], t83[0])]);
				{
					res = R([vbslq_u32(t84[0], t23[0], res[0])]);
					live = R([vbicq_u32(live[0], t84[0])]);
				}
				if any(&live) {
					let t85: R<1> = R([vcneq_u32(x9[0], t23[0])]);
					let t86: R<1> = R([vandq_u32(live[0], t85[0])]);
					let mut t87: R<1> = t85;
					if any(&t86) {
						let t88: R<1>;
						let t89 = bits(&t86);
						if t89.count_ones() <= 2 {
							let t90 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
							let mut t91 = [0u32; 16];
							let mut t92 = t89;
							while t92 != 0 {
								let j = t92.trailing_zeros() as usize;
								t92 &= t92 - 1;
								let t93 = if0ed75b927b07bcc(l, lid0, splat(u32::MAX), x0, t90[j]);
								t91[j] = if t93 { u32::MAX } else { 0 };
							}
							t88 = core::mem::transmute::<[u32; 16], R<1>>(t91);
						} else {
							let t94 = splat64(x0 as usize as u64);
							t88 = ie8d2e14df6c802c5(l, lid0, t86, t94, x7);
						}
						t87 = R([vbslq_u32(t86[0], t88[0], t87[0])]);
					}
					let t95: R<1> = R([vandq_u32(live[0], t87[0])]);
					if any(&t95) {
						let t96: R<1>;
						let t97 = bits(&t95);
						if t97.count_ones() <= 2 {
							let t98 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
							let mut t99 = [0u32; 16];
							let mut t100 = t97;
							while t100 != 0 {
								let j = t100.trailing_zeros() as usize;
								t100 &= t100 - 1;
								let t101 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t98[j], 7u32);
								t99[j] = t101;
							}
							t96 = core::mem::transmute::<[u32; 16], R<1>>(t99);
						} else {
							let t102 = splat64(x1 as usize as u64);
							t96 = i5fc9e3d704c246fd(l, lid0, t95, t102, x9, 7u32);
						}
						x10 = t96;
						let t103: R<1> = R([vceqq_u32(x10[0], t23[0])]);
						let mut t104 = Z1;
						let t105: R<1> = R([vandq_u32(t95[0], t103[0])]);
						let t106: R<1> = R([vbicq_u32(t95[0], t103[0])]);
						{
							t104 = R([vbslq_u32(t105[0], t23[0], t104[0])]);
						}
						if any(&t106) {
							let t107: R<1>;
							let t108 = bits(&t106);
							if t108.count_ones() <= 2 {
								let t109 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
								let mut t110 = [0u32; 16];
								let mut t111 = t108;
								while t111 != 0 {
									let j = t111.trailing_zeros() as usize;
									t111 &= t111 - 1;
									let t112 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t109[j], 4u32);
									t110[j] = t112;
								}
								t107 = core::mem::transmute::<[u32; 16], R<1>>(t110);
							} else {
								let t113 = splat64(x1 as usize as u64);
								t107 = i5fc9e3d704c246fd(l, lid0, t106, t113, x10, 4u32);
							}
							t104 = R([vbslq_u32(t106[0], t107[0], t104[0])]);
						}
						x11 = t104;
						let t114: R<1> = R([vceqq_u32(x11[0], t23[0])]);
						let t115: R<1> = R([vshlq_u32(x11[0], vdupq_n_s32(-3))]);
						let t116 = splat(x5);
						let t117: R<1> = R([vcneq_u32(t115[0], t116[0])]);
						let t118: R<1> = R([vorrq_u32(t114[0], t117[0])]);
						let t119: R<1> = R([vandq_u32(t95[0], t118[0])]);
						{
							let t120 = splat(4294967292u32);
							res = R([vbslq_u32(t119[0], t120[0], res[0])]);
							live = R([vbicq_u32(live[0], t119[0])]);
						}
					}
					if any(&live) {
						let t121: R<1> = R([vandq_u32(x8[0], vdupq_n_u32(7u32))]);
						res = R([vbslq_u32(live[0], t121[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `rel_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7cf5ced22079a49(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = id5c67ca45cac7360(l, lid0, live, x0, 0u32, x1, x2, 0u64);
	return res;
}

/// `ch_before`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7d7f69100d8cba3(l: &Launch, lid0: u32, k: R<1>, x0: i64, x1: i64, x2: i64, x3: i64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 < x2;
	if !t0 {
		let mut t1: bool = x0 == x2;
		if t1 {
			t1 = x1 < x3;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `wave_gate_lowest_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7e016bdbfaafa44(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ibb1353e84546f949(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ibb1353e84546f949(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `rr_sym_text`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7ff4ee21ded30b0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(16u64);
	let t1 = lda_u64(t0, live);
	let t2 = ie94bf0d23aeb4259(l, lid0, live, x0, x1);
	let t3 = t1 + t2;
	res = lda_u32(t3, live);
	return res;
}

/// `layer_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id81b0da1aaf04284(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x0i);
	let t1 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t0, 80);
	i08f10f040bc01b3c(l, lid0, live, t1, 1u32);
	let t2 = ix_on(live, x0i);
	let t3 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t2, 80);
	let t4: R<1> = R([vtstq_u32(t3[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t5) {
		let t6 = ix_on(t5, x0i);
		let t7 = ld_u64(x0b as *const u8, t6, 80);
		let t8 = ix_on(t5, x0i);
		let t9 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t8, 80);
		let t10: R<1> = R([vsubq_u32(x1[0], t9[0])]);
		let t11: R<2>;
		let t12 = bits(&t5);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<2>, [u32; 32]>(t7);
			let t14 = core::mem::transmute::<R<1>, [u32; 16]>(t10);
			let t15 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t16 = [0u32; 32];
			let mut t17 = t12;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t13[16 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8, t14[j], t15[j]);
				let t19: u64 = t18 as u64;
				t16[j] = t19 as u32;
				t16[16 + j] = (t19 >> 32) as u32;
			}
			t11 = core::mem::transmute::<[u32; 32], R<2>>(t16);
		} else {
			t11 = ida10d64194e4ab8c(l, lid0, t5, t7, t10, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t5[0], t11[r], res[r])));
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t20 = ix_on(live, x0i);
		let t21 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t20, 80);
		let t22 = eq64(t21, splat64(0u64));
		let t23: R<1> = R([vandq_u32(live[0], t22[0])]);
		if any(&t23) {
			let t24 = ix_on(t23, x0i);
			let t25 = ld_u64(x0b as *const u8, t24, 80);
			let t26: R<2>;
			let t27 = bits(&t23);
			if t27.count_ones() <= 2 {
				let t28 = core::mem::transmute::<R<2>, [u32; 32]>(t25);
				let t29 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let t30 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t31 = [0u32; 32];
				let mut t32 = t27;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t28[16 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], t30[j]);
					t31[j] = vgetq_lane_u32::<0>(t33[0]);
					t31[16 + j] = vgetq_lane_u32::<0>(t33[1]);
				}
				t26 = core::mem::transmute::<[u32; 32], R<2>>(t31);
			} else {
				t26 = ifcc406ae282bdf4e(l, lid0, t23, t25, x1, x2);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t23[0], t26[r], res[r])));
			live = R([vbicq_u32(live[0], t23[0])]);
		}
		if any(&live) {
			let t34 = ix_on(live, x0i);
			let t35 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t34, 80);
			let t36 = splat(2u32);
			let t37: R<1> = R([vceqq_u32(t35[0], t36[0])]);
			let mut t38 = Z2;
			let t39: R<1> = R([vandq_u32(live[0], t37[0])]);
			let t40: R<1> = R([vbicq_u32(live[0], t37[0])]);
			if any(&t39) {
				let t41 = ix_on(t39, x0i);
				let t42 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t41, 80);
				let t43 = ix_on(t39, x0i);
				let t44 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t43, 80);
				let t45: R<1> = R([vsubq_u32(x1[0], t44[0])]);
				let t46: R<2>;
				let t47 = bits(&t39);
				if t47.count_ones() <= 2 {
					let t48 = core::mem::transmute::<R<2>, [u32; 32]>(t42);
					let t49 = core::mem::transmute::<R<1>, [u32; 16]>(t45);
					let t50 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t51 = [0u32; 32];
					let mut t52 = t47;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = i24e2a540df547c1d(l, lid0, splat(u32::MAX), ((t48[16 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], t50[j]);
						let t54: u64 = t53 as u64;
						t51[j] = t54 as u32;
						t51[16 + j] = (t54 >> 32) as u32;
					}
					t46 = core::mem::transmute::<[u32; 32], R<2>>(t51);
				} else {
					t46 = i6a907a1fd05b018b(l, lid0, t39, t42, t45, x2);
				}
				t38 = R(core::array::from_fn(|r| vbslq_u32(t39[0], t46[r], t38[r])));
			}
			if any(&t40) {
				let t55 = ix_on(t40, x0i);
				let t56 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t55, 80);
				let t57 = ix_on(t40, x0i);
				let t58 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t57, 80);
				let t59: R<1> = R([vsubq_u32(x1[0], t58[0])]);
				let t60: R<2>;
				let t61 = bits(&t40);
				if t61.count_ones() <= 2 {
					let t62 = core::mem::transmute::<R<2>, [u32; 32]>(t56);
					let t63 = core::mem::transmute::<R<1>, [u32; 16]>(t59);
					let t64 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t65 = [0u32; 32];
					let mut t66 = t61;
					while t66 != 0 {
						let j = t66.trailing_zeros() as usize;
						t66 &= t66 - 1;
						let t67 = i9eed04bc3e56aedf(l, lid0, splat(u32::MAX), ((t62[16 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], t64[j]);
						let t68: u64 = t67 as u64;
						t65[j] = t68 as u32;
						t65[16 + j] = (t68 >> 32) as u32;
					}
					t60 = core::mem::transmute::<[u32; 32], R<2>>(t65);
				} else {
					t60 = i3875a2bc9f07d6cd(l, lid0, t40, t56, t59, x2);
				}
				t38 = R(core::array::from_fn(|r| vbslq_u32(t40[0], t60[r], t38[r])));
			}
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t38[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `text_same`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id83049e4b6fbd206(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> bool {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: i32 = 0;
	let mut x5: i32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = ie66b65b1283b46b7(l, lid0, live, x0);
	let t1 = ie66b65b1283b46b7(l, lid0, live, x1);
	't2: loop {
		if !true { break; }
		x4 = i2f52beb2f64fcf7d(l, lid0, live, t0.as_ptr());
		x5 = i2f52beb2f64fcf7d(l, lid0, live, t1.as_ptr());
		if ((x4) != (x5)) {
			res = 0i32 != 0;
			return res;
		}
		if ((x4) < (0i32)) {
			res = x4 == (-1i32);
			return res;
		}
	}
	res
}

/// `sk_count`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id84af425768c8bec(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<2>, x4: &mut R<2>) -> R<1> {
	let mut x5 = [[0u8; 24]; 16];
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x11: u64 = 0;
	let mut x16: u64 = 0;
	let mut x18: u64 = 0;
	let mut x6 = Z1;
	let [mut x9, mut x10, mut x12, mut x13, mut x14, mut x15, mut x17, mut x19, mut x20] = [Z2; 9];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1 = words1(t0);
	stj_u64(live, x0, |j| ((x5.as_mut_ptr() as *const u8) as *mut u8).add(t1[j] as usize * 24));
	let t2 = words1(t0);
	stj_u32(live, x1, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t2[j] as usize * 24));
	let t3 = words1(t0);
	stj_u32(live, x2, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize) as *mut u8).add(t3[j] as usize * 24));
	let t4 = splat(if 1i32 != 0 { 1 } else { 0 });
	let t5 = words1(t0);
	stj_u8(live, t4, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t5[j] as usize * 24));
	let t6 = ic6e841ff9eba1675(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
	let t7 = splat(1u32);
	let t8: R<1> = R([vcneq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	{
		let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t9[0], t10[0], res[0])]);
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		x6 = ic6e841ff9eba1675(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
		let t11: R<2>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 32];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t16 = i5ad7abb50c6bcaf2(l, lid0, t15);
				let t17: u64 = t16;
				t13[j] = t17 as u32;
				t13[16 + j] = (t17 >> 32) as u32;
			}
			t11 = core::mem::transmute::<[u32; 32], R<2>>(t13);
		} else {
			t11 = i1420ba1b9add0390(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = 0u32;
		loop {
			if !(x7 < 256u32) { break; }
			let t18 = ic6e841ff9eba1675(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
			let t19 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		x8 = 0u32;
		loop {
			if !(x8 < 256u32) { break; }
			let t20: R<2>;
			let t21 = bits(&live);
			if t21.count_ones() <= 2 {
				let mut t22 = [0u32; 32];
				let mut t23 = t21;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
					let t25 = i5ad7abb50c6bcaf2(l, lid0, t24);
					let t26: u64 = t25;
					t22[j] = t26 as u32;
					t22[16 + j] = (t26 >> 32) as u32;
				}
				t20 = core::mem::transmute::<[u32; 32], R<2>>(t22);
			} else {
				t20 = i1420ba1b9add0390(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
			}
			let t27 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t28: R<2>;
		let t29 = bits(&live);
		if t29.count_ones() <= 2 {
			let mut t30 = [0u32; 32];
			let mut t31 = t29;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t33 = i5ad7abb50c6bcaf2(l, lid0, t32);
				let t34: u64 = t33;
				t30[j] = t34 as u32;
				t30[16 + j] = (t34 >> 32) as u32;
			}
			t28 = core::mem::transmute::<[u32; 32], R<2>>(t30);
		} else {
			t28 = i1420ba1b9add0390(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
		}
		x9 = t28;
		let t35 = splat64(0u64);
		x10 = t35;
		let t36 = ix_on(live, t0);
		let t37 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t36, 24);
		let t38: R<1> = R([vceqzq_u32(t37[0])]);
		let t39: R<1> = R([vandq_u32(live[0], t38[0])]);
		{
			let t40 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t39[0], t40[0], res[0])]);
			live = R([vbicq_u32(live[0], t39[0])]);
		}
		if any(&live) {
			let t41 = Z1;
			let t42: R<1> = R([vceqq_u32(x6[0], t41[0])]);
			let t43: R<1> = R([vandq_u32(live[0], t42[0])]);
			if any(&t43) {
				x11 = 0u64;
				let mut t44 = t43;
				loop {
					let t45 = lt64(splat64(x11), x9);
					let t46 = ix_on(t44, t0);
					let t47 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t46, 24);
					let t48: R<1> = R([vtstq_u32(t47[0], t47[0])]);
					let t49: R<1> = R([vandq_u32(t45[0], t48[0])]);
					t44 = R([vandq_u32(t44[0], t49[0])]);
					if !any(&t44) { break; }
					let t50: R<2>;
					let t51 = bits(&t44);
					if t51.count_ones() <= 2 {
						let mut t52 = [0u32; 32];
						let mut t53 = t51;
						while t53 != 0 {
							let j = t53.trailing_zeros() as usize;
							t53 &= t53 - 1;
							let t54: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
							let t55 = i5ad7abb50c6bcaf2(l, lid0, t54);
							let t56: u64 = t55;
							t52[j] = t56 as u32;
							t52[16 + j] = (t56 >> 32) as u32;
						}
						t50 = core::mem::transmute::<[u32; 32], R<2>>(t52);
					} else {
						t50 = i1420ba1b9add0390(l, lid0, t44, x5.as_mut_ptr() as *const u8, 0u32);
					}
					let t57: R<2>;
					let t58 = bits(&t44);
					if t58.count_ones() <= 2 {
						let t59 = core::mem::transmute::<R<2>, [u32; 32]>(t50);
						let mut t60 = [0u32; 32];
						let mut t61 = t58;
						while t61 != 0 {
							let j = t61.trailing_zeros() as usize;
							t61 &= t61 - 1;
							let t62 = icb1710e31fa870c1(l, lid0, splat(u32::MAX), (t59[16 + j] as u64) << 32 | t59[j] as u64);
							let t63: u64 = t62 as u64;
							t60[j] = t63 as u32;
							t60[16 + j] = (t63 >> 32) as u32;
						}
						t57 = core::mem::transmute::<[u32; 32], R<2>>(t60);
					} else {
						t57 = icf9216f333892545(l, lid0, t44, t50);
					}
					x12 = t57;
					let t64: R<2>;
					let t65 = bits(&t44);
					if t65.count_ones() <= 2 {
						let mut t66 = [0u32; 32];
						let mut t67 = t65;
						while t67 != 0 {
							let j = t67.trailing_zeros() as usize;
							t67 &= t67 - 1;
							let t68: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
							let t69 = i5ad7abb50c6bcaf2(l, lid0, t68);
							let t70: u64 = t69;
							t66[j] = t70 as u32;
							t66[16 + j] = (t70 >> 32) as u32;
						}
						t64 = core::mem::transmute::<[u32; 32], R<2>>(t66);
					} else {
						t64 = i1420ba1b9add0390(l, lid0, t44, x5.as_mut_ptr() as *const u8, 0u32);
					}
					x13 = t64;
					let t71 = eq64(x12, x3);
					let t72: R<1> = R([vandq_u32(t44[0], t71[0])]);
					{
						x10 = R(core::array::from_fn(|r| vbslq_u32(t72[0], x13[r], x10[r])));
					}
					let t73: R<1> = R([vandq_u32(t44[0], live[0])]);
					let t74 = x11;
					x11 = x11.wrapping_add(1u64);
				}
			}
			let t75: R<1> = R([vbicq_u32(live[0], t42[0])]);
			if any(&t75) {
				let t76: R<1> = R([vceqq_u32(x6[0], t7[0])]);
				let t77: R<1> = R([vandq_u32(t75[0], t76[0])]);
				if any(&t77) {
					let t78: R<2>;
					let t79 = bits(&t77);
					if t79.count_ones() <= 2 {
						let mut t80 = [0u32; 32];
						let mut t81 = t79;
						while t81 != 0 {
							let j = t81.trailing_zeros() as usize;
							t81 &= t81 - 1;
							let t82: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
							let t83 = i5ad7abb50c6bcaf2(l, lid0, t82);
							let t84: u64 = t83;
							t80[j] = t84 as u32;
							t80[16 + j] = (t84 >> 32) as u32;
						}
						t78 = core::mem::transmute::<[u32; 32], R<2>>(t80);
					} else {
						t78 = i1420ba1b9add0390(l, lid0, t77, x5.as_mut_ptr() as *const u8, 0u32);
					}
					let t85: R<2>;
					let t86 = bits(&t77);
					if t86.count_ones() <= 2 {
						let t87 = core::mem::transmute::<R<2>, [u32; 32]>(t78);
						let mut t88 = [0u32; 32];
						let mut t89 = t86;
						while t89 != 0 {
							let j = t89.trailing_zeros() as usize;
							t89 &= t89 - 1;
							let t90 = icb1710e31fa870c1(l, lid0, splat(u32::MAX), (t87[16 + j] as u64) << 32 | t87[j] as u64);
							let t91: u64 = t90 as u64;
							t88[j] = t91 as u32;
							t88[16 + j] = (t91 >> 32) as u32;
						}
						t85 = core::mem::transmute::<[u32; 32], R<2>>(t88);
					} else {
						t85 = icf9216f333892545(l, lid0, t77, t78);
					}
					x14 = t85;
					x15 = t35;
					x16 = 0u64;
					let mut t92 = t77;
					loop {
						let t93 = lt64(splat64(x16), x9);
						let t94 = ix_on(t92, t0);
						let t95 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t94, 24);
						let t96: R<1> = R([vtstq_u32(t95[0], t95[0])]);
						let t97: R<1> = R([vandq_u32(t93[0], t96[0])]);
						t92 = R([vandq_u32(t92[0], t97[0])]);
						if !any(&t92) { break; }
						let t98: R<2>;
						let t99 = bits(&t92);
						if t99.count_ones() <= 2 {
							let mut t100 = [0u32; 32];
							let mut t101 = t99;
							while t101 != 0 {
								let j = t101.trailing_zeros() as usize;
								t101 &= t101 - 1;
								let t102: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
								let t103 = i5ad7abb50c6bcaf2(l, lid0, t102);
								let t104: u64 = t103;
								t100[j] = t104 as u32;
								t100[16 + j] = (t104 >> 32) as u32;
							}
							t98 = core::mem::transmute::<[u32; 32], R<2>>(t100);
						} else {
							t98 = i1420ba1b9add0390(l, lid0, t92, x5.as_mut_ptr() as *const u8, 0u32);
						}
						x15 = x15 + t98;
						let t105: R<2>;
						let t106 = bits(&t92);
						if t106.count_ones() <= 2 {
							let mut t107 = [0u32; 32];
							let mut t108 = t106;
							while t108 != 0 {
								let j = t108.trailing_zeros() as usize;
								t108 &= t108 - 1;
								let t109: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
								let t110 = i5ad7abb50c6bcaf2(l, lid0, t109);
								let t111: u64 = t110;
								t107[j] = t111 as u32;
								t107[16 + j] = (t111 >> 32) as u32;
							}
							t105 = core::mem::transmute::<[u32; 32], R<2>>(t107);
						} else {
							t105 = i1420ba1b9add0390(l, lid0, t92, x5.as_mut_ptr() as *const u8, 0u32);
						}
						x17 = t105;
						let t112 = x14 + x15;
						let t113 = eq64(t112, x3);
						let t114: R<1> = R([vandq_u32(t92[0], t113[0])]);
						{
							x10 = R(core::array::from_fn(|r| vbslq_u32(t114[0], x17[r], x10[r])));
						}
						let t115: R<1> = R([vandq_u32(t92[0], live[0])]);
						let t116 = x16;
						x16 = x16.wrapping_add(1u64);
					}
				}
				let t117: R<1> = R([vbicq_u32(t75[0], t76[0])]);
				if any(&t117) {
					let t118 = splat(2u32);
					let t119: R<1> = R([vceqq_u32(x6[0], t118[0])]);
					let t120: R<1> = R([vandq_u32(t117[0], t119[0])]);
					if any(&t120) {
						x18 = 0u64;
						let mut t121 = t120;
						loop {
							let t122 = lt64(splat64(x18), x9);
							let t123 = ix_on(t121, t0);
							let t124 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t123, 24);
							let t125: R<1> = R([vtstq_u32(t124[0], t124[0])]);
							let t126: R<1> = R([vandq_u32(t122[0], t125[0])]);
							t121 = R([vandq_u32(t121[0], t126[0])]);
							if !any(&t121) { break; }
							let t127: R<2>;
							let t128 = bits(&t121);
							if t128.count_ones() <= 2 {
								let mut t129 = [0u32; 32];
								let mut t130 = t128;
								while t130 != 0 {
									let j = t130.trailing_zeros() as usize;
									t130 &= t130 - 1;
									let t131: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t132 = i5ad7abb50c6bcaf2(l, lid0, t131);
									let t133: u64 = t132;
									t129[j] = t133 as u32;
									t129[16 + j] = (t133 >> 32) as u32;
								}
								t127 = core::mem::transmute::<[u32; 32], R<2>>(t129);
							} else {
								t127 = i1420ba1b9add0390(l, lid0, t121, x5.as_mut_ptr() as *const u8, 0u32);
							}
							x19 = t127;
							let t134: R<2>;
							let t135 = bits(&t121);
							if t135.count_ones() <= 2 {
								let mut t136 = [0u32; 32];
								let mut t137 = t135;
								while t137 != 0 {
									let j = t137.trailing_zeros() as usize;
									t137 &= t137 - 1;
									let t138: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t139 = i5ad7abb50c6bcaf2(l, lid0, t138);
									let t140: u64 = t139;
									t136[j] = t140 as u32;
									t136[16 + j] = (t140 >> 32) as u32;
								}
								t134 = core::mem::transmute::<[u32; 32], R<2>>(t136);
							} else {
								t134 = i1420ba1b9add0390(l, lid0, t121, x5.as_mut_ptr() as *const u8, 0u32);
							}
							x20 = t134;
							let t141 = eq64(x19, x3);
							let t142: R<1> = R([vandq_u32(t121[0], t141[0])]);
							{
								x10 = R(core::array::from_fn(|r| vbslq_u32(t142[0], x20[r], x10[r])));
							}
							let t143: R<1> = R([vandq_u32(t121[0], live[0])]);
							let t144 = x18;
							x18 = x18.wrapping_add(1u64);
						}
					}
					let t145: R<1> = R([vbicq_u32(t117[0], t119[0])]);
					{
						let t146 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t145[0], t146[0], res[0])]);
						live = R([vbicq_u32(live[0], t145[0])]);
					}
				}
			}
			if any(&live) {
				let t147 = ix_on(live, t0);
				let t148 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t147, 24);
				let t149: R<1> = R([vceqzq_u32(t148[0])]);
				let t150: R<1> = R([vandq_u32(live[0], t149[0])]);
				{
					let t151 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t150[0], t151[0], res[0])]);
					live = R([vbicq_u32(live[0], t150[0])]);
				}
				if any(&live) {
					(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], x10[r], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0].0[r])));
					let t152 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(live[0], t152[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `layer_part_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8932426a18c2baa(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t1, 200);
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
		let t10 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t9, 200);
		let t11 = if6376ba454eaeba6(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t11[r], t5[r])));
	}
	res = t5;
	return res;
}

/// `member_kill`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id89523e91c215e86(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x3: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x1b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3: R<1> = R([vceqzq_u32(t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t5, 80);
		let t7 = ix_on(t4, t0);
		let t8 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t7, 80);
		let t9: R<1>;
		let t10 = bits(&t4);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<2>, [u32; 32]>(t8);
			let mut t12 = [0u32; 16];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t11[16 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8);
				t12[j] = t14;
			}
			t9 = core::mem::transmute::<[u32; 16], R<1>>(t12);
		} else {
			t9 = i802454d4e888592b(l, lid0, t4, t8);
		}
		let t15: R<1> = R([vaddq_u32(t9[0], x2[0])]);
		let t16: R<2>;
		let t17 = bits(&t4);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<2>, [u32; 32]>(t6);
			let t19 = core::mem::transmute::<R<1>, [u32; 16]>(t15);
			let mut t20 = [0u32; 32];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t18[16 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 1u32);
				t20[j] = vgetq_lane_u32::<0>(t22[0]);
				t20[16 + j] = vgetq_lane_u32::<0>(t22[1]);
			}
			t16 = core::mem::transmute::<[u32; 32], R<2>>(t20);
		} else {
			let t23 = splat(1u32);
			t16 = ifcc406ae282bdf4e(l, lid0, t4, t6, t15, t23);
		}
		let t24: R<1> = R([t16[0]]);
		res = R([vbslq_u32(t4[0], t24[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t25 = ix_on(live, t0);
		let t26 = ld_u64(x1b as *const u8, t25, 80);
		let t27: R<1>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let t29 = core::mem::transmute::<R<2>, [u32; 32]>(t26);
			let t30 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t31 = [0u32; 16];
			let mut t32 = t28;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = i08907385b38ebd81(l, lid0, splat(u32::MAX), ((t29[16 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j]);
				t31[j] = if t33 { u32::MAX } else { 0 };
			}
			t27 = core::mem::transmute::<[u32; 16], R<1>>(t31);
		} else {
			t27 = i2af5ae17bf97d19d(l, lid0, live, t26, x2);
		}
		let t34: R<1> = R([vmvnq_u32(t27[0])]);
		let t35: R<1> = R([vbicq_u32(live[0], t34[0])]);
		let mut t36: R<1> = t34;
		if any(&t35) {
			let t37 = ix_on(t35, t0);
			let t38 = ld_u64(x1b as *const u8, t37, 80);
			let t39: R<1>;
			let t40 = bits(&t35);
			if t40.count_ones() <= 2 {
				let t41 = core::mem::transmute::<R<2>, [u32; 32]>(t38);
				let t42 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t43 = [0u32; 16];
				let mut t44 = t40;
				while t44 != 0 {
					let j = t44.trailing_zeros() as usize;
					t44 &= t44 - 1;
					let t45 = ia71573b6ad53452b(l, lid0, splat(u32::MAX), ((t41[16 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, t42[j]);
					t43[j] = t45 as u32;
				}
				t39 = core::mem::transmute::<[u32; 16], R<1>>(t43);
			} else {
				t39 = i04388703f7e34912(l, lid0, t35, t38, x2);
			}
			let t46 = splat(0i32 as u32);
			let t47: R<1> = R([vcgeq_s32(vreinterpretq_s32_u32(t39[0]), vreinterpretq_s32_u32(t46[0]))]);
			t36 = R([vbslq_u32(t35[0], t47[0], t36[0])]);
		}
		let t48: R<1> = R([vandq_u32(live[0], t36[0])]);
		{
			let t49 = splat(4294967295u32);
			res = R([vbslq_u32(t48[0], t49[0], res[0])]);
			live = R([vbicq_u32(live[0], t48[0])]);
		}
		if any(&live) {
			let t50 = ix_on(live, t0);
			let t51 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t50, 80);
			let t52 = ix_on(live, t0);
			let t53 = ld_u64(x1b as *const u8, t52, 80);
			let t54 = ix_on(live, t0);
			let t55 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t54, 80);
			let t56 = i633d4cdf0e36542a(l, lid0, live, x0, t51, t53, x2, t55);
			x4 = i3f6105b1c25b736d(l, lid0, live, t56.as_ptr() as *const u8, 0u32);
			let mut t57 = live;
			loop {
				let t58 = splat(4294967295u32);
				let t59: R<1> = R([vcneq_u32(x4[0], t58[0])]);
				t57 = R([vandq_u32(t57[0], t59[0])]);
				if !any(&t57) { break; }
				x5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				x6 = 0u32;
				let mut t60 = t57;
				loop {
					let t61 = ix_on(t60, t0);
					let t62 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t61, 80);
					let t63 = splat(x6);
					let t64: R<1> = R([vcltq_u32(t63[0], t62[0])]);
					let t65: R<1> = R([vandq_u32(t64[0], x5[0])]);
					t60 = R([vandq_u32(t60[0], t65[0])]);
					if !any(&t60) { break; }
					let t66 = splat(x6);
					let t67 = i370ca26cb427336c(l, lid0, t60, (t56.as_ptr() as *const u8).wrapping_add(16u64 as usize), 0u32, x4, t66);
					let t68 = ix_on(t60, t0);
					let t69 = ld_u64(x1b as *const u8, t68, 80);
					let t70: R<2>;
					let t71 = bits(&t60);
					if t71.count_ones() <= 2 {
						let t72 = core::mem::transmute::<R<2>, [u32; 32]>(t69);
						let t73 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
						let mut t74 = [0u32; 32];
						let mut t75 = t71;
						while t75 != 0 {
							let j = t75.trailing_zeros() as usize;
							t75 &= t75 - 1;
							let t76 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t72[16 + j] as u64) << 32 | t72[j] as u64) as usize as *const u8, t73[j], x6);
							let t77: u64 = t76 as u64;
							t74[j] = t77 as u32;
							t74[16 + j] = (t77 >> 32) as u32;
						}
						t70 = core::mem::transmute::<[u32; 32], R<2>>(t74);
					} else {
						let t78 = splat(x6);
						t70 = ida10d64194e4ab8c(l, lid0, t60, t69, x2, t78);
					}
					let t79 = eq64(t67, t70);
					x5 = R([vbslq_u32(t60[0], t79[0], x5[0])]);
					let t80: R<1> = R([vandq_u32(t60[0], live[0])]);
					let t81 = x6;
					x6 = x6.wrapping_add(1u32);
				}
				let t82: R<1> = R([vandq_u32(t57[0], x5[0])]);
				{
					res = R([vbslq_u32(t82[0], x4[0], res[0])]);
					live = R([vbicq_u32(live[0], t82[0])]);
				}
				let t83: R<1> = R([vandq_u32(t57[0], live[0])]);
				x4 = i3f6105b1c25b736d(l, lid0, t83, t56.as_ptr() as *const u8, 0u32);
				t57 = R([vandq_u32(t57[0], live[0])]);
			}
			if any(&live) {
				let t84 = splat(4294967295u32);
				res = R([vbslq_u32(live[0], t84[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `wv_below`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8a37b01425f85c3(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>, x3: R<1>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4: R<1>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 16];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
				let t9 = iaa91abd5026983eb(l, lid0, splat(u32::MAX), t8);
				t6[j] = if t9 { u32::MAX } else { 0 };
			}
			t4 = core::mem::transmute::<[u32; 16], R<1>>(t6);
		} else {
			t4 = i100cc1eab74b242c(l, lid0, t2, x0b.wrapping_add(40u64 as usize), x0i);
		}
		t3 = R([vbslq_u32(t2[0], t4[0], t3[0])]);
	}
	let t10: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t10) {
		let t11 = iota(x0i);
		let t12 = ix_on(t10, t11);
		let t13 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t12, 88);
		let t14: R<1>;
		let t15 = bits(&t10);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<2>, [u32; 32]>(t13);
			let t17 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t18 = [0u32; 16];
			let mut t19 = t15;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t16[16 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8, t17[j], 1u32);
				t18[j] = t20;
			}
			t14 = core::mem::transmute::<[u32; 16], R<1>>(t18);
		} else {
			t14 = i5fc9e3d704c246fd(l, lid0, t10, t13, x2, 1u32);
		}
		let t21 = splat(1u32);
		let t22: R<1> = R([vsubq_u32(t14[0], t21[0])]);
		let t23 = ix_on(t10, t11);
		let t24 = ld_u32(x0b.wrapping_add(40u64 as usize).wrapping_add(40u64 as usize) as *const u8, t23, 88);
		let t25: R<1> = R([t24[0]]);
		let t26 = cat_w(t25, Z1) + splat64(1i64 as u64);
		let t27 = bits(&t10);
		if t27.count_ones() <= 2 {
			let t28 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t29 = core::mem::transmute::<R<1>, [u32; 16]>(t22);
			let t30 = core::mem::transmute::<R<2>, [u32; 32]>(t26);
			let mut t31 = t27;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				ic9eeecf195fa2d54(l, lid0, splat(u32::MAX), ((t28[16 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], ((t30[16 + j] as u64) << 32 | t30[j] as u64) as i64);
			}
		} else {
			i9b0579a3244d8e7c(l, lid0, t10, x1, t22, t26);
		}
	}
}

/// `ukl_atomic_or`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id910e6ff58564cb1(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let (mut t0, mut t1, mut t2, mut t3) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
	for r in 0..1 { vst1q_u32(t0.as_mut_ptr().add(16 * r), live[r]); vst1q_u32(t1.as_mut_ptr().add(16 * r), x0i[r]); vst1q_u32(t2.as_mut_ptr().add(16 * r), x1[r]); }
	for j in 0..16 { if t0[j] != 0 { t3[j] = AtomicU32::from_ptr((x0b as *mut u8).add(t1[j] as usize * 1) as *mut u32).fetch_or(t2[j], Relaxed); } }
	res = R([vld1q_u32(t3.as_ptr().add(0))]);
	return res;
}

/// `clif_f16_ld`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id91c8f241d35c9b0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>, x3: R<1>, x4: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = id5de6e8fea7fc899(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `po_price`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9579a6e74d40b70(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: u32, x3: R<2>) -> [[u8; 32]; 16] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x28: [R<2>; 3] = [Z2; 3];
	let mut x30: [R<2>; 3] = [Z2; 3];
	let mut x9: u32 = 0;
	let mut x18: u32 = 0;
	let mut x22: u32 = 0;
	let mut x29: u32 = 0;
	let mut x4_28: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x17, mut x20, mut x21, mut x24, mut x27, mut x4_24] = [Z1; 15];
	let [mut x5, mut x16, mut x19, mut x23, mut x25, mut x26, mut x31, mut x4_0, mut x4_8, mut x4_16] = [Z2; 10];
	let mut live = k;
	let mut res: [[u8; 32]; 16] = [[0u8; 32]; 16];
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x4_0 = t0;
	x4_8 = t0;
	x4_16 = t0;
	let t1 = Z1;
	x4_24 = t1;
	x4_28 = 0u32;
	x5 = i95162a8293807e5e(l, lid0, live, x0, x1b, x1i, x2);
	x6 = i867d7618d14d6bcc(l, lid0, live, x0, x1b, x1i, x2);
	let t2 = iota(x1i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u64(x1b as *const u8, t3, 40);
	let t5 = i038018cbe473ba35(l, lid0, live, t4, x5, x6);
	let t6 = splat(4294967295u32);
	let t7: R<1> = R([vcneq_u32(t5[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	{
		let mut t9 = [[0u8; 32]; 16];
		let t10 = core::mem::transmute::<R<2>, [u32; 32]>(x4_0);
		let t11 = core::mem::transmute::<R<2>, [u32; 32]>(x4_8);
		let t12 = core::mem::transmute::<R<2>, [u32; 32]>(x4_16);
		let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x4_24);
		for j in 0..16 { (t9[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t10[16 + j] as u64) << 32 | t10[j] as u64); (t9[j].as_mut_ptr().add(8) as *mut u64).write_unaligned((t11[16 + j] as u64) << 32 | t11[j] as u64); (t9[j].as_mut_ptr().add(16) as *mut u64).write_unaligned((t12[16 + j] as u64) << 32 | t12[j] as u64); (t9[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t13[j]); (t9[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); }
		let t14 = core::mem::transmute::<R<1>, [u32; 16]>(t8);
		for j in 0..16 { if t14[j] != 0 { res[j] = (((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		x7 = t6;
		x8 = R([x5[0]]);
		x9 = 0u32;
		let t15 = ix_on(live, t2);
		let t16 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t15, 40);
		let t17 = t16 + splat64(320u64);
		x10 = lda_u32(t17, live);
		let mut t18 = live;
		loop {
			let t19 = bits(&t18);
			if t19.count_ones() <= 2 {
				let mut t20 = t19;
				while t20 != 0 {
					let j = t20.trailing_zeros() as usize;
					t20 &= t20 - 1;
					let t21 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
					let mut x7_j: u32 = t21[j];
					let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
					let mut x8_j: u32 = t22[j];
					let mut x9_j: u32 = x9;
					let t23 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
					let mut x10_j: u32 = t23[j];
					loop {
						let mut t24: bool = x9_j < x10_j;
						if t24 {
							t24 = x7_j == 4294967295u32;
						}
						if !t24 { break; }
						let mut t25: bool = x8_j != 0u32;
						if t25 {
							t25 = (((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as u64).wrapping_add(8u64) as *const *const u8).read_unaligned().wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x9_j).wrapping_add(0u32))) as u64) as usize) as *const u32).read_unaligned() == x8_j;
						}
						if t25 {
							x7_j = x9_j;
						}
						let t26 = x9_j;
						x9_j = x9_j.wrapping_add(1u32);
					}
					let mut t27 = words1(x7);
					t27[j] = x7_j as u32;
					x7 = regs1(t27);
				}
				break;
			}
			let t28 = splat(x9);
			let t29: R<1> = R([vcltq_u32(t28[0], x10[0])]);
			let t30: R<1> = R([vceqq_u32(x7[0], t6[0])]);
			let t31: R<1> = R([vandq_u32(t29[0], t30[0])]);
			t18 = R([vandq_u32(t18[0], t31[0])]);
			if !any(&t18) { break; }
			let t32: R<1> = R([vcneq_u32(x8[0], t1[0])]);
			let t33 = ix_on(t18, t2);
			let t34 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t33, 40);
			let t35 = t34 + splat64(384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x9).wrapping_add(0u32))) as u64);
			let t36 = lda_u32(t35, t18);
			let t37: R<1> = R([vceqq_u32(t36[0], x8[0])]);
			let t38: R<1> = R([vandq_u32(t32[0], t37[0])]);
			let t39: R<1> = R([vandq_u32(t18[0], t38[0])]);
			{
				let t40 = splat(x9);
				x7 = R([vbslq_u32(t39[0], t40[0], x7[0])]);
			}
			let t41: R<1> = R([vandq_u32(t18[0], live[0])]);
			let t42 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t43: R<1> = R([vceqq_u32(x7[0], t6[0])]);
		let t44: R<1> = R([vandq_u32(live[0], t43[0])]);
		{
			let mut t45 = [[0u8; 32]; 16];
			let t46 = core::mem::transmute::<R<2>, [u32; 32]>(x4_0);
			let t47 = core::mem::transmute::<R<2>, [u32; 32]>(x4_8);
			let t48 = core::mem::transmute::<R<2>, [u32; 32]>(x4_16);
			let t49 = core::mem::transmute::<R<1>, [u32; 16]>(x4_24);
			for j in 0..16 { (t45[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t46[16 + j] as u64) << 32 | t46[j] as u64); (t45[j].as_mut_ptr().add(8) as *mut u64).write_unaligned((t47[16 + j] as u64) << 32 | t47[j] as u64); (t45[j].as_mut_ptr().add(16) as *mut u64).write_unaligned((t48[16 + j] as u64) << 32 | t48[j] as u64); (t45[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t49[j]); (t45[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); }
			let t50 = core::mem::transmute::<R<1>, [u32; 16]>(t44);
			for j in 0..16 { if t50[j] != 0 { res[j] = (((t45.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t44[0])]);
		}
		if any(&live) {
			let t51 = ix_on(live, t2);
			let t52 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t51, 40);
			let t53 = splat(8u32);
			let t54: R<1> = R([vmulq_u32(t53[0], x7[0])]);
			let t55 = splat(3u32);
			let t56: R<1> = R([vaddq_u32(t54[0], t55[0])]);
			let t57 = splat(4u32);
			let t58: R<1> = R([vmulq_u32(t57[0], t56[0])]);
			let t59 = splat(384u32);
			let t60: R<1> = R([vaddq_u32(t59[0], t58[0])]);
			let t61: R<1> = R([t60[0]]);
			let t62 = t52 + cat_w(t61, Z1);
			x11 = lda_u32(t62, live);
			let t63 = ix_on(live, t2);
			let t64 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t63, 40);
			let t65: R<1> = R([vmulq_u32(t53[0], x7[0])]);
			let t66 = splat(2u32);
			let t67: R<1> = R([vaddq_u32(t65[0], t66[0])]);
			let t68: R<1> = R([vmulq_u32(t57[0], t67[0])]);
			let t69: R<1> = R([vaddq_u32(t59[0], t68[0])]);
			let t70: R<1> = R([t69[0]]);
			let t71 = t64 + cat_w(t70, Z1);
			x12 = lda_u32(t71, live);
			let t72: R<1> = R([vcneq_u32(x11[0], t6[0])]);
			let mut t73 = Z1;
			let t74: R<1> = R([vandq_u32(live[0], t72[0])]);
			let t75: R<1> = R([vbicq_u32(live[0], t72[0])]);
			{
				t73 = R([vbslq_u32(t74[0], x11[0], t73[0])]);
			}
			{
				t73 = R([vbslq_u32(t75[0], x12[0], t73[0])]);
			}
			x13 = t73;
			x15 = i077fae70a106e25f(l, lid0, live, x0, x1b, x1i, x2, x3, &mut x14);
			x16 = t0;
			x17 = t1;
			x18 = 0u32;
			let mut t76 = live;
			loop {
				let t77 = bits(&t76);
				if t77.count_ones() <= 2 {
					let mut t78 = t77;
					while t78 != 0 {
						let j = t78.trailing_zeros() as usize;
						t78 &= t78 - 1;
						let t79 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
						let mut x6_j: u32 = t79[j];
						let t80 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
						let mut x15_j: u32 = t80[j];
						let t81 = core::mem::transmute::<R<2>, [u32; 32]>(x16);
						let mut x16_j: u64 = (t81[16 + j] as u64) << 32 | t81[j] as u64;
						let t82 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
						let mut x17_j: u32 = t82[j];
						let mut x18_j: u32 = x18;
						loop {
							let mut t83: bool = x18_j < x6_j;
							if t83 {
								t83 = x18_j < 16u32;
							}
							if !t83 { break; }
							if (((((x15_j).wrapping_shr((x18_j) as u32)) & (1u32))) != (0u32)) {
								x16_j = x16_j | (x18_j as u64).wrapping_shl((4u32.wrapping_mul(x17_j) as u64) as u32);
								let t84 = x17_j;
								x17_j = x17_j.wrapping_add(1u32);
							}
							let t85 = x18_j;
							x18_j = x18_j.wrapping_add(1u32);
						}
						let mut t86 = words2(x16);
						t86[j] = x16_j as u32;
						t86[16 + j] = (x16_j as u64 >> 32) as u32;
						x16 = regs2(t86);
						let mut t87 = words1(x17);
						t87[j] = x17_j as u32;
						x17 = regs1(t87);
					}
					break;
				}
				let t88 = splat(x18);
				let t89: R<1> = R([vcltq_u32(t88[0], x6[0])]);
				let t90 = splat(if x18 < 16u32 { u32::MAX } else { 0 });
				let t91: R<1> = R([vandq_u32(t89[0], t90[0])]);
				t76 = R([vandq_u32(t76[0], t91[0])]);
				if !any(&t76) { break; }
				let t92: R<1> = R([vshlq_u32(x15[0], vnegq_s32(vdupq_n_s32((x18 & 31) as i32)))]);
				let t93 = splat(1u32);
				let t94: R<1> = R([vandq_u32(t92[0], t93[0])]);
				let t95: R<1> = R([vcneq_u32(t94[0], t1[0])]);
				let t96: R<1> = R([vandq_u32(t76[0], t95[0])]);
				{
					let t97: R<1> = R([vmulq_u32(t57[0], x17[0])]);
					let t98: R<1> = R([t97[0]]);
					let t99 = shlv64(splat64(x18 as u64), t98);
					let t100 = x16 | t99;
					x16 = R(core::array::from_fn(|r| vbslq_u32(t96[0], t100[r], x16[r])));
					let t101 = x17;
					x17 = R([vsubq_u32(x17[0], t96[0])]);
				}
				let t102: R<1> = R([vandq_u32(t76[0], live[0])]);
				let t103 = x18;
				x18 = x18.wrapping_add(1u32);
			}
			x4_28 = 1u32;
			let t104: R<2>;
			let t105 = bits(&live);
			if t105.count_ones() <= 2 {
				let t106 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
				let mut t107 = [0u32; 32];
				let mut t108 = t105;
				while t108 != 0 {
					let j = t108.trailing_zeros() as usize;
					t108 &= t108 - 1;
					let t109 = id2125bb75ce53e17(l, lid0, splat(u32::MAX), a0, t106[j], 0u64, 0u32);
					t107[j] = vgetq_lane_u32::<0>(t109[0]);
					t107[16 + j] = vgetq_lane_u32::<0>(t109[1]);
				}
				t104 = core::mem::transmute::<[u32; 32], R<2>>(t107);
			} else {
				t104 = i51e18dc31a715d4e(l, lid0, live, a0, x13, t0, t1);
			}
			x4_16 = t104;
			let t110: R<2>;
			let t111 = bits(&live);
			if t111.count_ones() <= 2 {
				let t112 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
				let t113 = core::mem::transmute::<R<2>, [u32; 32]>(x16);
				let t114 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
				let mut t115 = [0u32; 32];
				let mut t116 = t111;
				while t116 != 0 {
					let j = t116.trailing_zeros() as usize;
					t116 &= t116 - 1;
					let t117 = id2125bb75ce53e17(l, lid0, splat(u32::MAX), a0, t112[j], (t113[16 + j] as u64) << 32 | t113[j] as u64, t114[j]);
					t115[j] = vgetq_lane_u32::<0>(t117[0]);
					t115[16 + j] = vgetq_lane_u32::<0>(t117[1]);
				}
				t110 = core::mem::transmute::<[u32; 32], R<2>>(t115);
			} else {
				t110 = i51e18dc31a715d4e(l, lid0, live, a0, x13, x16, x17);
			}
			x4_0 = t110;
			let t118 = i367957d109bf6939(l, lid0, live, x0, x1b, x1i, x2);
			let t119: R<1> = R([vmvnq_u32(t118[0])]);
			let t120: R<1> = R([vandq_u32(live[0], t119[0])]);
			if any(&t120) {
				let t121 = ieb27894bd287e9b2(l, lid0, t120, x0, x1b, x1i, x2);
				let t122 = ix_on(t120, t2);
				let t123 = ld_u64(x1b as *const u8, t122, 40);
				let t124: R<2>;
				let t125 = bits(&t120);
				if t125.count_ones() <= 2 {
					let t126 = core::mem::transmute::<R<2>, [u32; 32]>(t123);
					let mut t127 = [0u32; 32];
					let mut t128 = t125;
					while t128 != 0 {
						let j = t128.trailing_zeros() as usize;
						t128 &= t128 - 1;
						let t129 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), ((t126[16 + j] as u64) << 32 | t126[j] as u64) as usize as *const u8, 23u32);
						let t130: u64 = t129 as u64;
						t127[j] = t130 as u32;
						t127[16 + j] = (t130 >> 32) as u32;
					}
					t124 = core::mem::transmute::<[u32; 32], R<2>>(t127);
				} else {
					t124 = i3101405974d17494(l, lid0, t120, t123, 23u32);
				}
				let t131 = eq64(t121, t124);
				let t132: R<1> = R([vandq_u32(t120[0], t131[0])]);
				{
					x4_0 = R(core::array::from_fn(|r| vbslq_u32(t132[0], t0[r], x4_0[r])));
				}
				let t133 = splat64(65536u64);
				x4_8 = R(core::array::from_fn(|r| vbslq_u32(t120[0], t133[r], x4_8[r])));
				let t134 = splat(133u32);
				x4_24 = R([vbslq_u32(t120[0], t134[0], x4_24[0])]);
				let mut t135 = [[0u8; 32]; 16];
				let t136 = core::mem::transmute::<R<2>, [u32; 32]>(x4_0);
				let t137 = core::mem::transmute::<R<2>, [u32; 32]>(x4_8);
				let t138 = core::mem::transmute::<R<2>, [u32; 32]>(x4_16);
				let t139 = core::mem::transmute::<R<1>, [u32; 16]>(x4_24);
				for j in 0..16 { (t135[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t136[16 + j] as u64) << 32 | t136[j] as u64); (t135[j].as_mut_ptr().add(8) as *mut u64).write_unaligned((t137[16 + j] as u64) << 32 | t137[j] as u64); (t135[j].as_mut_ptr().add(16) as *mut u64).write_unaligned((t138[16 + j] as u64) << 32 | t138[j] as u64); (t135[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t139[j]); (t135[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); }
				let t140 = core::mem::transmute::<R<1>, [u32; 16]>(t120);
				for j in 0..16 { if t140[j] != 0 { res[j] = (((t135.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
				live = R([vbicq_u32(live[0], t120[0])]);
			}
			if any(&live) {
				let t141: R<2>;
				let t142 = bits(&live);
				if t142.count_ones() <= 2 {
					let t143 = core::mem::transmute::<R<2>, [u32; 32]>(x4_16);
					let mut t144 = [0u32; 32];
					let mut t145 = t142;
					while t145 != 0 {
						let j = t145.trailing_zeros() as usize;
						t145 &= t145 - 1;
						let t146 = i8ec19df3097561e0(l, lid0, splat(u32::MAX), (t143[16 + j] as u64) << 32 | t143[j] as u64, 65536u64);
						let t147: u64 = t146;
						t144[j] = t147 as u32;
						t144[16 + j] = (t147 >> 32) as u32;
					}
					t141 = core::mem::transmute::<[u32; 32], R<2>>(t144);
				} else {
					let t148 = splat64(65536u64);
					t141 = ie6fdfa013775a7e5(l, lid0, live, x4_16, t148);
				}
				x4_8 = t141;
				x4_24 = t55;
				let t149: R<1> = R([vcneq_u32(x15[0], t1[0])]);
				let t150: R<1> = R([vandq_u32(live[0], t149[0])]);
				if any(&t150) {
					x19 = t0;
					x20 = t1;
					x21 = t6;
					x22 = 0u32;
					let mut t151 = t150;
					loop {
						let t152 = splat(x22);
						let t153: R<1> = R([vcltq_u32(t152[0], x6[0])]);
						let t154 = splat(if x22 < 16u32 { u32::MAX } else { 0 });
						let t155: R<1> = R([vandq_u32(t153[0], t154[0])]);
						t151 = R([vandq_u32(t151[0], t155[0])]);
						if !any(&t151) { break; }
						let mut t156 = Z1;
						let t157: R<1> = R([vshlq_u32(x15[0], vnegq_s32(vdupq_n_s32((x22 & 31) as i32)))]);
						let t158 = splat(1u32);
						let t159: R<1> = R([vandq_u32(t157[0], t158[0])]);
						let t160: R<1> = R([vceqq_u32(t159[0], t1[0])]);
						let t161: R<1> = R([vandq_u32(t151[0], t160[0])]);
						if any(&t161) {
							t156 = R([vorrq_u32(t156[0], t161[0])]);
						}
						let t162: R<1> = R([vbicq_u32(vandq_u32(t151[0], live[0]), t156[0])]);
						if any(&t162) {
							x24 = i005d181067086d7d(l, lid0, t162, x0, x1b, x1i, x2, x22, &mut x23);
							if2b18105624532a3(l, lid0, t162, a0, x13, x22, &mut x28);
							let t163: R<1> = R([vceqq_u32(x24[0], t57[0])]);
							let t164 = splat(5u32);
							let t165: R<1> = R([vceqq_u32(x24[0], t164[0])]);
							let t166: R<1> = R([vorrq_u32(t163[0], t165[0])]);
							let t167: R<1> = R([vandq_u32(t162[0], t166[0])]);
							let mut t168: R<1> = t166;
							if any(&t167) {
								let t169 = iac62a02cc41ccba3(l, lid0, t167, a0, x13, x22, x23, &mut x25);
								t168 = R([vbslq_u32(t167[0], t169[0], t168[0])]);
							}
							let t170: R<1> = R([vandq_u32(t162[0], t168[0])]);
							{
								let t171: R<2>;
								let t172 = bits(&t170);
								if t172.count_ones() <= 2 {
									let t173 = core::mem::transmute::<R<2>, [u32; 32]>(x25);
									let mut t174 = [0u32; 32];
									let mut t175 = t172;
									while t175 != 0 {
										let j = t175.trailing_zeros() as usize;
										t175 &= t175 - 1;
										let t176 = i8ec19df3097561e0(l, lid0, splat(u32::MAX), (t173[16 + j] as u64) << 32 | t173[j] as u64, 65536u64);
										let t177: u64 = t176;
										t174[j] = t177 as u32;
										t174[16 + j] = (t177 >> 32) as u32;
									}
									t171 = core::mem::transmute::<[u32; 32], R<2>>(t174);
								} else {
									let t178 = splat64(65536u64);
									t171 = ie6fdfa013775a7e5(l, lid0, t170, x25, t178);
								}
								x26 = R(core::array::from_fn(|r| vbslq_u32(t170[0], t171[r], x26[r])));
								x27 = R([vbslq_u32(t170[0], t158[0], x27[0])]);
							}
							let t179: R<1> = R([vbicq_u32(t162[0], t168[0])]);
							{
								let t180 = eq64(x28[0], splat64(0u64));
								let t181: R<1> = R([vandq_u32(t179[0], t180[0])]);
								{
									let t182: R<2>;
									let t183 = bits(&t181);
									if t183.count_ones() <= 2 {
										let t184 = core::mem::transmute::<R<2>, [u32; 32]>(x4_16);
										let mut t185 = [0u32; 32];
										let mut t186 = t183;
										while t186 != 0 {
											let j = t186.trailing_zeros() as usize;
											t186 &= t186 - 1;
											let t187 = i8ec19df3097561e0(l, lid0, splat(u32::MAX), (t184[16 + j] as u64) << 32 | t184[j] as u64, 65536u64);
											let t188: u64 = t187;
											t185[j] = t188 as u32;
											t185[16 + j] = (t188 >> 32) as u32;
										}
										t182 = core::mem::transmute::<[u32; 32], R<2>>(t185);
									} else {
										let t189 = splat64(65536u64);
										t182 = ie6fdfa013775a7e5(l, lid0, t181, x4_16, t189);
									}
									x26 = R(core::array::from_fn(|r| vbslq_u32(t181[0], t182[r], x26[r])));
									x27 = R([vbslq_u32(t181[0], t57[0], x27[0])]);
								}
								let t190: R<1> = R([vbicq_u32(t179[0], t180[0])]);
								{
									let t191: R<2>;
									let t192 = bits(&t190);
									if t192.count_ones() <= 2 {
										let t193 = core::mem::transmute::<R<2>, [u32; 32]>(x28[2]);
										let mut t194 = [0u32; 32];
										let mut t195 = t192;
										while t195 != 0 {
											let j = t195.trailing_zeros() as usize;
											t195 &= t195 - 1;
											let t196 = i8ec19df3097561e0(l, lid0, splat(u32::MAX), (t193[16 + j] as u64) << 32 | t193[j] as u64, 65536u64);
											let t197: u64 = t196;
											t194[j] = t197 as u32;
											t194[16 + j] = (t197 >> 32) as u32;
										}
										t191 = core::mem::transmute::<[u32; 32], R<2>>(t194);
									} else {
										let t198 = splat64(65536u64);
										t191 = ie6fdfa013775a7e5(l, lid0, t190, x28[2], t198);
									}
									let (mut t199xl, mut t199xh, mut t199yl, mut t199yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
									vst1q_u32(t199xl.as_mut_ptr().add(0), t191[0]); vst1q_u32(t199xh.as_mut_ptr().add(0), t191[1]); vst1q_u32(t199yl.as_mut_ptr().add(0), x28[0][0]); vst1q_u32(t199yh.as_mut_ptr().add(0), x28[0][1]);
									for j in 0..16 { let q = (((t199xh[j] as u64) << 32 | t199xl[j] as u64) as u64).checked_div(((t199yh[j] as u64) << 32 | t199yl[j] as u64) as u64).unwrap_or(0) as u64; t199xl[j] = q as u32; t199xh[j] = (q >> 32) as u32; }
									let t200: R<1> = R([vld1q_u32(t199xl.as_ptr().add(0))]);
									let t201: R<1> = R([vld1q_u32(t199xh.as_ptr().add(0))]);
									let t202 = cat_w(t200, t201);
									x26 = R(core::array::from_fn(|r| vbslq_u32(t190[0], t202[r], x26[r])));
									x27 = R([vbslq_u32(t190[0], t66[0], x27[0])]);
								}
							}
							let t203: R<1> = R([vceqq_u32(x21[0], t6[0])]);
							let t204 = lt64(x26, x19);
							let t205: R<1> = R([vorrq_u32(t203[0], t204[0])]);
							let t206: R<1> = R([vandq_u32(t162[0], t205[0])]);
							{
								x19 = R(core::array::from_fn(|r| vbslq_u32(t206[0], x26[r], x19[r])));
								x20 = R([vbslq_u32(t206[0], x27[0], x20[0])]);
								let t207 = splat(x22);
								x21 = R([vbslq_u32(t206[0], t207[0], x21[0])]);
							}
						}
						let t208: R<1> = R([vandq_u32(t151[0], live[0])]);
						let t209 = x22;
						x22 = x22.wrapping_add(1u32);
					}
					x4_8 = R(core::array::from_fn(|r| vbslq_u32(t150[0], x19[r], x4_8[r])));
					x4_24 = R([vbslq_u32(t150[0], x20[0], x4_24[0])]);
					x29 = 0u32;
					let mut t210 = t150;
					loop {
						let t211 = splat(x29);
						let t212: R<1> = R([vcltq_u32(t211[0], x6[0])]);
						let t213 = splat(if x29 < 16u32 { u32::MAX } else { 0 });
						let t214: R<1> = R([vandq_u32(t212[0], t213[0])]);
						t210 = R([vandq_u32(t210[0], t214[0])]);
						if !any(&t210) { break; }
						let mut t215 = Z1;
						let t216: R<1> = R([vshlq_u32(x15[0], vnegq_s32(vdupq_n_s32((x29 & 31) as i32)))]);
						let t217 = splat(1u32);
						let t218: R<1> = R([vandq_u32(t216[0], t217[0])]);
						let t219: R<1> = R([vceqq_u32(t218[0], t1[0])]);
						let t220 = splat(x29);
						let t221: R<1> = R([vceqq_u32(t220[0], x21[0])]);
						let t222: R<1> = R([vorrq_u32(t219[0], t221[0])]);
						let t223: R<1> = R([vandq_u32(t210[0], t222[0])]);
						if any(&t223) {
							t215 = R([vorrq_u32(t215[0], t223[0])]);
						}
						let t224: R<1> = R([vbicq_u32(vandq_u32(t210[0], live[0]), t215[0])]);
						if any(&t224) {
							if2b18105624532a3(l, lid0, t224, a0, x13, x29, &mut x30);
							x31 = x30[1];
							let t225 = lt64(splat64(1u64), x31);
							let mut t226 = Z2;
							let t227: R<1> = R([vandq_u32(t224[0], t225[0])]);
							let t228: R<1> = R([vbicq_u32(t224[0], t225[0])]);
							{
								t226 = R(core::array::from_fn(|r| vbslq_u32(t227[0], x31[r], t226[r])));
							}
							{
								let t229 = splat64(1u64);
								t226 = R(core::array::from_fn(|r| vbslq_u32(t228[0], t229[r], t226[r])));
							}
							let (mut t230xl, mut t230xh, mut t230yl, mut t230yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
							vst1q_u32(t230xl.as_mut_ptr().add(0), x4_8[0]); vst1q_u32(t230xh.as_mut_ptr().add(0), x4_8[1]); vst1q_u32(t230yl.as_mut_ptr().add(0), t226[0]); vst1q_u32(t230yh.as_mut_ptr().add(0), t226[1]);
							for j in 0..16 { let q = (((t230xh[j] as u64) << 32 | t230xl[j] as u64) as u64).checked_div(((t230yh[j] as u64) << 32 | t230yl[j] as u64) as u64).unwrap_or(0) as u64; t230xl[j] = q as u32; t230xh[j] = (q >> 32) as u32; }
							let t231: R<1> = R([vld1q_u32(t230xl.as_ptr().add(0))]);
							let t232: R<1> = R([vld1q_u32(t230xh.as_ptr().add(0))]);
							let t233 = cat_w(t231, t232);
							x4_8 = R(core::array::from_fn(|r| vbslq_u32(t224[0], t233[r], x4_8[r])));
						}
						let t234: R<1> = R([vandq_u32(t210[0], live[0])]);
						let t235 = x29;
						x29 = x29.wrapping_add(1u32);
					}
				}
				let t236: R<1> = R([vcneq_u32(x14[0], t1[0])]);
				let t237: R<1> = R([vandq_u32(live[0], t236[0])]);
				{
					let t238 = lt64(splat64(65536u64), x4_8);
					let t239: R<1> = R([vandq_u32(t237[0], t238[0])]);
					{
						let t240 = splat64(65536u64);
						x4_8 = R(core::array::from_fn(|r| vbslq_u32(t239[0], t240[r], x4_8[r])));
					}
					let t241 = splat(128u32);
					let t242: R<1> = R([vorrq_u32(x4_24[0], t241[0])]);
					x4_24 = R([vbslq_u32(t237[0], t242[0], x4_24[0])]);
				}
				let mut t243 = [[0u8; 32]; 16];
				let t244 = core::mem::transmute::<R<2>, [u32; 32]>(x4_0);
				let t245 = core::mem::transmute::<R<2>, [u32; 32]>(x4_8);
				let t246 = core::mem::transmute::<R<2>, [u32; 32]>(x4_16);
				let t247 = core::mem::transmute::<R<1>, [u32; 16]>(x4_24);
				for j in 0..16 { (t243[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t244[16 + j] as u64) << 32 | t244[j] as u64); (t243[j].as_mut_ptr().add(8) as *mut u64).write_unaligned((t245[16 + j] as u64) << 32 | t245[j] as u64); (t243[j].as_mut_ptr().add(16) as *mut u64).write_unaligned((t246[16 + j] as u64) << 32 | t246[j] as u64); (t243[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t247[j]); (t243[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); }
				let t248 = core::mem::transmute::<R<1>, [u32; 16]>(live);
				for j in 0..16 { if t248[j] != 0 { res[j] = (((t243.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `ch_recursive`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id96bed067b0d0a27(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	x4 = i6e8e0a5e0a7139d8(l, lid0, live, x0, x2, x3);
	res = i64636761eb6ea6c8(l, lid0, live, x0, x1, x2, x4, x4);
	return res;
}

/// `parts_seal`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9771dc483978ae8(l: &Launch, lid0: u32, x0: *const u8, mut x1: R<1>, x2: u32, x3: u32, arg8: *const u8) -> R<1> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x5, mut x8, mut x9, mut x10, mut x11, mut x12, mut x15, mut x19, mut x20_0, mut x20_4] = [Z1; 10];
	let [mut x13, mut x14, mut x18] = [Z2; 3];
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	let t0 = i1f7bb67239c20698(l, lid0, splat(u32::MAX), x1, x2, arg8);
	x1 = splat(t0);
	let t1 = splat(1u32);
	x5 = t1;
	let mut t2 = live;
	loop {
		let t3 = bits(&t2);
		if t3.count_ones() <= 2 {
			let mut t4 = t3;
			while t4 != 0 {
				let j = t4.trailing_zeros() as usize;
				t4 &= t4 - 1;
				let t5 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut x1_j: u32 = t5[j];
				let t6 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut x5_j: u32 = t6[j];
				loop {
					if !(x5_j < x1_j) { break; }
					x5_j = x5_j.wrapping_shl(1u32 as u32);
				}
				let mut t7 = words1(x5);
				t7[j] = x5_j as u32;
				x5 = regs1(t7);
			}
			break;
		}
		let t8: R<1> = R([vcltq_u32(x5[0], x1[0])]);
		t2 = R([vandq_u32(t2[0], t8[0])]);
		if !any(&t2) { break; }
		let t9: R<1> = R([vshlq_u32(x5[0], vdupq_n_s32((1u32 & 31) as i32))]);
		x5 = R([vbslq_u32(t2[0], t9[0], x5[0])]);
	}
	x6 = 2u32;
	let mut t10 = live;
	loop {
		let t11 = splat(x6);
		let t12: R<1> = R([vcleq_u32(t11[0], x5[0])]);
		t10 = R([vandq_u32(t10[0], t12[0])]);
		if !any(&t10) { break; }
		let mut t13 = Z1;
		x7 = x6.wrapping_shr(1u32 as u32);
		't14: loop {
			if !(x7 > 0u32) { break; }
			let t15 = iota(x2);
			x8 = R([vbslq_u32(t10[0], t15[0], x8[0])]);
			let mut t16 = t10;
			loop {
				let t17: R<1> = R([vshlq_u32(x5[0], vdupq_n_s32(-1))]);
				let t18: R<1> = R([vcltq_u32(x8[0], t17[0])]);
				t16 = R([vandq_u32(t16[0], t18[0])]);
				if !any(&t16) { break; }
				let mut t19 = Z1;
				let t20 = splat(x7);
				let mut t21x = [0u32; 16];
				let mut t21y = [0u32; 16];
				for r in 0..1 { vst1q_u32(t21x.as_mut_ptr().add(16 * r), x8[r]); vst1q_u32(t21y.as_mut_ptr().add(16 * r), t20[r]); }
				for j in 0..16 { t21x[j] = (t21x[j] as u32).checked_div(t21y[j] as u32).unwrap_or(0) as u32; }
				x9 = R([vld1q_u32(t21x.as_ptr().add(0))]);
				let t22 = splat(x7);
				let mut t23x = [0u32; 16];
				let mut t23y = [0u32; 16];
				for r in 0..1 { vst1q_u32(t23x.as_mut_ptr().add(16 * r), x8[r]); vst1q_u32(t23y.as_mut_ptr().add(16 * r), t22[r]); }
				for j in 0..16 { t23x[j] = (t23x[j] as u32).checked_rem(t23y[j] as u32).unwrap_or(0) as u32; }
				x10 = R([vld1q_u32(t23x.as_ptr().add(0))]);
				let t24: R<1>;
				if ((x7) == ((x6).wrapping_shr((1u32) as u32))) {
					let t25 = splat(x6);
					let t26: R<1> = R([vmulq_u32(x9[0], t25[0])]);
					t24 = R([vaddq_u32(t26[0], x10[0])]);
				} else {
					let t27 = splat(2u32);
					let t28: R<1> = R([vmulq_u32(x9[0], t27[0])]);
					let t29 = splat(x7);
					let t30: R<1> = R([vmulq_u32(t28[0], t29[0])]);
					t24 = R([vaddq_u32(t30[0], x10[0])]);
				}
				x11 = t24;
				let t31: R<1>;
				if ((x7) == ((x6).wrapping_shr((1u32) as u32))) {
					let t32 = splat(x6);
					let t33: R<1> = R([vmulq_u32(x9[0], t32[0])]);
					let t34 = splat(x6);
					let t35: R<1> = R([vaddq_u32(t33[0], t34[0])]);
					let t36: R<1> = R([vsubq_u32(t35[0], t1[0])]);
					t31 = R([vsubq_u32(t36[0], x10[0])]);
				} else {
					let t37 = splat(x7);
					t31 = R([vaddq_u32(x11[0], t37[0])]);
				}
				x12 = t31;
				let t38: R<1> = R([vcgeq_u32(x12[0], x1[0])]);
				let t39: R<1> = R([vandq_u32(t16[0], t38[0])]);
				if any(&t39) {
					t19 = R([vorrq_u32(t19[0], t39[0])]);
				}
				let t40: R<1> = R([vbicq_u32(vandq_u32(t16[0], live[0]), t19[0])]);
				if any(&t40) {
					let t41 = splat(8u32);
					let t42: R<1> = R([vmulq_u32(t41[0], x11[0])]);
					let t43 = splat(336u32);
					let t44: R<1> = R([vaddq_u32(t43[0], t42[0])]);
					let t45 = ix_on(t40, t44);
					x13 = ld_u64(x0 as *const u8, t45, 1);
					let t46: R<1> = R([vmulq_u32(t41[0], x12[0])]);
					let t47: R<1> = R([vaddq_u32(t43[0], t46[0])]);
					let t48 = ix_on(t40, t47);
					x14 = ld_u64(x0 as *const u8, t48, 1);
					let t49 = lt64s(x14, x13);
					let t50: R<1> = R([vandq_u32(t40[0], t49[0])]);
					{
						let t51: R<1> = R([vmulq_u32(t41[0], x11[0])]);
						let t52: R<1> = R([vaddq_u32(t43[0], t51[0])]);
						let t53 = words1(t52);
						stj_u64(t50, x14, |j| (x0 as *mut u8).add(t53[j] as usize * 1));
						let t54: R<1> = R([vmulq_u32(t41[0], x12[0])]);
						let t55: R<1> = R([vaddq_u32(t43[0], t54[0])]);
						let t56 = words1(t55);
						stj_u64(t50, x13, |j| (x0 as *mut u8).add(t56[j] as usize * 1));
					}
				}
				let t57: R<1> = R([vandq_u32(t16[0], live[0])]);
				let t58 = splat(x3);
				let t59: R<1> = R([vaddq_u32(x8[0], t58[0])]);
				x8 = R([vbslq_u32(t57[0], t59[0], x8[0])]);
			}
			i1524a186ede64168(l, lid0, t10);
			x7 = x7.wrapping_shr(1u32 as u32);
		}
		let t60: R<1> = R([vandq_u32(t10[0], live[0])]);
		x6 = x6.wrapping_shl(1u32 as u32);
	}
	let t61 = Z1;
	x15 = t61;
	x16 = 0u32;
	let mut t62 = live;
	loop {
		let t63 = splat(x16);
		let t64: R<1> = R([vcltq_u32(t63[0], x1[0])]);
		t62 = R([vandq_u32(t62[0], t64[0])]);
		if !any(&t62) { break; }
		x17 = x2.wrapping_add(x16);
		let t65 = iota(x17);
		let t66: R<1> = R([vcltq_u32(t65[0], x1[0])]);
		let mut t67 = Z2;
		let t68: R<1> = R([vandq_u32(t62[0], t66[0])]);
		let t69: R<1> = R([vbicq_u32(t62[0], t66[0])]);
		if any(&t68) {
			let t70: R<2>;
			if (8u32) == 8u32 && ((x17.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 15 * ((8u32) as u64) <= u32::MAX as u64 && all(&t68) {
				let t71 = (x0 as *const u8).add((x17.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
				let t72 = vld2q_u32((t71 as *const u32).add(0));
				t70 = R([t72.0, t72.1]);
			} else {
				let mut t73 = Z2;
				if ((x17.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 15 * ((8u32) as u64) <= u32::MAX as u64 && all(&t68) {
					let t74 = (x0 as *const u8).add((x17.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
					let t75 = (8u32 as usize) * 1;
					t73 = ldj_u64(|j| t74.add(j * t75) as *const u8);
				} else {
					let t76: R<1> = R([vmlaq_u32(vdupq_n_u32(x17.wrapping_mul(8u32).wrapping_add(336u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
					let t77 = ix_on(t68, t76);
					t73 = ld_u64(x0 as *const u8, t77, 1);
				}
				t70 = t73;
			}
			t67 = R(core::array::from_fn(|r| vbslq_u32(t68[0], t70[r], t67[r])));
		}
		{
			let t78 = splat64(0i64 as u64);
			t67 = R(core::array::from_fn(|r| vbslq_u32(t69[0], t78[r], t67[r])));
		}
		x18 = t67;
		let t79: R<1> = R([vcltq_u32(t65[0], x1[0])]);
		let t80: R<2>;
		if (8u32) == 8u32 && ((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 15 * ((8u32) as u64) <= u32::MAX as u64 && all(&t62) {
			let t81 = (x0 as *const u8).add((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
			let t82 = vld2q_u32((t81 as *const u32).add(0));
			t80 = R([t82.0, t82.1]);
		} else {
			let mut t83 = Z2;
			if ((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 15 * ((8u32) as u64) <= u32::MAX as u64 && all(&t62) {
				let t84 = (x0 as *const u8).add((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
				let t85 = (8u32 as usize) * 1;
				t83 = ldj_u64(|j| t84.add(j * t85) as *const u8);
			} else {
				let t86: R<1> = R([vmlaq_u32(vdupq_n_u32(x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
				let t87 = ix_on(t62, t86);
				t83 = ld_u64(x0 as *const u8, t87, 1);
			}
			t80 = t83;
		}
		let t88 = ne64(t80, x18);
		let t89: R<1> = R([vceqq_u32(t65[0], t61[0])]);
		let t90: R<1> = R([vorrq_u32(t89[0], t88[0])]);
		x19 = R([vandq_u32(t79[0], t90[0])]);
		let mut t91 = Z1;
		let t92: R<1> = R([vandq_u32(t62[0], x19[0])]);
		let t93: R<1> = R([vbicq_u32(t62[0], x19[0])]);
		{
			t91 = R([vbslq_u32(t92[0], t1[0], t91[0])]);
		}
		{
			t91 = R([vbslq_u32(t93[0], t61[0], t91[0])]);
		}
		let t94 = ic28e8299ae6df8b2(l, lid0, t62, t91, x2, x3, arg8);
		let t95 = iota(0u32);
		let t96 = ix_on(t62, t95);
		x20_0 = ld_u32((t94.as_ptr() as *const u8) as *const u8, t96, 8);
		let t97 = ix_on(t62, t95);
		x20_4 = ld_u32((t94.as_ptr() as *const u8).wrapping_add(4) as *const u8, t97, 8);
		i1524a186ede64168(l, lid0, t62);
		let t98: R<1> = R([vandq_u32(t62[0], x19[0])]);
		{
			let t99: R<1> = R([vaddq_u32(x15[0], x20_0[0])]);
			let t100 = splat(8u32);
			let t101: R<1> = R([vmulq_u32(t100[0], t99[0])]);
			let t102 = splat(336u32);
			let t103: R<1> = R([vaddq_u32(t102[0], t101[0])]);
			let t104 = words1(t103);
			stj_u64(t98, x18, |j| (x0 as *mut u8).add(t104[j] as usize * 1));
		}
		let t105: R<1> = R([vaddq_u32(x15[0], x20_4[0])]);
		x15 = R([vbslq_u32(t62[0], t105[0], x15[0])]);
		i1524a186ede64168(l, lid0, t62);
		let t106: R<1> = R([vandq_u32(t62[0], live[0])]);
		x16 = x16.wrapping_add(x3);
	}
	if (((x2) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 15))) {
	} else {
		let t107 = iota(x2);
		let t108: R<1> = R([vceqq_u32(t107[0], t61[0])]);
		let t109: R<1> = R([vandq_u32(live[0], t108[0])]);
		{
			let t110 = splat(8u32);
			let t111: R<1> = R([vmulq_u32(t110[0], x15[0])]);
			let t112 = splat(16u32);
			let t113: R<1> = R([vaddq_u32(t112[0], t111[0])]);
			let t114 = core::mem::transmute::<R<1>, [u32; 16]>(t113);
			let t115 = bits(&t109);
			if t115 != 0 { let j = 31 - t115.leading_zeros() as usize; (x0.wrapping_add(320usize) as *mut u64).write_unaligned((t114[j] as usize).wrapping_mul(1) as u64); }
			let t116 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
			let t117 = bits(&t109);
			if t117 != 0 { let j = 31 - t117.leading_zeros() as usize; (x0.wrapping_add(328usize) as *mut u64).write_unaligned((t116[j] as usize).wrapping_mul(1) as u64); }
		}
	}
	res = x15;
	return res;
}

/// `consolidate_encplan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9b6e5ad9866cd8d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i8ce1e6db72af87c0(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i8ce1e6db72af87c0(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `house_probe_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9b955767bb826af(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: *const u8 = core::ptr::null();
	let mut x19: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x15_8: u32 = 0;
	let [mut x20, mut x24, mut x27, mut x29, mut x28_0, mut x28_4] = [Z1; 6];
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
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x16 = id6cb6480bc2e3961(l, lid0, splat(u32::MAX), arg1, arg0, arg2);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x19 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), x16);
	let t15 = Z1;
	x20 = t15;
	x21 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), x18);
	x22 = x9;
	loop {
		let t16 = iota(x22);
		let t17 = splat(x19);
		let t18: R<1> = R([vcltq_u32(t16[0], t17[0])]);
		if !all(&t18) { break; }
		let t19 = i40fd9aa867d364fd(l, lid0, splat(u32::MAX), arg0, x17, x18, x21, x15_8, x22);
		let mut t20 = Z1;
		let t21: R<1> = R([vmvnq_u32(t19[0])]);
		{
			let t22 = splat(1u32);
			t20 = R([vbslq_u32(t19[0], t22[0], t20[0])]);
		}
		{
			t20 = R([vbslq_u32(t21[0], t15[0], t20[0])]);
		}
		x20 = R([vaddq_u32(x20[0], t20[0])]);
		x22 = x22.wrapping_add(x10);
	}
	let mut t23 = live;
	loop {
		let t24 = iota(x22);
		let t25 = splat(x19);
		let t26: R<1> = R([vcltq_u32(t24[0], t25[0])]);
		t23 = R([vandq_u32(t23[0], t26[0])]);
		if !any(&t23) { break; }
		let t27 = i40fd9aa867d364fd(l, lid0, t23, arg0, x17, x18, x21, x15_8, x22);
		let mut t28 = Z1;
		let t29: R<1> = R([vandq_u32(t23[0], t27[0])]);
		let t30: R<1> = R([vbicq_u32(t23[0], t27[0])]);
		{
			let t31 = splat(1u32);
			t28 = R([vbslq_u32(t29[0], t31[0], t28[0])]);
		}
		{
			t28 = R([vbslq_u32(t30[0], t15[0], t28[0])]);
		}
		let t32: R<1> = R([vaddq_u32(x20[0], t28[0])]);
		x20 = R([vbslq_u32(t23[0], t32[0], x20[0])]);
		let t33: R<1> = R([vandq_u32(t23[0], live[0])]);
		x22 = x22.wrapping_add(x10);
	}
	let t34 = i1900aeba042390b3(l, lid0, splat(u32::MAX), x20, x9, x10, arg8);
	x20 = splat(t34);
	if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
	} else {
		let t35 = iota(x9);
		let t36: R<1> = R([vceqq_u32(t35[0], t15[0])]);
		let t37: R<1> = R([vandq_u32(live[0], t36[0])]);
		{
			let t38 = splat64(x18 as usize as u64);
			let t39 = i5867f467bf142651(l, lid0, t37, t38, x20);
			let t40 = bits(&t37);
			if t40 != 0 {
			    let j = 31 - t40.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t39)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x23 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x24 = t15;
	x25 = 0u32;
	loop {
		if !(x25 < x19) { break; }
		x26 = x9.wrapping_add(x25);
		let t41 = iota(x26);
		let t42 = splat(x19);
		let t43: R<1> = R([vcltq_u32(t41[0], t42[0])]);
		let mut t44: R<1> = t43;
		if any(&t43) {
			let t45 = i40fd9aa867d364fd(l, lid0, t43, arg0, x17, x18, x21, x15_8, x26);
			t44 = R([vbslq_u32(t43[0], t45[0], t44[0])]);
		}
		let mut t46 = Z1;
		let t47: R<1> = R([vmvnq_u32(t44[0])]);
		{
			let t48 = splat(1u32);
			t46 = R([vbslq_u32(t44[0], t48[0], t46[0])]);
		}
		{
			t46 = R([vbslq_u32(t47[0], t15[0], t46[0])]);
		}
		x27 = t46;
		let t49 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		let t50 = iota(0u32);
		x28_0 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t50, 8);
		x28_4 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(4) as *const u8, t50, 8);
		let t51: R<1> = R([vcneq_u32(x27[0], t15[0])]);
		let t52 = splat(if x23 != 4294967295u32 { u32::MAX } else { 0 });
		let t53: R<1> = R([vandq_u32(t51[0], t52[0])]);
		if any(&t53) {
			let t54 = splat(x23);
			let t55: R<1> = R([vaddq_u32(t54[0], x24[0])]);
			x29 = R([vaddq_u32(t55[0], x28_0[0])]);
			x30 = 0u32;
			loop {
				if !(x30 < 4u32) { break; }
				let t56: R<2>;
				let t57 = bits(&t53);
				if t57.count_ones() <= 2 {
					let mut t58 = [0u32; 32];
					let mut t59 = t57;
					while t59 != 0 {
						let j = t59.trailing_zeros() as usize;
						t59 &= t59 - 1;
						let t60 = i9289edb44abadcb5(l, lid0, splat(u32::MAX), x17, x26.wrapping_add(j as u32), x30);
						let t61: u64 = t60 as u64;
						t58[j] = t61 as u32;
						t58[16 + j] = (t61 >> 32) as u32;
					}
					t56 = core::mem::transmute::<[u32; 32], R<2>>(t58);
				} else {
					t56 = ibe660331f38e0100(l, lid0, t53, x17, x26, x30);
				}
				let t62 = bits(&t53);
				if t62.count_ones() <= 2 {
					let t63 = core::mem::transmute::<R<1>, [u32; 16]>(x29);
					let t64 = core::mem::transmute::<R<2>, [u32; 32]>(t56);
					let mut t65 = t62;
					while t65 != 0 {
						let j = t65.trailing_zeros() as usize;
						t65 &= t65 - 1;
						ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x18, t63[j], x30, ((t64[16 + j] as u64) << 32 | t64[j] as u64) as i64);
					}
				} else {
					let t66 = splat64(x18 as usize as u64);
					let t67 = splat(x30);
					ieada0311f9031904(l, lid0, t53, t66, x29, t67, t56);
				}
				let t68 = x30;
				x30 = x30.wrapping_add(1u32);
			}
			x31 = 0u32;
			loop {
				if !(x31 < 3u32) { break; }
				let t69: R<2>;
				let t70 = bits(&t53);
				if t70.count_ones() <= 2 {
					let mut t71 = [0u32; 32];
					let mut t72 = t70;
					while t72 != 0 {
						let j = t72.trailing_zeros() as usize;
						t72 &= t72 - 1;
						let t73 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x16, x26.wrapping_add(j as u32), x31);
						let t74: u64 = t73 as u64;
						t71[j] = t74 as u32;
						t71[16 + j] = (t74 >> 32) as u32;
					}
					t69 = core::mem::transmute::<[u32; 32], R<2>>(t71);
				} else {
					let t75 = splat64(x16 as usize as u64);
					let t76 = splat(x31);
					t69 = ida10d64194e4ab8c(l, lid0, t53, t75, t41, t76);
				}
				let t77 = bits(&t53);
				if t77.count_ones() <= 2 {
					let t78 = core::mem::transmute::<R<1>, [u32; 16]>(x29);
					let t79 = core::mem::transmute::<R<2>, [u32; 32]>(t69);
					let mut t80 = t77;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x18, t78[j], 4u32.wrapping_add(x31), ((t79[16 + j] as u64) << 32 | t79[j] as u64) as i64);
					}
				} else {
					let t81 = splat64(x18 as usize as u64);
					let t82 = splat(4u32.wrapping_add(x31));
					ieada0311f9031904(l, lid0, t53, t81, x29, t82, t69);
				}
				let t83 = x31;
				x31 = x31.wrapping_add(1u32);
			}
			let t84 = splat64(x18 as usize as u64);
			let t85 = splat(1i32 as u32);
			i08f29643d6b14a44(l, lid0, t53, t84, x29, t85);
		}
		if (((x26) as u64 + 15) <= u32::MAX as u64 && ((x26) as u64) >= ((x19) as u64)) {
		} else if ((x26) as u64 + 15) < ((x19) as u64) {
			let t86: R<1> = R([vcneq_u32(x27[0], t15[0])]);
			let t87 = splat(if x23 != 4294967295u32 { u32::MAX } else { 0 });
			let t88: R<1> = R([vandq_u32(t86[0], t87[0])]);
			let mut t89 = Z1;
			let t90: R<1> = R([vmvnq_u32(t88[0])]);
			{
				let t91 = splat(1u32);
				t89 = R([vbslq_u32(t88[0], t91[0], t89[0])]);
			}
			{
				t89 = R([vbslq_u32(t90[0], t15[0], t89[0])]);
			}
			let t92: R<1> = R([vmlaq_u32(vdupq_n_u32(x26.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(32u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(40u32))]);
			let t93 = words1(t92);
			stjf_u32(t89, |j| (x17 as *mut u8).add(t93[j] as usize * 1));
		} else {
			let t94 = splat(x19);
			let t95: R<1> = R([vcltq_u32(t41[0], t94[0])]);
			let t96: R<1> = R([vandq_u32(live[0], t95[0])]);
			{
				let t97: R<1> = R([vcneq_u32(x27[0], t15[0])]);
				let t98 = splat(if x23 != 4294967295u32 { u32::MAX } else { 0 });
				let t99: R<1> = R([vandq_u32(t97[0], t98[0])]);
				let mut t100 = Z1;
				let t101: R<1> = R([vandq_u32(t96[0], t99[0])]);
				let t102: R<1> = R([vbicq_u32(t96[0], t99[0])]);
				{
					let t103 = splat(1u32);
					t100 = R([vbslq_u32(t101[0], t103[0], t100[0])]);
				}
				{
					t100 = R([vbslq_u32(t102[0], t15[0], t100[0])]);
				}
				let t104: R<1> = R([vmlaq_u32(vdupq_n_u32(x26.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(32u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(40u32))]);
				let t105 = words1(t104);
				stj_u32(t96, t100, |j| (x17 as *mut u8).add(t105[j] as usize * 1));
			}
		}
		x24 = R([vaddq_u32(x24[0], x28_4[0])]);
		x25 = x25.wrapping_add(x10);
	}
}

/// `wv_px_first`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9fcdefd018c5856(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) -> R<1> {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x7 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x6 <= x3 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2: R<1>;
		let t3 = bits(&t0);
		if t3.count_ones() <= 2 {
			let mut t4 = [0u32; 16];
			let mut t5 = t3;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = i15fcd1a59d87bbe6(l, lid0, splat(u32::MAX), x0, x6);
				t4[j] = t6;
			}
			t2 = core::mem::transmute::<[u32; 16], R<1>>(t4);
		} else {
			let t7 = i15fcd1a59d87bbe6(l, lid0, t0, x0, x6);
			t2 = splat(t7);
		}
		let t8: R<1>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<1>, [u32; 16]>(t2);
			let mut t11 = [0u32; 16];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ib46858e26e0899ab(l, lid0, splat(u32::MAX), x0, t10[j]);
				t11[j] = t13;
			}
			t8 = core::mem::transmute::<[u32; 16], R<1>>(t11);
		} else {
			let t14 = splat64(x0 as usize as u64);
			t8 = i8b008846a4031683(l, lid0, t0, t14, t2);
		}
		let t15 = splat(24u32);
		let t16: R<1> = R([vaddq_u32(t8[0], t15[0])]);
		let t17 = ix_on(t0, t16);
		x7 = ld_u32(x0 as *const u8, t17, 1);
		x8 = 1u32;
		let mut t18 = t0;
		loop {
			let t19 = splat(x8);
			let t20: R<1> = R([vcltq_u32(t19[0], x7[0])]);
			let mut t21: bool = x6 < x3;
			if !t21 {
				t21 = x8 < x4;
			}
			let t22 = splat(if t21 { u32::MAX } else { 0 });
			let t23: R<1> = R([vandq_u32(t20[0], t22[0])]);
			t18 = R([vandq_u32(t18[0], t23[0])]);
			if !any(&t18) { break; }
			let t24: R<1>;
			let t25 = bits(&t18);
			if t25.count_ones() <= 2 {
				let mut t26 = [0u32; 16];
				let mut t27 = t25;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = iba86900cb11503f5(l, lid0, splat(u32::MAX), x0, x1, x2, x6, x8);
					t26[j] = vgetq_lane_u32::<0>(t28[0]);
				}
				t24 = core::mem::transmute::<[u32; 16], R<1>>(t26);
			} else {
				t24 = iba86900cb11503f5(l, lid0, t18, x0, x1, x2, x6, x8);
			}
			let t29 = splat(x5);
			let t30: R<1> = R([vceqq_u32(t24[0], t29[0])]);
			let t31: R<1> = R([vandq_u32(t18[0], t30[0])]);
			{
				let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t31[0], t32[0], res[0])]);
				live = R([vbicq_u32(live[0], t31[0])]);
			}
			let t33: R<1> = R([vandq_u32(t18[0], live[0])]);
			let t34 = x8;
			x8 = x8.wrapping_add(1u32);
			t18 = R([vandq_u32(t18[0], live[0])]);
		}
		let t35: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t36 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t37 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t37[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `runs_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida10d64194e4ab8c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t2 = splat(472u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = x0 + cat_w(t4, Z1);
	x3 = lda_u64(t5, live);
	let t6 = splat(376u32);
	let t7: R<1> = R([vaddq_u32(t6[0], x2[0])]);
	let t8: R<1> = R([t7[0]]);
	let t9 = x0 + cat_w(t8, Z1);
	let t10 = lda_u8(t9, live);
	let t11 = Z1;
	let t12: R<1> = R([vcneq_u32(t10[0], t11[0])]);
	let mut t13 = Z2;
	let t14: R<1> = R([vandq_u32(live[0], t12[0])]);
	let t15: R<1> = R([vbicq_u32(live[0], t12[0])]);
	{
		let t16: R<1> = R([vmulq_u32(t0[0], x1[0])]);
		let t17: R<1> = R([t16[0]]);
		let t18 = x3 + cat_w(t17, Z1);
		let t19 = x0 + t18;
		let t20 = lda_u64(t19, t14);
		t13 = R(core::array::from_fn(|r| vbslq_u32(t14[0], t20[r], t13[r])));
	}
	{
		let t21 = splat(4u32);
		let t22: R<1> = R([vmulq_u32(t21[0], x1[0])]);
		let t23: R<1> = R([t22[0]]);
		let t24 = x3 + cat_w(t23, Z1);
		let t25 = x0 + t24;
		let t26 = lda_u32(t25, t15);
		let t27 = sx64(t26);
		t13 = R(core::array::from_fn(|r| vbslq_u32(t15[0], t27[r], t13[r])));
	}
	res = t13;
	return res;
}

/// `ft_at`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida1ddee9d697f8f3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i50f14941f585e4f8(l, lid0, live, x0);
	res = 384u32.wrapping_add(4u32.wrapping_mul(t0.wrapping_mul(x1).wrapping_add(x2)));
	return res;
}

/// `wv_seeds`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida2fd85f5e9bcda1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: u32) -> u32 {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x5 = (x2.wrapping_add(352usize) as *const u32).read_unaligned();
	let mut t0: bool = x4 != 3u32;
	if t0 {
		t0 = x5 != 0u32;
	}
	let mut t1: bool = t0;
	if t1 {
		t1 = (x2.wrapping_add(356usize) as *const u32).read_unaligned() != 0u32;
	}
	if t1 {
		res = 0u32;
		return res;
	}
	if ((x4) == (0u32)) {
		let t2 = iedeb8262966b3b5c(l, lid0, live, x1);
		res = (x0.wrapping_add(500usize) as *const u32).read_unaligned().wrapping_mul(t2);
		return res;
	}
	if ((x4) == (1u32)) {
		res = (x0.wrapping_add(512usize) as *const u32).read_unaligned();
		return res;
	}
	let mut t3: bool = x4 == 2u32;
	if t3 {
		t3 = x5 >= 2u32;
	}
	let mut t4: bool = t3;
	if t4 {
		t4 = (x2.wrapping_add(364usize) as *const u32).read_unaligned() != 2u32;
	}
	if t4 {
		let t5 = i59cd80ad08d379e9(l, lid0, live, x0, x2);
		res = (x0.wrapping_add(536usize) as *const u32).read_unaligned().wrapping_sub(t5);
		return res;
	}
	if ((x4) == (2u32)) {
		let t6 = i59cd80ad08d379e9(l, lid0, live, x0, x2);
		res = (x0.wrapping_add(520usize) as *const u32).read_unaligned().wrapping_sub(t6);
		return res;
	}
	let mut t7: bool = x4 == 4u32;
	if t7 {
		t7 = (x2.wrapping_add(364usize) as *const u32).read_unaligned() == 0u32;
	}
	if t7 {
		res = 0u32;
		return res;
	}
	if ((x5) != (0u32)) {
		res = (x0.wrapping_add(528usize) as *const u32).read_unaligned().wrapping_mul((x3.wrapping_add(320usize) as *const u32).read_unaligned());
		return res;
	}
	let t8 = i95883d5f5c3defea(l, lid0, live, x2);
	res = (x0.wrapping_add(528usize) as *const u32).read_unaligned().wrapping_mul(t8);
	return res;
}

/// `stats_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida8f1d9d1900b599(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8) -> [[u8; 112]; 16] {
	let mut x2 = [[0u8; 112]; 16];
	let mut x4: u32 = 0;
	let mut x3 = Z1;
	let mut live = k;
	let mut res: [[u8; 112]; 16] = [[0u8; 112]; 16];
	if !any(&live) { return res; }
	x3 = i19ec44f86206fddd(l, lid0, live, x0b, x0i);
	let t0 = i6825ba5f5acbf1d5(l, lid0, live, x0b, x0i, x1);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(72)), ((x2.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *mut u8, 72); } }
	let t2 = i5d1e6755a9f85b05(l, lid0, live, x1);
	let t3 = splat(t2);
	let t4 = iota(0u32);
	let t5 = words1(t4);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u8).add(t5[j] as usize * 112));
	let t6 = ib8f6ffb1bfcd4b89(l, lid0, live, x1);
	let t7 = splat(t6);
	let t8 = words1(t4);
	stj_u32(live, t7, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u8).add(t8[j] as usize * 112));
	let t9 = i5f24ed675e925d7d(l, lid0, live, x1);
	let t10 = splat(t9);
	let t11 = words1(t4);
	stj_u32(live, t10, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u8).add(t11[j] as usize * 112));
	let t12 = words1(t4);
	stj_u32(live, x3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u8).add(t12[j] as usize * 112));
	let t13 = splat(6u32);
	let t14 = words1(t4);
	stj_u32(live, t13, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u8).add(t14[j] as usize * 112));
	let t15 = splat(2u32);
	let t16 = words1(t4);
	stj_u32(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u8).add(t16[j] as usize * 112));
	x4 = 0u32;
	loop {
		if !(x4 < 3u32) { break; }
		let t17: R<1>;
		if ((x4) == (0u32)) {
			t17 = i6e17e9c1d8cb93cb(l, lid0, live, (x2.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize), 0u32);
		} else {
			let t18 = ix_on(live, t4);
			let t19 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u8, t18, 112);
			let t20 = splat64(x1 as usize as u64);
			t17 = i3f17f166ad8bc938(l, lid0, live, t20, t19);
		}
		let t21 = splat(1024u32);
		let t22: R<1> = R([vaddq_u32(t17[0], t21[0])]);
		let t23 = splat(1u32);
		let t24: R<1> = R([vsubq_u32(t22[0], t23[0])]);
		let t25: R<1> = R([vshlq_u32(t24[0], vdupq_n_s32(-10))]);
		let t26 = words1(t4);
		stj_u32(live, t25, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t26[j] as usize * 112));
		let t27 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	for j in 0..16 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *const [u8; 112]).read_unaligned(); } }
	return res;
}

/// `ukl_min`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idac1e0f63776b4cc(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vcltq_u32(x0[0], x1[0])]);
	let mut t1 = Z1;
	let t2: R<1> = R([vandq_u32(live[0], t0[0])]);
	let t3: R<1> = R([vbicq_u32(live[0], t0[0])]);
	{
		t1 = R([vbslq_u32(t2[0], x0[0], t1[0])]);
	}
	{
		t1 = R([vbslq_u32(t3[0], x1[0], t1[0])]);
	}
	res = t1;
	return res;
}

/// `delta_net_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idac570ee56380efb(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9] = [Z1; 4];
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x1i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t2, 200);
		let t4 = splat(x4);
		let t5: R<1> = R([vcltq_u32(t4[0], t3[0])]);
		t0 = R([vandq_u32(t0[0], t5[0])]);
		if !any(&t0) { break; }
		let t6 = splat(x4);
		let t7 = if6376ba454eaeba6(l, lid0, t0, x1b, x1i, x2, t6);
		let t8: R<2>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
			let t11 = core::mem::transmute::<R<2>, [u32; 32]>(t7);
			let mut t12 = [0u32; 32];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t10[16 + j] as u64) << 32 | t10[j] as u64, (t11[16 + j] as u64) << 32 | t11[j] as u64);
				let t15: u64 = t14;
				t12[j] = t15 as u32;
				t12[16 + j] = (t15 >> 32) as u32;
			}
			t8 = core::mem::transmute::<[u32; 32], R<2>>(t12);
		} else {
			let t16 = splat64(0u64);
			t8 = i9746db4fcee249a6(l, lid0, t0, t16, 0u32, x3, t7);
		}
		x3 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t8[r], x3[r])));
		let t17: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t18 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t19 = splat64(0u64);
	let t20 = splat64(24301u64);
	x3 = i9746db4fcee249a6(l, lid0, live, t19, 0u32, x3, t20);
	let t21 = iota(x0i);
	let t22 = ix_on(live, t21);
	let t23 = ld_u64(x0b as *const u8, t22, 80);
	x5 = i57147dbb4485bbdb(l, lid0, live, t23);
	let t24 = addrs_w(x5, live);
	let t25 = ix_on(live, t21);
	let t26 = ld_u64(x0b as *const u8, t25, 80);
	let t27 = t26 + splat64(632u64);
	x6 = lda_u32(t27, live);
	let t28: R<1> = R([x3[0]]);
	x7 = R([vandq_u32(t28[0], x6[0])]);
	let mut t29 = live;
	loop {
		let t30 = splat(if true { u32::MAX } else { 0 });
		t29 = R([vandq_u32(t29[0], t30[0])]);
		if !any(&t29) { break; }
		let t31: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t32: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t33 = cat_w(t31, t32);
		let t34 = x5 + t33;
		let t35: R<1>;
		let t36 = bits(&t29);
		if t36.count_ones() <= 2 {
			let t37 = core::mem::transmute::<R<2>, [u32; 32]>(t34);
			let mut t38 = [0u32; 16];
			let mut t39 = t36;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t37[16 + j] as u64) << 32 | t37[j] as u64) as u64 as usize as *const u8);
				t38[j] = t40;
			}
			t35 = core::mem::transmute::<[u32; 16], R<1>>(t38);
		} else {
			t35 = i37864869d0862691(l, lid0, t29, t34);
		}
		x8 = t35;
		let t41 = Z1;
		let t42: R<1> = R([vceqq_u32(x8[0], t41[0])]);
		let t43: R<1> = R([vandq_u32(t29[0], t42[0])]);
		{
			let t44 = splat(0i32 as u32);
			res = R([vbslq_u32(t43[0], t44[0], res[0])]);
			live = R([vbicq_u32(live[0], t43[0])]);
		}
		let t45: R<1> = R([vandq_u32(t29[0], live[0])]);
		if any(&t45) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t46 = t45;
			loop {
				let t47 = iota(x1i);
				let t48 = ix_on(t46, t47);
				let t49 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t48, 200);
				let t50 = splat(x10);
				let t51: R<1> = R([vcltq_u32(t50[0], t49[0])]);
				let t52: R<1> = R([vandq_u32(t51[0], x9[0])]);
				t46 = R([vandq_u32(t46[0], t52[0])]);
				if !any(&t46) { break; }
				let t53 = ix_on(t46, t21);
				let t54 = ld_u64(x0b as *const u8, t53, 80);
				let t55 = splat(1u32);
				let t56: R<1> = R([vsubq_u32(x8[0], t55[0])]);
				let t57: R<2>;
				let t58 = bits(&t46);
				if t58.count_ones() <= 2 {
					let t59 = core::mem::transmute::<R<2>, [u32; 32]>(t54);
					let t60 = core::mem::transmute::<R<1>, [u32; 16]>(t56);
					let mut t61 = [0u32; 32];
					let mut t62 = t58;
					while t62 != 0 {
						let j = t62.trailing_zeros() as usize;
						t62 &= t62 - 1;
						let t63 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t59[16 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t60[j], x10);
						let t64: u64 = t63 as u64;
						t61[j] = t64 as u32;
						t61[16 + j] = (t64 >> 32) as u32;
					}
					t57 = core::mem::transmute::<[u32; 32], R<2>>(t61);
				} else {
					let t65 = splat(x10);
					t57 = ida10d64194e4ab8c(l, lid0, t46, t54, t56, t65);
				}
				let t66 = splat(x10);
				let t67 = if6376ba454eaeba6(l, lid0, t46, x1b, x1i, x2, t66);
				let t68 = eq64(t57, t67);
				x9 = R([vbslq_u32(t46[0], t68[0], x9[0])]);
				let t69: R<1> = R([vandq_u32(t46[0], live[0])]);
				let t70 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t71: R<1> = R([vandq_u32(t45[0], x9[0])]);
			if any(&t71) {
				let t72 = ix_on(t71, t21);
				let t73 = ld_u64(x0b as *const u8, t72, 80);
				let t74: R<1>;
				let t75 = bits(&t71);
				if t75.count_ones() <= 2 {
					let t76 = core::mem::transmute::<R<2>, [u32; 32]>(t73);
					let t77 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
					let mut t78 = [0u32; 16];
					let mut t79 = t75;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i97e47de068cd17ae(l, lid0, splat(u32::MAX), ((t76[16 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8, t77[j]);
						t78[j] = t80 as u32;
					}
					t74 = core::mem::transmute::<[u32; 16], R<1>>(t78);
				} else {
					t74 = icf1759c879d72208(l, lid0, t71, t73, x7);
				}
				res = R([vbslq_u32(t71[0], t74[0], res[0])]);
				live = R([vbicq_u32(live[0], t71[0])]);
			}
		}
		let t81: R<1> = R([vandq_u32(t29[0], live[0])]);
		let t82 = splat(1u32);
		let t83: R<1> = R([vaddq_u32(x7[0], t82[0])]);
		x7 = R([vandq_u32(t83[0], x6[0])]);
		t29 = R([vandq_u32(t29[0], live[0])]);
	}
	res
}

/// `member_kills`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idade35b8ede3e46d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<1>) -> R<1> {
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
	if any(&t5) {
		let t7 = idac570ee56380efb(l, lid0, t5, x0b, x0i, x1b, x1i, x3);
		let t8 = splat(0i32 as u32);
		let t9: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t7[0]), vreinterpretq_s32_u32(t8[0]))]);
		let t10: R<1> = R([vshrq_n_u32::<31>(t9[0])]);
		t4 = R([vbslq_u32(t5[0], t10[0], t4[0])]);
	}
	if any(&t6) {
		let t11 = i55db01af5e119f11(l, lid0, t6, x0b, x0i, x2, x3);
		let t12: R<1> = R([vshrq_n_u32::<31>(t11[0])]);
		t4 = R([vbslq_u32(t6[0], t12[0], t4[0])]);
	}
	res = R([vtstq_u32(t4[0], t4[0])]);
	return res;
}

/// `shape_ix_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idaf11e0ce7804221(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	let t1: R<1> = R([vmulq_u32(x1[0], t0[0])]);
	let t2 = splat(64u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4 = splat(4u32);
	let t5: R<1> = R([vaddq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([t5[0]]);
	let t7 = x0 + cat_w(t6, Z1);
	res = lda_u32(t7, live);
	return res;
}

/// `runs_len`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb16c44b2d552bb4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x1 = (x0.wrapping_add(336usize) as *const u32).read_unaligned();
	x2 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	let t0: u32;
	if ((x1) < (x2)) {
		t0 = x1;
	} else {
		t0 = x2;
	}
	res = t0;
	return res;
}


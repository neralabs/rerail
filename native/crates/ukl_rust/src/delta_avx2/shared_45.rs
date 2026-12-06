//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_proposed`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id38850bd0c10e704(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<2>, x4: R<1>) -> R<1> {
	let mut x13 = [[0u8; 208]; 8];
	let mut x8: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x11, mut x12, mut x14] = [Z1; 8];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 120);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x2);
	x5 = id5731f759ce68c43(l, lid0, live, t2, t5);
	let t6 = ix_on(live, t0);
	let t7 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t6, 120);
	x6 = i4e7f85ed6c92bde8(l, lid0, live, t7, x2);
	let t8 = Z1;
	x7 = t8;
	let t9 = ix_on(live, t0);
	let t10 = ld_u64(x0b as *const u8, t9, 120);
	let t11 = ix_on(live, t0);
	let t12 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t11, 120);
	let t13 = ix_on(live, t0);
	let t14 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 120);
	let t15 = ix_on(live, t0);
	let t16 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t15, 120);
	let t17 = ix_on(live, t0);
	let t18 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t17, 120);
	let t19 = ix_on(live, t0);
	let t20 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t19, 120);
	let t21 = iad5df55d7c5124bd(l, lid0, live, t20, x1);
	let t22 = splat(4294967295u32);
	let t23 = i1a56240d19f65836(l, lid0, live, t10, t12, t14, t16, t18, x0b.wrapping_add(40u64 as usize), x0i, t21, t22, t8, t8, t8, t22);
	let t24 = ix_on(live, t0);
	let t25 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t24, 120);
	let t26 = ix_on(live, t0);
	let t27 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t26, 120);
	let t28 = ix_on(live, t0);
	let t29 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t28, 120);
	let t30 = splat(2u32);
	let t31 = i5eb6b67aede8ef98(l, lid0, live, t27, t29, t30);
	let t32: R<1> = R([t31[0]]);
	let t33 = t25 + cat_w(t32, Z1);
	let t34 = lda_u32(t33, live);
	x9 = i4761ca19c80b7dfd(l, lid0, live, t23.as_ptr() as *const u8, 0u32, x5, x6, t34);
	let t35: R<1> = R([vceqq_u32(x9[0], t22[0])]);
	let t36: R<1> = R([vandq_u32(live[0], t35[0])]);
	{
		res = R([vbslq_u32(t36[0], t8[0], res[0])]);
		live = R([vbicq_u32(live[0], t36[0])]);
	}
	if any(&live) {
		let t37 = splat(4u32);
		x10 = R([vceqq_u32(x6[0], t37[0])]);
		let t38 = ix_on(live, t0);
		let t39 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t38, 120);
		let t40: R<1>;
		let t41 = bits(&live);
		if t41.count_ones() <= 2 {
			let t42 = core::mem::transmute::<R<2>, [u32; 16]>(t39);
			let t43 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
			let mut t44 = [0u32; 8];
			let mut t45 = t41;
			while t45 != 0 {
				let j = t45.trailing_zeros() as usize;
				t45 &= t45 - 1;
				let t46 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t42[8 + j] as u64) << 32 | t42[j] as u64) as usize as *const u8, t43[j], 2u32);
				t44[j] = t46;
			}
			t40 = core::mem::transmute::<[u32; 8], R<1>>(t44);
		} else {
			t40 = i5fc9e3d704c246fd(l, lid0, live, t39, x5, 2u32);
		}
		x11 = t40;
		let t47: R<1> = R([vceqq_u32(x11[0], t22[0])]);
		let t48: R<1> = R([vandq_u32(x10[0], t47[0])]);
		let t49: R<1> = R([vandq_u32(live[0], t48[0])]);
		{
			res = R([vbslq_u32(t49[0], t8[0], res[0])]);
			live = R([vbicq_u32(live[0], t49[0])]);
		}
		if any(&live) {
			let mut t50 = Z1;
			let t51: R<1> = R([vandq_u32(live[0], x10[0])]);
			let t52: R<1> = R([vbicq_u32(live[0], x10[0])]);
			if any(&t51) {
				let t53 = ix_on(t51, t0);
				let t54 = ld_u64(x0b as *const u8, t53, 120);
				let t55: R<1>;
				let t56 = bits(&t51);
				if t56.count_ones() <= 2 {
					let t57 = core::mem::transmute::<R<2>, [u32; 16]>(t54);
					let t58 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
					let mut t59 = [0u32; 8];
					let mut t60 = t56;
					while t60 != 0 {
						let j = t60.trailing_zeros() as usize;
						t60 &= t60 - 1;
						let t61 = i9301eb663a8d2ccb(l, lid0, splat(u32::MAX), ((t57[8 + j] as u64) << 32 | t57[j] as u64) as usize as *const u8, t58[j]);
						t59[j] = vgetq_lane_u32::<0>(t61[0]);
					}
					t55 = core::mem::transmute::<[u32; 8], R<1>>(t59);
				} else {
					t55 = ia931b8b27c609d86(l, lid0, t51, t54, x11);
				}
				t50 = R([vbslq_u32(t51[0], t55[0], t50[0])]);
			}
			{
				t50 = R([vbslq_u32(t52[0], t8[0], t50[0])]);
			}
			x12 = t50;
			let t62 = if2f26bad4bb1bb4f(l, lid0, live, t23.as_ptr() as *const u8, 0u32, x2, x5, x9);
			let t63 = core::mem::transmute::<R<1>, [u32; 8]>(live);
			for j in 0..8 { if t63[j] != 0 { core::ptr::copy(((t62.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
			x14 = idbb6018b887d2e5d(l, lid0, live, x13.as_mut_ptr() as *const u8, 0u32);
			let mut t64 = live;
			loop {
				let t65: R<1> = R([vcneq_u32(x14[0], t22[0])]);
				t64 = R([vandq_u32(t64[0], t65[0])]);
				if !any(&t64) { break; }
				let mut t66 = Z1;
				let t67: R<1> = R([vandq_u32(t64[0], x10[0])]);
				let mut t68: R<1> = x10;
				if any(&t67) {
					let t69: R<1> = R([vcgeq_u32(x14[0], x12[0])]);
					let t70: R<1> = R([vbicq_u32(t67[0], t69[0])]);
					let mut t71: R<1> = t69;
					if any(&t70) {
						let t72 = ix_on(t70, t0);
						let t73 = ld_u64(x0b as *const u8, t72, 120);
						let t74 = i528d0ba5eb22eeb9(l, lid0, t70, t73, x11, x14);
						let t75: R<1> = R([vmvnq_u32(t74[0])]);
						t71 = R([vbslq_u32(t70[0], t75[0], t71[0])]);
					}
					t68 = R([vbslq_u32(t67[0], t71[0], t68[0])]);
				}
				let t76: R<1> = R([vandq_u32(t64[0], t68[0])]);
				if any(&t76) {
					t66 = R([vorrq_u32(t66[0], t76[0])]);
				}
				let t77: R<1> = R([vbicq_u32(vandq_u32(t64[0], live[0]), t66[0])]);
				if any(&t77) {
					let t78 = id0844bb25f5de140(l, lid0, t77, t23.as_ptr() as *const u8, 0u32, x2, x5, x9, x14);
					let t79: R<1> = R([vmvnq_u32(t78[0])]);
					let t80: R<1> = R([vandq_u32(t77[0], t79[0])]);
					if any(&t80) {
						t66 = R([vorrq_u32(t66[0], t80[0])]);
					}
					let t81: R<1> = R([vbicq_u32(vandq_u32(t77[0], live[0]), t66[0])]);
					if any(&t81) {
						let t82 = ix_on(t81, t0);
						let t83 = ld_u64(x0b as *const u8, t82, 120);
						let t84 = ix_on(t81, t0);
						let t85 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t84, 120);
						let t86 = ix_on(t81, t0);
						let t87 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t86, 120);
						let t88 = ix_on(t81, t0);
						let t89 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t88, 120);
						let t90 = ix_on(t81, t0);
						let t91 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t90, 120);
						let t92 = ix_on(t81, t0);
						let t93 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t92, 120);
						let t94: R<1>;
						let t95 = bits(&t81);
						if t95.count_ones() <= 2 {
							let t96 = core::mem::transmute::<R<2>, [u32; 16]>(t93);
							let t97 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
							let mut t98 = [0u32; 8];
							let mut t99 = t95;
							while t99 != 0 {
								let j = t99.trailing_zeros() as usize;
								t99 &= t99 - 1;
								let t100 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), ((t96[8 + j] as u64) << 32 | t96[j] as u64) as usize as *const u8, t97[j]);
								t98[j] = t100;
							}
							t94 = core::mem::transmute::<[u32; 8], R<1>>(t98);
						} else {
							t94 = iad5df55d7c5124bd(l, lid0, t81, t93, x1);
						}
						let t101 = i1a56240d19f65836(l, lid0, t81, t83, t85, t87, t89, t91, x0b.wrapping_add(40u64 as usize), x0i, t22, x2, x5, x9, x14, t94);
						let t102: R<1> = R([vaddq_u32(x4[0], x7[0])]);
						let t103 = i7766463478d1718b(l, lid0, t81, t101.as_ptr() as *const u8, 0u32, x1, 0i32 != 0, x3, t102);
						let t104: R<1> = R([vaddq_u32(x7[0], t103[0])]);
						x7 = R([vbslq_u32(t81[0], t104[0], x7[0])]);
					}
				}
				let t105: R<1> = R([vandq_u32(t64[0], live[0])]);
				let t106 = idbb6018b887d2e5d(l, lid0, t105, x13.as_mut_ptr() as *const u8, 0u32);
				x14 = R([vbslq_u32(t105[0], t106[0], x14[0])]);
			}
			res = R([vbslq_u32(live[0], x7[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wave_filter_count_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3a3161e371d5c0e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ia59ce21165bf5551(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ia59ce21165bf5551(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_counts`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3ace252f9b26bff(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>, x4: u32) -> R<1> {
	let mut x5 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x5 = iaf62aad86f02f2ab(l, lid0, live, x0, x1, x2, x3, x4);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x5[0], t0[0])]);
	let t2: R<1> = R([vbicq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4: R<1>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let t6 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t7 = [0u32; 8];
			let mut t8 = t5;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x2, t6[j], 0u32);
				t7[j] = t9;
			}
			t4 = core::mem::transmute::<[u32; 8], R<1>>(t7);
		} else {
			let t10 = splat64(x2 as usize as u64);
			let t11 = Z1;
			t4 = i5eb6b67aede8ef98(l, lid0, t2, t10, x3, t11);
		}
		let t12 = ix_on(t2, t4);
		let t13 = ld_u32(x2 as *const u8, t12, 1);
		let t14: R<1>;
		let t15 = bits(&t2);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
			let mut t17 = [0u32; 8];
			let mut t18 = t15;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i6c26bb9a131a7cc4(l, lid0, splat(u32::MAX), x0, t16[j], x4);
				t17[j] = t19;
			}
			t14 = core::mem::transmute::<[u32; 8], R<1>>(t17);
		} else {
			let t20 = splat64(x0 as usize as u64);
			let t21 = splat(x4);
			t14 = ibc0c30cbf3bd0e8e(l, lid0, t2, t20, t13, t21);
		}
		let t22: R<1>;
		let t23 = bits(&t2);
		if t23.count_ones() <= 2 {
			let t24 = core::mem::transmute::<R<1>, [u32; 8]>(t14);
			let mut t25 = [0u32; 8];
			let mut t26 = t23;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = if0ed75b927b07bcc(l, lid0, splat(u32::MAX), x0, t24[j]);
				t25[j] = if t27 { u32::MAX } else { 0 };
			}
			t22 = core::mem::transmute::<[u32; 8], R<1>>(t25);
		} else {
			let t28 = splat64(x0 as usize as u64);
			t22 = ie8d2e14df6c802c5(l, lid0, t2, t28, t14);
		}
		let t29: R<1> = R([vmvnq_u32(t22[0])]);
		t3 = R([vbslq_u32(t2[0], t29[0], t3[0])]);
	}
	let t30: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		res = R([vbslq_u32(t30[0], t0[0], res[0])]);
		live = R([vbicq_u32(live[0], t30[0])]);
	}
	if any(&live) {
		let t31: R<1>;
		let t32 = bits(&live);
		if t32.count_ones() <= 2 {
			let t33 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
			let mut t34 = [0u32; 8];
			let mut t35 = t32;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				let t36 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t33[j], 7u32);
				t34[j] = t36;
			}
			t31 = core::mem::transmute::<[u32; 8], R<1>>(t34);
		} else {
			let t37 = splat64(x1 as usize as u64);
			t31 = i5fc9e3d704c246fd(l, lid0, live, t37, x5, 7u32);
		}
		res = R([vbslq_u32(live[0], t31[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `po_bound`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3b030a68b80bf33(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>) -> R<1> {
	let mut x5: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x6, mut x10] = [Z1; 3];
	let [mut x7, mut x11] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t1, 128);
	let t3 = Z1;
	let t4: R<1> = R([vcneq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t5) {
		let t6 = ix_on(t5, t0);
		let t7 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t6, 128);
		let t8 = ix_on(t5, t0);
		let t9 = ld_u64(x1b.wrapping_add(32u64 as usize) as *const u8, t8, 128);
		let t10 = splat64(((-1i32) as i64) as u64);
		let t11 = splat64(((-1i32) as i64) as u64);
		x4 = ie8e949bf2fc88d66(l, lid0, t5, x0, t7, t9, t10, t11);
		x5 = 0u32;
		let mut t12 = t5;
		loop {
			let t13 = splat(x5);
			let t14: R<1> = R([vcltq_u32(t13[0], x4[0])]);
			t12 = R([vandq_u32(t12[0], t14[0])]);
			if !any(&t12) { break; }
			let t15 = ix_on(t12, t0);
			let t16 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t15, 128);
			let t17 = ix_on(t12, t0);
			let t18 = ld_u64(x1b.wrapping_add(32u64 as usize) as *const u8, t17, 128);
			let t19 = splat64(((-1i32) as i64) as u64);
			let t20 = splat64(((-1i32) as i64) as u64);
			let t21 = splat64((x5 as i64) as u64);
			x6 = i8879e90130c64060(l, lid0, t12, x0, t16, t18, t19, t20, t21);
			let t22 = splat(4294967295u32);
			let t23: R<1> = R([vcneq_u32(x6[0], t22[0])]);
			let t24: R<1> = R([vandq_u32(t12[0], t23[0])]);
			let mut t25: R<1> = t23;
			if any(&t24) {
				let t26 = ix_on(t24, t0);
				let t27 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t26, 128);
				let t28 = cat_w(lo(x6), Z1);
				let t29 = i3fa33d6c9ecdfd8b(l, lid0, t24, x0, t27, t28, &mut x7);
				let t30 = splat(1u32);
				let t31: R<1> = R([vceqq_u32(t29[0], t30[0])]);
				t25 = R([vbslq_u32(t24[0], t31[0], t25[0])]);
			}
			let t32 = eq64(x7, x2);
			let t33: R<1> = R([vandq_u32(t25[0], t32[0])]);
			let t34: R<1> = R([vandq_u32(t12[0], t33[0])]);
			{
				let t35 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t34[0], t35[0], res[0])]);
				live = R([vbicq_u32(live[0], t34[0])]);
			}
			let t36: R<1> = R([vandq_u32(t12[0], live[0])]);
			let t37 = x5;
			x5 = x5.wrapping_add(1u32);
			t12 = R([vandq_u32(t12[0], live[0])]);
		}
	}
	if any(&live) {
		x8 = 0u32;
		let mut t38 = live;
		loop {
			let t39 = ix_on(t38, t0);
			let t40 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t39, 128);
			let t41 = splat(x8);
			let t42: R<1> = R([vcltq_u32(t41[0], t40[0])]);
			t38 = R([vandq_u32(t38[0], t42[0])]);
			if !any(&t38) { break; }
			let mut t43 = Z1;
			let t44 = shr64(x3, (x8 as u64) as u32);
			let t45 = splat(1u32);
			let t46: R<1> = R([vandq_u32(t44[0], t45[0])]);
			let t47 = eq64(cat_w(t46, Z1), splat64(0u64));
			let t48: R<1> = R([vandq_u32(t38[0], t47[0])]);
			if any(&t48) {
				t43 = R([vorrq_u32(t43[0], t48[0])]);
			}
			let t49: R<1> = R([vbicq_u32(vandq_u32(t38[0], live[0]), t43[0])]);
			if any(&t49) {
				x9 = 0u32;
				let t50 = splat(x8);
				x10 = i50a1c6a7b32e20e0(l, lid0, t49, x0, x1b, x1i, t50);
				let mut t51 = t49;
				loop {
					let t52 = splat(x9);
					let t53: R<1> = R([vcltq_u32(t52[0], x10[0])]);
					t51 = R([vandq_u32(t51[0], t53[0])]);
					if !any(&t51) { break; }
					let t54 = splat(x8);
					let t55 = ic05e381b7a70dbf5(l, lid0, t51, x0, x1b, x1i, t54, x9, &mut x11);
					let t56: R<1> = R([vceqq_u32(t55[0], t45[0])]);
					let t57 = eq64(x11, x2);
					let t58: R<1> = R([vandq_u32(t56[0], t57[0])]);
					let t59: R<1> = R([vandq_u32(t51[0], t58[0])]);
					{
						let t60 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t59[0], t60[0], res[0])]);
						live = R([vbicq_u32(live[0], t59[0])]);
					}
					let t61: R<1> = R([vandq_u32(t51[0], live[0])]);
					let t62 = x9;
					x9 = x9.wrapping_add(1u32);
					t51 = R([vandq_u32(t51[0], live[0])]);
				}
			}
			let t63: R<1> = R([vandq_u32(t38[0], live[0])]);
			let t64 = x8;
			x8 = x8.wrapping_add(1u32);
			t38 = R([vandq_u32(t38[0], live[0])]);
		}
		if any(&live) {
			let t65 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t65[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wv_end`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3e8059377554d53(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>, x4: u32, x5: u32) -> R<1> {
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
	x7 = ibc0c30cbf3bd0e8e(l, lid0, live, t4, x6, t5);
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
			let t14 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
			let mut t15 = [0u32; 8];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = ic848a1b9e59e9e96(l, lid0, splat(u32::MAX), x0, t14[j]);
				t15[j] = t17;
			}
			t12 = core::mem::transmute::<[u32; 8], R<1>>(t15);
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
				let t26 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t27 = [0u32; 8];
				let mut t28 = t25;
				while t28 != 0 {
					let j = t28.trailing_zeros() as usize;
					t28 &= t28 - 1;
					let t29 = if14f6669d904bb9c(l, lid0, splat(u32::MAX), x0, t26[j]);
					t27[j] = t29;
				}
				t24 = core::mem::transmute::<[u32; 8], R<1>>(t27);
			} else {
				t24 = icd90e39e546fe129(l, lid0, live, x0, x6);
			}
			let t30: R<1> = R([vceqq_u32(t24[0], t1[0])]);
			let t31: R<1> = R([vandq_u32(live[0], t30[0])]);
			if any(&t31) {
				let t32: R<1>;
				let t33 = bits(&t31);
				if t33.count_ones() <= 2 {
					let t34 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let mut t35 = [0u32; 8];
					let mut t36 = t33;
					while t36 != 0 {
						let j = t36.trailing_zeros() as usize;
						t36 &= t36 - 1;
						let t37 = iee1d838fefbc5380(l, lid0, splat(u32::MAX), x0, t34[j]);
						t35[j] = t37;
					}
					t32 = core::mem::transmute::<[u32; 8], R<1>>(t35);
				} else {
					let t38 = splat64(x0 as usize as u64);
					t32 = i3efa102eeb2d1d20(l, lid0, t31, t38, x6);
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
					let t46 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
					let mut t47 = [0u32; 8];
					let mut t48 = t45;
					while t48 != 0 {
						let j = t48.trailing_zeros() as usize;
						t48 &= t48 - 1;
						let t49 = i45f0b33370fd0a0b(l, lid0, splat(u32::MAX), x0, t46[j]);
						t47[j] = t49;
					}
					t44 = core::mem::transmute::<[u32; 8], R<1>>(t47);
				} else {
					let t50 = splat64(x0 as usize as u64);
					t44 = i7c06c1558ed043dc(l, lid0, t43, t50, x7);
				}
				let t51: R<1>;
				let t52 = bits(&t43);
				if t52.count_ones() <= 2 {
					let t53 = core::mem::transmute::<R<1>, [u32; 8]>(t44);
					let mut t54 = [0u32; 8];
					let mut t55 = t52;
					while t55 != 0 {
						let j = t55.trailing_zeros() as usize;
						t55 &= t55 - 1;
						let t56 = i0eef5517b0747716(l, lid0, splat(u32::MAX), x1, t53[j]);
						t54[j] = vgetq_lane_u32::<0>(t56[0]);
					}
					t51 = core::mem::transmute::<[u32; 8], R<1>>(t54);
				} else {
					let t57 = splat64(x1 as usize as u64);
					t51 = id5731f759ce68c43(l, lid0, t43, t57, t44);
				}
				x9 = R([vbslq_u32(t43[0], t51[0], x9[0])]);
				let t58: R<1> = R([vceqq_u32(x9[0], t23[0])]);
				let t59: R<1> = R([vbicq_u32(t43[0], t58[0])]);
				let mut t60: R<1> = t58;
				if any(&t59) {
					let t61: R<1>;
					let t62 = bits(&t59);
					if t62.count_ones() <= 2 {
						let t63 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
						let mut t64 = [0u32; 8];
						let mut t65 = t62;
						while t65 != 0 {
							let j = t65.trailing_zeros() as usize;
							t65 &= t65 - 1;
							let t66 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t63[j], 4u32);
							t64[j] = t66;
						}
						t61 = core::mem::transmute::<[u32; 8], R<1>>(t64);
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
						let t74 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
						let mut t75 = [0u32; 8];
						let mut t76 = t73;
						while t76 != 0 {
							let j = t76.trailing_zeros() as usize;
							t76 &= t76 - 1;
							let t77 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t74[j], 4u32);
							t75[j] = t77;
						}
						t72 = core::mem::transmute::<[u32; 8], R<1>>(t75);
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
							let t90 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
							let mut t91 = [0u32; 8];
							let mut t92 = t89;
							while t92 != 0 {
								let j = t92.trailing_zeros() as usize;
								t92 &= t92 - 1;
								let t93 = if0ed75b927b07bcc(l, lid0, splat(u32::MAX), x0, t90[j]);
								t91[j] = if t93 { u32::MAX } else { 0 };
							}
							t88 = core::mem::transmute::<[u32; 8], R<1>>(t91);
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
							let t98 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
							let mut t99 = [0u32; 8];
							let mut t100 = t97;
							while t100 != 0 {
								let j = t100.trailing_zeros() as usize;
								t100 &= t100 - 1;
								let t101 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t98[j], 7u32);
								t99[j] = t101;
							}
							t96 = core::mem::transmute::<[u32; 8], R<1>>(t99);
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
								let t109 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
								let mut t110 = [0u32; 8];
								let mut t111 = t108;
								while t111 != 0 {
									let j = t111.trailing_zeros() as usize;
									t111 &= t111 - 1;
									let t112 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t109[j], 4u32);
									t110[j] = t112;
								}
								t107 = core::mem::transmute::<[u32; 8], R<1>>(t110);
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

/// `rr_text`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3efa93df05beb71(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [[u8; 24]; 8] {
	let mut x2_0: *const u8 = core::ptr::null();
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	x2_0 = 0usize as *const u8;
	let t0 = Z1;
	x2_8 = t0;
	x2_12 = t0;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	x2_0 = (x0 as *const *const u8).read_unaligned();
	x2_8 = ic9547b89660574b4(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), x1);
	x2_12 = ie5f5e6748fa9c4c4(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), x1);
	x2_16 = 0i32 != 0;
	let mut t1 = [[0u8; 24]; 8];
	let t2 = core::mem::transmute::<R<1>, [u32; 8]>(x2_8);
	let t3 = core::mem::transmute::<R<1>, [u32; 8]>(x2_12);
	for j in 0..8 { (t1[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x2_0); (t1[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t2[j]); (t1[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t3[j]); (t1[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t1[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t1[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t1[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `k0_put`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3fd4ead39d0f9ab(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>, x6: R<2>, x7: R<2>) {
	let mut x8 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(144u64 as usize) as *const u8, t1, 152);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t3, 152);
	let t5 = splat(4294967295u32);
	let t6: R<1> = R([vcneq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let t8: R<1> = R([vandq_u32(t7[0], t6[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	if any(&t9) {
		let t10: R<1>;
		let t11 = bits(&t9);
		if t11.count_ones() <= 2 {
			let mut t12 = [0u32; 8];
			let mut t13 = t11;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i4c6ac821d056dfff(l, lid0, splat(u32::MAX), x1);
				t12[j] = t14;
			}
			t10 = core::mem::transmute::<[u32; 8], R<1>>(t12);
		} else {
			let t15 = i4c6ac821d056dfff(l, lid0, t9, x1);
			t10 = splat(t15);
		}
		x8 = t10;
		let t16 = ix_on(t9, t0);
		let t17 = ld_u64(x0b.wrapping_add(72u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t16, 152);
		let t18 = ix_on(t9, t0);
		let t19 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t18, 152);
		let t20 = bits(&t9);
		if t20.count_ones() <= 2 {
			let t21 = core::mem::transmute::<R<2>, [u32; 16]>(t17);
			let t22 = core::mem::transmute::<R<1>, [u32; 8]>(t19);
			let t23 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let mut t24 = t20;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, t22[j], 0u32, ((t23[8 + j] as u64) << 32 | t23[j] as u64) as i64);
			}
		} else {
			let t25 = Z1;
			ieada0311f9031904(l, lid0, t9, t17, t19, t25, x2);
		}
		let t26 = ix_on(t9, t0);
		let t27 = ld_u64(x0b.wrapping_add(72u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t26, 152);
		let t28 = ix_on(t9, t0);
		let t29 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t28, 152);
		let t30 = bits(&t9);
		if t30.count_ones() <= 2 {
			let t31 = core::mem::transmute::<R<2>, [u32; 16]>(t27);
			let t32 = core::mem::transmute::<R<1>, [u32; 8]>(t29);
			let t33 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
			let mut t34 = t30;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t31[8 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8, t32[j], 1u32, ((t33[8 + j] as u64) << 32 | t33[j] as u64) as i64);
			}
		} else {
			let t35 = splat(1u32);
			ieada0311f9031904(l, lid0, t9, t27, t29, t35, x3);
		}
		let t36 = splat(2u32);
		let t37: R<1> = R([vcgtq_u32(x8[0], t36[0])]);
		let t38: R<1> = R([vandq_u32(t37[0], t9[0])]);
		if any(&t38) {
			let t39 = ix_on(t9, t0);
			let t40 = ld_u64(x0b.wrapping_add(72u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t39, 152);
			let t41 = ix_on(t9, t0);
			let t42 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t41, 152);
			let t43 = bits(&t9);
			if t43.count_ones() <= 2 {
				let t44 = core::mem::transmute::<R<2>, [u32; 16]>(t40);
				let t45 = core::mem::transmute::<R<1>, [u32; 8]>(t42);
				let t46 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
				let mut t47 = t43;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t44[8 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j], 2u32, ((t46[8 + j] as u64) << 32 | t46[j] as u64) as i64);
				}
			} else {
				ieada0311f9031904(l, lid0, t9, t40, t42, t36, x4);
			}
		}
		let t48 = splat(3u32);
		let t49: R<1> = R([vcgtq_u32(x8[0], t48[0])]);
		let t50: R<1> = R([vandq_u32(t49[0], t9[0])]);
		if any(&t50) {
			let t51 = ix_on(t9, t0);
			let t52 = ld_u64(x0b.wrapping_add(72u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t51, 152);
			let t53 = ix_on(t9, t0);
			let t54 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t53, 152);
			let t55 = bits(&t9);
			if t55.count_ones() <= 2 {
				let t56 = core::mem::transmute::<R<2>, [u32; 16]>(t52);
				let t57 = core::mem::transmute::<R<1>, [u32; 8]>(t54);
				let t58 = core::mem::transmute::<R<2>, [u32; 16]>(x5);
				let mut t59 = t55;
				while t59 != 0 {
					let j = t59.trailing_zeros() as usize;
					t59 &= t59 - 1;
					ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t56[8 + j] as u64) << 32 | t56[j] as u64) as usize as *const u8, t57[j], 3u32, ((t58[8 + j] as u64) << 32 | t58[j] as u64) as i64);
				}
			} else {
				ieada0311f9031904(l, lid0, t9, t52, t54, t48, x5);
			}
			let t60 = ix_on(t9, t0);
			let t61 = ld_u64(x0b.wrapping_add(72u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t60, 152);
			let t62 = ix_on(t9, t0);
			let t63 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t62, 152);
			let t64 = bits(&t9);
			if t64.count_ones() <= 2 {
				let t65 = core::mem::transmute::<R<2>, [u32; 16]>(t61);
				let t66 = core::mem::transmute::<R<1>, [u32; 8]>(t63);
				let t67 = core::mem::transmute::<R<2>, [u32; 16]>(x6);
				let mut t68 = t64;
				while t68 != 0 {
					let j = t68.trailing_zeros() as usize;
					t68 &= t68 - 1;
					ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t65[8 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8, t66[j], 4u32, ((t67[8 + j] as u64) << 32 | t67[j] as u64) as i64);
				}
			} else {
				let t69 = splat(4u32);
				ieada0311f9031904(l, lid0, t9, t61, t63, t69, x6);
			}
			let t70 = ix_on(t9, t0);
			let t71 = ld_u64(x0b.wrapping_add(72u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t70, 152);
			let t72 = ix_on(t9, t0);
			let t73 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t72, 152);
			let t74 = bits(&t9);
			if t74.count_ones() <= 2 {
				let t75 = core::mem::transmute::<R<2>, [u32; 16]>(t71);
				let t76 = core::mem::transmute::<R<1>, [u32; 8]>(t73);
				let t77 = core::mem::transmute::<R<2>, [u32; 16]>(x7);
				let mut t78 = t74;
				while t78 != 0 {
					let j = t78.trailing_zeros() as usize;
					t78 &= t78 - 1;
					ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t75[8 + j] as u64) << 32 | t75[j] as u64) as usize as *const u8, t76[j], 5u32, ((t77[8 + j] as u64) << 32 | t77[j] as u64) as i64);
				}
			} else {
				let t79 = splat(5u32);
				ieada0311f9031904(l, lid0, t9, t71, t73, t79, x7);
			}
		}
		let t80 = ix_on(t9, t0);
		let t81 = ld_u64(x0b.wrapping_add(72u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t80, 152);
		let t82 = ix_on(t9, t0);
		let t83 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t82, 152);
		let t84 = ix_on(t9, t0);
		let t85 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t84, 152);
		iaee5656c67a2d849(l, lid0, t9, t81, t83, t85);
		let t86 = ix_on(t9, t0);
		let t87 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t86, 152);
		let t88 = t87;
		let t89 = splat(1u32);
		let t90: R<1> = R([vaddq_u32(t87[0], t89[0])]);
		let t91 = words1(t0);
		stj_u32(t9, t90, |j| (x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t91[j] as usize * 152));
	}
	let t92 = ix_on(live, t0);
	let t93 = ld_u32(x0b.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t92, 152);
	let t94 = t93;
	let t95 = splat(1u32);
	let t96: R<1> = R([vaddq_u32(t93[0], t95[0])]);
	let t97 = words1(t0);
	stj_u32(live, t96, |j| (x0b.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t97[j] as usize * 152));
}

/// `ch_analyse`.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3ff06e4cbd1fe88(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<2>, x5: R<2>, x6: R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x9 = [[0u8; 208]; 8];
	let mut x18 = [[0u8; 208]; 8];
	let mut x41 = [[0u8; 208]; 8];
	let mut x47 = [[0u8; 208]; 8];
	let mut x54 = [[0u8; 208]; 8];
	let mut x59 = [[0u8; 208]; 8];
	let mut x64 = [[0u8; 208]; 8];
	let mut x66 = [[0u8; 208]; 8];
	let mut x68 = [[0u8; 208]; 8];
	let mut x15: u32 = 0;
	let mut x23: u32 = 0;
	let mut x26: u32 = 0;
	let mut x33: u32 = 0;
	let mut x37: u32 = 0;
	let mut x39: u32 = 0;
	let mut x50: u32 = 0;
	let mut x56: u32 = 0;
	let mut x62: u32 = 0;
	let [mut x7, mut x8, mut x10, mut x11, mut x14, mut x16, mut x19, mut x22, mut x24, mut x27, mut x28, mut x30, mut x34, mut x36, mut x38, mut x40, mut x42, mut x44, mut x45, mut x46, mut x48, mut x52, mut x53, mut x55, mut x57, mut x60, mut x63, mut x65, mut x67, mut x69] = [Z1; 30];
	let [mut x12, mut x13, mut x17, mut x20, mut x21, mut x25, mut x29, mut x31, mut x32, mut x35, mut x43, mut x49, mut x51, mut x58, mut x61] = [Z2; 15];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = Z1;
		return res;
	}
	let t0 = splat(32u32);
	let t1: R<1> = R([vcgtq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(1u32);
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = Z1;
		x7 = t4;
		x8 = t4;
		let t5 = if744221f5e55cc53(l, lid0, live, x0, x4, x5);
		let t6 = core::mem::transmute::<R<1>, [u32; 8]>(live);
		for j in 0..8 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
		x10 = idbb6018b887d2e5d(l, lid0, live, x9.as_mut_ptr() as *const u8, 0u32);
		let mut t7 = live;
		loop {
			let t8 = splat(4294967295u32);
			let t9: R<1> = R([vcneq_u32(x10[0], t8[0])]);
			t7 = R([vandq_u32(t7[0], t9[0])]);
			if !any(&t7) { break; }
			let t10 = x8;
			x8 = R([vsubq_u32(x8[0], t7[0])]);
			let t11: R<1> = R([vandq_u32(t7[0], live[0])]);
			x10 = idbb6018b887d2e5d(l, lid0, t11, x9.as_mut_ptr() as *const u8, 0u32);
		}
		let t12 = splat(64u32);
		let t13: R<1> = R([vcgtq_u32(x8[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		{
			let t15 = splat(1u32);
			res = R([vbslq_u32(t14[0], t15[0], res[0])]);
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		if any(&live) {
			let t16 = splat64(0i64 as u64);
			x11 = ifcf376b0e11d9b4f(l, lid0, live, x0, x4, x5, 1i32 != 0, t16, t16);
			let mut t17 = live;
			loop {
				let t18 = splat(4294967295u32);
				let t19: R<1> = R([vcneq_u32(x11[0], t18[0])]);
				t17 = R([vandq_u32(t17[0], t19[0])]);
				if !any(&t17) { break; }
				let mut t20 = Z1;
				x12 = i28f2cc2fe7408237(l, lid0, t17, x0, x11);
				x13 = ia88efc4e3f2d8073(l, lid0, t17, x0, x11);
				let t21 = lt64s(x12, splat64(0i64 as u64));
				let t22 = ge64s(x12, splat64(64i64 as u64));
				let t23: R<1> = R([vorrq_u32(t21[0], t22[0])]);
				let t24 = ge64s(x13, splat64(64i64 as u64));
				let t25: R<1> = R([vorrq_u32(t23[0], t24[0])]);
				let t26: R<1> = R([vandq_u32(t17[0], t25[0])]);
				{
					let t27 = splat(1u32);
					res = R([vbslq_u32(t26[0], t27[0], res[0])]);
					live = R([vbicq_u32(live[0], t26[0])]);
				}
				let t28: R<1> = R([vbicq_u32(vandq_u32(t17[0], live[0]), t20[0])]);
				if any(&t28) {
					let t29 = splat64(x1 as usize as u64);
					let t30 = i8b940927d6db7cbc(l, lid0, t28, x0, t29, x11);
					let t31: R<1> = R([vmvnq_u32(t30[0])]);
					let t32: R<1> = R([vandq_u32(t28[0], t31[0])]);
					if any(&t32) {
						t20 = R([vorrq_u32(t20[0], t32[0])]);
					}
					let t33: R<1> = R([vbicq_u32(vandq_u32(t28[0], live[0]), t20[0])]);
					if any(&t33) {
						x14 = t18;
						x15 = 0u32;
						let mut t34 = t33;
						loop {
							let t35: R<1> = R([vceqq_u32(x14[0], t18[0])]);
							let t36: R<1> = R([vandq_u32(vdupq_n_u32(if x15 < 4u32 { u32::MAX } else { 0 }), t35[0])]);
							t34 = R([vandq_u32(t34[0], t36[0])]);
							if !any(&t34) { break; }
							let t37: R<2>;
							let t38 = bits(&t34);
							if t38.count_ones() <= 2 {
								let mut t39 = [0u32; 16];
								let mut t40 = t38;
								while t40 != 0 {
									let j = t40.trailing_zeros() as usize;
									t40 &= t40 - 1;
									let t41 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 29u32.wrapping_add(x15));
									let t42: u64 = t41 as u64;
									t39[j] = t42 as u32;
									t39[8 + j] = (t42 >> 32) as u32;
								}
								t37 = core::mem::transmute::<[u32; 16], R<2>>(t39);
							} else {
								let t43 = i33c18fc931fb820f(l, lid0, t34, x1, 29u32.wrapping_add(x15));
								t37 = splat64(t43 as u64);
							}
							let t44 = ne64(t37, splat64(0i64 as u64));
							let t45: R<1> = R([vandq_u32(t34[0], t44[0])]);
							let mut t46: R<1> = t44;
							if any(&t45) {
								let t47: R<2>;
								let t48 = bits(&t45);
								if t48.count_ones() <= 2 {
									let mut t49 = [0u32; 16];
									let mut t50 = t48;
									while t50 != 0 {
										let j = t50.trailing_zeros() as usize;
										t50 &= t50 - 1;
										let t51 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 29u32.wrapping_add(x15));
										let t52: u64 = t51 as u64;
										t49[j] = t52 as u32;
										t49[8 + j] = (t52 >> 32) as u32;
									}
									t47 = core::mem::transmute::<[u32; 16], R<2>>(t49);
								} else {
									let t53 = i33c18fc931fb820f(l, lid0, t45, x1, 29u32.wrapping_add(x15));
									t47 = splat64(t53 as u64);
								}
								let t54 = splat64(a1 as usize as u64);
								let t55 = splat(a0);
								let t56 = splat(5u32);
								let t57 = ie66e47c31f67939d(l, lid0, t45, t54, t55, x11, t56);
								let t58 = eq64(t47, t57);
								t46 = R([vbslq_u32(t45[0], t58[0], t46[0])]);
							}
							let t59: R<1> = R([vandq_u32(t34[0], t46[0])]);
							{
								let t60 = splat(x15);
								x14 = R([vbslq_u32(t59[0], t60[0], x14[0])]);
							}
							let t61: R<1> = R([vandq_u32(t34[0], live[0])]);
							let t62 = x15;
							x15 = x15.wrapping_add(1u32);
						}
						let t63: R<1> = R([vceqq_u32(x14[0], t18[0])]);
						let t64: R<1> = R([vandq_u32(t33[0], t63[0])]);
						{
							let t65 = splat(13u32);
							res = R([vbslq_u32(t64[0], t65[0], res[0])]);
							live = R([vbicq_u32(live[0], t64[0])]);
						}
						let t66: R<1> = R([vbicq_u32(vandq_u32(t33[0], live[0]), t20[0])]);
						if any(&t66) {
							let t67 = splat(168u32);
							let t68: R<1> = R([vmulq_u32(t67[0], x7[0])]);
							x16 = R([vaddq_u32(x2[0], t68[0])]);
							let t69: R<1> = R([x12[0]]);
							let t70: R<1> = R([vaddq_u32(x16[0], t4[0])]);
							let t71 = words1(t70);
							stj_u32(t66, t69, |j| (x1 as *mut u8).add(t71[j] as usize * 1));
							let t72 = splat(1u32);
							let t73: R<1> = R([vaddq_u32(x14[0], t72[0])]);
							let t74 = splat(4u32);
							let t75: R<1> = R([vaddq_u32(x16[0], t74[0])]);
							let t76 = words1(t75);
							stj_u32(t66, t73, |j| (x1 as *mut u8).add(t76[j] as usize * 1));
							let t77 = splat(8u32);
							let t78: R<1> = R([vaddq_u32(x16[0], t77[0])]);
							let t79 = words1(t78);
							stj_u32(t66, x7, |j| (x1 as *mut u8).add(t79[j] as usize * 1));
							let t80 = splat(12u32);
							let t81: R<1> = R([vaddq_u32(x16[0], t80[0])]);
							let t82 = words1(t81);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t82[j] as usize * 1));
							let t83 = splat(16u32);
							let t84: R<1> = R([vaddq_u32(x16[0], t83[0])]);
							let t85 = words1(t84);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t85[j] as usize * 1));
							let t86 = splat(20u32);
							let t87: R<1> = R([vaddq_u32(x16[0], t86[0])]);
							let t88 = words1(t87);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t88[j] as usize * 1));
							let t89: R<1> = R([vaddq_u32(x16[0], t0[0])]);
							let t90 = words1(t89);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t90[j] as usize * 1));
							let t91 = splat(36u32);
							let t92: R<1> = R([vaddq_u32(x16[0], t91[0])]);
							let t93 = words1(t92);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t93[j] as usize * 1));
							let t94 = splat(24u32);
							let t95: R<1> = R([vaddq_u32(x16[0], t94[0])]);
							let t96 = splat64(0u64);
							let t97 = words1(t95);
							stj_u64(t66, t96, |j| (x1 as *mut u8).add(t97[j] as usize * 1));
							let t98 = x7;
							x7 = R([vsubq_u32(x7[0], t66[0])]);
						}
					}
				}
				let t99: R<1> = R([vandq_u32(t17[0], live[0])]);
				let t100 = i28f2cc2fe7408237(l, lid0, t99, x0, x11);
				let t101 = ia88efc4e3f2d8073(l, lid0, t99, x0, x11);
				let t102 = ifcf376b0e11d9b4f(l, lid0, t99, x0, x4, x5, 0i32 != 0, t100, t101);
				x11 = R([vbslq_u32(t99[0], t102[0], x11[0])]);
				t17 = R([vandq_u32(t17[0], live[0])]);
			}
			if any(&live) {
				let t103 = splat64(0u64);
				x17 = R(core::array::from_fn(|r| vbslq_u32(live[0], t103[r], x17[r])));
				let t104 = if744221f5e55cc53(l, lid0, live, x0, x4, x5);
				let t105 = core::mem::transmute::<R<1>, [u32; 8]>(live);
				for j in 0..8 { if t105[j] != 0 { core::ptr::copy(((t104.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x18.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
				let t106 = idbb6018b887d2e5d(l, lid0, live, x18.as_mut_ptr() as *const u8, 0u32);
				x19 = R([vbslq_u32(live[0], t106[0], x19[0])]);
				let mut t107 = live;
				loop {
					let t108 = splat(4294967295u32);
					let t109: R<1> = R([vcneq_u32(x19[0], t108[0])]);
					t107 = R([vandq_u32(t107[0], t109[0])]);
					if !any(&t107) { break; }
					let mut t110 = Z1;
					x20 = i28f2cc2fe7408237(l, lid0, t107, x0, x19);
					x21 = ia88efc4e3f2d8073(l, lid0, t107, x0, x19);
					let t111 = ge64s(x21, splat64(0i64 as u64));
					let t112: R<1> = R([vbicq_u32(t107[0], t111[0])]);
					let mut t113: R<1> = t111;
					if any(&t112) {
						let t114 = splat64(x1 as usize as u64);
						let t115 = i8b940927d6db7cbc(l, lid0, t112, x0, t114, x19);
						t113 = R([vbslq_u32(t112[0], t115[0], t113[0])]);
					}
					let t116: R<1> = R([vandq_u32(t107[0], t113[0])]);
					if any(&t116) {
						t110 = R([vorrq_u32(t110[0], t116[0])]);
					}
					let t117: R<1> = R([vbicq_u32(vandq_u32(t107[0], live[0]), t110[0])]);
					if any(&t117) {
						x22 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x23 = 0u32;
						x24 = ie8e949bf2fc88d66(l, lid0, t117, x0, x4, x5, x20, x21);
						let mut t118 = t117;
						loop {
							let t119 = splat(x23);
							let t120: R<1> = R([vcltq_u32(t119[0], x24[0])]);
							let t121: R<1> = R([vandq_u32(t120[0], x22[0])]);
							t118 = R([vandq_u32(t118[0], t121[0])]);
							if !any(&t118) { break; }
							let t122 = splat64(x1 as usize as u64);
							let t123 = splat(x23);
							let t124 = ifeac7376d74af133(l, lid0, t118, x0, t122, x4, x5, x19, t123, &mut x25);
							let t125 = splat(1u32);
							let t126: R<1> = R([vceqq_u32(t124[0], t125[0])]);
							let t127: R<1> = R([vandq_u32(t118[0], t126[0])]);
							let mut t128: R<1> = t126;
							if any(&t127) {
								let t129 = id4f3d1922b628de7(l, lid0, t127, x0, x1, x4, x5, x25);
								t128 = R([vbslq_u32(t127[0], t129[0], t128[0])]);
							}
							let t130: R<1> = R([vandq_u32(t118[0], t128[0])]);
							{
								let t131 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								x22 = R([vbslq_u32(t130[0], t131[0], x22[0])]);
							}
							let t132: R<1> = R([vandq_u32(t118[0], live[0])]);
							let t133 = x23;
							x23 = x23.wrapping_add(1u32);
						}
						let t134: R<1> = R([vandq_u32(t117[0], x22[0])]);
						{
							let t135: R<1> = R([x20[0]]);
							let t136 = shlv64(splat64(1u64), t135);
							let t137 = x17 | t136;
							x17 = R(core::array::from_fn(|r| vbslq_u32(t134[0], t137[r], x17[r])));
						}
					}
					let t138: R<1> = R([vandq_u32(t107[0], live[0])]);
					let t139 = idbb6018b887d2e5d(l, lid0, t138, x18.as_mut_ptr() as *const u8, 0u32);
					x19 = R([vbslq_u32(t138[0], t139[0], x19[0])]);
				}
				x26 = 0u32;
				let mut t140 = live;
				loop {
					let t141 = splat(x26);
					let t142: R<1> = R([vcltq_u32(t141[0], x3[0])]);
					t140 = R([vandq_u32(t140[0], t142[0])]);
					if !any(&t140) { break; }
					let mut t143 = Z1;
					let t144 = splat(168u32.wrapping_mul(x26));
					x27 = R([vaddq_u32(x2[0], t144[0])]);
					x28 = t4;
					let t145: R<2>;
					let t146 = bits(&t140);
					if t146.count_ones() <= 2 {
						let t147 = core::mem::transmute::<R<1>, [u32; 8]>(x27);
						let mut t148 = [0u32; 16];
						let mut t149 = t146;
						while t149 != 0 {
							let j = t149.trailing_zeros() as usize;
							t149 &= t149 - 1;
							let t150 = ic749f2aafec7a6e5(l, lid0, splat(u32::MAX), x1, t147[j]);
							let t151: u64 = t150 as u64;
							t148[j] = t151 as u32;
							t148[8 + j] = (t151 >> 32) as u32;
						}
						t145 = core::mem::transmute::<[u32; 16], R<2>>(t148);
					} else {
						let t152 = splat64(x1 as usize as u64);
						t145 = i8349fdfae9a40bd4(l, lid0, t140, t152, x27);
					}
					x29 = t145;
					x30 = ifcf376b0e11d9b4f(l, lid0, t140, x0, x4, x5, 1i32 != 0, t16, t16);
					let mut t153 = t140;
					loop {
						let t154 = splat(4294967295u32);
						let t155: R<1> = R([vcneq_u32(x30[0], t154[0])]);
						t153 = R([vandq_u32(t153[0], t155[0])]);
						if !any(&t153) { break; }
						let mut t156 = Z1;
						x31 = i28f2cc2fe7408237(l, lid0, t153, x0, x30);
						x32 = ia88efc4e3f2d8073(l, lid0, t153, x0, x30);
						let t157 = ne64(x31, x29);
						let t158 = lt64s(x32, splat64(0i64 as u64));
						let t159: R<1> = R([vorrq_u32(t157[0], t158[0])]);
						let t160: R<1> = R([vandq_u32(t153[0], t159[0])]);
						if any(&t160) {
							t156 = R([vorrq_u32(t156[0], t160[0])]);
						}
						let t161: R<1> = R([vbicq_u32(vandq_u32(t153[0], live[0]), t156[0])]);
						if any(&t161) {
							x33 = 0u32;
							x34 = ie8e949bf2fc88d66(l, lid0, t161, x0, x4, x5, x31, x32);
							let mut t162 = t161;
							loop {
								let t163 = splat(x33);
								let t164: R<1> = R([vcltq_u32(t163[0], x34[0])]);
								t162 = R([vandq_u32(t162[0], t164[0])]);
								if !any(&t162) { break; }
								let mut t165 = Z1;
								let t166 = splat64(x1 as usize as u64);
								let t167 = splat(x33);
								let t168 = ifeac7376d74af133(l, lid0, t162, x0, t166, x4, x5, x30, t167, &mut x35);
								let t169 = splat(1u32);
								let t170: R<1> = R([vcneq_u32(t168[0], t169[0])]);
								let t171: R<1> = R([vandq_u32(t162[0], t170[0])]);
								if any(&t171) {
									t165 = R([vorrq_u32(t165[0], t171[0])]);
								}
								let t172: R<1> = R([vbicq_u32(vandq_u32(t162[0], live[0]), t165[0])]);
								if any(&t172) {
									x36 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									x37 = 0u32;
									let mut t173 = t172;
									loop {
										let t174 = splat(x37);
										let t175: R<1> = R([vcltq_u32(t174[0], x28[0])]);
										t173 = R([vandq_u32(t173[0], t175[0])]);
										if !any(&t173) { break; }
										let t176: R<1> = R([vbicq_u32(t173[0], x36[0])]);
										let mut t177: R<1> = x36;
										if any(&t176) {
											let t178: R<2>;
											let t179 = bits(&t176);
											if t179.count_ones() <= 2 {
												let t180 = core::mem::transmute::<R<1>, [u32; 8]>(x27);
												let mut t181 = [0u32; 16];
												let mut t182 = t179;
												while t182 != 0 {
													let j = t182.trailing_zeros() as usize;
													t182 &= t182 - 1;
													let t183 = if1017b8a9e56e99a(l, lid0, splat(u32::MAX), x1, t180[j], x37);
													let t184: u64 = t183 as u64;
													t181[j] = t184 as u32;
													t181[8 + j] = (t184 >> 32) as u32;
												}
												t178 = core::mem::transmute::<[u32; 16], R<2>>(t181);
											} else {
												let t185 = splat64(x1 as usize as u64);
												let t186 = splat(x37);
												t178 = ie2dd5800d7881037(l, lid0, t176, t185, x27, t186);
											}
											let t187 = eq64(t178, x35);
											t177 = R([vbslq_u32(t176[0], t187[0], t177[0])]);
										}
										x36 = R([vbslq_u32(t173[0], t177[0], x36[0])]);
										let t188: R<1> = R([vandq_u32(t173[0], live[0])]);
										let t189 = x37;
										x37 = x37.wrapping_add(1u32);
									}
									let t190: R<1> = R([vbicq_u32(t172[0], x36[0])]);
									let mut t191: R<1> = x36;
									if any(&t190) {
										let t192 = ia86517c652823539(l, lid0, t190, x0, x4, x5, x29, x35);
										let t193: R<1> = R([vmvnq_u32(t192[0])]);
										t191 = R([vbslq_u32(t190[0], t193[0], t191[0])]);
									}
									let t194: R<1> = R([vandq_u32(t172[0], t191[0])]);
									if any(&t194) {
										t165 = R([vorrq_u32(t165[0], t194[0])]);
									}
									let t195: R<1> = R([vbicq_u32(vandq_u32(t172[0], live[0]), t165[0])]);
									if any(&t195) {
										let t196: R<1> = R([vaddq_u32(x28[0], t169[0])]);
										let t197 = splat(16u32);
										let t198: R<1> = R([vcgeq_u32(t196[0], t197[0])]);
										let t199: R<1> = R([vandq_u32(t195[0], t198[0])]);
										{
											let t200 = splat(2u32);
											res = R([vbslq_u32(t199[0], t200[0], res[0])]);
											live = R([vbicq_u32(live[0], t199[0])]);
										}
										let t201: R<1> = R([vbicq_u32(vandq_u32(t195[0], live[0]), t165[0])]);
										if any(&t201) {
											let t202 = splat(40u32);
											let t203: R<1> = R([vaddq_u32(x27[0], t202[0])]);
											let t204 = splat(8u32);
											let t205: R<1> = R([vmulq_u32(t204[0], x28[0])]);
											let t206: R<1> = R([vaddq_u32(t203[0], t205[0])]);
											let t207 = words1(t206);
											stj_u64(t201, x35, |j| (x1 as *mut u8).add(t207[j] as usize * 1));
											let t208 = x28;
											x28 = R([vsubq_u32(x28[0], t201[0])]);
										}
									}
								}
								let t209: R<1> = R([vandq_u32(t162[0], live[0])]);
								let t210 = x33;
								x33 = x33.wrapping_add(1u32);
								t162 = R([vandq_u32(t162[0], live[0])]);
							}
						}
						let t211: R<1> = R([vandq_u32(t153[0], live[0])]);
						let t212 = i28f2cc2fe7408237(l, lid0, t211, x0, x30);
						let t213 = ia88efc4e3f2d8073(l, lid0, t211, x0, x30);
						let t214 = ifcf376b0e11d9b4f(l, lid0, t211, x0, x4, x5, 0i32 != 0, t212, t213);
						x30 = R([vbslq_u32(t211[0], t214[0], x30[0])]);
						t153 = R([vandq_u32(t153[0], live[0])]);
					}
					let t215: R<1> = R([vbicq_u32(vandq_u32(t140[0], live[0]), t143[0])]);
					if any(&t215) {
						x38 = t4;
						x39 = 0u32;
						let mut t216 = t215;
						loop {
							let t217 = splat(x39);
							let t218: R<1> = R([vcltq_u32(t217[0], x28[0])]);
							t216 = R([vandq_u32(t216[0], t218[0])]);
							if !any(&t216) { break; }
							x40 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							let t219 = if744221f5e55cc53(l, lid0, t216, x0, x4, x5);
							let t220 = core::mem::transmute::<R<1>, [u32; 8]>(t216);
							for j in 0..8 { if t220[j] != 0 { core::ptr::copy(((t219.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x41.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							x42 = idbb6018b887d2e5d(l, lid0, t216, x41.as_mut_ptr() as *const u8, 0u32);
							let mut t221 = t216;
							loop {
								let t222 = splat(4294967295u32);
								let t223: R<1> = R([vcneq_u32(x42[0], t222[0])]);
								let t224: R<1> = R([vmvnq_u32(x40[0])]);
								let t225: R<1> = R([vandq_u32(t223[0], t224[0])]);
								t221 = R([vandq_u32(t221[0], t225[0])]);
								if !any(&t221) { break; }
								let t226 = i28f2cc2fe7408237(l, lid0, t221, x0, x42);
								let t227 = eq64(t226, x29);
								let t228: R<1> = R([vandq_u32(t221[0], t227[0])]);
								let mut t229: R<1> = t227;
								if any(&t228) {
									let t230 = ia88efc4e3f2d8073(l, lid0, t228, x0, x42);
									let t231 = ge64s(t230, splat64(0i64 as u64));
									t229 = R([vbslq_u32(t228[0], t231[0], t229[0])]);
								}
								let t232: R<1> = R([vandq_u32(t221[0], t229[0])]);
								let mut t233: R<1> = t229;
								if any(&t232) {
									let t234: R<2>;
									let t235 = bits(&t232);
									if t235.count_ones() <= 2 {
										let t236 = core::mem::transmute::<R<1>, [u32; 8]>(x27);
										let mut t237 = [0u32; 16];
										let mut t238 = t235;
										while t238 != 0 {
											let j = t238.trailing_zeros() as usize;
											t238 &= t238 - 1;
											let t239 = if1017b8a9e56e99a(l, lid0, splat(u32::MAX), x1, t236[j], x39);
											let t240: u64 = t239 as u64;
											t237[j] = t240 as u32;
											t237[8 + j] = (t240 >> 32) as u32;
										}
										t234 = core::mem::transmute::<[u32; 16], R<2>>(t237);
									} else {
										let t241 = splat64(x1 as usize as u64);
										let t242 = splat(x39);
										t234 = ie2dd5800d7881037(l, lid0, t232, t241, x27, t242);
									}
									let t243 = splat64(x1 as usize as u64);
									let t244 = ib50f8edeeff91d75(l, lid0, t232, x0, t243, x4, x5, x42, t234);
									t233 = R([vbslq_u32(t232[0], t244[0], t233[0])]);
								}
								x40 = R([vbslq_u32(t221[0], t233[0], x40[0])]);
								let t245: R<1> = R([vandq_u32(t221[0], live[0])]);
								let t246 = idbb6018b887d2e5d(l, lid0, t245, x41.as_mut_ptr() as *const u8, 0u32);
								x42 = R([vbslq_u32(t245[0], t246[0], x42[0])]);
							}
							let t247: R<1> = R([vmvnq_u32(x40[0])]);
							let t248: R<1> = R([vandq_u32(t216[0], t247[0])]);
							{
								let t249 = splat(1u32.wrapping_shl(x39 as u32));
								let t250: R<1> = R([vorrq_u32(x38[0], t249[0])]);
								x38 = R([vbslq_u32(t248[0], t250[0], x38[0])]);
							}
							let t251: R<1> = R([vandq_u32(t216[0], live[0])]);
							let t252 = x39;
							x39 = x39.wrapping_add(1u32);
						}
						x43 = t103;
						x44 = t4;
						x45 = t4;
						let mut t253 = Z1;
						let t254: R<1> = R([vandq_u32(t215[0], x6[0])]);
						let t255: R<1> = R([vbicq_u32(t215[0], x6[0])]);
						{
							let t256 = splat(1u32);
							t253 = R([vbslq_u32(t254[0], t256[0], t253[0])]);
						}
						{
							let t257: R<1> = R([vcneq_u32(x38[0], t4[0])]);
							let mut t258 = Z1;
							let t259: R<1> = R([vandq_u32(t255[0], t257[0])]);
							let t260: R<1> = R([vbicq_u32(t255[0], t257[0])]);
							{
								let t261 = splat(1u32);
								t258 = R([vbslq_u32(t259[0], t261[0], t258[0])]);
							}
							{
								t258 = R([vbslq_u32(t260[0], t4[0], t258[0])]);
							}
							let t262 = splat(1u32);
							let t263: R<1> = R([vaddq_u32(t262[0], t258[0])]);
							t253 = R([vbslq_u32(t255[0], t263[0], t253[0])]);
						}
						x46 = t253;
						let t264: R<1> = R([vcneq_u32(x38[0], t4[0])]);
						let t265: R<1> = R([vandq_u32(t215[0], t264[0])]);
						if any(&t265) {
							let t266 = if744221f5e55cc53(l, lid0, t265, x0, x4, x5);
							let t267 = core::mem::transmute::<R<1>, [u32; 8]>(t265);
							for j in 0..8 { if t267[j] != 0 { core::ptr::copy(((t266.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x47.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							x48 = idbb6018b887d2e5d(l, lid0, t265, x47.as_mut_ptr() as *const u8, 0u32);
							let mut t268 = t265;
							loop {
								let t269 = splat(4294967295u32);
								let t270: R<1> = R([vcneq_u32(x48[0], t269[0])]);
								t268 = R([vandq_u32(t268[0], t270[0])]);
								if !any(&t268) { break; }
								let mut t271 = Z1;
								x49 = i28f2cc2fe7408237(l, lid0, t268, x0, x48);
								let t272: R<1> = R([x49[0]]);
								let t273 = shrv64(x17, t272);
								let t274 = splat(1u32);
								let t275: R<1> = R([vandq_u32(t273[0], t274[0])]);
								let t276 = eq64(cat_w(t275, Z1), splat64(0u64));
								let t277: R<1> = R([vandq_u32(t268[0], t276[0])]);
								if any(&t277) {
									t271 = R([vorrq_u32(t271[0], t277[0])]);
								}
								let t278: R<1> = R([vbicq_u32(vandq_u32(t268[0], live[0]), t271[0])]);
								if any(&t278) {
									x50 = 0u32;
									let mut t279 = t278;
									loop {
										let t280 = splat(x50);
										let t281: R<1> = R([vcltq_u32(t280[0], x28[0])]);
										t279 = R([vandq_u32(t279[0], t281[0])]);
										if !any(&t279) { break; }
										let t282: R<1> = R([vshlq_u32(x38[0], vnegq_s32(vdupq_n_s32((x50 & 31) as i32)))]);
										let t283: R<1> = R([vandq_u32(t282[0], t274[0])]);
										let t284: R<1> = R([vcneq_u32(t283[0], t4[0])]);
										let t285: R<1> = R([vandq_u32(t279[0], t284[0])]);
										let mut t286: R<1> = t284;
										if any(&t285) {
											let t287: R<2>;
											let t288 = bits(&t285);
											if t288.count_ones() <= 2 {
												let t289 = core::mem::transmute::<R<1>, [u32; 8]>(x27);
												let mut t290 = [0u32; 16];
												let mut t291 = t288;
												while t291 != 0 {
													let j = t291.trailing_zeros() as usize;
													t291 &= t291 - 1;
													let t292 = if1017b8a9e56e99a(l, lid0, splat(u32::MAX), x1, t289[j], x50);
													let t293: u64 = t292 as u64;
													t290[j] = t293 as u32;
													t290[8 + j] = (t293 >> 32) as u32;
												}
												t287 = core::mem::transmute::<[u32; 16], R<2>>(t290);
											} else {
												let t294 = splat64(x1 as usize as u64);
												let t295 = splat(x50);
												t287 = ie2dd5800d7881037(l, lid0, t285, t294, x27, t295);
											}
											let t296 = splat64(x1 as usize as u64);
											let t297 = i3fa75f5a79b41341(l, lid0, t285, x0, t296, x4, x5, x48, t287);
											t286 = R([vbslq_u32(t285[0], t297[0], t286[0])]);
										}
										let t298: R<1> = R([vandq_u32(t279[0], t286[0])]);
										{
											let t299: R<1> = R([x49[0]]);
											let t300 = shlv64(splat64(1u64), t299);
											let t301 = x43 | t300;
											x43 = R(core::array::from_fn(|r| vbslq_u32(t298[0], t301[r], x43[r])));
										}
										let t302: R<1> = R([vandq_u32(t279[0], live[0])]);
										let t303 = x50;
										x50 = x50.wrapping_add(1u32);
									}
								}
								let t304: R<1> = R([vandq_u32(t268[0], live[0])]);
								let t305 = idbb6018b887d2e5d(l, lid0, t304, x47.as_mut_ptr() as *const u8, 0u32);
								x48 = R([vbslq_u32(t304[0], t305[0], x48[0])]);
							}
							x51 = t103;
							let mut t306 = t265;
							loop {
								let t307 = !x51;
								let t308 = x43 & t307;
								let t309 = ne64(t308, splat64(0u64));
								t306 = R([vandq_u32(t306[0], t309[0])]);
								if !any(&t306) { break; }
								let mut t310 = Z1;
								let t311 = !x51;
								let t312 = x43 & t311;
								let t313: R<1>;
								let t314 = bits(&t306);
								if t314.count_ones() <= 2 {
									let t315 = core::mem::transmute::<R<2>, [u32; 16]>(t312);
									let mut t316 = [0u32; 8];
									let mut t317 = t314;
									while t317 != 0 {
										let j = t317.trailing_zeros() as usize;
										t317 &= t317 - 1;
										let t318 = i5cdd584c9bcaa26f(l, lid0, splat(u32::MAX), (t315[8 + j] as u64) << 32 | t315[j] as u64);
										t316[j] = t318;
									}
									t313 = core::mem::transmute::<[u32; 8], R<1>>(t316);
								} else {
									t313 = i26bf56edfd41bef0(l, lid0, t306, t312);
								}
								x52 = t313;
								let t319: R<1> = R([x52[0]]);
								let t320 = shlv64(splat64(1u64), t319);
								let t321 = x51 | t320;
								x51 = R(core::array::from_fn(|r| vbslq_u32(t306[0], t321[r], x51[r])));
								let t322 = splat(4294967295u32);
								x53 = t322;
								let t323 = if744221f5e55cc53(l, lid0, t306, x0, x4, x5);
								let t324 = core::mem::transmute::<R<1>, [u32; 8]>(t306);
								for j in 0..8 { if t324[j] != 0 { core::ptr::copy(((t323.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x54.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
								x55 = idbb6018b887d2e5d(l, lid0, t306, x54.as_mut_ptr() as *const u8, 0u32);
								let mut t325 = t306;
								loop {
									let t326: R<1> = R([vcneq_u32(x55[0], t322[0])]);
									let t327: R<1> = R([vceqq_u32(x53[0], t322[0])]);
									let t328: R<1> = R([vandq_u32(t326[0], t327[0])]);
									t325 = R([vandq_u32(t325[0], t328[0])]);
									if !any(&t325) { break; }
									let t329 = i28f2cc2fe7408237(l, lid0, t325, x0, x55);
									let t330: R<1> = R([x52[0]]);
									let t331 = eq64(t329, cat_w(t330, Z1));
									let t332: R<1> = R([vandq_u32(t325[0], t331[0])]);
									let mut t333: R<1> = t331;
									if any(&t332) {
										let t334 = ia88efc4e3f2d8073(l, lid0, t332, x0, x55);
										let t335 = eq64(t334, splat64(((-1i32) as i64) as u64));
										t333 = R([vbslq_u32(t332[0], t335[0], t333[0])]);
									}
									let t336: R<1> = R([vandq_u32(t325[0], t333[0])]);
									{
										x53 = R([vbslq_u32(t336[0], x55[0], x53[0])]);
									}
									let t337: R<1> = R([vandq_u32(t325[0], live[0])]);
									let t338 = idbb6018b887d2e5d(l, lid0, t337, x54.as_mut_ptr() as *const u8, 0u32);
									x55 = R([vbslq_u32(t337[0], t338[0], x55[0])]);
								}
								let t339: R<1> = R([vceqq_u32(x53[0], t322[0])]);
								let t340: R<1> = R([vandq_u32(t306[0], t339[0])]);
								if any(&t340) {
									t310 = R([vorrq_u32(t310[0], t340[0])]);
								}
								let t341: R<1> = R([vbicq_u32(vandq_u32(t306[0], live[0]), t310[0])]);
								if any(&t341) {
									x56 = 0u32;
									let t342 = cat_w(lo(x52), Z1);
									let t343 = splat64(((-1i32) as i64) as u64);
									x57 = ie8e949bf2fc88d66(l, lid0, t341, x0, x4, x5, t342, t343);
									let mut t344 = t341;
									loop {
										let t345 = splat(x56);
										let t346: R<1> = R([vcltq_u32(t345[0], x57[0])]);
										t344 = R([vandq_u32(t344[0], t346[0])]);
										if !any(&t344) { break; }
										let mut t347 = Z1;
										let t348 = splat64(x1 as usize as u64);
										let t349 = splat(x56);
										let t350 = ifeac7376d74af133(l, lid0, t344, x0, t348, x4, x5, x53, t349, &mut x58);
										let t351 = splat(1u32);
										let t352: R<1> = R([vcneq_u32(t350[0], t351[0])]);
										let t353: R<1> = R([vandq_u32(t344[0], t352[0])]);
										if any(&t353) {
											t347 = R([vorrq_u32(t347[0], t353[0])]);
										}
										let t354: R<1> = R([vbicq_u32(vandq_u32(t344[0], live[0]), t347[0])]);
										if any(&t354) {
											let t355 = if744221f5e55cc53(l, lid0, t354, x0, x4, x5);
											let t356 = core::mem::transmute::<R<1>, [u32; 8]>(t354);
											for j in 0..8 { if t356[j] != 0 { core::ptr::copy(((t355.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x59.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
											x60 = idbb6018b887d2e5d(l, lid0, t354, x59.as_mut_ptr() as *const u8, 0u32);
											let mut t357 = t354;
											loop {
												let t358: R<1> = R([vcneq_u32(x60[0], t322[0])]);
												t357 = R([vandq_u32(t357[0], t358[0])]);
												if !any(&t357) { break; }
												x61 = i28f2cc2fe7408237(l, lid0, t357, x0, x60);
												let t359: R<1> = R([x61[0]]);
												let t360 = shrv64(x17, t359);
												let t361: R<1> = R([vandq_u32(t360[0], t351[0])]);
												let t362 = ne64(cat_w(t361, Z1), splat64(0u64));
												let t363: R<1> = R([x61[0]]);
												let t364 = shrv64(x43, t363);
												let t365: R<1> = R([vandq_u32(t364[0], t351[0])]);
												let t366 = eq64(cat_w(t365, Z1), splat64(0u64));
												let t367: R<1> = R([vandq_u32(t362[0], t366[0])]);
												let t368: R<1> = R([vandq_u32(t357[0], t367[0])]);
												let mut t369: R<1> = t367;
												if any(&t368) {
													let t370 = splat64(x1 as usize as u64);
													let t371 = i3fa75f5a79b41341(l, lid0, t368, x0, t370, x4, x5, x60, x58);
													t369 = R([vbslq_u32(t368[0], t371[0], t369[0])]);
												}
												let t372: R<1> = R([vandq_u32(t357[0], t369[0])]);
												{
													let t373: R<1> = R([x61[0]]);
													let t374 = shlv64(splat64(1u64), t373);
													let t375 = x43 | t374;
													x43 = R(core::array::from_fn(|r| vbslq_u32(t372[0], t375[r], x43[r])));
												}
												let t376: R<1> = R([vandq_u32(t357[0], live[0])]);
												let t377 = idbb6018b887d2e5d(l, lid0, t376, x59.as_mut_ptr() as *const u8, 0u32);
												x60 = R([vbslq_u32(t376[0], t377[0], x60[0])]);
											}
										}
										let t378: R<1> = R([vandq_u32(t344[0], live[0])]);
										let t379 = x56;
										x56 = x56.wrapping_add(1u32);
									}
								}
							}
							x62 = 0u32;
							let mut t380 = t265;
							loop {
								let t381 = splat(x62);
								let t382: R<1> = R([vcltq_u32(t381[0], x28[0])]);
								t380 = R([vandq_u32(t380[0], t382[0])]);
								if !any(&t380) { break; }
								x63 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								let t383 = if744221f5e55cc53(l, lid0, t380, x0, x4, x5);
								let t384 = core::mem::transmute::<R<1>, [u32; 8]>(t380);
								for j in 0..8 { if t384[j] != 0 { core::ptr::copy(((t383.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x64.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
								x65 = idbb6018b887d2e5d(l, lid0, t380, x64.as_mut_ptr() as *const u8, 0u32);
								let mut t385 = t380;
								loop {
									let t386 = splat(4294967295u32);
									let t387: R<1> = R([vcneq_u32(x65[0], t386[0])]);
									let t388: R<1> = R([vmvnq_u32(x63[0])]);
									let t389: R<1> = R([vandq_u32(t387[0], t388[0])]);
									t385 = R([vandq_u32(t385[0], t389[0])]);
									if !any(&t385) { break; }
									let t390 = ia88efc4e3f2d8073(l, lid0, t385, x0, x65);
									let t391 = lt64s(t390, splat64(0i64 as u64));
									let t392: R<1> = R([vandq_u32(t385[0], t391[0])]);
									let mut t393: R<1> = t391;
									if any(&t392) {
										let t394 = i28f2cc2fe7408237(l, lid0, t392, x0, x65);
										let t395: R<1> = R([t394[0]]);
										let t396 = shrv64(x43, t395);
										let t397 = splat(1u32);
										let t398: R<1> = R([vandq_u32(t396[0], t397[0])]);
										let t399 = ne64(cat_w(t398, Z1), splat64(0u64));
										t393 = R([vbslq_u32(t392[0], t399[0], t393[0])]);
									}
									let t400: R<1> = R([vandq_u32(t385[0], t393[0])]);
									let mut t401: R<1> = t393;
									if any(&t400) {
										let t402: R<2>;
										let t403 = bits(&t400);
										if t403.count_ones() <= 2 {
											let t404 = core::mem::transmute::<R<1>, [u32; 8]>(x27);
											let mut t405 = [0u32; 16];
											let mut t406 = t403;
											while t406 != 0 {
												let j = t406.trailing_zeros() as usize;
												t406 &= t406 - 1;
												let t407 = if1017b8a9e56e99a(l, lid0, splat(u32::MAX), x1, t404[j], x62);
												let t408: u64 = t407 as u64;
												t405[j] = t408 as u32;
												t405[8 + j] = (t408 >> 32) as u32;
											}
											t402 = core::mem::transmute::<[u32; 16], R<2>>(t405);
										} else {
											let t409 = splat64(x1 as usize as u64);
											let t410 = splat(x62);
											t402 = ie2dd5800d7881037(l, lid0, t400, t409, x27, t410);
										}
										let t411 = splat64(x1 as usize as u64);
										let t412 = ib50f8edeeff91d75(l, lid0, t400, x0, t411, x4, x5, x65, t402);
										t401 = R([vbslq_u32(t400[0], t412[0], t401[0])]);
									}
									x63 = R([vbslq_u32(t385[0], t401[0], x63[0])]);
									let t413: R<1> = R([vandq_u32(t385[0], live[0])]);
									let t414 = idbb6018b887d2e5d(l, lid0, t413, x64.as_mut_ptr() as *const u8, 0u32);
									x65 = R([vbslq_u32(t413[0], t414[0], x65[0])]);
								}
								let t415: R<1> = R([vandq_u32(t380[0], x63[0])]);
								{
									let t416 = splat(1u32.wrapping_shl(x62 as u32));
									let t417: R<1> = R([vorrq_u32(x44[0], t416[0])]);
									x44 = R([vbslq_u32(t415[0], t417[0], x44[0])]);
								}
								let t418: R<1> = R([vandq_u32(t380[0], live[0])]);
								let t419 = x62;
								x62 = x62.wrapping_add(1u32);
							}
							let t420: R<1> = R([vmvnq_u32(x44[0])]);
							let t421: R<1> = R([vandq_u32(x38[0], t420[0])]);
							let t422: R<1> = R([vcneq_u32(t421[0], t4[0])]);
							let t423: R<1> = R([vandq_u32(t265[0], t422[0])]);
							{
								let t424 = splat(14u32);
								res = R([vbslq_u32(t423[0], t424[0], res[0])]);
								live = R([vbicq_u32(live[0], t423[0])]);
							}
							let t425: R<1> = R([vbicq_u32(vandq_u32(t265[0], live[0]), t143[0])]);
							if any(&t425) {
								let t426 = splat(1u32);
								x45 = R([vbslq_u32(t425[0], t426[0], x45[0])]);
								let t427: R<1> = R([vmvnq_u32(x6[0])]);
								let t428: R<1> = R([vandq_u32(t425[0], t427[0])]);
								if any(&t428) {
									let t429 = if744221f5e55cc53(l, lid0, t428, x0, x4, x5);
									let t430 = core::mem::transmute::<R<1>, [u32; 8]>(t428);
									for j in 0..8 { if t430[j] != 0 { core::ptr::copy(((t429.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x66.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
									x67 = idbb6018b887d2e5d(l, lid0, t428, x66.as_mut_ptr() as *const u8, 0u32);
									let mut t431 = t428;
									loop {
										let t432 = splat(4294967295u32);
										let t433: R<1> = R([vcneq_u32(x67[0], t432[0])]);
										t431 = R([vandq_u32(t431[0], t433[0])]);
										if !any(&t431) { break; }
										let t434 = ia88efc4e3f2d8073(l, lid0, t431, x0, x67);
										let t435 = lt64s(t434, splat64(0i64 as u64));
										let t436: R<1> = R([vandq_u32(t431[0], t435[0])]);
										let mut t437: R<1> = t435;
										if any(&t436) {
											let t438 = i28f2cc2fe7408237(l, lid0, t436, x0, x67);
											let t439: R<1> = R([t438[0]]);
											let t440 = shrv64(x43, t439);
											let t441: R<1> = R([vandq_u32(t440[0], t426[0])]);
											let t442 = ne64(cat_w(t441, Z1), splat64(0u64));
											t437 = R([vbslq_u32(t436[0], t442[0], t437[0])]);
										}
										let t443: R<1> = R([vandq_u32(t431[0], t437[0])]);
										let mut t444: R<1> = t437;
										if any(&t443) {
											let t445 = splat64(a1 as usize as u64);
											let t446 = splat(a0);
											let t447 = splat(4u32);
											let t448 = ie66e47c31f67939d(l, lid0, t443, t445, t446, x67, t447);
											let t449: R<1>;
											let t450 = bits(&t443);
											if t450.count_ones() <= 2 {
												let t451 = core::mem::transmute::<R<2>, [u32; 16]>(t448);
												let mut t452 = [0u32; 8];
												let mut t453 = t450;
												while t453 != 0 {
													let j = t453.trailing_zeros() as usize;
													t453 &= t453 - 1;
													let t454 = i2010b12be95456c5(l, lid0, splat(u32::MAX), x1, ((t451[8 + j] as u64) << 32 | t451[j] as u64) as i64);
													t452[j] = if t454 { u32::MAX } else { 0 };
												}
												t449 = core::mem::transmute::<[u32; 8], R<1>>(t452);
											} else {
												let t455 = splat64(x1 as usize as u64);
												t449 = idc24d06265ef9807(l, lid0, t443, t455, t448);
											}
											let t456: R<1> = R([vmvnq_u32(t449[0])]);
											t444 = R([vbslq_u32(t443[0], t456[0], t444[0])]);
										}
										let t457: R<1> = R([vandq_u32(t431[0], t444[0])]);
										{
											let t458 = x45;
											x45 = R([vsubq_u32(x45[0], t457[0])]);
										}
										let t459: R<1> = R([vandq_u32(t431[0], live[0])]);
										let t460 = idbb6018b887d2e5d(l, lid0, t459, x66.as_mut_ptr() as *const u8, 0u32);
										x67 = R([vbslq_u32(t459[0], t460[0], x67[0])]);
									}
								}
							}
						}
						let t461: R<1> = R([vbicq_u32(vandq_u32(t215[0], live[0]), t143[0])]);
						if any(&t461) {
							let t462 = if744221f5e55cc53(l, lid0, t461, x0, x4, x5);
							let t463 = core::mem::transmute::<R<1>, [u32; 8]>(t461);
							for j in 0..8 { if t463[j] != 0 { core::ptr::copy(((t462.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x68.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							let t464: R<1> = R([vmvnq_u32(x6[0])]);
							let t465: R<1> = R([vandq_u32(t461[0], t464[0])]);
							if any(&t465) {
								x69 = idbb6018b887d2e5d(l, lid0, t465, x68.as_mut_ptr() as *const u8, 0u32);
								let mut t466 = t465;
								loop {
									let t467 = splat(4294967295u32);
									let t468: R<1> = R([vcneq_u32(x69[0], t467[0])]);
									t466 = R([vandq_u32(t466[0], t468[0])]);
									if !any(&t466) { break; }
									let t469 = i28f2cc2fe7408237(l, lid0, t466, x0, x69);
									let t470 = eq64(t469, x29);
									let t471: R<1> = R([vandq_u32(t466[0], t470[0])]);
									let mut t472: R<1> = t470;
									if any(&t471) {
										let t473 = ia88efc4e3f2d8073(l, lid0, t471, x0, x69);
										let t474 = ge64s(t473, splat64(0i64 as u64));
										t472 = R([vbslq_u32(t471[0], t474[0], t472[0])]);
									}
									let t475: R<1> = R([vandq_u32(t466[0], t472[0])]);
									let mut t476: R<1> = t472;
									if any(&t475) {
										let t477 = splat64(a1 as usize as u64);
										let t478 = splat(a0);
										let t479 = splat(4u32);
										let t480 = ie66e47c31f67939d(l, lid0, t475, t477, t478, x69, t479);
										let t481: R<1>;
										let t482 = bits(&t475);
										if t482.count_ones() <= 2 {
											let t483 = core::mem::transmute::<R<2>, [u32; 16]>(t480);
											let mut t484 = [0u32; 8];
											let mut t485 = t482;
											while t485 != 0 {
												let j = t485.trailing_zeros() as usize;
												t485 &= t485 - 1;
												let t486 = i2010b12be95456c5(l, lid0, splat(u32::MAX), x1, ((t483[8 + j] as u64) << 32 | t483[j] as u64) as i64);
												t484[j] = if t486 { u32::MAX } else { 0 };
											}
											t481 = core::mem::transmute::<[u32; 8], R<1>>(t484);
										} else {
											let t487 = splat64(x1 as usize as u64);
											t481 = idc24d06265ef9807(l, lid0, t475, t487, t480);
										}
										let t488: R<1> = R([vmvnq_u32(t481[0])]);
										t476 = R([vbslq_u32(t475[0], t488[0], t476[0])]);
									}
									let t489: R<1> = R([vandq_u32(t466[0], t476[0])]);
									{
										let t490 = x46;
										x46 = R([vsubq_u32(x46[0], t489[0])]);
									}
									let t491: R<1> = R([vandq_u32(t466[0], live[0])]);
									let t492 = idbb6018b887d2e5d(l, lid0, t491, x68.as_mut_ptr() as *const u8, 0u32);
									x69 = R([vbslq_u32(t491[0], t492[0], x69[0])]);
								}
							}
							let t493 = splat(12u32);
							let t494: R<1> = R([vaddq_u32(x27[0], t493[0])]);
							let t495 = words1(t494);
							stj_u32(t461, x28, |j| (x1 as *mut u8).add(t495[j] as usize * 1));
							let t496 = splat(16u32);
							let t497: R<1> = R([vaddq_u32(x27[0], t496[0])]);
							let t498 = words1(t497);
							stj_u32(t461, x44, |j| (x1 as *mut u8).add(t498[j] as usize * 1));
							let t499 = splat(20u32);
							let t500: R<1> = R([vaddq_u32(x27[0], t499[0])]);
							let t501 = words1(t500);
							stj_u32(t461, x38, |j| (x1 as *mut u8).add(t501[j] as usize * 1));
							let t502: R<1> = R([vaddq_u32(x27[0], t0[0])]);
							let t503 = words1(t502);
							stj_u32(t461, x45, |j| (x1 as *mut u8).add(t503[j] as usize * 1));
							let t504 = splat(36u32);
							let t505: R<1> = R([vaddq_u32(x27[0], t504[0])]);
							let t506 = words1(t505);
							stj_u32(t461, x46, |j| (x1 as *mut u8).add(t506[j] as usize * 1));
							let t507 = splat(24u32);
							let t508: R<1> = R([vaddq_u32(x27[0], t507[0])]);
							let t509 = words1(t508);
							stj_u64(t461, x43, |j| (x1 as *mut u8).add(t509[j] as usize * 1));
						}
					}
					let t510: R<1> = R([vandq_u32(t140[0], live[0])]);
					let t511 = x26;
					x26 = x26.wrapping_add(1u32);
					t140 = R([vandq_u32(t140[0], live[0])]);
				}
				if any(&live) {
					res = R([vbslq_u32(live[0], t4[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `wv_seeds`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id40017037367d227(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: u32) -> u32 {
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
		res = (x0.wrapping_add(532usize) as *const u32).read_unaligned().wrapping_mul(t2);
		return res;
	}
	if ((x4) == (1u32)) {
		res = (x0.wrapping_add(544usize) as *const u32).read_unaligned();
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
		let t5 = iaf5fc2e7cff61c76(l, lid0, live, x0, x2);
		res = (x0.wrapping_add(568usize) as *const u32).read_unaligned().wrapping_sub(t5);
		return res;
	}
	if ((x4) == (2u32)) {
		let t6 = iaf5fc2e7cff61c76(l, lid0, live, x0, x2);
		res = (x0.wrapping_add(552usize) as *const u32).read_unaligned().wrapping_sub(t6);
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
		res = (x0.wrapping_add(560usize) as *const u32).read_unaligned().wrapping_mul((x3.wrapping_add(320usize) as *const u32).read_unaligned());
		return res;
	}
	let t8 = i95883d5f5c3defea(l, lid0, live, x2);
	res = (x0.wrapping_add(560usize) as *const u32).read_unaligned().wrapping_mul(t8);
	return res;
}

/// `ch_fn_swap`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id448eb15a6b06b6c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(1u32);
	let t1 = i3e91ac5fac0f36e0(l, lid0, live, x0, x1, t0);
	let t2: R<1> = R([vshlq_u32(t1[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	let t3: R<1> = R([vandq_u32(t2[0], t0[0])]);
	let t4 = Z1;
	res = R([vcneq_u32(t3[0], t4[0])]);
	return res;
}

/// `wv_kernel`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id46bae68a696b38f(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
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

/// `wv_xknown`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id486bb91e62631e1(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: u32) -> R<1> {
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(x2);
	x3 = i76407ef7fb0397e1(l, lid0, live, x1, t0);
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	let t3 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 120);
	let t4: R<1> = R([x3[0]]);
	let t5 = t3 + cat_w(t4, Z1);
	x4 = lda_u32(t5, live);
	let t6 = splat(1u32);
	let t7: R<1> = R([vceqq_u32(x4[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	if any(&t8) {
		let t9: R<1>;
		let t10 = bits(&t8);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 8];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i88d618e5f0d8cef2(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), x2);
				t11[j] = vgetq_lane_u32::<0>(t13[0]);
			}
			t9 = core::mem::transmute::<[u32; 8], R<1>>(t11);
		} else {
			t9 = if2be57f46fa6b2d9(l, lid0, t8, x0b, x0i, x2);
		}
		let t14 = splat(4294967295u32);
		let t15: R<1> = R([vcneq_u32(t9[0], t14[0])]);
		res = R([vbslq_u32(t8[0], t15[0], res[0])]);
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t16 = splat(2u32);
		let t17: R<1> = R([vceqq_u32(x4[0], t16[0])]);
		let t18 = ix_on(live, t1);
		let t19 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t18, 120);
		let t20 = splat(4u32);
		let t21: R<1> = R([vaddq_u32(x3[0], t20[0])]);
		let t22: R<1> = R([t21[0]]);
		let t23 = t19 + cat_w(t22, Z1);
		let t24 = lda_u32(t23, live);
		let t25 = splat(255u32);
		let t26: R<1> = R([vandq_u32(t24[0], t25[0])]);
		let t27 = ix_on(live, t1);
		let t28 = ld_u32(x0b.wrapping_add(96u64 as usize) as *const u8, t27, 120);
		let t29: R<1> = R([vceqq_u32(t26[0], t28[0])]);
		let t30: R<1> = R([vandq_u32(t17[0], t29[0])]);
		let t31: R<1> = R([vandq_u32(live[0], t30[0])]);
		{
			let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t31[0], t32[0], res[0])]);
			live = R([vbicq_u32(live[0], t31[0])]);
		}
		if any(&live) {
			let t33 = ix_on(live, t1);
			let t34 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t33, 120);
			let t35: R<1>;
			let t36 = bits(&live);
			if t36.count_ones() <= 2 {
				let t37 = core::mem::transmute::<R<2>, [u32; 16]>(t34);
				let t38 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut t39 = [0u32; 8];
				let mut t40 = t36;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					let t41 = id042711a209e12bd(l, lid0, splat(u32::MAX), ((t37[8 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8, t38[j]);
					t39[j] = if t41 { u32::MAX } else { 0 };
				}
				t35 = core::mem::transmute::<[u32; 8], R<1>>(t39);
			} else {
				t35 = i8923314ba697ade8(l, lid0, live, t34, x3);
			}
			res = R([vbslq_u32(live[0], t35[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `merge_ranges_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4be07d0c0711657(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(8u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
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
		let t11 = ia9208c479d1500b2(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia88c326129157283(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i437c2f88c596cfdc(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = i54ce8d1602b191d5(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t21 = splat(8u32);
		let t22: R<1> = R([vaddq_u32(t20[0], t21[0])]);
		let t23: R<1> = R([vcltq_u32(t0[0], t22[0])]);
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		if any(&t24) {
			let t25 = ic38f217fa0734f66(l, lid0, t24, t11.as_ptr() as *const u8, 0u32, x13);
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
				i62b18ab8fea6f35a(l, lid0, t24, x13, t19.as_ptr() as *const u8, 0u32, t25.as_ptr() as *const u8, 0u32, x10);
			}
		}
		let t30 = i0dde794b64ee3e35(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t31 = ix_on(live, t13);
		let t32 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t31, 216);
		let t33 = i0dde794b64ee3e35(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t34 = ix_on(live, t13);
		let t35 = ld_u32((t33.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t34, 216);
		let t36: R<1> = R([vaddq_u32(t32[0], t35[0])]);
		let t37 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t38: R<1> = R([vmulq_u32(t36[0], t37[0])]);
		let t39: R<1> = R([vcltq_u32(t0[0], t38[0])]);
		let t40: R<1> = R([vandq_u32(live[0], t39[0])]);
		if any(&t40) {
			let t41 = id5ea74a56baa53b1(l, lid0, t40, t11.as_ptr() as *const u8, 0u32, x13);
			let t42 = ix_on(t40, t13);
			let t43 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t42, 64);
			let t44 = ix_on(t40, t13);
			let t45 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t44, 104);
			let t46 = ix_on(t40, t13);
			let t47 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t46, 104);
			let t48: R<1>;
			let t49 = bits(&t40);
			if t49.count_ones() <= 2 {
				let t50 = core::mem::transmute::<R<2>, [u32; 16]>(t43);
				let t51 = core::mem::transmute::<R<1>, [u32; 8]>(t45);
				let t52 = core::mem::transmute::<R<1>, [u32; 8]>(t47);
				let mut t53 = [0u32; 8];
				let mut t54 = t49;
				while t54 != 0 {
					let j = t54.trailing_zeros() as usize;
					t54 &= t54 - 1;
					let t55 = ied48224a11c59d7f(l, lid0, splat(u32::MAX), ((t50[8 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8, 32u32, t51[j], t52[j]);
					t53[j] = t55;
				}
				t48 = core::mem::transmute::<[u32; 8], R<1>>(t53);
			} else {
				t48 = i869658fcd4733343(l, lid0, t40, t43, 32u32, t45, t47);
			}
			iff6d9472492c11ee(l, lid0, t40, x13, t19.as_ptr() as *const u8, 0u32, t41.as_ptr() as *const u8, 0u32, t48, x10);
		}
	}
}

/// `consolidate_encwords_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4e2c5e1b7cd7b49(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(8u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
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
		let t11 = ia9208c479d1500b2(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia88c326129157283(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i437c2f88c596cfdc(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = iafca8c0ebc765a3d(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		idca3682e3cc14b4f(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x13, x10);
	}
}

/// `desc_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4e36aed394043d9(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let [mut x2, mut x4, mut x5, mut x6] = [Z1; 4];
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x2 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64(8u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x3 = t1;
	let t3 = addrs_w(x3, live);
	x4 = Z1;
	x5 = x2;
	loop {
		let t4: R<1> = R([vcltq_u32(x4[0], x5[0])]);
		let t5: R<1> = R([vandq_u32(t4[0], live[0])]);
		if !any(&t5) { break; }
		let t6: R<1> = R([vaddq_u32(x4[0], x5[0])]);
		x6 = R([vshlq_u32(t6[0], vdupq_n_s32(-1))]);
		let t7: R<1> = R([vshlq_n_u32::<5>(x6[0])]);
		let t8: R<1> = R([vshrq_n_u32::<27>(x6[0])]);
		let t9 = cat_w(t7, t8);
		let t10 = x3 + t9;
		let t11 = lda_u32(t10, live);
		let t12: R<1> = R([vcltq_u32(t11[0], x1[0])]);
		let t13: R<1> = R([vandq_u32(t12[0], live[0])]);
		if any(&t13) {
			let t14 = splat(1u32);
			x4 = R([vaddq_u32(x6[0], t14[0])]);
		} else {
			x5 = x6;
		}
	}
	let t15: R<1> = R([vcltq_u32(x4[0], x2[0])]);
	let t16: R<1> = R([vshlq_n_u32::<5>(x4[0])]);
	let t17: R<1> = R([vshrq_n_u32::<27>(x4[0])]);
	let t18 = cat_w(t16, t17);
	let t19 = x3 + t18;
	let t20 = lda_u32(t19, live);
	let t21: R<1> = R([vceqq_u32(t20[0], x1[0])]);
	let t22: R<1> = R([vandq_u32(t15[0], t21[0])]);
	let mut t23 = Z2;
	let t24: R<1> = R([vandq_u32(live[0], t22[0])]);
	let t25: R<1> = R([vbicq_u32(live[0], t22[0])]);
	{
		let t26: R<1> = R([vshlq_n_u32::<5>(x4[0])]);
		let t27: R<1> = R([vshrq_n_u32::<27>(x4[0])]);
		let t28 = cat_w(t26, t27);
		let t29 = x3 + t28;
		t23 = R(core::array::from_fn(|r| vbslq_u32(t24[0], t29[r], t23[r])));
	}
	{
		let t30 = splat64(0u64);
		t23 = R(core::array::from_fn(|r| vbslq_u32(t25[0], t30[r], t23[r])));
	}
	res = t23;
	return res;
}

/// `ch_agg_result`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4f3d1922b628de7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<2>) -> R<1> {
	let mut x5 = [[0u8; 208]; 8];
	let [mut x6, mut x7] = [Z1; 2];
	let mut x8 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = if744221f5e55cc53(l, lid0, live, x0, x2, x3);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	x6 = idbb6018b887d2e5d(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4: R<1> = R([vcneq_u32(x6[0], t3[0])]);
		t2 = R([vandq_u32(t2[0], t4[0])]);
		if !any(&t2) { break; }
		let mut t5 = Z1;
		let t6 = splat64(x1 as usize as u64);
		let t7 = i8b940927d6db7cbc(l, lid0, t2, x0, t6, x6);
		let t8: R<1> = R([vmvnq_u32(t7[0])]);
		let t9: R<1> = R([vandq_u32(t2[0], t8[0])]);
		if any(&t9) {
			t5 = R([vorrq_u32(t5[0], t9[0])]);
		}
		let t10: R<1> = R([vbicq_u32(vandq_u32(t2[0], live[0]), t5[0])]);
		if any(&t10) {
			let t11 = i28f2cc2fe7408237(l, lid0, t10, x0, x6);
			let t12 = splat64(((-1i32) as i64) as u64);
			let t13 = splat64(((-1i32) as i64) as u64);
			x7 = i8879e90130c64060(l, lid0, t10, x0, x2, x3, t11, t12, t13);
			let t14: R<1> = R([vcneq_u32(x7[0], t3[0])]);
			let t15: R<1> = R([vandq_u32(t10[0], t14[0])]);
			let mut t16: R<1> = t14;
			if any(&t15) {
				let t17 = cat_w(lo(x7), Z1);
				let t18 = i3fa33d6c9ecdfd8b(l, lid0, t15, x0, x2, t17, &mut x8);
				let t19 = splat(1u32);
				let t20: R<1> = R([vceqq_u32(t18[0], t19[0])]);
				t16 = R([vbslq_u32(t15[0], t20[0], t16[0])]);
			}
			let t21 = eq64(x8, x4);
			let t22: R<1> = R([vandq_u32(t16[0], t21[0])]);
			let t23: R<1> = R([vandq_u32(t10[0], t22[0])]);
			{
				let t24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t23[0], t24[0], res[0])]);
				live = R([vbicq_u32(live[0], t23[0])]);
			}
		}
		let t25: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t26 = idbb6018b887d2e5d(l, lid0, t25, x5.as_mut_ptr() as *const u8, 0u32);
		x6 = R([vbslq_u32(t25[0], t26[0], x6[0])]);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		let t27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `sk_label_add`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4f92de0a7d7b1fd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64, x2: u64) -> bool {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = i0811a12302195364(l, lid0, live, x1);
	if !(t0) {
		res = 0i32 != 0;
		return res;
	}
	let mut t1: bool = (x0.wrapping_add(56usize) as *const u64).read_unaligned() >= 1024u64;
	if t1 {
		let t2 = if83b8e17a12650f2(l, lid0, live, x0, x1);
		t1 = (x0.wrapping_add(18768usize).wrapping_add((t2 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() == (-1i64);
	}
	if t1 {
		res = 0i32 != 0;
		return res;
	}
	ia24cedc4624d8b5a(l, lid0, live, x0);
	x3 = if83b8e17a12650f2(l, lid0, live, x0, x1);
	if (((x0.wrapping_add(18768usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((0u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) == (-1i64)) {
		(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x1);
		(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(0i64);
		let t3 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
		(x0.wrapping_add(56usize) as *mut u64).write_unaligned((x0.wrapping_add(56usize) as *const u64).read_unaligned().wrapping_add(1u64));
	} else {
		if (((x0.wrapping_add(18768usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) == (0i64)) {
			let t4 = (x0.wrapping_add(72usize) as *const u64).read_unaligned();
			(x0.wrapping_add(72usize) as *mut u64).write_unaligned((x0.wrapping_add(72usize) as *const u64).read_unaligned().wrapping_sub(1u64));
		}
	}
	x4 = (x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
	(x0.wrapping_add(64usize) as *mut u64).write_unaligned((x0.wrapping_add(64usize) as *const u64).read_unaligned().wrapping_add(2u64.wrapping_mul(x4).wrapping_mul(x2).wrapping_add(x2.wrapping_mul(x2))));
	(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned((x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_add(x2 as i64));
	res = 1i32 != 0;
	return res;
}

/// `consolidate_passes_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4fd35a742af0df6(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(8u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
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
		let t11 = ia9208c479d1500b2(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia88c326129157283(l, lid0, live, t12, t15);
		let t17 = ix_on(live, t13);
		x12_0 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t17, 64);
		let t18 = addrs_w(x12_0, live);
		let t19 = ix_on(live, t13);
		x12_16 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16) as *const u8, t19, 64);
		let t20 = ix_on(live, t13);
		x12_20 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(20) as *const u8, t20, 64);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t21 = ix_on(live, t13);
		let t22 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t21, 48);
		i6465de852a5e2b3a(l, lid0, live, t11.as_ptr() as *const u8, 0u32, x12_0, 12u32, x12_0, x12_16, x12_20, t22, x10);
	}
}

/// `po_rows`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id532067d81198afb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: u32) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let [mut x3, mut x4, mut x5] = [Z1; 3];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(x2);
	let t1 = i02ac22158516dd96(l, lid0, live, x0, x1b, x1i, t0, &mut x3, &mut x4);
	let t2 = splat(4294967295u32);
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = splat64(0u64);
		res = R(core::array::from_fn(|r| vbslq_u32(t4[0], t5[r], res[r])));
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6: R<1> = R([vcneq_u32(x4[0], t2[0])]);
		let mut t7 = Z1;
		let t8: R<1> = R([vandq_u32(live[0], t6[0])]);
		let t9: R<1> = R([vbicq_u32(live[0], t6[0])]);
		{
			t7 = R([vbslq_u32(t8[0], x4[0], t7[0])]);
		}
		{
			t7 = R([vbslq_u32(t9[0], x3[0], t7[0])]);
		}
		x5 = t7;
		let t10: R<1> = R([vceqq_u32(x5[0], t2[0])]);
		let mut t11 = Z2;
		let t12: R<1> = R([vandq_u32(live[0], t10[0])]);
		let t13: R<1> = R([vbicq_u32(live[0], t10[0])]);
		{
			let t14 = splat64(0u64);
			t11 = R(core::array::from_fn(|r| vbslq_u32(t12[0], t14[r], t11[r])));
		}
		if any(&t13) {
			let t15: R<2>;
			let t16 = bits(&t13);
			if t16.count_ones() <= 2 {
				let t17 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut t18 = [0u32; 16];
				let mut t19 = t16;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = i9b8d4633cf82c54d(l, lid0, splat(u32::MAX), a0, t17[j], 0u64, 0u32);
					t18[j] = vgetq_lane_u32::<0>(t20[0]);
					t18[8 + j] = vgetq_lane_u32::<0>(t20[1]);
				}
				t15 = core::mem::transmute::<[u32; 16], R<2>>(t18);
			} else {
				let t21 = splat64(0u64);
				let t22 = Z1;
				t15 = i3cb689788e56046e(l, lid0, t13, a0, x5, t21, t22);
			}
			t11 = R(core::array::from_fn(|r| vbslq_u32(t13[0], t15[r], t11[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t11[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_f16_ld`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id54357cdfcf8d192(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>, x3: R<1>, x4: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = if247f00e12432f3f(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `rl_find`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5731f759ce68c43(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(4294967295u32);
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x2 = 0u32;
		let mut t4 = live;
		loop {
			let t5: R<1>;
			let t6 = bits(&t4);
			if t6.count_ones() <= 2 {
				let t7 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let mut t8 = [0u32; 8];
				let mut t9 = t6;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i0b93bd43c346be7b(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8);
					t8[j] = t10;
				}
				t5 = core::mem::transmute::<[u32; 8], R<1>>(t8);
			} else {
				t5 = i7565f67111ae4a23(l, lid0, t4, x0);
			}
			let t11 = splat(x2);
			let t12: R<1> = R([vcltq_u32(t11[0], t5[0])]);
			t4 = R([vandq_u32(t4[0], t12[0])]);
			if !any(&t4) { break; }
			let t13: R<1>;
			let t14 = bits(&t4);
			if t14.count_ones() <= 2 {
				let t15 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let mut t16 = [0u32; 8];
				let mut t17 = t14;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8, x2, 0u32);
					t16[j] = t18;
				}
				t13 = core::mem::transmute::<[u32; 8], R<1>>(t16);
			} else {
				let t19 = splat(x2);
				t13 = i5fc9e3d704c246fd(l, lid0, t4, x0, t19, 0u32);
			}
			let t20: R<1> = R([vceqq_u32(t13[0], x1[0])]);
			let t21: R<1> = R([vandq_u32(t4[0], t20[0])]);
			{
				let t22 = splat(x2);
				res = R([vbslq_u32(t21[0], t22[0], res[0])]);
				live = R([vbicq_u32(live[0], t21[0])]);
			}
			let t23: R<1> = R([vandq_u32(t4[0], live[0])]);
			let t24 = x2;
			x2 = x2.wrapping_add(1u32);
			t4 = R([vandq_u32(t4[0], live[0])]);
		}
		if any(&live) {
			let t25 = splat(4294967295u32);
			res = R([vbslq_u32(live[0], t25[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `layer_entries`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id58af15ebada9a13(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if a0 {
		t0 = 0u32;
	} else {
		t0 = (a1.wrapping_add(36usize) as *const u32).read_unaligned();
	}
	res = t0;
	return res;
}

/// `parts_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id58c46b49e6c4cec(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if (8u32) == 8u32 && ((x1.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x0 as *const u8).add((x1.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
		let t2 = vld2q_u32((t1 as *const u32).add(0));
		t0 = R([t2.0, t2.1]);
	} else {
		let mut t3 = Z2;
		if ((x1.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t4 = (x0 as *const u8).add((x1.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
			let t5 = (8u32 as usize) * 1;
			t3 = ldj_u64(|j| t4.add(j * t5) as *const u8);
		} else {
			let t6: R<1> = R([vmlaq_u32(vdupq_n_u32(x1.wrapping_mul(8u32).wrapping_add(336u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
			let t7 = ix_on(live, t6);
			t3 = ld_u64(x0 as *const u8, t7, 1);
		}
		t0 = t3;
	}
	res = t0;
	return res;
}

/// `layer_part_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id592426fc17609d1(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t1, 208);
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
		let t10 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t9, 208);
		let t11 = i3ae6ded38415a018(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t11[r], t5[r])));
	}
	res = t5;
	return res;
}


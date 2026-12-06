//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `text_same`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idfce1e775d109b6b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<1> {
	let mut x2 = [[0u8; 40]; 8];
	let mut x3 = [[0u8; 40]; 8];
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = if580de80def9e568(l, lid0, live, x0b, x0i);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)), ((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *mut u8, 40); } }
	let t2 = if580de80def9e568(l, lid0, live, x1b, x1i);
	let t3 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t3[j] != 0 { core::ptr::copy(((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)), ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *mut u8, 40); } }
	let mut t4 = live;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t4 = R([vandq_u32(t4[0], t5[0])]);
		if !any(&t4) { break; }
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10: *const u8 = ((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t11 = i3d2e7eeda0beb197(l, lid0, t10);
				t8[j] = t11 as u32;
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			t6 = ie77d86d0ca9afba0(l, lid0, t4, x2.as_mut_ptr() as *const u8, 0u32);
		}
		x4 = t6;
		let t12: R<1>;
		let t13 = bits(&t4);
		if t13.count_ones() <= 2 {
			let mut t14 = [0u32; 8];
			let mut t15 = t13;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16: *const u8 = ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t17 = i3d2e7eeda0beb197(l, lid0, t16);
				t14[j] = t17 as u32;
			}
			t12 = core::mem::transmute::<[u32; 8], R<1>>(t14);
		} else {
			t12 = ie77d86d0ca9afba0(l, lid0, t4, x3.as_mut_ptr() as *const u8, 0u32);
		}
		x5 = t12;
		let t18: R<1> = R([vcneq_u32(x4[0], x5[0])]);
		let t19: R<1> = R([vandq_u32(t4[0], t18[0])]);
		{
			let t20 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t19[0], t20[0], res[0])]);
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		let t21: R<1> = R([vandq_u32(t4[0], live[0])]);
		if any(&t21) {
			let t22 = splat(0i32 as u32);
			let t23: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x4[0]), vreinterpretq_s32_u32(t22[0]))]);
			let t24: R<1> = R([vandq_u32(t21[0], t23[0])]);
			{
				let t25 = splat((-1i32) as u32);
				let t26: R<1> = R([vceqq_u32(x4[0], t25[0])]);
				res = R([vbslq_u32(t24[0], t26[0], res[0])]);
				live = R([vbicq_u32(live[0], t24[0])]);
			}
		}
		let t27: R<1> = R([vandq_u32(t4[0], live[0])]);
		t4 = R([vandq_u32(t4[0], live[0])]);
	}
	res
}

/// `own_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idfe24faea021c286(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 120);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 120);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t9, 120);
		let t11 = splat(4u32);
		let t12: R<1> = R([vmulq_u32(t11[0], x1[0])]);
		let t13: R<1> = R([vaddq_u32(t10[0], t12[0])]);
		let t14: R<1> = R([t13[0]]);
		let t15 = t8 + cat_w(t14, Z1);
		let t16 = lda_u32(t15, t5);
		let t17 = if80f86ec183260c0(l, lid0, t5, x0b.wrapping_add(32u64 as usize), x0i, t16, x2);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t17[r], t4[r])));
	}
	if any(&t6) {
		let t18 = ix_on(t6, t0);
		let t19 = ld_u64(x0b as *const u8, t18, 120);
		let t20 = ix_on(t6, t0);
		let t21 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 120);
		let t22: R<2>;
		let t23 = bits(&t6);
		if t23.count_ones() <= 2 {
			let t24 = core::mem::transmute::<R<2>, [u32; 16]>(t19);
			let t25 = core::mem::transmute::<R<1>, [u32; 8]>(t21);
			let t26 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let t27 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t28 = [0u32; 16];
			let mut t29 = t23;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i7a883994139c7412(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], t26[j], t27[j]);
				t28[j] = vgetq_lane_u32::<0>(t30[0]);
				t28[8 + j] = vgetq_lane_u32::<0>(t30[1]);
			}
			t22 = core::mem::transmute::<[u32; 16], R<2>>(t28);
		} else {
			t22 = i5d27fc58b0be2896(l, lid0, t6, t19, t21, x1, x2);
		}
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t22[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `wave_head_write_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0622745335ff386(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x27: [R<1>; 6] = [Z1; 6];
	let mut x41 = [[0u8; 208]; 8];
	let mut x63 = [[0u8; 128]; 8];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x25: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x48: u32 = 0;
	let mut x50: u32 = 0;
	let mut x55: u32 = 0;
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let mut x67: u32 = 0;
	let [mut x17, mut x20, mut x21, mut x22, mut x23, mut x24, mut x26, mut x28, mut x29, mut x30, mut x31, mut x34, mut x35, mut x36, mut x42, mut x43, mut x44, mut x51, mut x56, mut x60, mut x61, mut x62, mut x65] = [Z1; 23];
	let [mut x32, mut x33, mut x37, mut x40, mut x45, mut x46, mut x47, mut x49, mut x52, mut x53, mut x54, mut x57, mut x64, mut x66] = [Z2; 14];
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = splat64(x15 as usize as u64);
		let t12 = splat(3u32);
		let t13 = i5eb6b67aede8ef98(l, lid0, live, t11, t0, t12);
		let t14 = ix_on(live, t13);
		x17 = ld_u32(x15 as *const u8, t14, 1);
		let t15: R<1> = R([vshlq_u32(x17[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
		let t16 = splat(6u32);
		let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
		{
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		if any(&live) {
			x18 = (arg2 as *const u32).read_unaligned();
			x19 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
			x20 = i5d4b6f6fcc7c03a8(l, lid0, live, x11, x14, x15, t0, x18);
			x21 = i52f457392fe6e064(l, lid0, live, x11, x14, x15, t0, x18, x19);
			let t19 = ic1ed42fd1b467e8a(l, lid0, live, x21);
			let t20: R<1> = R([vmvnq_u32(t19[0])]);
			let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
			{
				live = R([vbicq_u32(live[0], t21[0])]);
			}
			if any(&live) {
				let t22 = splat64(x15 as usize as u64);
				let t23 = Z1;
				let t24 = i5eb6b67aede8ef98(l, lid0, live, t22, t0, t23);
				let t25 = ix_on(live, t24);
				let t26 = ld_u32(x15 as *const u8, t25, 1);
				let t27 = splat64(x11 as usize as u64);
				let t28 = splat(x18);
				x22 = ibc0c30cbf3bd0e8e(l, lid0, live, t27, t26, t28);
				let t29 = splat(268435455u32);
				x23 = R([vandq_u32(x17[0], t29[0])]);
				let t30 = splat64(x11 as usize as u64);
				x24 = i6b371e870e33c626(l, lid0, live, t30, x22);
				let t31 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t32 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t33 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t34 = ie9b6294900e29a40(l, lid0, live, arg1, t31, t32, 5u32, x19, 2u32, t33);
				let t35 = splat(x19.wrapping_mul(8u32));
				let t36: R<1> = R([vaddq_u32(t35[0], x21[0])]);
				let t37 = splat64(x14 as usize as u64);
				x26 = i34384edc517d1117(l, lid0, live, t37, t36);
				let t38 = id37f2151bf82602a(l, lid0, live, x11, x22);
				let t39: R<1> = R([vandq_u32(live[0], t38[0])]);
				if any(&t39) {
					let t40 = t34.as_ptr();
					x28 = i894f89e1ab791b86(l, lid0, t39, arg0, x11, x12, x13, x14, t40, x15, x16, t0, x18, x19, &mut x27);
					let t41 = splat(4294967295u32);
					let t42: R<1> = R([vceqq_u32(x28[0], t41[0])]);
					let t43: R<1> = R([vandq_u32(t39[0], t42[0])]);
					{
						live = R([vbicq_u32(live[0], t43[0])]);
					}
					let t44: R<1> = R([vandq_u32(t39[0], live[0])]);
					if any(&t44) {
						let t45 = x27[1];
						let t46 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
						let t47 = i7bdb71eb5cab45d5(l, lid0, t44, x16, x28, t45, t46, &mut x29, &mut x32, &mut x30, &mut x33, &mut x31);
						let t48: R<1>;
						let t49 = bits(&t44);
						if t49.count_ones() <= 2 {
							let t50 = core::mem::transmute::<R<1>, [u32; 8]>(x28);
							let mut t51 = [0u32; 8];
							let mut t52 = t49;
							while t52 != 0 {
								let j = t52.trailing_zeros() as usize;
								t52 &= t52 - 1;
								let t53 = i0e792f2cc39c296f(l, lid0, splat(u32::MAX), x16, t50[j]);
								t51[j] = t53;
							}
							t48 = core::mem::transmute::<[u32; 8], R<1>>(t51);
						} else {
							t48 = i2566268ce603d243(l, lid0, t44, x16, x28);
						}
						let t54 = splat(9u32);
						let t55: R<1> = R([vaddq_u32(x27[1][0], t54[0])]);
						let t56 = splat(8u32);
						let t57: R<1> = R([vmulq_u32(t56[0], t55[0])]);
						let t58: R<1> = R([vaddq_u32(t48[0], t57[0])]);
						let t59 = ix_on(t44, t58);
						let t60 = ld_u64(x16 as *const u8, t59, 1);
						x34 = R([t60[0]]);
						let t61: R<1>;
						let t62 = bits(&t44);
						if t62.count_ones() <= 2 {
							let t63 = core::mem::transmute::<R<1>, [u32; 8]>(x28);
							let mut t64 = [0u32; 8];
							let mut t65 = t62;
							while t65 != 0 {
								let j = t65.trailing_zeros() as usize;
								t65 &= t65 - 1;
								let t66 = i0e792f2cc39c296f(l, lid0, splat(u32::MAX), x16, t63[j]);
								t64[j] = t66;
							}
							t61 = core::mem::transmute::<[u32; 8], R<1>>(t64);
						} else {
							t61 = i2566268ce603d243(l, lid0, t44, x16, x28);
						}
						x35 = t61;
						let t67: R<1>;
						let t68 = bits(&t44);
						if t68.count_ones() <= 2 {
							let t69 = core::mem::transmute::<R<1>, [u32; 8]>(x28);
							let mut t70 = [0u32; 8];
							let mut t71 = t68;
							while t71 != 0 {
								let j = t71.trailing_zeros() as usize;
								t71 &= t71 - 1;
								let t72 = i0e792f2cc39c296f(l, lid0, splat(u32::MAX), x16, t69[j]);
								t70[j] = t72;
							}
							t67 = core::mem::transmute::<[u32; 8], R<1>>(t70);
						} else {
							t67 = i2566268ce603d243(l, lid0, t44, x16, x28);
						}
						let t73 = splat(10u32);
						let t74: R<1> = R([vaddq_u32(x27[1][0], t73[0])]);
						let t75: R<1> = R([vmulq_u32(t56[0], t74[0])]);
						let t76: R<1> = R([vaddq_u32(t67[0], t75[0])]);
						let t77 = ix_on(t44, t76);
						let t78 = ld_u64(x16 as *const u8, t77, 1);
						x36 = R([t78[0]]);
						let t79: R<1> = R([vcneq_u32(x34[0], t29[0])]);
						let t80: R<1> = R([vorrq_u32(x29[0], x30[0])]);
						let t81: R<1> = R([vandq_u32(t79[0], t80[0])]);
						let t82: R<1> = R([vandq_u32(t44[0], t81[0])]);
						if any(&t82) {
							let t83 = splat(5u32);
							let t84: R<1> = R([vaddq_u32(t83[0], x27[4][0])]);
							let t85 = ix_on(t82, t84);
							let t86 = arg1 as *const u32;
							let mut t87 = Z1;
							let t88 = words1(t85);
							t87 = ldj_u32(|j| t86.add(t88[j] as usize) as *const u8);
							let t89: R<2>;
							let t90 = bits(&t82);
							if t90.count_ones() <= 2 {
								let t91 = core::mem::transmute::<R<1>, [u32; 8]>(t87);
								let mut t92 = [0u32; 16];
								let mut t93 = t90;
								while t93 != 0 {
									let j = t93.trailing_zeros() as usize;
									t93 &= t93 - 1;
									let t94 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t91[j]);
									let t95: u64 = t94 as usize as u64;
									t92[j] = t95 as u32;
									t92[8 + j] = (t95 >> 32) as u32;
								}
								t89 = core::mem::transmute::<[u32; 16], R<2>>(t92);
							} else {
								let t96 = splat64(arg0 as usize as u64);
								t89 = i46ba30499d95dd4a(l, lid0, t82, t96, t87);
							}
							x37 = t89;
							let t97 = addrs_w(x37, t82);
							x38 = 0u32;
							loop {
								if !(x38 < 2u32) { break; }
								let mut t98 = Z1;
								let t99: R<1>;
								if ((x38) == (0u32)) {
									t99 = R([vshrq_n_u32::<31>(x29[0])]);
								} else {
									t99 = R([vshrq_n_u32::<31>(x30[0])]);
								}
								let t100: R<1> = R([vtstq_u32(t99[0], t99[0])]);
								let t101: R<1> = R([vmvnq_u32(t100[0])]);
								let t102: R<1> = R([vandq_u32(t82[0], t101[0])]);
								if any(&t102) {
									t98 = R([vorrq_u32(t98[0], t102[0])]);
								}
								let t103: R<1> = R([vbicq_u32(vandq_u32(t82[0], live[0]), t98[0])]);
								if any(&t103) {
									x39 = 0u32;
									let mut t104 = t103;
									loop {
										let t105 = splat(x39);
										let t106: R<1> = R([vcltq_u32(t105[0], x27[1][0])]);
										t104 = R([vandq_u32(t104[0], t106[0])]);
										if !any(&t104) { break; }
										let t107 = splat(8u32.wrapping_mul(x39));
										let t108: R<1> = R([vaddq_u32(x35[0], t107[0])]);
										let t109 = ix_on(t104, t108);
										let t110 = ld_u64(x16 as *const u8, t109, 1);
										let t111 = bits(&t104);
										if t111.count_ones() <= 2 {
											let t112 = core::mem::transmute::<R<2>, [u32; 16]>(x37);
											let t113 = core::mem::transmute::<R<1>, [u32; 8]>(x34);
											let t114 = core::mem::transmute::<R<2>, [u32; 16]>(t110);
											let mut t115 = t111;
											while t115 != 0 {
												let j = t115.trailing_zeros() as usize;
												t115 &= t115 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t112[8 + j] as u64) << 32 | t112[j] as u64) as usize as *const u8, t113[j], x39, ((t114[8 + j] as u64) << 32 | t114[j] as u64) as i64);
											}
										} else {
											let t116 = splat(x39);
											ieada0311f9031904(l, lid0, t104, x37, x34, t116, t110);
										}
										let t117: R<1> = R([vandq_u32(t104[0], live[0])]);
										let t118 = x39;
										x39 = x39.wrapping_add(1u32);
									}
									let t119: R<2>;
									if ((x38) == (0u32)) {
										t119 = x32;
									} else {
										t119 = x33;
									}
									let t120 = bits(&t103);
									if t120.count_ones() <= 2 {
										let t121 = core::mem::transmute::<R<2>, [u32; 16]>(x37);
										let t122 = core::mem::transmute::<R<1>, [u32; 8]>(x34);
										let t123 = core::mem::transmute::<R<1>, [u32; 8]>(x27[1]);
										let t124 = core::mem::transmute::<R<2>, [u32; 16]>(t119);
										let mut t125 = t120;
										while t125 != 0 {
											let j = t125.trailing_zeros() as usize;
											t125 &= t125 - 1;
											ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t121[8 + j] as u64) << 32 | t121[j] as u64) as usize as *const u8, t122[j], t123[j], ((t124[8 + j] as u64) << 32 | t124[j] as u64) as i64);
										}
									} else {
										ieada0311f9031904(l, lid0, t103, x37, x34, x27[1], t119);
									}
									let t126: i32;
									if ((x38) == (0u32)) {
										t126 = -1i32;
									} else {
										t126 = 1i32;
									}
									let t127 = splat(t126 as u32);
									iaee5656c67a2d849(l, lid0, t103, x37, x34, t127);
									let t128 = x34;
									x34 = R([vsubq_u32(x34[0], t103[0])]);
								}
								let t129 = x38;
								x38 = x38.wrapping_add(1u32);
							}
						}
						let t130: R<1> = R([vcneq_u32(x36[0], t29[0])]);
						let t131: R<1> = R([vandq_u32(x31[0], t130[0])]);
						let t132: R<1> = R([vandq_u32(t44[0], t131[0])]);
						if any(&t132) {
							let t133: R<2>;
							let t134 = bits(&t132);
							if t134.count_ones() <= 2 {
								let mut t135 = [0u32; 16];
								let mut t136 = t134;
								while t136 != 0 {
									let j = t136.trailing_zeros() as usize;
									t136 &= t136 - 1;
									let t137 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t138: u64 = t137 as usize as u64;
									t135[j] = t138 as u32;
									t135[8 + j] = (t138 >> 32) as u32;
								}
								t133 = core::mem::transmute::<[u32; 16], R<2>>(t135);
							} else {
								let t139 = i23fa898e87babca6(l, lid0, t132, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
								t133 = splat64(t139 as usize as u64);
							}
							x40 = t133;
							let t140 = addrs_w(x40, t132);
							let t141: R<1>;
							let t142 = bits(&t132);
							if t142.count_ones() <= 2 {
								let t143 = core::mem::transmute::<R<1>, [u32; 8]>(x27[3]);
								let mut t144 = [0u32; 8];
								let mut t145 = t142;
								while t145 != 0 {
									let j = t145.trailing_zeros() as usize;
									t145 &= t145 - 1;
									let t146 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, t143[j], 2u32);
									t144[j] = t146;
								}
								t141 = core::mem::transmute::<[u32; 8], R<1>>(t144);
							} else {
								let t147 = splat64(x14 as usize as u64);
								t141 = i5fc9e3d704c246fd(l, lid0, t132, t147, x27[3], 2u32);
							}
							let t148 = i22aa461a083dab99(l, lid0, t132, arg0, t141, x16, x35, x27[1]);
							let t149 = core::mem::transmute::<R<1>, [u32; 8]>(t132);
							for j in 0..8 { if t149[j] != 0 { core::ptr::copy(((t148.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x41.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							let t150: R<1> = R([vmulq_u32(t56[0], x36[0])]);
							let t151: R<1> = R([vaddq_u32(t150[0], t23[0])]);
							let t152 = splat(4u32);
							let t153: R<1> = R([vmulq_u32(t152[0], t151[0])]);
							let t154 = splat(480u32);
							let t155: R<1> = R([vaddq_u32(t154[0], t153[0])]);
							let t156: R<1> = R([t155[0]]);
							let t157 = x40 + cat_w(t156, Z1);
							sta_u32(t157, t132, x27[3]);
							let t158 = i2b3b70dd274c23c8(l, lid0, t132, x41.as_mut_ptr() as *const u8, 0u32);
							let t159: R<1> = R([vmulq_u32(t56[0], x36[0])]);
							let t160 = splat(1u32);
							let t161: R<1> = R([vaddq_u32(t159[0], t160[0])]);
							let t162: R<1> = R([vmulq_u32(t152[0], t161[0])]);
							let t163: R<1> = R([vaddq_u32(t154[0], t162[0])]);
							let t164: R<1> = R([t163[0]]);
							let t165 = x40 + cat_w(t164, Z1);
							sta_u32(t165, t132, t158);
							let t166: R<1> = R([vmulq_u32(t56[0], x36[0])]);
							let t167 = splat(2u32);
							let t168: R<1> = R([vaddq_u32(t166[0], t167[0])]);
							let t169: R<1> = R([vmulq_u32(t152[0], t168[0])]);
							let t170: R<1> = R([vaddq_u32(t154[0], t169[0])]);
							let t171: R<1> = R([t170[0]]);
							let t172 = x40 + cat_w(t171, Z1);
							sta_u32(t172, t132, t23);
							let t173: R<1> = R([vmulq_u32(t56[0], x36[0])]);
							let t174: R<1> = R([vaddq_u32(t173[0], t12[0])]);
							let t175: R<1> = R([vmulq_u32(t152[0], t174[0])]);
							let t176: R<1> = R([vaddq_u32(t154[0], t175[0])]);
							let t177: R<1> = R([t176[0]]);
							let t178 = x40 + cat_w(t177, Z1);
							sta_u32(t178, t132, t29);
							let t179: R<1> = R([vmulq_u32(t56[0], x36[0])]);
							let t180: R<1> = R([vaddq_u32(t179[0], t152[0])]);
							let t181: R<1> = R([vmulq_u32(t152[0], t180[0])]);
							let t182: R<1> = R([vaddq_u32(t154[0], t181[0])]);
							let t183: R<1> = R([t182[0]]);
							let t184 = x40 + cat_w(t183, Z1);
							sta_u32(t184, t132, t23);
							let t185: R<1> = R([vmulq_u32(t56[0], x36[0])]);
							let t186 = splat(5u32);
							let t187: R<1> = R([vaddq_u32(t185[0], t186[0])]);
							let t188: R<1> = R([vmulq_u32(t152[0], t187[0])]);
							let t189: R<1> = R([vaddq_u32(t154[0], t188[0])]);
							let t190: R<1> = R([t189[0]]);
							let t191 = x40 + cat_w(t190, Z1);
							sta_u32(t191, t132, t56);
							let t192: R<1> = R([vmulq_u32(t56[0], x36[0])]);
							let t193: R<1> = R([vaddq_u32(t192[0], t16[0])]);
							let t194: R<1> = R([vmulq_u32(t152[0], t193[0])]);
							let t195: R<1> = R([vaddq_u32(t154[0], t194[0])]);
							let t196: R<1> = R([t195[0]]);
							let t197 = x40 + cat_w(t196, Z1);
							sta_u32(t197, t132, t23);
							let t198: R<1> = R([vmulq_u32(t56[0], x36[0])]);
							let t199 = splat(7u32);
							let t200: R<1> = R([vaddq_u32(t198[0], t199[0])]);
							let t201: R<1> = R([vmulq_u32(t152[0], t200[0])]);
							let t202: R<1> = R([vaddq_u32(t154[0], t201[0])]);
							let t203: R<1> = R([t202[0]]);
							let t204 = x40 + cat_w(t203, Z1);
							sta_u32(t204, t132, t23);
						}
						live = R([vbicq_u32(live[0], t44[0])]);
					}
				}
				if any(&live) {
					let t205 = i4abf703d0837b218(l, lid0, live, x11, x22);
					let t206: R<1> = R([vandq_u32(live[0], t205[0])]);
					if any(&t206) {
						x42 = ibd67e0a7027380e1(l, lid0, t206, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, x16, x10, x18, x19);
						let t207 = splat(1u32);
						x43 = R([vsubq_u32(x24[0], t207[0])]);
						let t208 = splat(4294967295u32);
						let t209: R<1> = R([vceqq_u32(x42[0], t208[0])]);
						let t210: R<1> = R([vceqq_u32(x23[0], t29[0])]);
						let t211: R<1> = R([vorrq_u32(t209[0], t210[0])]);
						let t212 = splat(268435454u32);
						let t213: R<1> = R([vceqq_u32(x23[0], t212[0])]);
						let t214: R<1> = R([vorrq_u32(t211[0], t213[0])]);
						let t215: R<1> = R([vandq_u32(t206[0], t214[0])]);
						{
							live = R([vbicq_u32(live[0], t215[0])]);
						}
						let t216: R<1> = R([vandq_u32(t206[0], live[0])]);
						if any(&t216) {
							let t217: R<1>;
							let t218 = bits(&t216);
							if t218.count_ones() <= 2 {
								let t219 = core::mem::transmute::<R<1>, [u32; 8]>(x42);
								let mut t220 = [0u32; 8];
								let mut t221 = t218;
								while t221 != 0 {
									let j = t221.trailing_zeros() as usize;
									t221 &= t221 - 1;
									let t222 = ia9eea6f7ff942b5a(l, lid0, splat(u32::MAX), x16, t219[j]);
									t220[j] = t222;
								}
								t217 = core::mem::transmute::<[u32; 8], R<1>>(t220);
							} else {
								t217 = ibd061457d81b382a(l, lid0, t216, x16, x42);
							}
							x44 = t217;
							let t223 = splat(8u32);
							let t224: R<1> = R([vmulq_u32(t223[0], x43[0])]);
							let t225: R<1> = R([vaddq_u32(x44[0], t224[0])]);
							let t226 = ix_on(t216, t225);
							x45 = ld_u64(x16 as *const u8, t226, 1);
							let t227: R<2>;
							let t228 = bits(&t216);
							if t228.count_ones() <= 2 {
								let t229 = core::mem::transmute::<R<1>, [u32; 8]>(x42);
								let mut t230 = [0u32; 16];
								let mut t231 = t228;
								while t231 != 0 {
									let j = t231.trailing_zeros() as usize;
									t231 &= t231 - 1;
									let t232 = i6b5f42f5580ce218(l, lid0, splat(u32::MAX), x16, t229[j]);
									let t233: u64 = t232 as u64;
									t230[j] = t233 as u32;
									t230[8 + j] = (t233 >> 32) as u32;
								}
								t227 = core::mem::transmute::<[u32; 16], R<2>>(t230);
							} else {
								t227 = i3428aa567cd1dffa(l, lid0, t216, x16, x42);
							}
							x46 = x45 + t227;
							let t234 = splat(5u32);
							let t235: R<1> = R([vaddq_u32(t234[0], x21[0])]);
							let t236 = ix_on(t216, t235);
							let t237 = arg1 as *const u32;
							let mut t238 = Z1;
							let t239 = words1(t236);
							t238 = ldj_u32(|j| t237.add(t239[j] as usize) as *const u8);
							let t240: R<2>;
							let t241 = bits(&t216);
							if t241.count_ones() <= 2 {
								let t242 = core::mem::transmute::<R<1>, [u32; 8]>(t238);
								let mut t243 = [0u32; 16];
								let mut t244 = t241;
								while t244 != 0 {
									let j = t244.trailing_zeros() as usize;
									t244 &= t244 - 1;
									let t245 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t242[j]);
									let t246: u64 = t245 as usize as u64;
									t243[j] = t246 as u32;
									t243[8 + j] = (t246 >> 32) as u32;
								}
								t240 = core::mem::transmute::<[u32; 16], R<2>>(t243);
							} else {
								let t247 = splat64(arg0 as usize as u64);
								t240 = i46ba30499d95dd4a(l, lid0, t216, t247, t238);
							}
							x47 = t240;
							let t248 = addrs_w(x47, t216);
							x48 = 0u32;
							loop {
								if !(x48 < 2u32) { break; }
								let mut t249 = Z1;
								let t250: R<2>;
								if ((x48) == (0u32)) {
									t250 = x45;
								} else {
									t250 = x46;
								}
								x49 = t250;
								let t251 = eq64(x49, splat64(0i64 as u64));
								let t252: R<1> = R([vandq_u32(t216[0], t251[0])]);
								if any(&t252) {
									t249 = R([vorrq_u32(t249[0], t252[0])]);
								}
								let t253: R<1> = R([vbicq_u32(vandq_u32(t216[0], live[0]), t249[0])]);
								if any(&t253) {
									x50 = 0u32;
									let mut t254 = t253;
									loop {
										let t255 = splat(x50);
										let t256: R<1> = R([vcltq_u32(t255[0], x43[0])]);
										t254 = R([vandq_u32(t254[0], t256[0])]);
										if !any(&t254) { break; }
										let t257 = splat(8u32.wrapping_mul(x50));
										let t258: R<1> = R([vaddq_u32(x44[0], t257[0])]);
										let t259 = ix_on(t254, t258);
										let t260 = ld_u64(x16 as *const u8, t259, 1);
										let t261 = bits(&t254);
										if t261.count_ones() <= 2 {
											let t262 = core::mem::transmute::<R<2>, [u32; 16]>(x47);
											let t263 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
											let t264 = core::mem::transmute::<R<2>, [u32; 16]>(t260);
											let mut t265 = t261;
											while t265 != 0 {
												let j = t265.trailing_zeros() as usize;
												t265 &= t265 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t262[8 + j] as u64) << 32 | t262[j] as u64) as usize as *const u8, t263[j], x50, ((t264[8 + j] as u64) << 32 | t264[j] as u64) as i64);
											}
										} else {
											let t266 = splat(x50);
											ieada0311f9031904(l, lid0, t254, x47, x23, t266, t260);
										}
										let t267: R<1> = R([vandq_u32(t254[0], live[0])]);
										let t268 = x50;
										x50 = x50.wrapping_add(1u32);
									}
									let t269 = bits(&t253);
									if t269.count_ones() <= 2 {
										let t270 = core::mem::transmute::<R<2>, [u32; 16]>(x47);
										let t271 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
										let t272 = core::mem::transmute::<R<1>, [u32; 8]>(x43);
										let t273 = core::mem::transmute::<R<2>, [u32; 16]>(x49);
										let mut t274 = t269;
										while t274 != 0 {
											let j = t274.trailing_zeros() as usize;
											t274 &= t274 - 1;
											ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t270[8 + j] as u64) << 32 | t270[j] as u64) as usize as *const u8, t271[j], t272[j], ((t273[8 + j] as u64) << 32 | t273[j] as u64) as i64);
										}
									} else {
										ieada0311f9031904(l, lid0, t253, x47, x23, x43, x49);
									}
									let t275: i32;
									if ((x48) == (0u32)) {
										t275 = -1i32;
									} else {
										t275 = 1i32;
									}
									let t276 = splat(t275 as u32);
									iaee5656c67a2d849(l, lid0, t253, x47, x23, t276);
									let t277 = x23;
									x23 = R([vsubq_u32(x23[0], t253[0])]);
								}
								let t278 = x48;
								x48 = x48.wrapping_add(1u32);
							}
							live = R([vbicq_u32(live[0], t216[0])]);
						}
					}
					if any(&live) {
						let t279 = iaac73ffc0f3bc29f(l, lid0, live, x11, x14, x15, t0, x18);
						let t280 = splat(4294967295u32);
						let t281: R<1> = R([vcneq_u32(t279[0], t280[0])]);
						let t282: R<1> = R([vandq_u32(live[0], t281[0])]);
						if any(&t282) {
							x51 = ie36d04316de7f480(l, lid0, t282, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, x16, x10, x18, x19);
							let t283: R<1> = R([vceqq_u32(x51[0], t280[0])]);
							let t284: R<1> = R([vandq_u32(t282[0], t283[0])]);
							{
								live = R([vbicq_u32(live[0], t284[0])]);
							}
							let t285: R<1> = R([vandq_u32(t282[0], live[0])]);
							if any(&t285) {
								let t286 = splat(4u32);
								let t287: R<1> = R([vmulq_u32(t286[0], x51[0])]);
								let t288 = splat(2u32);
								let t289: R<1> = R([vaddq_u32(t287[0], t288[0])]);
								let t290: R<1> = R([vmulq_u32(t286[0], t289[0])]);
								let t291 = splat(384u32);
								let t292: R<1> = R([vaddq_u32(t291[0], t290[0])]);
								let t293 = ix_on(t285, t292);
								let t294 = ld_u32(x16 as *const u8, t293, 1);
								x52 = cat_w(lo(t294), Z1);
								let t295: R<1> = R([vmulq_u32(t286[0], x51[0])]);
								let t296 = splat(1u32);
								let t297: R<1> = R([vaddq_u32(t295[0], t296[0])]);
								let t298: R<1> = R([vmulq_u32(t286[0], t297[0])]);
								let t299: R<1> = R([vaddq_u32(t291[0], t298[0])]);
								let t300 = ix_on(t285, t299);
								let t301 = ld_u32(x16 as *const u8, t300, 1);
								let t302 = sx64(t301);
								x53 = x52 + t302;
								let t303: R<1> = R([vcneq_u32(x23[0], t29[0])]);
								let t304 = splat(268435454u32);
								let t305: R<1> = R([vcneq_u32(x23[0], t304[0])]);
								let t306: R<1> = R([vandq_u32(t303[0], t305[0])]);
								let t307: R<1> = R([vandq_u32(t285[0], t306[0])]);
								if any(&t307) {
									let t308 = splat(5u32);
									let t309: R<1> = R([vaddq_u32(t308[0], x21[0])]);
									let t310 = ix_on(t307, t309);
									let t311 = arg1 as *const u32;
									let mut t312 = Z1;
									let t313 = words1(t310);
									t312 = ldj_u32(|j| t311.add(t313[j] as usize) as *const u8);
									let t314: R<2>;
									let t315 = bits(&t307);
									if t315.count_ones() <= 2 {
										let t316 = core::mem::transmute::<R<1>, [u32; 8]>(t312);
										let mut t317 = [0u32; 16];
										let mut t318 = t315;
										while t318 != 0 {
											let j = t318.trailing_zeros() as usize;
											t318 &= t318 - 1;
											let t319 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t316[j]);
											let t320: u64 = t319 as usize as u64;
											t317[j] = t320 as u32;
											t317[8 + j] = (t320 >> 32) as u32;
										}
										t314 = core::mem::transmute::<[u32; 16], R<2>>(t317);
									} else {
										let t321 = splat64(arg0 as usize as u64);
										t314 = i46ba30499d95dd4a(l, lid0, t307, t321, t312);
									}
									x54 = t314;
									let t322 = addrs_w(x54, t307);
									x55 = 0u32;
									let mut t323 = t307;
									loop {
										let t324 = splat(x55);
										let t325: R<1> = R([vcltq_u32(t324[0], x24[0])]);
										t323 = R([vandq_u32(t323[0], t325[0])]);
										if !any(&t323) { break; }
										let t326 = splat(x55);
										let t327 = i29abe2ef24757e09(l, lid0, t323, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, t326);
										let t328 = bits(&t323);
										if t328.count_ones() <= 2 {
											let t329 = core::mem::transmute::<R<2>, [u32; 16]>(x54);
											let t330 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
											let t331 = core::mem::transmute::<R<2>, [u32; 16]>(t327);
											let mut t332 = t328;
											while t332 != 0 {
												let j = t332.trailing_zeros() as usize;
												t332 &= t332 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t329[8 + j] as u64) << 32 | t329[j] as u64) as usize as *const u8, t330[j], x55, ((t331[8 + j] as u64) << 32 | t331[j] as u64) as i64);
											}
										} else {
											let t333 = splat(x55);
											ieada0311f9031904(l, lid0, t323, x54, x23, t333, t327);
										}
										let t334: R<1> = R([vandq_u32(t323[0], live[0])]);
										let t335 = x55;
										x55 = x55.wrapping_add(1u32);
									}
									let t336: R<1> = R([vandq_u32(t307[0], x26[0])]);
									if any(&t336) {
										let t337 = iddfdba8b49788c01(l, lid0, t336, arg0, x11, x14, t34.as_ptr(), x15, x10);
										let t338 = bits(&t336);
										if t338.count_ones() <= 2 {
											let t339 = core::mem::transmute::<R<2>, [u32; 16]>(x54);
											let t340 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
											let t341 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
											let t342 = core::mem::transmute::<R<2>, [u32; 16]>(t337);
											let mut t343 = t338;
											while t343 != 0 {
												let j = t343.trailing_zeros() as usize;
												t343 &= t343 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t339[8 + j] as u64) << 32 | t339[j] as u64) as usize as *const u8, t340[j], t341[j], ((t342[8 + j] as u64) << 32 | t342[j] as u64) as i64);
											}
										} else {
											ieada0311f9031904(l, lid0, t336, x54, x23, x24, t337);
										}
									}
									let t344 = eq64(x52, splat64(0i64 as u64));
									let mut t345 = Z1;
									let t346: R<1> = R([vandq_u32(t307[0], t344[0])]);
									let t347: R<1> = R([vbicq_u32(t307[0], t344[0])]);
									{
										let t348 = splat(1i32 as u32);
										t345 = R([vbslq_u32(t346[0], t348[0], t345[0])]);
									}
									{
										let t349 = splat((-1i32) as u32);
										t345 = R([vbslq_u32(t347[0], t349[0], t345[0])]);
									}
									iaee5656c67a2d849(l, lid0, t307, x54, x23, t345);
								}
								let t350: R<1> = R([vmulq_u32(t286[0], x51[0])]);
								let t351: R<1> = R([vaddq_u32(t350[0], t12[0])]);
								let t352: R<1> = R([vmulq_u32(t286[0], t351[0])]);
								let t353: R<1> = R([vaddq_u32(t291[0], t352[0])]);
								let t354 = ix_on(t285, t353);
								x56 = ld_u32(x16 as *const u8, t354, 1);
								let t355 = eq64(x52, x53);
								let t356: R<1> = R([vceqq_u32(x56[0], t29[0])]);
								let t357: R<1> = R([vorrq_u32(t355[0], t356[0])]);
								let t358: R<1> = R([vandq_u32(t285[0], t357[0])]);
								{
									live = R([vbicq_u32(live[0], t358[0])]);
								}
								let t359: R<1> = R([vandq_u32(t285[0], live[0])]);
								if any(&t359) {
									let t360: R<1>;
									let t361 = bits(&t359);
									if t361.count_ones() <= 2 {
										let mut t362 = [0u32; 8];
										let mut t363 = t361;
										while t363 != 0 {
											let j = t363.trailing_zeros() as usize;
											t363 &= t363 - 1;
											let t364 = i31a3c2d5df059865(l, lid0, splat(u32::MAX), x11, x14, x15, x10.wrapping_add(j as u32), x18);
											t362[j] = vgetq_lane_u32::<0>(t364[0]);
										}
										t360 = core::mem::transmute::<[u32; 8], R<1>>(t362);
									} else {
										t360 = idd7344eaddde1509(l, lid0, t359, x11, x14, x15, x10, x18);
									}
									let t365 = splat(5u32);
									let t366: R<1> = R([vaddq_u32(t365[0], t360[0])]);
									let t367 = ix_on(t359, t366);
									let t368 = arg1 as *const u32;
									let mut t369 = Z1;
									let t370 = words1(t367);
									t369 = ldj_u32(|j| t368.add(t370[j] as usize) as *const u8);
									let t371: R<2>;
									let t372 = bits(&t359);
									if t372.count_ones() <= 2 {
										let t373 = core::mem::transmute::<R<1>, [u32; 8]>(t369);
										let mut t374 = [0u32; 16];
										let mut t375 = t372;
										while t375 != 0 {
											let j = t375.trailing_zeros() as usize;
											t375 &= t375 - 1;
											let t376 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t373[j]);
											let t377: u64 = t376 as usize as u64;
											t374[j] = t377 as u32;
											t374[8 + j] = (t377 >> 32) as u32;
										}
										t371 = core::mem::transmute::<[u32; 16], R<2>>(t374);
									} else {
										let t378 = splat64(arg0 as usize as u64);
										t371 = i46ba30499d95dd4a(l, lid0, t359, t378, t369);
									}
									x57 = t371;
									let t379 = addrs_w(x57, t359);
									let t380 = lt64s(splat64(0i64 as u64), x52);
									let t381: R<1> = R([vandq_u32(t359[0], t380[0])]);
									if any(&t381) {
										x58 = 0u32;
										let mut t382 = t381;
										loop {
											let t383 = splat(x58);
											let t384: R<1> = R([vcltq_u32(t383[0], x24[0])]);
											t382 = R([vandq_u32(t382[0], t384[0])]);
											if !any(&t382) { break; }
											let t385 = splat(x58);
											let t386 = i29abe2ef24757e09(l, lid0, t382, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, t385);
											let t387 = bits(&t382);
											if t387.count_ones() <= 2 {
												let t388 = core::mem::transmute::<R<2>, [u32; 16]>(x57);
												let t389 = core::mem::transmute::<R<1>, [u32; 8]>(x56);
												let t390 = core::mem::transmute::<R<2>, [u32; 16]>(t386);
												let mut t391 = t387;
												while t391 != 0 {
													let j = t391.trailing_zeros() as usize;
													t391 &= t391 - 1;
													ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t388[8 + j] as u64) << 32 | t388[j] as u64) as usize as *const u8, t389[j], x58, ((t390[8 + j] as u64) << 32 | t390[j] as u64) as i64);
												}
											} else {
												let t392 = splat(x58);
												ieada0311f9031904(l, lid0, t382, x57, x56, t392, t386);
											}
											let t393: R<1> = R([vandq_u32(t382[0], live[0])]);
											let t394 = x58;
											x58 = x58.wrapping_add(1u32);
										}
										let t395 = bits(&t381);
										if t395.count_ones() <= 2 {
											let t396 = core::mem::transmute::<R<2>, [u32; 16]>(x57);
											let t397 = core::mem::transmute::<R<1>, [u32; 8]>(x56);
											let t398 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
											let t399 = core::mem::transmute::<R<2>, [u32; 16]>(x52);
											let mut t400 = t395;
											while t400 != 0 {
												let j = t400.trailing_zeros() as usize;
												t400 &= t400 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t396[8 + j] as u64) << 32 | t396[j] as u64) as usize as *const u8, t397[j], t398[j], ((t399[8 + j] as u64) << 32 | t399[j] as u64) as i64);
											}
										} else {
											ieada0311f9031904(l, lid0, t381, x57, x56, x24, x52);
										}
										let t401 = splat((-1i32) as u32);
										iaee5656c67a2d849(l, lid0, t381, x57, x56, t401);
										let t402 = x56;
										x56 = R([vsubq_u32(x56[0], t381[0])]);
									}
									let t403 = lt64s(splat64(0i64 as u64), x53);
									let t404: R<1> = R([vandq_u32(t359[0], t403[0])]);
									if any(&t404) {
										x59 = 0u32;
										let mut t405 = t404;
										loop {
											let t406 = splat(x59);
											let t407: R<1> = R([vcltq_u32(t406[0], x24[0])]);
											t405 = R([vandq_u32(t405[0], t407[0])]);
											if !any(&t405) { break; }
											let t408 = splat(x59);
											let t409 = i29abe2ef24757e09(l, lid0, t405, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, t408);
											let t410 = bits(&t405);
											if t410.count_ones() <= 2 {
												let t411 = core::mem::transmute::<R<2>, [u32; 16]>(x57);
												let t412 = core::mem::transmute::<R<1>, [u32; 8]>(x56);
												let t413 = core::mem::transmute::<R<2>, [u32; 16]>(t409);
												let mut t414 = t410;
												while t414 != 0 {
													let j = t414.trailing_zeros() as usize;
													t414 &= t414 - 1;
													ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t411[8 + j] as u64) << 32 | t411[j] as u64) as usize as *const u8, t412[j], x59, ((t413[8 + j] as u64) << 32 | t413[j] as u64) as i64);
												}
											} else {
												let t415 = splat(x59);
												ieada0311f9031904(l, lid0, t405, x57, x56, t415, t409);
											}
											let t416: R<1> = R([vandq_u32(t405[0], live[0])]);
											let t417 = x59;
											x59 = x59.wrapping_add(1u32);
										}
										let t418 = bits(&t404);
										if t418.count_ones() <= 2 {
											let t419 = core::mem::transmute::<R<2>, [u32; 16]>(x57);
											let t420 = core::mem::transmute::<R<1>, [u32; 8]>(x56);
											let t421 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
											let t422 = core::mem::transmute::<R<2>, [u32; 16]>(x53);
											let mut t423 = t418;
											while t423 != 0 {
												let j = t423.trailing_zeros() as usize;
												t423 &= t423 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t419[8 + j] as u64) << 32 | t419[j] as u64) as usize as *const u8, t420[j], t421[j], ((t422[8 + j] as u64) << 32 | t422[j] as u64) as i64);
											}
										} else {
											ieada0311f9031904(l, lid0, t404, x57, x56, x24, x53);
										}
										let t424 = splat(1i32 as u32);
										iaee5656c67a2d849(l, lid0, t404, x57, x56, t424);
									}
									live = R([vbicq_u32(live[0], t359[0])]);
								}
							}
						}
						if any(&live) {
							let t425: R<1> = R([vceqq_u32(x23[0], t29[0])]);
							let t426: R<1> = R([vandq_u32(live[0], t425[0])]);
							{
								live = R([vbicq_u32(live[0], t426[0])]);
							}
							if any(&live) {
								let t427 = splat64(x15 as usize as u64);
								let t428 = splat(2u32);
								let t429 = i5eb6b67aede8ef98(l, lid0, live, t427, t0, t428);
								let t430 = ix_on(live, t429);
								x60 = ld_u32(x15 as *const u8, t430, 1);
								let t431 = i895b9a90698af967(l, lid0, live, x11, x14, x15, t0, x18, x19);
								x61 = i40e5b98fbf668132(l, lid0, live, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, x16, t0, x22, t431, x18, x19);
								let t432 = splat(if (t34.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
								x62 = R([vandq_u32(x26[0], t432[0])]);
								let t433: R<1> = R([vandq_u32(live[0], x62[0])]);
								if any(&t433) {
									let t434 = ie41c5b59c46b2946(l, lid0, t433, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, x63.as_mut_ptr() as *const u8, 0u32);
								}
								let t435 = splat(0i32 as u32);
								let t436: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x60[0]), vreinterpretq_s32_u32(t435[0]))]);
								let t437: R<1> = R([vandq_u32(live[0], t436[0])]);
								if any(&t437) {
									let t438: R<2>;
									let t439 = bits(&t437);
									if t439.count_ones() <= 2 {
										let mut t440 = [0u32; 16];
										let mut t441 = t439;
										while t441 != 0 {
											let j = t441.trailing_zeros() as usize;
											t441 &= t441 - 1;
											let t442 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
											let t443: u64 = t442 as usize as u64;
											t440[j] = t443 as u32;
											t440[8 + j] = (t443 >> 32) as u32;
										}
										t438 = core::mem::transmute::<[u32; 16], R<2>>(t440);
									} else {
										let t444 = i23fa898e87babca6(l, lid0, t437, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										t438 = splat64(t444 as usize as u64);
									}
									x64 = t438;
									let t445 = addrs_w(x64, t437);
									x65 = ic0e10576fc7afa4b(l, lid0, t437, arg0, x14, x16, x61, x24, x20);
									let t446 = splat(8u32);
									let t447: R<1> = R([vmulq_u32(t446[0], x23[0])]);
									let t448: R<1> = R([vaddq_u32(t447[0], t23[0])]);
									let t449 = splat(4u32);
									let t450: R<1> = R([vmulq_u32(t449[0], t448[0])]);
									let t451 = splat(480u32);
									let t452: R<1> = R([vaddq_u32(t451[0], t450[0])]);
									let t453: R<1> = R([t452[0]]);
									let t454 = x64 + cat_w(t453, Z1);
									sta_u32(t454, t437, x20);
									let t455: R<1> = R([vmulq_u32(t446[0], x23[0])]);
									let t456 = splat(1u32);
									let t457: R<1> = R([vaddq_u32(t455[0], t456[0])]);
									let t458: R<1> = R([vmulq_u32(t449[0], t457[0])]);
									let t459: R<1> = R([vaddq_u32(t451[0], t458[0])]);
									let t460: R<1> = R([t459[0]]);
									let t461 = x64 + cat_w(t460, Z1);
									sta_u32(t461, t437, x65);
									let t462: R<1> = R([vmulq_u32(t446[0], x23[0])]);
									let t463: R<1> = R([vaddq_u32(t462[0], t428[0])]);
									let t464: R<1> = R([vmulq_u32(t449[0], t463[0])]);
									let t465: R<1> = R([vaddq_u32(t451[0], t464[0])]);
									let t466: R<1> = R([t465[0]]);
									let t467 = x64 + cat_w(t466, Z1);
									sta_u32(t467, t437, t23);
									let t468: R<1> = R([vmulq_u32(t446[0], x23[0])]);
									let t469: R<1> = R([vaddq_u32(t468[0], t12[0])]);
									let t470: R<1> = R([vmulq_u32(t449[0], t469[0])]);
									let t471: R<1> = R([vaddq_u32(t451[0], t470[0])]);
									let t472: R<1> = R([t471[0]]);
									let t473 = x64 + cat_w(t472, Z1);
									sta_u32(t473, t437, t29);
									let mut t474 = Z1;
									let t475: R<1> = R([vandq_u32(t437[0], x62[0])]);
									let t476: R<1> = R([vbicq_u32(t437[0], x62[0])]);
									if any(&t475) {
										let t477: R<1>;
										let t478 = bits(&t475);
										if t478.count_ones() <= 2 {
											let t479 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
											let mut t480 = [0u32; 8];
											let mut t481 = t478;
											while t481 != 0 {
												let j = t481.trailing_zeros() as usize;
												t481 &= t481 - 1;
												let t482 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, t479[j], 2u32);
												t480[j] = t482;
											}
											t477 = core::mem::transmute::<[u32; 8], R<1>>(t480);
										} else {
											let t483 = splat64(x14 as usize as u64);
											t477 = i5fc9e3d704c246fd(l, lid0, t475, t483, x20, 2u32);
										}
										let t484: R<1>;
										let t485 = bits(&t475);
										if t485.count_ones() <= 2 {
											let t486 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
											let mut t487 = [0u32; 8];
											let mut t488 = t485;
											while t488 != 0 {
												let j = t488.trailing_zeros() as usize;
												t488 &= t488 - 1;
												let t489 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, t486[j], 1u32);
												t487[j] = t489;
											}
											t484 = core::mem::transmute::<[u32; 8], R<1>>(t487);
										} else {
											let t490 = splat64(x14 as usize as u64);
											t484 = i5fc9e3d704c246fd(l, lid0, t475, t490, x20, 1u32);
										}
										let t491: R<1> = R([vsubq_u32(t484[0], t456[0])]);
										let t492 = splat64(arg0 as usize as u64);
										let t493 = i726eb9c947aab882(l, lid0, t475, t492, t477, x65, t491);
										let t494: R<1> = R([t493[0]]);
										t474 = R([vbslq_u32(t475[0], t494[0], t474[0])]);
									}
									{
										t474 = R([vbslq_u32(t476[0], t23[0], t474[0])]);
									}
									let t495: R<1> = R([vmulq_u32(t446[0], x23[0])]);
									let t496: R<1> = R([vaddq_u32(t495[0], t449[0])]);
									let t497: R<1> = R([vmulq_u32(t449[0], t496[0])]);
									let t498: R<1> = R([vaddq_u32(t451[0], t497[0])]);
									let t499: R<1> = R([t498[0]]);
									let t500 = x64 + cat_w(t499, Z1);
									sta_u32(t500, t437, t474);
									let mut t501 = Z1;
									let t502: R<1> = R([vandq_u32(t437[0], x62[0])]);
									let t503: R<1> = R([vbicq_u32(t437[0], x62[0])]);
									{
										t501 = R([vbslq_u32(t502[0], t456[0], t501[0])]);
									}
									{
										t501 = R([vbslq_u32(t503[0], t23[0], t501[0])]);
									}
									let t504: R<1> = R([vmulq_u32(t446[0], x23[0])]);
									let t505 = splat(5u32);
									let t506: R<1> = R([vaddq_u32(t504[0], t505[0])]);
									let t507: R<1> = R([vmulq_u32(t449[0], t506[0])]);
									let t508: R<1> = R([vaddq_u32(t451[0], t507[0])]);
									let t509: R<1> = R([t508[0]]);
									let t510 = x64 + cat_w(t509, Z1);
									sta_u32(t510, t437, t501);
									let t511: R<1> = R([vmulq_u32(t446[0], x23[0])]);
									let t512: R<1> = R([vaddq_u32(t511[0], t16[0])]);
									let t513: R<1> = R([vmulq_u32(t449[0], t512[0])]);
									let t514: R<1> = R([vaddq_u32(t451[0], t513[0])]);
									let t515: R<1> = R([t514[0]]);
									let t516 = x64 + cat_w(t515, Z1);
									sta_u32(t516, t437, t23);
									let t517: R<1> = R([vmulq_u32(t446[0], x23[0])]);
									let t518 = splat(7u32);
									let t519: R<1> = R([vaddq_u32(t517[0], t518[0])]);
									let t520: R<1> = R([vmulq_u32(t449[0], t519[0])]);
									let t521: R<1> = R([vaddq_u32(t451[0], t520[0])]);
									let t522: R<1> = R([t521[0]]);
									let t523 = x64 + cat_w(t522, Z1);
									sta_u32(t523, t437, t23);
									let t524: R<1> = R([vandq_u32(t437[0], x62[0])]);
									if any(&t524) {
										let t525: R<2>;
										let t526 = bits(&t524);
										if t526.count_ones() <= 2 {
											let mut t527 = [0u32; 16];
											let mut t528 = t526;
											while t528 != 0 {
												let j = t528.trailing_zeros() as usize;
												t528 &= t528 - 1;
												let t529 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
												let t530: u64 = t529 as usize as u64;
												t527[j] = t530 as u32;
												t527[8 + j] = (t530 >> 32) as u32;
											}
											t525 = core::mem::transmute::<[u32; 16], R<2>>(t527);
										} else {
											let t531 = i23fa898e87babca6(l, lid0, t524, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
											t525 = splat64(t531 as usize as u64);
										}
										let t532: R<1> = R([vshlq_u32(x21[0], vdupq_n_s32((28u32 & 31) as i32))]);
										let t533 = splat(2147483648u32);
										let t534: R<1> = R([vorrq_u32(t533[0], t532[0])]);
										let t535: R<1> = R([vaddq_u32(x23[0], t456[0])]);
										let t536: R<1> = R([vorrq_u32(t534[0], t535[0])]);
										let t537 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
										i3d352a8b0aea908d(l, lid0, t524, arg0, x14, t34.as_ptr(), t525, x21, x63.as_mut_ptr() as *const u8, 0u32, x24, t537, t536);
									}
									live = R([vbicq_u32(live[0], t437[0])]);
								}
								if any(&live) {
									let t538 = splat(5u32);
									let t539: R<1> = R([vaddq_u32(t538[0], x21[0])]);
									let t540 = ix_on(live, t539);
									let t541 = arg1 as *const u32;
									let mut t542 = Z1;
									let t543 = words1(t540);
									t542 = ldj_u32(|j| t541.add(t543[j] as usize) as *const u8);
									let t544 = splat64(arg0 as usize as u64);
									x66 = i46ba30499d95dd4a(l, lid0, live, t544, t542);
									let t545 = addrs_w(x66, live);
									x67 = 0u32;
									let mut t546 = live;
									loop {
										let t547 = splat(x67);
										let t548: R<1> = R([vcltq_u32(t547[0], x24[0])]);
										t546 = R([vandq_u32(t546[0], t548[0])]);
										if !any(&t546) { break; }
										let t549 = splat(x67);
										let t550 = i29abe2ef24757e09(l, lid0, t546, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, t549);
										let t551 = bits(&t546);
										if t551.count_ones() <= 2 {
											let t552 = core::mem::transmute::<R<2>, [u32; 16]>(x66);
											let t553 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
											let t554 = core::mem::transmute::<R<2>, [u32; 16]>(t550);
											let mut t555 = t551;
											while t555 != 0 {
												let j = t555.trailing_zeros() as usize;
												t555 &= t555 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t552[8 + j] as u64) << 32 | t552[j] as u64) as usize as *const u8, t553[j], x67, ((t554[8 + j] as u64) << 32 | t554[j] as u64) as i64);
											}
										} else {
											let t556 = splat(x67);
											ieada0311f9031904(l, lid0, t546, x66, x23, t556, t550);
										}
										let t557: R<1> = R([vandq_u32(t546[0], live[0])]);
										let t558 = x67;
										x67 = x67.wrapping_add(1u32);
									}
									let t559: R<1> = R([vandq_u32(live[0], x26[0])]);
									if any(&t559) {
										let t560 = splat(4u32);
										let t561: R<1> = R([vmulq_u32(t560[0], x61[0])]);
										let t562: R<1> = R([vaddq_u32(t561[0], t428[0])]);
										let t563: R<1> = R([vmulq_u32(t560[0], t562[0])]);
										let t564 = splat(384u32);
										let t565: R<1> = R([vaddq_u32(t564[0], t563[0])]);
										let t566 = ix_on(t559, t565);
										let t567 = ld_u32(x16 as *const u8, t566, 1);
										let t568: R<1> = R([vsubq_u32(t280[0], t567[0])]);
										let t569 = bits(&t559);
										if t569.count_ones() <= 2 {
											let t570 = core::mem::transmute::<R<2>, [u32; 16]>(x66);
											let t571 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
											let t572 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
											let t573 = core::mem::transmute::<R<1>, [u32; 8]>(t568);
											let mut t574 = t569;
											while t574 != 0 {
												let j = t574.trailing_zeros() as usize;
												t574 &= t574 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t570[8 + j] as u64) << 32 | t570[j] as u64) as usize as *const u8, t571[j], t572[j], ((t573[j] as usize).wrapping_mul(1) as u64) as i64);
											}
										} else {
											let t575 = cat_w(lo(t568), Z1);
											ieada0311f9031904(l, lid0, t559, x66, x23, x24, t575);
										}
									}
									iaee5656c67a2d849(l, lid0, live, x66, x23, x60);
									let t576: R<1> = R([vandq_u32(live[0], x62[0])]);
									if any(&t576) {
										let t577: R<2>;
										let t578 = bits(&t576);
										if t578.count_ones() <= 2 {
											let mut t579 = [0u32; 16];
											let mut t580 = t578;
											while t580 != 0 {
												let j = t580.trailing_zeros() as usize;
												t580 &= t580 - 1;
												let t581 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
												let t582: u64 = t581 as usize as u64;
												t579[j] = t582 as u32;
												t579[8 + j] = (t582 >> 32) as u32;
											}
											t577 = core::mem::transmute::<[u32; 16], R<2>>(t579);
										} else {
											let t583 = i23fa898e87babca6(l, lid0, t576, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
											t577 = splat64(t583 as usize as u64);
										}
										let t584 = ic0e10576fc7afa4b(l, lid0, t576, arg0, x14, x16, x61, x24, x20);
										let t585: R<1> = R([vcneq_u32(t584[0], t280[0])]);
										let t586: R<1> = R([vshlq_u32(x21[0], vdupq_n_s32((28u32 & 31) as i32))]);
										let t587 = splat(1u32);
										let t588: R<1> = R([vaddq_u32(x23[0], t587[0])]);
										let t589: R<1> = R([vorrq_u32(t586[0], t588[0])]);
										i3d352a8b0aea908d(l, lid0, t576, arg0, x14, t34.as_ptr(), t577, x21, x63.as_mut_ptr() as *const u8, 0u32, x24, t585, t589);
									}
									let t590: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x60[0]), vreinterpretq_s32_u32(t435[0]))]);
									let t591: R<1> = R([vandq_u32(x62[0], t590[0])]);
									let t592: R<1> = R([vandq_u32(live[0], t591[0])]);
									{
										let t593: R<2>;
										let t594 = bits(&t592);
										if t594.count_ones() <= 2 {
											let mut t595 = [0u32; 16];
											let mut t596 = t594;
											while t596 != 0 {
												let j = t596.trailing_zeros() as usize;
												t596 &= t596 - 1;
												let t597 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
												let t598: u64 = t597 as usize as u64;
												t595[j] = t598 as u32;
												t595[8 + j] = (t598 >> 32) as u32;
											}
											t593 = core::mem::transmute::<[u32; 16], R<2>>(t595);
										} else {
											let t599 = i23fa898e87babca6(l, lid0, t592, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
											t593 = splat64(t599 as usize as u64);
										}
										let t600: R<2>;
										let t601 = bits(&t592);
										if t601.count_ones() <= 2 {
											let mut t602 = [0u32; 16];
											let mut t603 = t601;
											while t603 != 0 {
												let j = t603.trailing_zeros() as usize;
												t603 &= t603 - 1;
												let t604 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
												let t605: u64 = t604 as usize as u64;
												t602[j] = t605 as u32;
												t602[8 + j] = (t605 >> 32) as u32;
											}
											t600 = core::mem::transmute::<[u32; 16], R<2>>(t602);
										} else {
											let t606 = i23fa898e87babca6(l, lid0, t592, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
											t600 = splat64(t606 as usize as u64);
										}
										let t607 = t600 + splat64(360u64);
										let t608 = lda_u32(t607, t592);
										i48841945a05f40a5(l, lid0, t592, t593, t608, x21, x66, x23);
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

/// `wv_run_key`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie082d0ead2bd6fb2(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 120);
	x4 = i520f3b4e29864296(l, lid0, live, t2, x1);
	x5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	x6 = 0u32;
	let mut t3 = live;
	loop {
		let t4 = ix_on(t3, t0);
		let t5 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t4, 120);
		let t6: R<1>;
		let t7 = bits(&t3);
		if t7.count_ones() <= 2 {
			let t8 = core::mem::transmute::<R<2>, [u32; 16]>(t5);
			let t9 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t10 = [0u32; 8];
			let mut t11 = t7;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j]);
				t10[j] = t12;
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t10);
		} else {
			t6 = i6b371e870e33c626(l, lid0, t3, t5, x1);
		}
		let t13 = splat(x6);
		let t14: R<1> = R([vcltq_u32(t13[0], t6[0])]);
		let t15: R<1> = R([vandq_u32(t14[0], x5[0])]);
		t3 = R([vandq_u32(t3[0], t15[0])]);
		if !any(&t3) { break; }
		let t16: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((x6 & 31) as i32)))]);
		let t17 = splat(1u32);
		let t18: R<1> = R([vandq_u32(t16[0], t17[0])]);
		let t19 = Z1;
		let t20: R<1> = R([vcneq_u32(t18[0], t19[0])]);
		let t21: R<1> = R([vandq_u32(t3[0], t20[0])]);
		if any(&t21) {
			let t22: R<2>;
			let t23 = bits(&t21);
			if t23.count_ones() <= 2 {
				let t24 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
				let t25 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut t26 = [0u32; 16];
				let mut t27 = t23;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], x6);
					let t29: u64 = t28 as u64;
					t26[j] = t29 as u32;
					t26[8 + j] = (t29 >> 32) as u32;
				}
				t22 = core::mem::transmute::<[u32; 16], R<2>>(t26);
			} else {
				let t30 = splat(x6);
				t22 = ida10d64194e4ab8c(l, lid0, t21, x2, x3, t30);
			}
			let t31: R<1>;
			let t32 = bits(&t21);
			if t32.count_ones() <= 2 {
				let t33 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t34 = [0u32; 8];
				let mut t35 = t32;
				while t35 != 0 {
					let j = t35.trailing_zeros() as usize;
					t35 &= t35 - 1;
					let t36 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t33[j], x6);
					t34[j] = t36;
				}
				t31 = core::mem::transmute::<[u32; 8], R<1>>(t34);
			} else {
				let t37 = splat(x6);
				t31 = i76407ef7fb0397e1(l, lid0, t21, x1, t37);
			}
			let t38 = ib9aaa3c1f9ebff4c(l, lid0, t21, x0b, x0i, t31);
			let t39 = eq64(t22, t38);
			x5 = R([vbslq_u32(t21[0], t39[0], x5[0])]);
		}
		let t40: R<1> = R([vandq_u32(t3[0], live[0])]);
		let t41 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `docs_seal`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0bf86c1849e04e2(l: &Launch, lid0: u32, x0: *const u8, x1: u32) {
	let mut live = splat(u32::MAX);
	(x0.wrapping_add(320usize) as *mut u64).write_unaligned(32u32.wrapping_add(64u32.wrapping_mul(x1)) as u64);
	(x0.wrapping_add(328usize) as *mut u64).write_unaligned(x1 as u64);
}

/// `wv_doc`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0ee5aafc8b6ba30(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: R<1>, x3: *const u8, x4: *const u8) -> [[u8; 176]; 8] {
	let mut x5 = [[0u8; 176]; 8];
	let mut live = k;
	let mut res: [[u8; 176]; 8] = [[0u8; 176]; 8];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t2 = splat(1u32);
	let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmulq_u32(t0[0], t3[0])]);
	let t5 = splat(352u32);
	let t6: R<1> = R([vaddq_u32(t5[0], t4[0])]);
	let t7 = ix_on(live, t6);
	let t8 = ld_u64(x1 as *const u8, t7, 1);
	let t9: R<1> = R([t8[0]]);
	let t10 = splat64(arg0 as usize as u64);
	let t11 = i46ba30499d95dd4a(l, lid0, live, t10, t9);
	let t12: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t13 = splat(4u32);
	let t14: R<1> = R([vaddq_u32(t12[0], t13[0])]);
	let t15: R<1> = R([vmulq_u32(t0[0], t14[0])]);
	let t16: R<1> = R([vaddq_u32(t5[0], t15[0])]);
	let t17 = ix_on(live, t16);
	let t18 = ld_u64(x1 as *const u8, t17, 1);
	let t19: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t20 = splat(2u32);
	let t21: R<1> = R([vaddq_u32(t19[0], t20[0])]);
	let t22: R<1> = R([vmulq_u32(t0[0], t21[0])]);
	let t23: R<1> = R([vaddq_u32(t5[0], t22[0])]);
	let t24 = ix_on(live, t23);
	let t25 = ld_u64(x1 as *const u8, t24, 1);
	let t26: R<1> = R([t25[0]]);
	let t27 = splat64(arg0 as usize as u64);
	let t28 = i46ba30499d95dd4a(l, lid0, live, t27, t26);
	let t29: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t30 = splat(6u32);
	let t31: R<1> = R([vaddq_u32(t29[0], t30[0])]);
	let t32: R<1> = R([vmulq_u32(t0[0], t31[0])]);
	let t33: R<1> = R([vaddq_u32(t5[0], t32[0])]);
	let t34 = ix_on(live, t33);
	let t35 = ld_u64(x1 as *const u8, t34, 1);
	let t36: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t37 = splat(7u32);
	let t38: R<1> = R([vaddq_u32(t36[0], t37[0])]);
	let t39: R<1> = R([vmulq_u32(t0[0], t38[0])]);
	let t40: R<1> = R([vaddq_u32(t5[0], t39[0])]);
	let t41 = ix_on(live, t40);
	let t42 = ld_u64(x1 as *const u8, t41, 1);
	let t43: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t44 = splat(3u32);
	let t45: R<1> = R([vaddq_u32(t43[0], t44[0])]);
	let t46: R<1> = R([vmulq_u32(t0[0], t45[0])]);
	let t47: R<1> = R([vaddq_u32(t5[0], t46[0])]);
	let t48 = ix_on(live, t47);
	let t49 = ld_u64(x1 as *const u8, t48, 1);
	let t50: R<1> = R([t49[0]]);
	let t51 = splat64(arg0 as usize as u64);
	let t52 = i46ba30499d95dd4a(l, lid0, live, t51, t50);
	let t53 = icab30169416d06a4(l, lid0, live, t11, t18, t28, t35, t42, t52, x3);
	let t54 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t54[j] != 0 { core::ptr::copy(((t53.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176)), ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176)) as *mut u8, 176); } }
	let t55 = splat64(x4 as usize as u64);
	let t56 = iota(0u32);
	let t57 = words1(t56);
	stj_u64(live, t55, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t57[j] as usize * 176));
	for j in 0..8 { { res[j] = (((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176)) as *const [u8; 176]).read_unaligned(); } }
	return res;
}

/// `due_to_merge`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1516f91b8819a19(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = x2;
	x4 = 1u32;
	x5 = x1;
	't0: loop {
		if !(x5 != 4294967295u32) { break; }
		x6 = i23fa898e87babca6(l, lid0, live, x0, x5);
		x7 = (x6.wrapping_add(360usize) as *const u32).read_unaligned().wrapping_add((x6.wrapping_add(364usize) as *const u32).read_unaligned());
		if ((x3) <= ((x7).checked_div(2u32).unwrap_or(0))) {
			break 't0;
		}
		x3 = x3.wrapping_add(x7);
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
		let t2 = iccf92246b536d40a(l, lid0, live, x0, x5);
		x5 = (t2.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned();
	}
	res = x4;
	return res;
}

/// `wn_laid`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie183ab45b5b0188a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(352u64);
	let t1 = lda_u64(t0, live);
	res = ne64(t1, splat64(0u64));
	return res;
}

/// `fx_own`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1eeaa6b4dd15968(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i5fc9e3d704c246fd(l, lid0, live, x0, x2, 4u32);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vshlq_u32(x3[0], vdupq_n_s32(-3))]);
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t4, 56);
	let t6: R<1> = R([vceqq_u32(t2[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(t1[0], t6[0])]);
	let mut t8 = Z1;
	let t9: R<1> = R([vandq_u32(live[0], t7[0])]);
	let t10: R<1> = R([vbicq_u32(live[0], t7[0])]);
	{
		let t11: R<1> = R([vandq_u32(x3[0], vdupq_n_u32(7u32))]);
		t8 = R([vbslq_u32(t9[0], t11[0], t8[0])]);
	}
	{
		t8 = R([vbslq_u32(t10[0], t0[0], t8[0])]);
	}
	res = t8;
	return res;
}

/// `wave_head_groups_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1f78939487452da(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x22: [R<1>; 6] = [Z1; 6];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let [mut x23, mut x24] = [Z1; 2];
	let [mut x25, mut x26, mut x27, mut x28, mut x29] = [Z2; 5];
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(17u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x18 = (arg2 as *const u32).read_unaligned();
		x19 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x20 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = ie9b6294900e29a40(l, lid0, live, arg1, t11, t12, 5u32, x19, 2u32, t13);
		let t15 = t14.as_ptr();
		x23 = i1305f4c76ab1c086(l, lid0, live, arg0, x11, x12, x13, x14, t15, x15, x16, t0, x18, x19, &mut x22);
		let t16 = splat(4294967295u32);
		let t17: R<1> = R([vceqq_u32(x23[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
		{
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		if any(&live) {
			let t19 = ifdc3e647ce911520(l, lid0, live, x20);
			let t20: R<1>;
			if t19 {
				let t21 = i2566268ce603d243(l, lid0, live, x16, x23);
				t20 = id65af0c890cda92e(l, lid0, live, x17, x16, t21, x22[2], x22[1]);
			} else {
				t20 = t16;
			}
			x24 = t20;
			let t22 = splat64(0i64 as u64);
			x25 = t22;
			x26 = t22;
			let t23: R<1> = R([x22[5][0]]);
			x27 = cat_w(t23, Z1);
			x28 = t22;
			x29 = t22;
			let t24: R<1> = R([vcneq_u32(x24[0], t16[0])]);
			let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
			if any(&t25) {
				let t26 = splat(8u32);
				let t27: R<1> = R([vaddq_u32(x24[0], t26[0])]);
				let t28: R<1>;
				let t29 = bits(&t25);
				if t29.count_ones() <= 2 {
					let mut t30 = [0u32; 8];
					let mut t31 = t29;
					while t31 != 0 {
						let j = t31.trailing_zeros() as usize;
						t31 &= t31 - 1;
						let t32 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
						t30[j] = t32;
					}
					t28 = core::mem::transmute::<[u32; 8], R<1>>(t30);
				} else {
					let t33 = i10464fd7240d0ad5(l, lid0, t25, x17, 0u32);
					t28 = splat(t33);
				}
				let t34: R<1> = R([vmulq_u32(t26[0], t28[0])]);
				let t35: R<1> = R([vaddq_u32(t27[0], t34[0])]);
				let t36 = splat(24u32);
				let t37: R<1> = R([vaddq_u32(t35[0], t36[0])]);
				let t38 = ix_on(t25, t37);
				let t39 = ld_u32(x17 as *const u8, t38, 1);
				let t40 = splat(1u32);
				let t41: R<1> = R([vandq_u32(t39[0], t40[0])]);
				let t42 = Z1;
				let t43: R<1> = R([vcneq_u32(t41[0], t42[0])]);
				let mut t44 = Z2;
				let t45: R<1> = R([vandq_u32(t25[0], t43[0])]);
				let t46: R<1> = R([vbicq_u32(t25[0], t43[0])]);
				{
					let t47 = splat64(2i64 as u64);
					t44 = R(core::array::from_fn(|r| vbslq_u32(t45[0], t47[r], t44[r])));
				}
				{
					t44 = R(core::array::from_fn(|r| vbslq_u32(t46[0], t22[r], t44[r])));
				}
				let t48 = splat64(1i64 as u64) | t44;
				x25 = R(core::array::from_fn(|r| vbslq_u32(t25[0], t48[r], x25[r])));
				let t49: R<1> = R([vaddq_u32(x24[0], t26[0])]);
				let t50: R<1>;
				let t51 = bits(&t25);
				if t51.count_ones() <= 2 {
					let mut t52 = [0u32; 8];
					let mut t53 = t51;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
						t52[j] = t54;
					}
					t50 = core::mem::transmute::<[u32; 8], R<1>>(t52);
				} else {
					let t55 = i10464fd7240d0ad5(l, lid0, t25, x17, 0u32);
					t50 = splat(t55);
				}
				let t56: R<1> = R([vmulq_u32(t26[0], t50[0])]);
				let t57: R<1> = R([vaddq_u32(t49[0], t56[0])]);
				let t58: R<1> = R([vaddq_u32(t57[0], t26[0])]);
				let t59 = ix_on(t25, t58);
				let t60 = ld_u32(x17 as *const u8, t59, 1);
				let t61 = cat_w(lo(t60), Z1);
				x27 = R(core::array::from_fn(|r| vbslq_u32(t25[0], t61[r], x27[r])));
				let t62: R<1> = R([vaddq_u32(x24[0], t26[0])]);
				let t63: R<1>;
				let t64 = bits(&t25);
				if t64.count_ones() <= 2 {
					let mut t65 = [0u32; 8];
					let mut t66 = t64;
					while t66 != 0 {
						let j = t66.trailing_zeros() as usize;
						t66 &= t66 - 1;
						let t67 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
						t65[j] = t67;
					}
					t63 = core::mem::transmute::<[u32; 8], R<1>>(t65);
				} else {
					let t68 = i10464fd7240d0ad5(l, lid0, t25, x17, 0u32);
					t63 = splat(t68);
				}
				let t69: R<1> = R([vmulq_u32(t26[0], t63[0])]);
				let t70: R<1> = R([vaddq_u32(t62[0], t69[0])]);
				let t71 = splat(32u32);
				let t72: R<1> = R([vaddq_u32(t70[0], t71[0])]);
				let t73 = ix_on(t25, t72);
				let t74 = ld_u64(x17 as *const u8, t73, 1);
				x29 = R(core::array::from_fn(|r| vbslq_u32(t25[0], t74[r], x29[r])));
				if ((x20) == (5u32)) {
					let t75 = x27 * splat64(2i64 as u64);
					x27 = R(core::array::from_fn(|r| vbslq_u32(t25[0], t75[r], x27[r])));
				} else {
					let t76: R<1> = R([vaddq_u32(x24[0], t26[0])]);
					let t77: R<1>;
					let t78 = bits(&t25);
					if t78.count_ones() <= 2 {
						let mut t79 = [0u32; 8];
						let mut t80 = t78;
						while t80 != 0 {
							let j = t80.trailing_zeros() as usize;
							t80 &= t80 - 1;
							let t81 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
							t79[j] = t81;
						}
						t77 = core::mem::transmute::<[u32; 8], R<1>>(t79);
					} else {
						let t82 = i10464fd7240d0ad5(l, lid0, t25, x17, 0u32);
						t77 = splat(t82);
					}
					let t83: R<1> = R([vmulq_u32(t26[0], t77[0])]);
					let t84: R<1> = R([vaddq_u32(t76[0], t83[0])]);
					let t85: R<1> = R([vaddq_u32(t84[0], t42[0])]);
					let t86 = ix_on(t25, t85);
					let t87 = ld_u32(x17 as *const u8, t86, 1);
					let t88: R<1> = R([vaddq_u32(x24[0], t26[0])]);
					let t89: R<1>;
					let t90 = bits(&t25);
					if t90.count_ones() <= 2 {
						let mut t91 = [0u32; 8];
						let mut t92 = t90;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
							t91[j] = t93;
						}
						t89 = core::mem::transmute::<[u32; 8], R<1>>(t91);
					} else {
						let t94 = i10464fd7240d0ad5(l, lid0, t25, x17, 0u32);
						t89 = splat(t94);
					}
					let t95: R<1> = R([vmulq_u32(t26[0], t89[0])]);
					let t96: R<1> = R([vaddq_u32(t88[0], t95[0])]);
					let t97 = splat(4u32);
					let t98: R<1> = R([vaddq_u32(t96[0], t97[0])]);
					let t99 = ix_on(t25, t98);
					let t100 = ld_u32(x17 as *const u8, t99, 1);
					let t101: R<1> = R([t100[0]]);
					let t102 = shl64(cat_w(t101, Z1), 32u64 as u32);
					let t103: R<1> = R([t87[0]]);
					let t104 = cat_w(t103, Z1) | t102;
					x26 = R(core::array::from_fn(|r| vbslq_u32(t25[0], t104[r], x26[r])));
					let t105: R<1> = R([vaddq_u32(x24[0], t26[0])]);
					let t106: R<1>;
					let t107 = bits(&t25);
					if t107.count_ones() <= 2 {
						let mut t108 = [0u32; 8];
						let mut t109 = t107;
						while t109 != 0 {
							let j = t109.trailing_zeros() as usize;
							t109 &= t109 - 1;
							let t110 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
							t108[j] = t110;
						}
						t106 = core::mem::transmute::<[u32; 8], R<1>>(t108);
					} else {
						let t111 = i10464fd7240d0ad5(l, lid0, t25, x17, 0u32);
						t106 = splat(t111);
					}
					let t112: R<1> = R([vmulq_u32(t26[0], t106[0])]);
					let t113: R<1> = R([vaddq_u32(t105[0], t112[0])]);
					let t114 = splat(40u32);
					let t115: R<1> = R([vaddq_u32(t113[0], t114[0])]);
					let t116 = ix_on(t25, t115);
					let t117 = ld_u64(x17 as *const u8, t116, 1);
					x28 = R(core::array::from_fn(|r| vbslq_u32(t25[0], t117[r], x28[r])));
				}
			}
			let t118 = i2566268ce603d243(l, lid0, live, x16, x23);
			let t119 = Z1;
			let t120: R<1> = R([vaddq_u32(x22[1][0], t119[0])]);
			let t121 = splat(8u32);
			let t122: R<1> = R([vmulq_u32(t121[0], t120[0])]);
			let t123: R<1> = R([vaddq_u32(t118[0], t122[0])]);
			let t124 = words1(t123);
			stj_u64(live, x25, |j| (x16 as *mut u8).add(t124[j] as usize * 1));
			let t125 = i2566268ce603d243(l, lid0, live, x16, x23);
			let t126 = splat(1u32);
			let t127: R<1> = R([vaddq_u32(x22[1][0], t126[0])]);
			let t128: R<1> = R([vmulq_u32(t121[0], t127[0])]);
			let t129: R<1> = R([vaddq_u32(t125[0], t128[0])]);
			let t130 = words1(t129);
			stj_u64(live, x26, |j| (x16 as *mut u8).add(t130[j] as usize * 1));
			let t131 = i2566268ce603d243(l, lid0, live, x16, x23);
			let t132 = splat(2u32);
			let t133: R<1> = R([vaddq_u32(x22[1][0], t132[0])]);
			let t134: R<1> = R([vmulq_u32(t121[0], t133[0])]);
			let t135: R<1> = R([vaddq_u32(t131[0], t134[0])]);
			let t136 = words1(t135);
			stj_u64(live, x27, |j| (x16 as *mut u8).add(t136[j] as usize * 1));
			let t137 = i2566268ce603d243(l, lid0, live, x16, x23);
			let t138 = splat(3u32);
			let t139: R<1> = R([vaddq_u32(x22[1][0], t138[0])]);
			let t140: R<1> = R([vmulq_u32(t121[0], t139[0])]);
			let t141: R<1> = R([vaddq_u32(t137[0], t140[0])]);
			let t142 = words1(t141);
			stj_u64(live, x28, |j| (x16 as *mut u8).add(t142[j] as usize * 1));
			let t143 = i2566268ce603d243(l, lid0, live, x16, x23);
			let t144 = splat(4u32);
			let t145: R<1> = R([vaddq_u32(x22[1][0], t144[0])]);
			let t146: R<1> = R([vmulq_u32(t121[0], t145[0])]);
			let t147: R<1> = R([vaddq_u32(t143[0], t146[0])]);
			let t148 = words1(t147);
			stj_u64(live, x29, |j| (x16 as *mut u8).add(t148[j] as usize * 1));
			let t149 = i2566268ce603d243(l, lid0, live, x16, x23);
			let t150 = splat(5u32);
			let t151: R<1> = R([vaddq_u32(x22[1][0], t150[0])]);
			let t152: R<1> = R([vmulq_u32(t121[0], t151[0])]);
			let t153: R<1> = R([vaddq_u32(t149[0], t152[0])]);
			let t154 = words1(t153);
			stj_u64(live, t22, |j| (x16 as *mut u8).add(t154[j] as usize * 1));
		}
	}
}

/// `consolidate_encplan_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1fec8637276fbaf(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
	let t5 = ice8caa1ae42aa2e5(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		let t8: u32;
		if ((x9_100) != (0u32)) {
			t8 = 1u32;
		} else {
			t8 = 0u32;
		}
		t7 = t8;
	}
	res = t7;
	return res;
}

/// `wave_seed_seed_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie220a98a65fa5b29(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = idcdb776d4480d10b(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = idcdb776d4480d10b(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `text_same`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie231d162c4343063(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> R<1> {
	let mut x2 = [[0u8; 40]; 8];
	let mut x3 = [[0u8; 40]; 8];
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ie66b65b1283b46b7(l, lid0, live, x0);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(t0.as_ptr(), ((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *mut u8, 40); } }
	let t2 = ie66b65b1283b46b7(l, lid0, live, x1);
	let t3 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t3[j] != 0 { core::ptr::copy(t2.as_ptr(), ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *mut u8, 40); } }
	let mut t4 = live;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t4 = R([vandq_u32(t4[0], t5[0])]);
		if !any(&t4) { break; }
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10: *const u8 = ((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t11 = i3d2e7eeda0beb197(l, lid0, t10);
				t8[j] = t11 as u32;
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			t6 = ie77d86d0ca9afba0(l, lid0, t4, x2.as_mut_ptr() as *const u8, 0u32);
		}
		x4 = t6;
		let t12: R<1>;
		let t13 = bits(&t4);
		if t13.count_ones() <= 2 {
			let mut t14 = [0u32; 8];
			let mut t15 = t13;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16: *const u8 = ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t17 = i3d2e7eeda0beb197(l, lid0, t16);
				t14[j] = t17 as u32;
			}
			t12 = core::mem::transmute::<[u32; 8], R<1>>(t14);
		} else {
			t12 = ie77d86d0ca9afba0(l, lid0, t4, x3.as_mut_ptr() as *const u8, 0u32);
		}
		x5 = t12;
		let t18: R<1> = R([vcneq_u32(x4[0], x5[0])]);
		let t19: R<1> = R([vandq_u32(t4[0], t18[0])]);
		{
			let t20 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t19[0], t20[0], res[0])]);
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		let t21: R<1> = R([vandq_u32(t4[0], live[0])]);
		if any(&t21) {
			let t22 = splat(0i32 as u32);
			let t23: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x4[0]), vreinterpretq_s32_u32(t22[0]))]);
			let t24: R<1> = R([vandq_u32(t21[0], t23[0])]);
			{
				let t25 = splat((-1i32) as u32);
				let t26: R<1> = R([vceqq_u32(x4[0], t25[0])]);
				res = R([vbslq_u32(t24[0], t26[0], res[0])]);
				live = R([vbicq_u32(live[0], t24[0])]);
			}
		}
		let t27: R<1> = R([vandq_u32(t4[0], live[0])]);
		t4 = R([vandq_u32(t4[0], live[0])]);
	}
	res
}

/// `ch_pv_step`.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2370b7c81bef6e8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2b: *const u8, x2i: u32, x3: R<1>) -> R<1> {
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = x3;
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(28u64 as usize) as *const u8, t1, 128);
	let t3 = splat(2u32);
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	let mut t6: R<1> = t4;
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t7, 128);
		let t9: R<1>;
		let t10 = bits(&t5);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t12 = core::mem::transmute::<R<1>, [u32; 8]>(t8);
			let mut t13 = [0u32; 8];
			let mut t14 = t10;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j], 20u32);
				t13[j] = t15;
			}
			t9 = core::mem::transmute::<[u32; 8], R<1>>(t13);
		} else {
			t9 = ie9dee7158312ecf0(l, lid0, t5, x1, t8, 20u32);
		}
		let t16 = Z1;
		let t17: R<1> = R([vcneq_u32(t9[0], t16[0])]);
		t6 = R([vbslq_u32(t5[0], t17[0], t6[0])]);
	}
	let t18: R<1> = R([vandq_u32(live[0], t6[0])]);
	if any(&t18) {
		let t19 = Z1;
		let t20: R<1> = R([vceqq_u32(x3[0], t19[0])]);
		let t21: R<1> = R([vandq_u32(t18[0], t20[0])]);
		{
			let t22 = splat(4294967294u32);
			res = R([vbslq_u32(t21[0], t22[0], res[0])]);
			live = R([vbicq_u32(live[0], t21[0])]);
		}
		let t23: R<1> = R([vandq_u32(t18[0], live[0])]);
		if any(&t23) {
			let t24 = splat(1u32);
			let t25: R<1> = R([vsubq_u32(x3[0], t24[0])]);
			x4 = R([vbslq_u32(t23[0], t25[0], x4[0])]);
		}
	}
	if any(&live) {
		let t26 = ix_on(live, t0);
		let t27 = ld_u64(x2b as *const u8, t26, 128);
		let t28 = ix_on(live, t0);
		let t29 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t28, 128);
		let t30 = splat64(0i64 as u64);
		x5 = ifcf376b0e11d9b4f(l, lid0, live, x0, t27, t29, 1i32 != 0, t30, t30);
		let mut t31 = live;
		loop {
			let t32 = splat(4294967295u32);
			let t33: R<1> = R([vcneq_u32(x5[0], t32[0])]);
			t31 = R([vandq_u32(t31[0], t33[0])]);
			if !any(&t31) { break; }
			let mut t34 = Z1;
			let t35 = ix_on(t31, t0);
			let t36 = ld_u32(x2b.wrapping_add(28u64 as usize) as *const u8, t35, 128);
			let t37 = ix_on(t31, t0);
			let t38 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t37, 128);
			let t39 = i5f6f8f803e027156(l, lid0, t31, x0, x1, t36, t38, x5);
			let t40: R<1> = R([vmvnq_u32(t39[0])]);
			let t41: R<1> = R([vandq_u32(t31[0], t40[0])]);
			if any(&t41) {
				t34 = R([vorrq_u32(t34[0], t41[0])]);
			}
			let t42: R<1> = R([vbicq_u32(vandq_u32(t31[0], live[0]), t34[0])]);
			if any(&t42) {
				let t43 = Z1;
				let t44: R<1> = R([vceqq_u32(x4[0], t43[0])]);
				let t45: R<1> = R([vandq_u32(t42[0], t44[0])]);
				{
					res = R([vbslq_u32(t45[0], x5[0], res[0])]);
					live = R([vbicq_u32(live[0], t45[0])]);
				}
				let t46: R<1> = R([vbicq_u32(vandq_u32(t42[0], live[0]), t34[0])]);
				if any(&t46) {
					let t47 = x4;
					x4 = R([vaddq_u32(x4[0], t46[0])]);
				}
			}
			let t48: R<1> = R([vandq_u32(t31[0], live[0])]);
			if any(&t48) {
				let t49 = ix_on(t48, t0);
				let t50 = ld_u64(x2b as *const u8, t49, 128);
				let t51 = ix_on(t48, t0);
				let t52 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t51, 128);
				let t53 = i28f2cc2fe7408237(l, lid0, t48, x0, x5);
				let t54 = ia88efc4e3f2d8073(l, lid0, t48, x0, x5);
				let t55 = ifcf376b0e11d9b4f(l, lid0, t48, x0, t50, t52, 0i32 != 0, t53, t54);
				x5 = R([vbslq_u32(t48[0], t55[0], x5[0])]);
			}
			t31 = R([vandq_u32(t31[0], live[0])]);
		}
		if any(&live) {
			let t56 = splat(4294967295u32);
			res = R([vbslq_u32(live[0], t56[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `ch_pv_term`.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie259226448175ce6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2b: *const u8, x2i: u32, x3: R<1>, x4: R<1>, x5: &mut R<2>) -> R<1> {
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(0i64 as u64);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t0[r], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0].0[r])));
	let t1 = splat(4294967294u32);
	let t2: R<1> = R([vceqq_u32(x3[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let t4 = iota(x2i);
		let t5 = ix_on(t3, t4);
		let t6 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t5, 128);
		let t7: R<2>;
		let t8 = bits(&t3);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t10 = core::mem::transmute::<R<1>, [u32; 8]>(t6);
			let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t12 = [0u32; 16];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i7e17651cd0fc679f(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 16], R<2>>(t12);
		} else {
			t7 = i90e793ab3b0995cb(l, lid0, t3, x1, t6, x4);
		}
		(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(t3[0], t7[r], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0].0[r])));
		let t16 = splat(1u32);
		res = R([vbslq_u32(t3[0], t16[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		x6 = i41de261f6af684d5(l, lid0, live, x0, x1, x2b, x2i, x3);
		let t17 = splat(4294967295u32);
		let t18: R<1> = R([vcneq_u32(x6[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		let mut t20: R<1> = t18;
		if any(&t19) {
			let t21: R<1>;
			let t22 = bits(&t19);
			if t22.count_ones() <= 2 {
				let t23 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let t24 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t25 = [0u32; 8];
				let mut t26 = t22;
				while t26 != 0 {
					let j = t26.trailing_zeros() as usize;
					t26 &= t26 - 1;
					let t27 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j], 12u32);
					t25[j] = t27;
				}
				t21 = core::mem::transmute::<[u32; 8], R<1>>(t25);
			} else {
				t21 = ie9dee7158312ecf0(l, lid0, t19, x1, x6, 12u32);
			}
			let t28: R<1> = R([vcltq_u32(x4[0], t21[0])]);
			t20 = R([vbslq_u32(t19[0], t28[0], t20[0])]);
		}
		let t29: R<1> = R([vandq_u32(live[0], t20[0])]);
		if any(&t29) {
			let t30: R<2>;
			let t31 = bits(&t29);
			if t31.count_ones() <= 2 {
				let t32 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let t33 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let t34 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut t35 = [0u32; 16];
				let mut t36 = t31;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = ib6f5ad8b632b4f82(l, lid0, splat(u32::MAX), ((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8, t33[j], t34[j]);
					let t38: u64 = t37 as u64;
					t35[j] = t38 as u32;
					t35[8 + j] = (t38 >> 32) as u32;
				}
				t30 = core::mem::transmute::<[u32; 16], R<2>>(t35);
			} else {
				t30 = if30d68ace53489cf(l, lid0, t29, x1, x6, x4);
			}
			(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(t29[0], t30[r], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0].0[r])));
			let t39 = splat(1u32);
			res = R([vbslq_u32(t29[0], t39[0], res[0])]);
			live = R([vbicq_u32(live[0], t29[0])]);
		}
		if any(&live) {
			let t40: R<1> = R([vcneq_u32(x6[0], t17[0])]);
			let t41: R<1> = R([vandq_u32(live[0], t40[0])]);
			if any(&t41) {
				let t42 = iota(x2i);
				let t43 = ix_on(t41, t42);
				let t44 = ld_u64(x2b as *const u8, t43, 128);
				let t45 = ix_on(t41, t42);
				let t46 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t45, 128);
				let t47: R<2>;
				let t48 = bits(&t41);
				if t48.count_ones() <= 2 {
					let t49 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
					let t50 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let mut t51 = [0u32; 16];
					let mut t52 = t48;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = ic749f2aafec7a6e5(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j]);
						let t54: u64 = t53 as u64;
						t51[j] = t54 as u32;
						t51[8 + j] = (t54 >> 32) as u32;
					}
					t47 = core::mem::transmute::<[u32; 16], R<2>>(t51);
				} else {
					t47 = i8349fdfae9a40bd4(l, lid0, t41, x1, x6);
				}
				let t55 = splat64(((-1i32) as i64) as u64);
				let t56 = splat64(((-1i32) as i64) as u64);
				x7 = i8879e90130c64060(l, lid0, t41, x0, t44, t46, t47, t55, t56);
				let t57: R<1> = R([vceqq_u32(x7[0], t17[0])]);
				let mut t58 = Z1;
				let t59: R<1> = R([vandq_u32(t41[0], t57[0])]);
				let t60: R<1> = R([vbicq_u32(t41[0], t57[0])]);
				{
					let t61 = Z1;
					t58 = R([vbslq_u32(t59[0], t61[0], t58[0])]);
				}
				if any(&t60) {
					let t62 = ix_on(t60, t42);
					let t63 = ld_u64(x2b as *const u8, t62, 128);
					let t64 = cat_w(lo(x7), Z1);
					let t65 = i3fa33d6c9ecdfd8b(l, lid0, t60, x0, t63, t64, &mut (*x5));
					t58 = R([vbslq_u32(t60[0], t65[0], t58[0])]);
				}
				res = R([vbslq_u32(t41[0], t58[0], res[0])]);
				live = R([vbicq_u32(live[0], t41[0])]);
			}
			if any(&live) {
				let t66 = iota(x2i);
				let t67 = ix_on(live, t66);
				let t68 = ld_u64(x2b as *const u8, t67, 128);
				let t69 = ix_on(live, t66);
				let t70 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t69, 128);
				let t71 = ifeac7376d74af133(l, lid0, live, x0, x1, t68, t70, x3, x4, &mut (*x5));
				res = R([vbslq_u32(live[0], t71[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `rr_counted`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2a2cba7e0a1fbb0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ifc18ab832c9fc59e(l, lid0, live, x0, x1);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4: R<1>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = id93b383fcb895123(l, lid0, splat(u32::MAX), x0, x1);
				t6[j] = vgetq_lane_u32::<0>(t8[0]);
			}
			t4 = core::mem::transmute::<[u32; 8], R<1>>(t6);
		} else {
			t4 = id93b383fcb895123(l, lid0, t2, x0, x1);
		}
		let t9 = splat(51u32);
		let t10: R<1> = R([vcltq_u32(t4[0], t9[0])]);
		t3 = R([vbslq_u32(t2[0], t10[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `merge_pscan_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2a841375ec19d2b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let mut x18: u32 = 0;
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
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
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
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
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
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t10)[j]);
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
	let t19 = ibb398414e703c345(l, lid0, splat(u32::MAX), t17.as_ptr());
	let t20 = ice8caa1ae42aa2e5(l, lid0, splat(u32::MAX), t18, t15.as_ptr(), t19);
	ic652fa61e81613c7(l, lid0, t17.as_ptr(), x17, x9, x10, arg8, arg5);
	idec5723a36beba07(l, lid0, t17.as_ptr(), t20.as_ptr(), x9, x10, arg8_x7);
}

/// `sk_bucket`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2ce9d5c0b08a4d6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = shr64(x0, 8u64 as u32);
	let t1 = splat(255u32);
	res = R([vandq_u32(t0[0], t1[0])]);
	return res;
}

/// `phase_place`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2e67b5f29a92860(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: *const u8, x3: u32, x4: u32, x5: u32, arg8: *const u8) {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x7, mut x8, mut x11, mut x14, mut x15, mut x16, mut x18, mut x12_0, mut x13_0, mut x12_4, mut x13_4] = [Z1; 11];
	let mut live = splat(u32::MAX);
	let t0 = iota(x1i);
	let t1 = ld_u64(x1b as *const u8, t0, 64);
	let t2 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t0, 64);
	let t3 = splat(4u32.wrapping_mul(x3));
	let t4: R<1> = R([vaddq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([t4[0]]);
	let t6 = t1 + cat_w(t5, Z1);
	x7 = lda_u32(t6, splat(u32::MAX));
	let t7 = ld_u64(x1b as *const u8, t0, 64);
	let t8 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t0, 64);
	let t9 = splat(4u32.wrapping_mul(x3));
	let t10: R<1> = R([vaddq_u32(t8[0], t9[0])]);
	let t11: R<1> = R([t10[0]]);
	let t12 = t7 + cat_w(t11, Z1);
	x8 = lda_u32(t12, splat(u32::MAX));
	x9 = 0u32;
	loop {
		if !(x9 < 64u32) { break; }
		x10 = x4.wrapping_add(x3.wrapping_mul(64u32).wrapping_add(x9));
		let t13 = iota(x0i);
		let t14 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t13, 48);
		let t15 = iota(x10);
		let t16: R<1> = R([vcltq_u32(t15[0], t14[0])]);
		let t17 = iota(x4.wrapping_add(x9));
		let t18 = splat(64u32);
		let t19: R<1> = R([vcltq_u32(t17[0], t18[0])]);
		let t20: R<1> = R([vandq_u32(t19[0], t16[0])]);
		let mut t21 = Z1;
		let t22: R<1> = R([vmvnq_u32(t20[0])]);
		if any(&t20) {
			let t23 = ix_on(t20, t0);
			let t24 = ld_u64(x1b as *const u8, t23, 64);
			let t25 = ix_on(t20, t0);
			let t26 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t25, 64);
			let t27: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t28: R<1> = R([vaddq_u32(t26[0], t27[0])]);
			let t29: R<1> = R([t28[0]]);
			let t30 = t24 + cat_w(t29, Z1);
			let t31 = lda_u32(t30, t20);
			t21 = R([vbslq_u32(t20[0], t31[0], t21[0])]);
		}
		{
			let t32 = splat(0i32 as u32);
			t21 = R([vbslq_u32(t22[0], t32[0], t21[0])]);
		}
		x11 = t21;
		let t33 = splat(0i32 as u32);
		let t34: R<1> = R([vcneq_u32(x11[0], t33[0])]);
		let mut t35 = Z1;
		let t36: R<1> = R([vmvnq_u32(t34[0])]);
		{
			let t37 = splat(1u32);
			t35 = R([vbslq_u32(t34[0], t37[0], t35[0])]);
		}
		{
			let t38 = Z1;
			t35 = R([vbslq_u32(t36[0], t38[0], t35[0])]);
		}
		let t39 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), t35, x4, x5, arg8);
		let t40 = iota(0u32);
		x12_0 = ld_u32((t39.as_ptr() as *const u8) as *const u8, t40, 8);
		x12_4 = ld_u32((t39.as_ptr() as *const u8).wrapping_add(4) as *const u8, t40, 8);
		let t41: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x11[0]), vreinterpretq_s32_u32(t33[0]))]);
		let mut t42 = Z1;
		let t43: R<1> = R([vmvnq_u32(t41[0])]);
		{
			let t44 = splat(1u32);
			t42 = R([vbslq_u32(t41[0], t44[0], t42[0])]);
		}
		{
			let t45 = Z1;
			t42 = R([vbslq_u32(t43[0], t45[0], t42[0])]);
		}
		let t46 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), t42, x4, x5, arg8);
		x13_0 = ld_u32((t46.as_ptr() as *const u8) as *const u8, t40, 8);
		x13_4 = ld_u32((t46.as_ptr() as *const u8).wrapping_add(4) as *const u8, t40, 8);
		let t47: R<1> = R([vcneq_u32(x11[0], t33[0])]);
		if any(&t47) {
			x14 = R([vaddq_u32(x7[0], x12_0[0])]);
			x15 = R([vaddq_u32(x8[0], x13_0[0])]);
			let t48 = ix_on(t47, t0);
			let t49 = ld_u64(x1b as *const u8, t48, 64);
			let t50 = ix_on(t47, t0);
			let t51 = ld_u64(x1b as *const u8, t50, 64);
			let t52 = ix_on(t47, t0);
			let t53 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t52, 64);
			let t54 = ix_on(t47, t0);
			let t55 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t54, 64);
			let t56: R<1>;
			let t57 = bits(&t47);
			if t57.count_ones() <= 2 {
				let t58 = core::mem::transmute::<R<2>, [u32; 16]>(t51);
				let t59 = core::mem::transmute::<R<1>, [u32; 8]>(t53);
				let t60 = core::mem::transmute::<R<1>, [u32; 8]>(t55);
				let mut t61 = [0u32; 8];
				let mut t62 = t57;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63 = ied48224a11c59d7f(l, lid0, splat(u32::MAX), ((t58[8 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, 12u32, t59[j], t60[j]);
					t61[j] = t63;
				}
				t56 = core::mem::transmute::<[u32; 8], R<1>>(t61);
			} else {
				t56 = i869658fcd4733343(l, lid0, t47, t51, 12u32, t53, t55);
			}
			let t64: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t65: R<1> = R([vaddq_u32(t56[0], t64[0])]);
			let t66: R<1> = R([t65[0]]);
			let t67 = t49 + cat_w(t66, Z1);
			x16 = lda_u32(t67, t47);
			let t68 = ix_on(t47, t0);
			let t69 = ld_u64(x1b as *const u8, t68, 64);
			let t70 = ix_on(t47, t0);
			let t71 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t70, 64);
			let t72 = splat(4u32);
			let t73: R<1> = R([vmulq_u32(t72[0], x14[0])]);
			let t74: R<1> = R([vaddq_u32(t71[0], t73[0])]);
			let t75: R<1> = R([t74[0]]);
			let t76 = t69 + cat_w(t75, Z1);
			sta_u32(t76, t47, x16);
			let t77: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x11[0]), vreinterpretq_s32_u32(t33[0]))]);
			let mut t78 = Z1;
			let t79: R<1> = R([vandq_u32(t47[0], t77[0])]);
			let t80: R<1> = R([vbicq_u32(t47[0], t77[0])]);
			{
				let t81 = splat(1u32);
				t78 = R([vbslq_u32(t79[0], t81[0], t78[0])]);
			}
			{
				let t82 = splat(4294967295u32);
				t78 = R([vbslq_u32(t80[0], t82[0], t78[0])]);
			}
			let t83 = ix_on(t47, t0);
			let t84 = ld_u64(x1b as *const u8, t83, 64);
			let t85 = ix_on(t47, t0);
			let t86 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t85, 64);
			let t87: R<1> = R([vmulq_u32(t72[0], x14[0])]);
			let t88: R<1> = R([vaddq_u32(t86[0], t87[0])]);
			let t89: R<1> = R([t88[0]]);
			let t90 = t84 + cat_w(t89, Z1);
			sta_u32(t90, t47, t78);
			let t91 = ix_on(t47, t0);
			let t92 = ld_u64(x1b as *const u8, t91, 64);
			let t93 = ix_on(t47, t0);
			let t94 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t93, 64);
			let t95: R<1> = R([vmulq_u32(t72[0], x14[0])]);
			let t96: R<1> = R([vaddq_u32(t94[0], t95[0])]);
			let t97: R<1> = R([t96[0]]);
			let t98 = t92 + cat_w(t97, Z1);
			sta_u32(t98, t47, x15);
			let t99: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x11[0]), vreinterpretq_s32_u32(t33[0]))]);
			let t100 = ix_on(t47, t13);
			let t101 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t100, 48);
			let t102 = t101 + splat64(12u64);
			let t103 = lda_u32(t102, t47);
			let t104 = Z1;
			let t105: R<1> = R([vcneq_u32(t103[0], t104[0])]);
			let t106: R<1> = R([vandq_u32(t99[0], t105[0])]);
			let t107: R<1> = R([vandq_u32(t47[0], t106[0])]);
			if any(&t107) {
				let t108 = ix_on(t107, t0);
				let t109 = ld_u64(x1b as *const u8, t108, 64);
				let t110 = ix_on(t107, t0);
				let t111 = ld_u32(x1b.wrapping_add(60u64 as usize) as *const u8, t110, 64);
				let t112: R<1> = R([vmulq_u32(t72[0], x15[0])]);
				let t113: R<1> = R([vaddq_u32(t111[0], t112[0])]);
				let t114: R<1> = R([t113[0]]);
				let t115 = t109 + cat_w(t114, Z1);
				sta_u32(t115, t107, x16);
			}
			let t116: R<1> = R([vbicq_u32(t47[0], t106[0])]);
			if any(&t116) {
				let t117: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x11[0]), vreinterpretq_s32_u32(t33[0]))]);
				let t118: R<1> = R([vandq_u32(t116[0], t117[0])]);
				if any(&t118) {
					x17 = 0u32;
					let t119: R<1>;
					let t120 = bits(&t118);
					if t120.count_ones() <= 2 {
						let mut t121 = [0u32; 8];
						let mut t122 = t120;
						while t122 != 0 {
							let j = t122.trailing_zeros() as usize;
							t122 &= t122 - 1;
							let t123 = icc6aaa53443cdadb(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(48)));
							t121[j] = t123;
						}
						t119 = core::mem::transmute::<[u32; 8], R<1>>(t121);
					} else {
						t119 = i54ce8d1602b191d5(l, lid0, t118, x0b, x0i);
					}
					x18 = t119;
					let mut t124 = t118;
					loop {
						let t125 = splat(x17);
						let t126: R<1> = R([vcltq_u32(t125[0], x18[0])]);
						t124 = R([vandq_u32(t124[0], t126[0])]);
						if !any(&t124) { break; }
						let t127: R<1>;
						let t128 = bits(&t124);
						if t128.count_ones() <= 2 {
							let mut t129 = [0u32; 8];
							let mut t130 = t128;
							while t130 != 0 {
								let j = t130.trailing_zeros() as usize;
								t130 &= t130 - 1;
								let t131 = i5d1e6755a9f85b05(l, lid0, splat(u32::MAX), x2);
								t129[j] = t131;
							}
							t127 = core::mem::transmute::<[u32; 8], R<1>>(t129);
						} else {
							let t132 = i5d1e6755a9f85b05(l, lid0, t124, x2);
							t127 = splat(t132);
						}
						let t133 = splat(x17);
						let t134 = icfec5b3b731b37b1(l, lid0, t124, x0b, x0i, x16, t133);
						i1e669210fcfff2be(l, lid0, t124, x2, t127, x15, x17, t134);
						let t135: R<1> = R([vandq_u32(t124[0], live[0])]);
						let t136 = x17;
						x17 = x17.wrapping_add(1u32);
					}
				}
			}
		}
		x7 = R([vaddq_u32(x7[0], x12_4[0])]);
		x8 = R([vaddq_u32(x8[0], x13_4[0])]);
		x9 = x9.wrapping_add(x5);
	}
}


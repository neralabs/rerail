//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `runs_first`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2af5ae17bf97d19d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i57147dbb4485bbdb(l, lid0, live, x0);
	let t1 = i115fef5e94801565(l, lid0, live, x0, x1);
	let t2: R<1> = R([vshlq_n_u32::<2>(t1[0])]);
	let t3: R<1> = R([vshrq_n_u32::<30>(t1[0])]);
	let t4 = cat_w(t2, t3);
	let t5 = t0 + t4;
	let t6 = i37864869d0862691(l, lid0, live, t5);
	let t7 = splat(1u32);
	let t8: R<1> = R([vaddq_u32(x1[0], t7[0])]);
	res = R([vceqq_u32(t6[0], t8[0])]);
	return res;
}

/// `rr_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b4047ba06eb7a6b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: *const u8, x3: u64, x4: u64, x5: *const u8, x6: *const u8) -> [u8; 168] {
	let mut x7 = [0u8; 168];
	let mut live = k;
	let mut res: [u8; 168] = [0u8; 168];
	if !any(&live) { return res; }
	((x7.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x0.wrapping_add(x1 as usize));
	((x7.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x2.wrapping_add(x3 as usize));
	((x7.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(x5);
	((x7.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(x6);
	let t0: *const u8 = ((x7.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const *const u8).read_unaligned();
	ife3eae1a980f51a3(l, lid0, live, t0, x4, (x7.as_mut_ptr() as *const u8).wrapping_add(32usize));
	res = ((x7.as_mut_ptr() as *const u8) as *const [u8; 168]).read_unaligned();
	return res;
}

/// `merge_segments_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b6daa9c5b0a44d5(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i14eaa9677bd50713(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i14eaa9677bd50713(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `probe_open_below`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b9c1a930fb9873c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32) -> R<1> {
	let mut x11: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x14, mut x17, mut x18, mut x19, mut x20] = [Z1; 15];
	let [mut x13, mut x16] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(184u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(4294967295u32);
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6 = x0 + splat64(136u64);
		x2 = lda_u32(t6, live);
		let t7 = Z1;
		x3 = t7;
		let mut t8 = live;
		loop {
			let t9: R<1> = R([vcltq_u32(x3[0], x2[0])]);
			let t10 = iota(x1i);
			let t11 = ix_on(t8, t10);
			let t12 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t11, 80);
			let t13: R<1> = R([vcltq_u32(x3[0], t12[0])]);
			let t14: R<1> = R([vandq_u32(t9[0], t13[0])]);
			let t15: R<1> = R([vandq_u32(t8[0], t14[0])]);
			let mut t16: R<1> = t14;
			if any(&t15) {
				let t17 = ix_on(t15, t10);
				let t18 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t17, 80);
				let t19: R<1> = R([x3[0]]);
				let t20 = t18 + cat_w(t19, Z1);
				let t21 = lda_u8(t20, t15);
				let t22: R<1>;
				let t23 = bits(&t15);
				if t23.count_ones() <= 2 {
					let t24 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
					let t25 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
					let mut t26 = [0u32; 16];
					let mut t27 = t23;
					while t27 != 0 {
						let j = t27.trailing_zeros() as usize;
						t27 &= t27 - 1;
						let t28 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), ((t24[16 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j]);
						t26[j] = t28;
					}
					t22 = core::mem::transmute::<[u32; 16], R<1>>(t26);
				} else {
					t22 = i046cb95311d890c8(l, lid0, t15, x0, x3);
				}
				let t29: R<1> = R([vceqq_u32(t21[0], t22[0])]);
				t16 = R([vbslq_u32(t15[0], t29[0], t16[0])]);
			}
			t8 = R([vandq_u32(t8[0], t16[0])]);
			if !any(&t8) { break; }
			let t30 = x3;
			x3 = R([vsubq_u32(x3[0], t8[0])]);
		}
		let t31: R<1> = R([vceqq_u32(x3[0], x2[0])]);
		let t32 = iota(x1i);
		let t33 = ix_on(live, t32);
		let t34 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t33, 80);
		let t35: R<1> = R([vcltq_u32(x2[0], t34[0])]);
		let t36: R<1> = R([vandq_u32(t31[0], t35[0])]);
		let t37 = ix_on(live, t32);
		let t38 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t37, 80);
		let t39: R<1> = R([x2[0]]);
		let t40 = t38 + cat_w(t39, Z1);
		let t41 = lda_u8(t40, live);
		let t42 = x0 + splat64(184u64);
		let t43 = lda_u32(t42, live);
		let t44: R<1> = R([vceqq_u32(t41[0], t43[0])]);
		let t45: R<1> = R([vandq_u32(t36[0], t44[0])]);
		let t46: R<1> = R([vandq_u32(live[0], t45[0])]);
		if any(&t46) {
			let t47 = ix_on(t46, t32);
			x4 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t47, 80);
			let t48 = ix_on(t46, t32);
			x5 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t48, 80);
			let mut t49 = t46;
			loop {
				let t50: R<1> = R([vcltq_u32(x4[0], x5[0])]);
				t49 = R([vandq_u32(t49[0], t50[0])]);
				if !any(&t49) { break; }
				let t51: R<1> = R([vaddq_u32(x4[0], x5[0])]);
				x6 = R([vshlq_u32(t51[0], vdupq_n_s32(-1))]);
				let t52 = i9a376e827a92c760(l, lid0, t49, x0, x1b, x1i, x6, x2);
				let t53 = splat(0i32 as u32);
				let t54: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t52[0]), vreinterpretq_s32_u32(t53[0]))]);
				let t55: R<1> = R([vandq_u32(t49[0], t54[0])]);
				{
					let t56 = splat(1u32);
					let t57: R<1> = R([vaddq_u32(x6[0], t56[0])]);
					x4 = R([vbslq_u32(t55[0], t57[0], x4[0])]);
				}
				let t58: R<1> = R([vbicq_u32(t49[0], t54[0])]);
				{
					x5 = R([vbslq_u32(t58[0], x6[0], x5[0])]);
				}
			}
			x7 = x4;
			let t59 = ix_on(t46, t32);
			x5 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t59, 80);
			let mut t60 = t46;
			loop {
				let t61: R<1> = R([vcltq_u32(x4[0], x5[0])]);
				t60 = R([vandq_u32(t60[0], t61[0])]);
				if !any(&t60) { break; }
				let t62: R<1> = R([vaddq_u32(x4[0], x5[0])]);
				x8 = R([vshlq_u32(t62[0], vdupq_n_s32(-1))]);
				let t63 = i9a376e827a92c760(l, lid0, t60, x0, x1b, x1i, x8, x2);
				let t64 = splat(0i32 as u32);
				let t65: R<1> = R([vcleq_s32(vreinterpretq_s32_u32(t63[0]), vreinterpretq_s32_u32(t64[0]))]);
				let t66: R<1> = R([vandq_u32(t60[0], t65[0])]);
				{
					let t67 = splat(1u32);
					let t68: R<1> = R([vaddq_u32(x8[0], t67[0])]);
					x4 = R([vbslq_u32(t66[0], t68[0], x4[0])]);
				}
				let t69: R<1> = R([vbicq_u32(t60[0], t65[0])]);
				{
					x5 = R([vbslq_u32(t69[0], x8[0], x5[0])]);
				}
			}
			x9 = x4;
			x4 = x7;
			x5 = x9;
			let mut t70 = t46;
			loop {
				let t71: R<1> = R([vcltq_u32(x4[0], x5[0])]);
				t70 = R([vandq_u32(t70[0], t71[0])]);
				if !any(&t70) { break; }
				let t72: R<1> = R([vaddq_u32(x4[0], x5[0])]);
				x10 = R([vshlq_u32(t72[0], vdupq_n_s32(-1))]);
				let t73 = x0 + splat64(184u64);
				let t74 = lda_u32(t73, t70);
				let t75 = i81ec57fa4bfb0930(l, lid0, t70, x1b, x1i, x10, t74);
				let t76 = x0 + splat64(192u64);
				let t77 = lda_u64(t76, t70);
				let t78 = lt64s(t75, t77);
				let t79: R<1> = R([vandq_u32(t70[0], t78[0])]);
				{
					let t80 = splat(1u32);
					let t81: R<1> = R([vaddq_u32(x10[0], t80[0])]);
					x4 = R([vbslq_u32(t79[0], t81[0], x4[0])]);
				}
				let t82: R<1> = R([vbicq_u32(t70[0], t78[0])]);
				{
					x5 = R([vbslq_u32(t82[0], x10[0], x5[0])]);
				}
			}
			let t83 = x0 + splat64(152u64);
			sta_u32(t83, t46, t7);
			let t84 = x0 + splat64(168u64);
			sta_u32(t84, t46, x2);
			let t85 = x0 + splat64(160u64);
			sta_u32(t85, t46, x7);
			let t86 = x0 + splat64(164u64);
			sta_u32(t86, t46, x4);
			let t87 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t46[0], t87[0], res[0])]);
			live = R([vbicq_u32(live[0], t46[0])]);
		}
		if any(&live) {
			x11 = 0u32;
			let t88: R<1>;
			let t89 = bits(&live);
			if t89.count_ones() <= 2 {
				let mut t90 = [0u32; 16];
				let mut t91 = t89;
				while t91 != 0 {
					let j = t91.trailing_zeros() as usize;
					t91 &= t91 - 1;
					let t92 = id58af15ebada9a13(l, lid0, splat(u32::MAX), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(80)));
					t90[j] = t92;
				}
				t88 = core::mem::transmute::<[u32; 16], R<1>>(t90);
			} else {
				t88 = i1d154bedb7f4de09(l, lid0, live, x1b, x1i);
			}
			x12 = t88;
			let mut t93 = live;
			loop {
				let t94 = splat(x11);
				let t95: R<1> = R([vcltq_u32(t94[0], x12[0])]);
				t93 = R([vandq_u32(t93[0], t95[0])]);
				if !any(&t93) { break; }
				let mut t96 = Z1;
				let t97: R<2>;
				let t98 = bits(&t93);
				if t98.count_ones() <= 2 {
					let mut t99 = [0u32; 32];
					let mut t100 = t98;
					while t100 != 0 {
						let j = t100.trailing_zeros() as usize;
						t100 &= t100 - 1;
						let t101 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(80)), x11);
						let t102: u64 = t101 as usize as u64;
						t99[j] = t102 as u32;
						t99[16 + j] = (t102 >> 32) as u32;
					}
					t97 = core::mem::transmute::<[u32; 32], R<2>>(t99);
				} else {
					t97 = i8c672693af5a6bcf(l, lid0, t93, x1b, x1i, x11);
				}
				x13 = t97;
				let t103 = addrs_w(x13, t93);
				let t104 = x13 + splat64(4u64);
				let t105: [usize; 16] = core::array::from_fn(|j| t103[j].wrapping_add(4u64 as u64 as usize));
				let t106 = ldj_u32(|j| (t105[j] as *const u8) as *const u8);
				let t107 = splat(2u32);
				let t108: R<1> = R([vceqq_u32(t106[0], t107[0])]);
				let t109 = x13 + splat64(0u64);
				let t110: [usize; 16] = core::array::from_fn(|j| t103[j].wrapping_add(0u64 as u64 as usize));
				let t111 = ldj_u32(|j| (t110[j] as *const u8) as *const u8);
				let t112: R<1> = R([vcgtq_u32(t111[0], x2[0])]);
				let t113: R<1> = R([vandq_u32(t108[0], t112[0])]);
				let t114: R<1> = R([vandq_u32(t93[0], t113[0])]);
				let mut t115: R<1> = t113;
				if any(&t114) {
					let t116: R<1>;
					let t117 = bits(&t114);
					if t117.count_ones() <= 2 {
						let t118 = core::mem::transmute::<R<2>, [u32; 32]>(x13);
						let t119 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
						let mut t120 = [0u32; 16];
						let mut t121 = t117;
						while t121 != 0 {
							let j = t121.trailing_zeros() as usize;
							t121 &= t121 - 1;
							let t122 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t118[16 + j] as u64) << 32 | t118[j] as u64) as usize as *const u8, t119[j]);
							t120[j] = t122;
						}
						t116 = core::mem::transmute::<[u32; 16], R<1>>(t120);
					} else {
						t116 = i71630803d8011a34(l, lid0, t114, x13, x2);
					}
					let t123 = x0 + splat64(184u64);
					let t124 = lda_u32(t123, t114);
					let t125: R<1> = R([vceqq_u32(t116[0], t124[0])]);
					t115 = R([vbslq_u32(t114[0], t125[0], t115[0])]);
				}
				x14 = t115;
				x15 = 0u32;
				let mut t126 = t93;
				loop {
					let t127 = splat(x15);
					let t128: R<1> = R([vcltq_u32(t127[0], x2[0])]);
					let t129: R<1> = R([vandq_u32(t128[0], x14[0])]);
					t126 = R([vandq_u32(t126[0], t129[0])]);
					if !any(&t126) { break; }
					let t130: R<1>;
					let t131 = bits(&t126);
					if t131.count_ones() <= 2 {
						let t132 = core::mem::transmute::<R<2>, [u32; 32]>(x13);
						let mut t133 = [0u32; 16];
						let mut t134 = t131;
						while t134 != 0 {
							let j = t134.trailing_zeros() as usize;
							t134 &= t134 - 1;
							let t135 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t132[16 + j] as u64) << 32 | t132[j] as u64) as usize as *const u8, x15);
							t133[j] = t135;
						}
						t130 = core::mem::transmute::<[u32; 16], R<1>>(t133);
					} else {
						let t136 = splat(x15);
						t130 = i71630803d8011a34(l, lid0, t126, x13, t136);
					}
					let t137: R<1>;
					let t138 = bits(&t126);
					if t138.count_ones() <= 2 {
						let t139 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
						let mut t140 = [0u32; 16];
						let mut t141 = t138;
						while t141 != 0 {
							let j = t141.trailing_zeros() as usize;
							t141 &= t141 - 1;
							let t142 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), ((t139[16 + j] as u64) << 32 | t139[j] as u64) as usize as *const u8, x15);
							t140[j] = t142;
						}
						t137 = core::mem::transmute::<[u32; 16], R<1>>(t140);
					} else {
						let t143 = splat(x15);
						t137 = i046cb95311d890c8(l, lid0, t126, x0, t143);
					}
					let t144: R<1> = R([vceqq_u32(t130[0], t137[0])]);
					x14 = R([vbslq_u32(t126[0], t144[0], x14[0])]);
					let t145: R<1> = R([vandq_u32(t126[0], live[0])]);
					let t146 = x15;
					x15 = x15.wrapping_add(1u32);
				}
				let t147: R<1> = R([vmvnq_u32(x14[0])]);
				let t148: R<1> = R([vandq_u32(t93[0], t147[0])]);
				if any(&t148) {
					t96 = R([vorrq_u32(t96[0], t148[0])]);
				}
				let t149: R<1> = R([vbicq_u32(vandq_u32(t93[0], live[0]), t96[0])]);
				if any(&t149) {
					let t150 = x0 + splat64(152u64);
					let t151 = splat(4u32);
					sta_u32(t150, t149, t151);
					let t152: R<1> = R([vcneq_u32(x2[0], t7[0])]);
					let t153: R<1> = R([vandq_u32(t149[0], t152[0])]);
					{
						iefbd6f1376c69a03(l, lid0, t153, x0, x13);
					}
					let t154: R<1> = R([vbicq_u32(t149[0], t152[0])]);
					if any(&t154) {
						let t155 = ix_on(t154, t32);
						x16 = ld_u64(x1b as *const u8, t155, 80);
						let t156 = addrs_w(x16, t154);
						let t157 = x13 - x16;
						let t158: u64 = 1i64 as u64;
						let t159 = splat(t158 as u32);
						let t160 = splat((t158 >> 32) as u32);
						let (mut t161xl, mut t161xh, mut t161yl, mut t161yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
						vst1q_u32(t161xl.as_mut_ptr().add(0), t157[0]); vst1q_u32(t161xh.as_mut_ptr().add(0), t157[1]); vst1q_u32(t161yl.as_mut_ptr().add(0), t159[0]); vst1q_u32(t161yh.as_mut_ptr().add(0), t160[0]);
						for j in 0..16 { let q = (((t161xh[j] as u64) << 32 | t161xl[j] as u64) as i64).checked_div(((t161yh[j] as u64) << 32 | t161yl[j] as u64) as i64).unwrap_or(0) as u64; t161xl[j] = q as u32; t161xh[j] = (q >> 32) as u32; }
						let t162: R<1> = R([vld1q_u32(t161xl.as_ptr().add(0))]);
						let t163: R<1> = R([vld1q_u32(t161xh.as_ptr().add(0))]);
						let t164 = cat_w(t162, t163);
						x17 = R([t164[0]]);
						let t165 = splat(40u32);
						let t166: R<1> = R([vaddq_u32(x17[0], t165[0])]);
						let t167: R<1>;
						let t168 = bits(&t154);
						if t168.count_ones() <= 2 {
							let t169 = core::mem::transmute::<R<2>, [u32; 32]>(x16);
							let t170 = core::mem::transmute::<R<1>, [u32; 16]>(t166);
							let mut t171 = [0u32; 16];
							let mut t172 = t168;
							while t172 != 0 {
								let j = t172.trailing_zeros() as usize;
								t172 &= t172 - 1;
								let t173 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), ((t169[16 + j] as u64) << 32 | t169[j] as u64) as usize as *const u8, t170[j], 4u32);
								t171[j] = t173;
							}
							t167 = core::mem::transmute::<[u32; 16], R<1>>(t171);
						} else {
							t167 = i9b1c3f4b861184ea(l, lid0, t154, x16, t166, 4u32);
						}
						let t174 = x0 + splat64(172u64);
						sta_u32(t174, t154, t167);
						let t175 = x0 + splat64(160u64);
						sta_u32(t175, t154, t7);
						let t176: R<1> = R([vaddq_u32(x17[0], t165[0])]);
						let t177: R<1>;
						let t178 = bits(&t154);
						if t178.count_ones() <= 2 {
							let t179 = core::mem::transmute::<R<2>, [u32; 32]>(x16);
							let t180 = core::mem::transmute::<R<1>, [u32; 16]>(t176);
							let mut t181 = [0u32; 16];
							let mut t182 = t178;
							while t182 != 0 {
								let j = t182.trailing_zeros() as usize;
								t182 &= t182 - 1;
								let t183 = i6cd9c82ced3f1e84(l, lid0, splat(u32::MAX), ((t179[16 + j] as u64) << 32 | t179[j] as u64) as usize as *const u8, t180[j]);
								t181[j] = t183;
							}
							t177 = core::mem::transmute::<[u32; 16], R<1>>(t181);
						} else {
							t177 = ia794f45399d118eb(l, lid0, t154, x16, t176);
						}
						let t184 = x0 + splat64(164u64);
						sta_u32(t184, t154, t177);
					}
					let t185 = x0 + splat64(160u64);
					x18 = lda_u32(t185, t149);
					let t186 = x0 + splat64(164u64);
					x19 = lda_u32(t186, t149);
					let mut t187 = t149;
					loop {
						let t188: R<1> = R([vcltq_u32(x18[0], x19[0])]);
						t187 = R([vandq_u32(t187[0], t188[0])]);
						if !any(&t187) { break; }
						let t189: R<1> = R([vaddq_u32(x18[0], x19[0])]);
						x20 = R([vshlq_u32(t189[0], vdupq_n_s32(-1))]);
						let t190: R<1>;
						let t191 = bits(&t187);
						if t191.count_ones() <= 2 {
							let t192 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
							let t193 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
							let mut t194 = [0u32; 16];
							let mut t195 = t191;
							while t195 != 0 {
								let j = t195.trailing_zeros() as usize;
								t195 &= t195 - 1;
								let t196 = i46bbd718f10b34e1(l, lid0, splat(u32::MAX), ((t192[16 + j] as u64) << 32 | t192[j] as u64) as usize as *const u8, t193[j]);
								t194[j] = t196;
							}
							t190 = core::mem::transmute::<[u32; 16], R<1>>(t194);
						} else {
							t190 = i6f93f05bd9060bb2(l, lid0, t187, x0, x20);
						}
						let t197 = x0 + splat64(184u64);
						let t198 = lda_u32(t197, t187);
						let t199 = i81ec57fa4bfb0930(l, lid0, t187, x1b, x1i, t190, t198);
						let t200 = x0 + splat64(192u64);
						let t201 = lda_u64(t200, t187);
						let t202 = lt64s(t199, t201);
						let t203: R<1> = R([vandq_u32(t187[0], t202[0])]);
						{
							let t204 = splat(1u32);
							let t205: R<1> = R([vaddq_u32(x20[0], t204[0])]);
							x18 = R([vbslq_u32(t203[0], t205[0], x18[0])]);
						}
						let t206: R<1> = R([vbicq_u32(t187[0], t202[0])]);
						{
							x19 = R([vbslq_u32(t206[0], x20[0], x19[0])]);
						}
					}
					let t207 = x0 + splat64(164u64);
					sta_u32(t207, t149, x18);
					let t208 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t149[0], t208[0], res[0])]);
					live = R([vbicq_u32(live[0], t149[0])]);
				}
				let t209: R<1> = R([vandq_u32(t93[0], live[0])]);
				let t210 = x11;
				x11 = x11.wrapping_add(1u32);
				t93 = R([vandq_u32(t93[0], live[0])]);
			}
			if any(&live) {
				let t211 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(live[0], t211[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `uglycl_gate_run_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2bbad2e3bd24eb40(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x16: [R<1>; 16] = [Z1; 16];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: *const u8 = core::ptr::null();
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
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
		x11 = (arg2 as *const u32).read_unaligned();
		x12 = (arg2.wrapping_add(4usize) as *const u32).read_unaligned();
		x13 = 0u32;
		let mut t11: bool = 320u32.wrapping_add(4u32.wrapping_mul(x11)) > (arg5.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		if !t11 {
			t11 = 320u32.wrapping_add(4u32.wrapping_mul(x12)) > (arg5.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		if t11 {
			x13 = 4u32;
		} else {
			x14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let mut t12 = live;
			let mut t13 = Z1;
			loop {
				let mut t14 = Z1;
				x17 = 0u32;
				x18 = 0u32;
				x13 = 0u32;
				't15: loop {
					if !(x18 < x11) { break; }
					't16: {
						x19 = (x14.wrapping_add((320u32.wrapping_add(4u32.wrapping_mul(x18)) as u64) as usize) as *const u32).read_unaligned();
						let mut t17: bool = x19 == 1u32;
						if !t17 {
							t17 = x19 == 2u32;
						}
						let mut t18: bool = t17;
						if !t18 {
							t18 = x19 == 3u32;
						}
						if t18 {
							if (((x18).wrapping_add(1u32)) >= (x11)) {
								x13 = 2u32;
								break 't15;
							}
							x20 = (x14.wrapping_add((320u32.wrapping_add(4u32.wrapping_mul(x18.wrapping_add(1u32))) as u64) as usize) as *const u32).read_unaligned();
							x18 = x18.wrapping_add(2u32);
							if ((x19) == (3u32)) {
								if ((x17) == (0u32)) {
									x13 = 3u32;
									break 't15;
								}
								x17 = x17.wrapping_sub(1u32);
								if ((x20) >= (x12)) {
									x13 = 4u32;
									break 't15;
								}
								let t19 = (x17 as u64).wrapping_mul(4u64) as usize / 4;
								let t20 = bits(&t12);
								if t20 != 0 {
								    let j = 31 - t20.leading_zeros() as usize;
								    (x15.wrapping_add((320u32.wrapping_add(4u32.wrapping_mul(x20)) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x16[t19])[j]);
								}
							} else {
								if ((x17) == (16u32)) {
									x13 = 3u32;
									break 't15;
								}
								let mut t21: bool = x19 == 2u32;
								if t21 {
									t21 = x20 >= x12;
								}
								if t21 {
									x13 = 4u32;
									break 't15;
								}
								let t22: u32;
								if ((x19) == (1u32)) {
									t22 = x20;
								} else {
									t22 = (x15.wrapping_add((320u32.wrapping_add(4u32.wrapping_mul(x20)) as u64) as usize) as *const u32).read_unaligned();
								}
								let t23 = (x17 as u64).wrapping_mul(4u64) as usize / 4;
								let t24 = splat(t22);
								x16[t23] = R([vbslq_u32(t12[0], t24[0], x16[t23][0])]);
								x17 = x17.wrapping_add(1u32);
							}
							break 't16;
						}
						x18 = x18.wrapping_add(1u32);
						if ((x19) == (19u32)) {
							if ((x17) == (0u32)) {
								x13 = 3u32;
								break 't15;
							}
							let t25 = (x17.wrapping_sub(1u32) as u64).wrapping_mul(4u64) as usize / 4;
							let t26 = Z1;
							let t27: R<1> = R([vceqq_u32(x16[t25][0], t26[0])]);
							let mut t28 = Z1;
							let t29: R<1> = R([vandq_u32(t12[0], t27[0])]);
							let t30: R<1> = R([vbicq_u32(t12[0], t27[0])]);
							{
								let t31 = splat(1u32);
								t28 = R([vbslq_u32(t29[0], t31[0], t28[0])]);
							}
							{
								t28 = R([vbslq_u32(t30[0], t26[0], t28[0])]);
							}
							let t32 = (x17.wrapping_sub(1u32) as u64).wrapping_mul(4u64) as usize / 4;
							x16[t32] = R([vbslq_u32(t12[0], t28[0], x16[t32][0])]);
						} else {
							let mut t33: bool = x19 >= 4u32;
							if t33 {
								t33 = x19 <= 18u32;
							}
							if t33 {
								if ((x17) < (2u32)) {
									x13 = 3u32;
									break 't15;
								}
								x17 = x17.wrapping_sub(1u32);
								let t34 = (x17.wrapping_sub(1u32) as u64).wrapping_mul(4u64) as usize / 4;
								let t35 = (x17 as u64).wrapping_mul(4u64) as usize / 4;
								let t36: R<1>;
								let t37 = bits(&t12);
								if t37.count_ones() <= 2 {
									let t38 = core::mem::transmute::<R<1>, [u32; 16]>(x16[t34]);
									let t39 = core::mem::transmute::<R<1>, [u32; 16]>(x16[t35]);
									let mut t40 = [0u32; 16];
									let mut t41 = t37;
									while t41 != 0 {
										let j = t41.trailing_zeros() as usize;
										t41 &= t41 - 1;
										let t42 = ibfa86a326b842668(l, lid0, x19, t38[j], t39[j]);
										t40[j] = t42;
									}
									t36 = core::mem::transmute::<[u32; 16], R<1>>(t40);
								} else {
									t36 = i825bec3b01ac2181(l, lid0, t12, x19, x16[t34], x16[t35]);
								}
								let t43 = (x17.wrapping_sub(1u32) as u64).wrapping_mul(4u64) as usize / 4;
								x16[t43] = R([vbslq_u32(t12[0], t36[0], x16[t43][0])]);
							} else {
								x13 = 1u32;
								break 't15;
							}
						}
					}
				}
				t12 = R([vbicq_u32(t12[0], t13[0])]);
				if any(&t12) {
					let t44 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t12 = R([vandq_u32(t12[0], t44[0])]);
				}
				if !any(&t12) { break; }
			}
		}
		if ((x13) != (0u32)) {
			(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | x13);
		}
	}
}

/// `merge_sort_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2bf54f615fcff1f1(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i8c282d9d0c648f8f(l, lid0, live, t0.as_ptr(), t2.as_ptr(), x5);
	return res;
}

/// `scan_item`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c17c47da2e9e0e3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>, mut x4: R<1>) -> [[u8; 32]; 16] {
	let mut x12 = [[0u8; 56]; 16];
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x5_26: u16 = 0;
	let [mut x8, mut x9, mut x10, mut x11, mut x5_0, mut x5_4, mut x5_8, mut x5_12, mut x5_16, mut x5_20, mut x5_24, mut x5_25, mut x5_28] = [Z1; 13];
	let mut live = k;
	let mut res: [[u8; 32]; 16] = [[0u8; 32]; 16];
	if !any(&live) { return res; }
	x5_24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	x5_25 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	let t0 = splat(4294967295u32);
	x5_28 = t0;
	let t1: R<1> = R([vcltq_u32(x4[0], x3[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3 = ie607bbebe758a2a0(l, lid0, t2, (x0.wrapping_add(24usize) as *const *const u8).read_unaligned(), x4);
		let t4 = iota(0u32);
		let t5 = ix_on(t2, t4);
		let t6 = ld_u32((t3.as_ptr() as *const u8) as *const u8, t5, 24);
		x5_0 = R([vbslq_u32(t2[0], t6[0], x5_0[0])]);
		let t7 = ix_on(t2, t4);
		let t8 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(4) as *const u8, t7, 24);
		x5_4 = R([vbslq_u32(t2[0], t8[0], x5_4[0])]);
		let t9 = ix_on(t2, t4);
		let t10 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 24);
		x5_8 = R([vbslq_u32(t2[0], t10[0], x5_8[0])]);
		let t11 = ix_on(t2, t4);
		let t12 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(12) as *const u8, t11, 24);
		x5_12 = R([vbslq_u32(t2[0], t12[0], x5_12[0])]);
		let t13 = ix_on(t2, t4);
		let t14 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(16) as *const u8, t13, 24);
		x5_16 = R([vbslq_u32(t2[0], t14[0], x5_16[0])]);
		let t15 = ix_on(t2, t4);
		let t16 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(20) as *const u8, t15, 24);
		x5_20 = R([vbslq_u32(t2[0], t16[0], x5_20[0])]);
		let mut t17 = [[0u8; 32]; 16];
		let t18 = core::mem::transmute::<R<1>, [u32; 16]>(x5_0);
		let t19 = core::mem::transmute::<R<1>, [u32; 16]>(x5_4);
		let t20 = core::mem::transmute::<R<1>, [u32; 16]>(x5_8);
		let t21 = core::mem::transmute::<R<1>, [u32; 16]>(x5_12);
		let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x5_16);
		let t23 = core::mem::transmute::<R<1>, [u32; 16]>(x5_20);
		let t24 = core::mem::transmute::<R<1>, [u32; 16]>(x5_24);
		let t25 = core::mem::transmute::<R<1>, [u32; 16]>(x5_25);
		let t26 = core::mem::transmute::<R<1>, [u32; 16]>(x5_28);
		for j in 0..16 { (t17[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t18[j]); (t17[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t19[j]); (t17[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t20[j]); (t17[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t21[j]); (t17[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t22[j]); (t17[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t23[j]); (t17[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t24[j] != 0); (t17[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t25[j] != 0); (t17[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x5_26); (t17[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t26[j]); }
		let t27 = core::mem::transmute::<R<1>, [u32; 16]>(t2);
		for j in 0..16 { if t27[j] != 0 { res[j] = (((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x4 = R([vsubq_u32(x4[0], x3[0])]);
		x6 = (x2.wrapping_add(320usize) as *const u32).read_unaligned();
		x7 = (x2.wrapping_add(324usize) as *const u32).read_unaligned();
		let t28 = Z1;
		let t29: R<1> = R([vceqq_u32(x4[0], t28[0])]);
		let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
		if any(&t30) {
			let t31 = i6e79adbd32c800ab(l, lid0, t30, x2, 328u32, 328u32.wrapping_add(x6));
			let t32 = splat((t31.as_ptr() as *const u32).read_unaligned());
			x5_0 = R([vbslq_u32(t30[0], t32[0], x5_0[0])]);
			let t33 = splat((t31.as_ptr().wrapping_add(4) as *const u32).read_unaligned());
			x5_4 = R([vbslq_u32(t30[0], t33[0], x5_4[0])]);
			let t34 = splat((t31.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
			x5_8 = R([vbslq_u32(t30[0], t34[0], x5_8[0])]);
			let t35 = splat((t31.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
			x5_12 = R([vbslq_u32(t30[0], t35[0], x5_12[0])]);
			let t36 = splat((t31.as_ptr().wrapping_add(16) as *const u32).read_unaligned());
			x5_16 = R([vbslq_u32(t30[0], t36[0], x5_16[0])]);
			let t37 = splat((t31.as_ptr().wrapping_add(20) as *const u32).read_unaligned());
			x5_20 = R([vbslq_u32(t30[0], t37[0], x5_20[0])]);
			let t38 = splat(320u32);
			x5_28 = R([vbslq_u32(t30[0], t38[0], x5_28[0])]);
			let mut t39 = [[0u8; 32]; 16];
			let t40 = core::mem::transmute::<R<1>, [u32; 16]>(x5_0);
			let t41 = core::mem::transmute::<R<1>, [u32; 16]>(x5_4);
			let t42 = core::mem::transmute::<R<1>, [u32; 16]>(x5_8);
			let t43 = core::mem::transmute::<R<1>, [u32; 16]>(x5_12);
			let t44 = core::mem::transmute::<R<1>, [u32; 16]>(x5_16);
			let t45 = core::mem::transmute::<R<1>, [u32; 16]>(x5_20);
			let t46 = core::mem::transmute::<R<1>, [u32; 16]>(x5_24);
			let t47 = core::mem::transmute::<R<1>, [u32; 16]>(x5_25);
			let t48 = core::mem::transmute::<R<1>, [u32; 16]>(x5_28);
			for j in 0..16 { (t39[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t40[j]); (t39[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t41[j]); (t39[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t42[j]); (t39[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t43[j]); (t39[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t44[j]); (t39[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t45[j]); (t39[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t46[j] != 0); (t39[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t47[j] != 0); (t39[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x5_26); (t39[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t48[j]); }
			let t49 = core::mem::transmute::<R<1>, [u32; 16]>(t30);
			for j in 0..16 { if t49[j] != 0 { res[j] = (((t39.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t30[0])]);
		}
		if any(&live) {
			let t50 = splat(1u32);
			let t51: R<1> = R([vceqq_u32(x4[0], t50[0])]);
			let t52: R<1> = R([vandq_u32(live[0], t51[0])]);
			if any(&t52) {
				let t53 = i6e79adbd32c800ab(l, lid0, t52, x2, 328u32.wrapping_add(x6), 328u32.wrapping_add(x6).wrapping_add(x7));
				let t54 = splat((t53.as_ptr() as *const u32).read_unaligned());
				x5_0 = R([vbslq_u32(t52[0], t54[0], x5_0[0])]);
				let t55 = splat((t53.as_ptr().wrapping_add(4) as *const u32).read_unaligned());
				x5_4 = R([vbslq_u32(t52[0], t55[0], x5_4[0])]);
				let t56 = splat((t53.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
				x5_8 = R([vbslq_u32(t52[0], t56[0], x5_8[0])]);
				let t57 = splat((t53.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
				x5_12 = R([vbslq_u32(t52[0], t57[0], x5_12[0])]);
				let t58 = splat((t53.as_ptr().wrapping_add(16) as *const u32).read_unaligned());
				x5_16 = R([vbslq_u32(t52[0], t58[0], x5_16[0])]);
				let t59 = splat((t53.as_ptr().wrapping_add(20) as *const u32).read_unaligned());
				x5_20 = R([vbslq_u32(t52[0], t59[0], x5_20[0])]);
				let t60 = splat(324u32);
				x5_28 = R([vbslq_u32(t52[0], t60[0], x5_28[0])]);
				let mut t61 = [[0u8; 32]; 16];
				let t62 = core::mem::transmute::<R<1>, [u32; 16]>(x5_0);
				let t63 = core::mem::transmute::<R<1>, [u32; 16]>(x5_4);
				let t64 = core::mem::transmute::<R<1>, [u32; 16]>(x5_8);
				let t65 = core::mem::transmute::<R<1>, [u32; 16]>(x5_12);
				let t66 = core::mem::transmute::<R<1>, [u32; 16]>(x5_16);
				let t67 = core::mem::transmute::<R<1>, [u32; 16]>(x5_20);
				let t68 = core::mem::transmute::<R<1>, [u32; 16]>(x5_24);
				let t69 = core::mem::transmute::<R<1>, [u32; 16]>(x5_25);
				let t70 = core::mem::transmute::<R<1>, [u32; 16]>(x5_28);
				for j in 0..16 { (t61[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t62[j]); (t61[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t63[j]); (t61[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t64[j]); (t61[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t65[j]); (t61[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t66[j]); (t61[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t67[j]); (t61[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t68[j] != 0); (t61[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t69[j] != 0); (t61[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x5_26); (t61[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t70[j]); }
				let t71 = core::mem::transmute::<R<1>, [u32; 16]>(t52);
				for j in 0..16 { if t71[j] != 0 { res[j] = (((t61.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
				live = R([vbicq_u32(live[0], t52[0])]);
			}
			if any(&live) {
				let t72 = splat(2u32);
				let t73: R<1> = R([vsubq_u32(x4[0], t72[0])]);
				x8 = R([vshlq_u32(t73[0], vdupq_n_s32(-1))]);
				let t74: R<2>;
				let t75 = bits(&live);
				if t75.count_ones() <= 2 {
					let t76 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
					let mut t77 = [0u32; 32];
					let mut t78 = t75;
					while t78 != 0 {
						let j = t78.trailing_zeros() as usize;
						t78 &= t78 - 1;
						let t79 = i1a98d90487dd19e9(l, lid0, splat(u32::MAX), x0, t76[j]);
						let t80: u64 = t79;
						t77[j] = t80 as u32;
						t77[16 + j] = (t80 >> 32) as u32;
					}
					t74 = core::mem::transmute::<[u32; 32], R<2>>(t77);
				} else {
					let t81 = splat64(x0 as usize as u64);
					t74 = ie94bf0d23aeb4259(l, lid0, live, t81, x8);
				}
				x9 = R([t74[0]]);
				let t82: R<1> = R([vsubq_u32(x4[0], t72[0])]);
				let t83: R<1> = R([vandq_u32(t82[0], vdupq_n_u32(1u32))]);
				let t84 = splat(4u32);
				let t85: R<1> = R([vmulq_u32(t84[0], t83[0])]);
				let t86: R<1> = R([vaddq_u32(x9[0], t85[0])]);
				let t87 = ix_on(live, t86);
				x10 = ld_u32(x1 as *const u8, t87, 1);
				let t88: R<1> = R([vsubq_u32(x4[0], t72[0])]);
				let t89: R<1> = R([vandq_u32(t88[0], vdupq_n_u32(1u32))]);
				x11 = R([vceqq_u32(t89[0], t50[0])]);
				let mut t90 = Z1;
				let t91: R<1> = R([vandq_u32(live[0], x11[0])]);
				let t92: R<1> = R([vbicq_u32(live[0], x11[0])]);
				{
					t90 = R([vbslq_u32(t91[0], t84[0], t90[0])]);
				}
				{
					t90 = R([vbslq_u32(t92[0], t28[0], t90[0])]);
				}
				x5_28 = R([vaddq_u32(x9[0], t90[0])]);
				let mut t93 = Z1;
				let t94: R<1> = R([vandq_u32(live[0], x11[0])]);
				let t95: R<1> = R([vbicq_u32(live[0], x11[0])]);
				{
					let t96: R<1> = R([vceqq_u32(x10[0], t0[0])]);
					let t97: R<1> = R([vshrq_n_u32::<31>(t96[0])]);
					t93 = R([vbslq_u32(t94[0], t97[0], t93[0])]);
				}
				{
					let t98: R<1> = R([vceqq_u32(x10[0], t0[0])]);
					let t99 = splat(4294967294u32);
					let t100: R<1> = R([vceqq_u32(x10[0], t99[0])]);
					let t101: R<1> = R([vorrq_u32(t98[0], t100[0])]);
					let t102: R<1> = R([vshrq_n_u32::<31>(t101[0])]);
					t93 = R([vbslq_u32(t95[0], t102[0], t93[0])]);
				}
				x5_24 = R([vtstq_u32(t93[0], t93[0])]);
				let t103: R<1> = R([vmvnq_u32(x5_24[0])]);
				let t104: R<1> = R([vandq_u32(live[0], t103[0])]);
				if any(&t104) {
					let t105 = i6e79adbd32c800ab(l, lid0, t104, x1, 0u32, 0u32);
					let t106 = splat((t105.as_ptr() as *const u32).read_unaligned());
					x5_0 = R([vbslq_u32(t104[0], t106[0], x5_0[0])]);
					let t107 = splat((t105.as_ptr().wrapping_add(4) as *const u32).read_unaligned());
					x5_4 = R([vbslq_u32(t104[0], t107[0], x5_4[0])]);
					let t108 = splat((t105.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
					x5_8 = R([vbslq_u32(t104[0], t108[0], x5_8[0])]);
					let t109 = splat((t105.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
					x5_12 = R([vbslq_u32(t104[0], t109[0], x5_12[0])]);
					let t110 = splat((t105.as_ptr().wrapping_add(16) as *const u32).read_unaligned());
					x5_16 = R([vbslq_u32(t104[0], t110[0], x5_16[0])]);
					let t111 = splat((t105.as_ptr().wrapping_add(20) as *const u32).read_unaligned());
					x5_20 = R([vbslq_u32(t104[0], t111[0], x5_20[0])]);
					let mut t112 = [[0u8; 32]; 16];
					let t113 = core::mem::transmute::<R<1>, [u32; 16]>(x5_0);
					let t114 = core::mem::transmute::<R<1>, [u32; 16]>(x5_4);
					let t115 = core::mem::transmute::<R<1>, [u32; 16]>(x5_8);
					let t116 = core::mem::transmute::<R<1>, [u32; 16]>(x5_12);
					let t117 = core::mem::transmute::<R<1>, [u32; 16]>(x5_16);
					let t118 = core::mem::transmute::<R<1>, [u32; 16]>(x5_20);
					let t119 = core::mem::transmute::<R<1>, [u32; 16]>(x5_24);
					let t120 = core::mem::transmute::<R<1>, [u32; 16]>(x5_25);
					let t121 = core::mem::transmute::<R<1>, [u32; 16]>(x5_28);
					for j in 0..16 { (t112[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t113[j]); (t112[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t114[j]); (t112[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t115[j]); (t112[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t116[j]); (t112[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t117[j]); (t112[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t118[j]); (t112[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t119[j] != 0); (t112[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t120[j] != 0); (t112[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x5_26); (t112[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t121[j]); }
					let t122 = core::mem::transmute::<R<1>, [u32; 16]>(t104);
					for j in 0..16 { if t122[j] != 0 { res[j] = (((t112.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
					live = R([vbicq_u32(live[0], t104[0])]);
				}
				if any(&live) {
					let t123 = i818178ead98e73f2(l, lid0, live, x0, x8);
					let t124 = core::mem::transmute::<R<1>, [u32; 16]>(live);
					for j in 0..16 { if t124[j] != 0 { core::ptr::copy(((t123.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)), ((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *mut u8, 56); } }
					let mut t125 = Z1;
					let t126: R<1> = R([vandq_u32(live[0], x11[0])]);
					let t127: R<1> = R([vbicq_u32(live[0], x11[0])]);
					if any(&t126) {
						let t128 = iota(0u32);
						let t129 = ix_on(t126, t128);
						let t130 = ld_u8((x12.as_mut_ptr() as *const u8).wrapping_add(50u64 as usize) as *const u8, t129, 56);
						t125 = R([vbslq_u32(t126[0], t130[0], t125[0])]);
					}
					if any(&t127) {
						let t131 = iota(0u32);
						let t132 = ix_on(t127, t131);
						let t133 = ld_u8((x12.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t132, 56);
						t125 = R([vbslq_u32(t127[0], t133[0], t125[0])]);
					}
					x5_24 = R([vtstq_u32(t125[0], t125[0])]);
					let t134: R<1> = R([vceqq_u32(x10[0], t0[0])]);
					x5_25 = R([vorrq_u32(x11[0], t134[0])]);
					let mut t135 = Z2;
					let t136: R<1> = R([vandq_u32(live[0], x11[0])]);
					let t137: R<1> = R([vbicq_u32(live[0], x11[0])]);
					{
						let t138 = iota(0u32);
						let t139: R<1> = R([vmulq_u32(t138[0], vdupq_n_u32(56))]);
						let t140: R<1> = R([vmulhiq_u32(t138[0], vdupq_n_u32(56))]);
						let t141 = cat_w(lo(t139), lo(t140));
						let t142 = splat64((x12.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t141;
						let t143 = cat_w(lo(t142), hi(t142));
						t135 = R(core::array::from_fn(|r| vbslq_u32(t136[0], t143[r], t135[r])));
					}
					{
						let t144 = iota(0u32);
						let t145: R<1> = R([vmulq_u32(t144[0], vdupq_n_u32(56))]);
						let t146: R<1> = R([vmulhiq_u32(t144[0], vdupq_n_u32(56))]);
						let t147 = cat_w(lo(t145), lo(t146));
						let t148 = splat64((x12.as_mut_ptr() as *const u8) as usize as u64) + t147;
						let t149 = cat_w(lo(t148), hi(t148));
						t135 = R(core::array::from_fn(|r| vbslq_u32(t137[0], t149[r], t135[r])));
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
					let mut t155 = [[0u8; 32]; 16];
					let t156 = core::mem::transmute::<R<1>, [u32; 16]>(x5_0);
					let t157 = core::mem::transmute::<R<1>, [u32; 16]>(x5_4);
					let t158 = core::mem::transmute::<R<1>, [u32; 16]>(x5_8);
					let t159 = core::mem::transmute::<R<1>, [u32; 16]>(x5_12);
					let t160 = core::mem::transmute::<R<1>, [u32; 16]>(x5_16);
					let t161 = core::mem::transmute::<R<1>, [u32; 16]>(x5_20);
					let t162 = core::mem::transmute::<R<1>, [u32; 16]>(x5_24);
					let t163 = core::mem::transmute::<R<1>, [u32; 16]>(x5_25);
					let t164 = core::mem::transmute::<R<1>, [u32; 16]>(x5_28);
					for j in 0..16 { (t155[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t156[j]); (t155[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t157[j]); (t155[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t158[j]); (t155[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t159[j]); (t155[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t160[j]); (t155[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t161[j]); (t155[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t162[j] != 0); (t155[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t163[j] != 0); (t155[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x5_26); (t155[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t164[j]); }
					let t165 = core::mem::transmute::<R<1>, [u32; 16]>(live);
					for j in 0..16 { if t165[j] != 0 { res[j] = (((t155.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `semi_change_semi_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c3c4b23a9ed49d5(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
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
	let t15 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i0f73d74a640890ac(l, lid0, arg0, arg2, 1i32 != 0, t15, t16, t17, x9, x10, arg8, arg8_x7);
}

/// `wave_join_write_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c55cc5cea730e3f(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `layer_entry`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c591d154bbbacce(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> *const u8 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	let t0 = idbd574e8f70b9cd0(l, lid0, live, a0, 112u32, 8u32);
	res = a0.wrapping_add((t0 as u64) as usize).wrapping_add((x1.wrapping_mul(120u32) as u64) as usize);
	return res;
}

/// `layer_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c932108ba5b6433(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut x2 = Z1;
	let mut x1 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(336u64);
	let t1 = lda_u64(t0, live);
	x1 = x0 + t1;
	let t2 = addrs_w(x1, live);
	let t3 = x0 + splat64(444u64);
	x2 = lda_u32(t3, live);
	let t4 = Z1;
	let t5: R<1> = R([vceqq_u32(x2[0], t4[0])]);
	let t6 = x0 + splat64(392u64);
	let t7 = lda_u64(t6, live);
	let t8 = eq64(t7, splat64(0u64));
	let t9: R<1> = R([vorrq_u32(t5[0], t8[0])]);
	let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
	if any(&t10) {
		let t11: R<1>;
		let t12 = bits(&t10);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let mut t14 = [0u32; 16];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i33913ec16f0e851f(l, lid0, splat(u32::MAX), ((t13[16 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8);
				t14[j] = t16;
			}
			t11 = core::mem::transmute::<[u32; 16], R<1>>(t14);
		} else {
			t11 = i4ea0ba58beddf592(l, lid0, t10, x1);
		}
		res = R([vbslq_u32(t10[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], t10[0])]);
	}
	if any(&live) {
		let t17: R<1>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let t19 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let mut t20 = [0u32; 16];
			let mut t21 = t18;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t19[16 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8);
				t20[j] = t22;
			}
			t17 = core::mem::transmute::<[u32; 16], R<1>>(t20);
		} else {
			t17 = i802454d4e888592b(l, lid0, live, x1);
		}
		let t23 = x0 + splat64(392u64);
		let t24 = lda_u64(t23, live);
		let t25 = x0 + t24;
		let t26 = splat(2u32);
		let t27: R<1> = R([vceqq_u32(x2[0], t26[0])]);
		let mut t28 = Z1;
		let t29: R<1> = R([vandq_u32(live[0], t27[0])]);
		let t30: R<1> = R([vbicq_u32(live[0], t27[0])]);
		{
			let t31 = splat(4u32);
			t28 = R([vbslq_u32(t29[0], t31[0], t28[0])]);
		}
		{
			let t32 = splat(4u32);
			t28 = R([vbslq_u32(t30[0], t32[0], t28[0])]);
		}
		let t33: R<1> = R([t28[0]]);
		let t34 = t25 + cat_w(t33, Z1);
		let t35 = lda_u32(t34, live);
		let t36: R<1> = R([vaddq_u32(t17[0], t35[0])]);
		res = R([vbslq_u32(live[0], t36[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `src_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c9bed2bcd406934(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: bool) -> [[u8; 40]; 16] {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x4_0: *const u8 = core::ptr::null();
	let mut x5_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x4_8: *const u8 = core::ptr::null();
	let mut x5_8: u32 = 0;
	let mut x4_16: *const u8 = core::ptr::null();
	let mut x4_24: u32 = 0;
	let mut x4_28: u32 = 0;
	let mut x4_32: u32 = 0;
	let [mut x6, mut x4_36] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 40]; 16] = [[0u8; 40]; 16];
	if !any(&live) { return res; }
	x4_0 = arg0;
	if x3 {
		x4_8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x4_16 = x4_8.wrapping_add(344usize);
		x4_32 = (x2 as *const u32).read_unaligned();
		let t0 = idb16c44b2d552bb4(l, lid0, live, x4_8);
		x4_36 = splat(t0);
		x4_24 = 4294967295u32;
		x4_28 = 0u32;
		let mut t1 = [[0u8; 40]; 16];
		let t2 = core::mem::transmute::<R<1>, [u32; 16]>(x4_36);
		for j in 0..16 { (t1[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t1[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x4_8); (t1[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16); (t1[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24); (t1[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); (t1[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t1[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t2[j]); }
		for j in 0..16 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
		return res;
	}
	x5_0 = (x2 as *const u32).read_unaligned();
	x5_4 = (x2.wrapping_add(4) as *const u32).read_unaligned();
	x5_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x4_8 = 0u64 as u64 as usize as *const u8;
	x4_24 = x5_0;
	x4_28 = x5_4;
	x4_32 = x5_8;
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, x5_0);
	let t4 = i23fa898e87babca6(l, lid0, live, arg0, x5_0);
	let t5 = i9d717b69ec7f538a(l, lid0, live, t4);
	let t6: u32;
	if t5 {
		t6 = 344u32;
	} else {
		t6 = 432u32;
	}
	x4_16 = t3.wrapping_add((t6 as u64) as usize);
	x4_36 = Z1;
	x6 = splat(x5_0);
	x7 = 0u32;
	loop {
		if !(x7 < x5_4) { break; }
		let t7 = splat64(arg0 as usize as u64);
		let t8 = i134db8613b1ab0de(l, lid0, live, t7, x6);
		let t9 = iota(0u32);
		let t10 = ix_on(live, t9);
		let t11 = ld_u32((t8.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t10, 80);
		let t12 = ix_on(live, t9);
		let t13 = ld_u32((t8.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t12, 80);
		let t14: R<1> = R([vsubq_u32(t11[0], t13[0])]);
		let t15 = i80798cef8da89bec(l, lid0, live, t8.as_ptr() as *const u8, 0u32);
		let t16: R<1> = R([vaddq_u32(t14[0], t15[0])]);
		x4_36 = R([vaddq_u32(x4_36[0], t16[0])]);
		let t17 = ix_on(live, t9);
		x6 = ld_u32((t8.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t17, 80);
		let t18 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let mut t19 = [[0u8; 40]; 16];
	let t20 = core::mem::transmute::<R<1>, [u32; 16]>(x4_36);
	for j in 0..16 { (t19[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t19[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x4_8); (t19[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16); (t19[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24); (t19[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); (t19[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t19[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t20[j]); }
	for j in 0..16 { { res[j] = (((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `delta_start`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2caa2bd41f18fd1a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	x2 = 0u32;
	x3 = x1;
	't0: loop {
		if !(x3 != 4294967295u32) { break; }
		x4 = i23fa898e87babca6(l, lid0, live, x0, x3);
		let t1 = i9d717b69ec7f538a(l, lid0, live, x4);
		if !(t1) {
			let t2 = if298084b9426c423(l, lid0, live, x4);
			res = x2.wrapping_add(t2);
			return res;
		}
		let t3 = idb16c44b2d552bb4(l, lid0, live, x4);
		x2 = x2.wrapping_add(t3);
		x3 = i62d8bbccd25488cd(l, lid0, live, x4);
	}
	res = x2;
	return res;
}

/// `ch_arg`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2cb668d942dbcb3e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = splat(4294967295u32);
		return res;
	}
	let t0 = i974fd6e1d832a64c(l, lid0, live, a1, a0, 0u32, x1, 1u32, x2);
	x7 = icdf1ad70cef2511a(l, lid0, live, t0.as_ptr() as *const u8, 0u32);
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
		let mut t15: R<1> = t10;
		if any(&t14) {
			let t16 = splat(4u32);
			let t17 = i35c2d45e0abb7129(l, lid0, t14, t4, t5, x7, t16);
			let t18: R<1> = R([x5[0]]);
			let t19 = eq64(t17, cat_w(t18, Z1));
			t15 = R([vbslq_u32(t14[0], t19[0], t15[0])]);
		}
		let t20: R<1> = R([vandq_u32(t1[0], t15[0])]);
		if any(&t20) {
			let t21 = splat(5u32);
			let t22 = i35c2d45e0abb7129(l, lid0, t20, t4, t5, x7, t21);
			let t23: R<1> = R([t22[0]]);
			res = R([vbslq_u32(t20[0], t23[0], res[0])]);
			live = R([vbicq_u32(live[0], t20[0])]);
		}
		let t24: R<1> = R([vandq_u32(t1[0], live[0])]);
		x7 = icdf1ad70cef2511a(l, lid0, t24, t0.as_ptr() as *const u8, 0u32);
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	if any(&live) {
		let t25 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t25[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wave_filter_count_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2cdbc59421181aa4(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ia59ce21165bf5551(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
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

/// `ic_words`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ce8e3cd9b29000f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<1> = R([x1[0]]);
	let t1 = x0 * cat_w(t0, Z1);
	let t2 = t1 + splat64(63u64);
	let t3 = splat(64u32);
	let (mut t4xl, mut t4xh, mut t4yl, mut t4yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
	vst1q_u32(t4xl.as_mut_ptr().add(0), t2[0]); vst1q_u32(t4xh.as_mut_ptr().add(0), t2[1]); vst1q_u32(t4yl.as_mut_ptr().add(0), t3[0]); vst1q_u32(t4yh.as_mut_ptr().add(0), Z);
	for j in 0..16 { let q = (((t4xh[j] as u64) << 32 | t4xl[j] as u64) as u64).checked_div(((t4yh[j] as u64) << 32 | t4yl[j] as u64) as u64).unwrap_or(0) as u64; t4xl[j] = q as u32; t4xh[j] = (q >> 32) as u32; }
	let t5: R<1> = R([vld1q_u32(t4xl.as_ptr().add(0))]);
	let t6: R<1> = R([vld1q_u32(t4xh.as_ptr().add(0))]);
	let t7 = cat_w(t5, t6);
	res = t7 + splat64(1u64);
	return res;
}

/// `ch_first2`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d009167828cb312(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: R<2>, x3: R<2>) -> R<1> {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((x1) == (4294967295u32)) {
		res = splat(4294967295u32);
		return res;
	}
	let t0 = i974fd6e1d832a64c(l, lid0, live, x0, x1, 0u32, x2, 1u32, x3);
	res = icdf1ad70cef2511a(l, lid0, live, t0.as_ptr() as *const u8, 0u32);
	return res;
}

/// `delta_runs_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d39d3493fc836ce(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u64) -> u64 {
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	x3 = i6d83eb77cf3ec40b(l, lid0, live, 1032u64);
	x4 = 0u32;
	loop {
		if !(x4 < x1) { break; }
		let t0: u32;
		if (((((x0.wrapping_add((((376u32).wrapping_add(x4)) as u64) as usize) as *const u8).read_unaligned()) as u32)) == (1u32)) {
			t0 = 8u32;
		} else {
			t0 = 4u32;
		}
		x3 = i6d83eb77cf3ec40b(l, lid0, live, x3.wrapping_add((t0 as u64).wrapping_mul(x2)));
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t2 = i6d83eb77cf3ec40b(l, lid0, live, x3.wrapping_add(4u64.wrapping_mul(x2)));
	x3 = i6d83eb77cf3ec40b(l, lid0, live, t2.wrapping_add(4u64.wrapping_mul(x2)));
	x5 = i146fdf561b41165f(l, lid0, live, x2);
	let t3 = i6d83eb77cf3ec40b(l, lid0, live, x3.wrapping_add(4u64.wrapping_mul(x5)));
	x3 = i6d83eb77cf3ec40b(l, lid0, live, t3.wrapping_add(4u64.wrapping_mul(x5)));
	x6 = 0u32;
	loop {
		if !(x6 < x1) { break; }
		let t4 = i67207689baed5b99(l, lid0, live, x0, x6);
		if t4 {
			let t5 = i6d83eb77cf3ec40b(l, lid0, live, x3.wrapping_add(4u64.wrapping_mul(x5)));
			x3 = i6d83eb77cf3ec40b(l, lid0, live, t5.wrapping_add(4u64.wrapping_mul(x2)));
		}
		let t6 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x3;
	return res;
}

/// `phase_pstarts`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ddc7f752d2f5ae6(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2);
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vbicq_u32(live[0], t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5 = i35065b9d82c59373(l, lid0, t3, x0b, x0i, x1b, x1i, t0);
		let t6 = iota(x2.wrapping_sub(1u32));
		let t7 = i35065b9d82c59373(l, lid0, t3, x0b, x0i, x1b, x1i, t6);
		let t8 = ne64(t5, t7);
		t4 = R([vbslq_u32(t3[0], t8[0], t4[0])]);
	}
	let mut t9 = Z1;
	let t10: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t11: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t12 = splat(1u32);
		t9 = R([vbslq_u32(t10[0], t12[0], t9[0])]);
	}
	{
		t9 = R([vbslq_u32(t11[0], t1[0], t9[0])]);
	}
	let t13 = iota(x1i);
	let t14 = ix_on(live, t13);
	let t15 = ld_u64(x1b as *const u8, t14, 64);
	let t16 = ix_on(live, t13);
	let t17 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t16, 64);
	let t18: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t19: R<1> = R([vaddq_u32(t17[0], t18[0])]);
	let t20: R<1> = R([t19[0]]);
	let t21 = t15 + cat_w(t20, Z1);
	sta_u32(t21, live, t9);
}

/// `ch_single`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2dfb5cea78abe04f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x5: bool = false;
	let [mut x4, mut x6, mut x10, mut x11] = [Z1; 4];
	let [mut x7, mut x8, mut x9, mut x12] = [Z2; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x5 = 1i32 != 0;
	x6 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	let t0 = splat64(0i64 as u64);
	x7 = t0;
	x8 = t0;
	x9 = t0;
	x10 = ic854306bd4237f31(l, lid0, live, x0, x2, x3, 1i32 != 0, t0, t0);
	let mut t1 = live;
	loop {
		let t2 = splat(4294967295u32);
		let t3: R<1> = R([vcneq_u32(x10[0], t2[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let mut t4 = Z1;
		x7 = i7d19448374910ed6(l, lid0, t1, x0, x10);
		x8 = i4482cd6f36c0d1a2(l, lid0, t1, x0, x10);
		x5 = 0i32 != 0;
		let t5 = splat64(a0 as usize as u64);
		let t6 = splat(a1);
		let t7 = splat(4u32);
		let t8 = i35c2d45e0abb7129(l, lid0, t1, t5, t6, x10, t7);
		let t9: R<2>;
		let t10 = bits(&t1);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 32];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 23u32);
				let t14: u64 = t13 as u64;
				t11[j] = t14 as u32;
				t11[16 + j] = (t14 >> 32) as u32;
			}
			t9 = core::mem::transmute::<[u32; 32], R<2>>(t11);
		} else {
			let t15 = i33c18fc931fb820f(l, lid0, t1, x1, 23u32);
			t9 = splat64(t15 as u64);
		}
		let t16 = eq64(t8, t9);
		let t17: R<1> = R([vandq_u32(t1[0], t16[0])]);
		if any(&t17) {
			t4 = R([vorrq_u32(t4[0], t17[0])]);
		}
		let t18: R<1> = R([vbicq_u32(vandq_u32(t1[0], live[0]), t4[0])]);
		if any(&t18) {
			let t19 = splat(5u32);
			let t20 = i35c2d45e0abb7129(l, lid0, t18, t5, t6, x10, t19);
			let t21 = iddc5bbbdef5f84cc(l, lid0, t18, x0, x2, x3, x7, x8);
			let t22: R<1>;
			let t23 = bits(&t18);
			if t23.count_ones() <= 2 {
				let t24 = core::mem::transmute::<R<2>, [u32; 32]>(t20);
				let t25 = core::mem::transmute::<R<1>, [u32; 16]>(t21);
				let mut t26 = [0u32; 16];
				let mut t27 = t23;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), x1, ((t24[16 + j] as u64) << 32 | t24[j] as u64) as i64, t25[j]);
					t26[j] = t28;
				}
				t22 = core::mem::transmute::<[u32; 16], R<1>>(t26);
			} else {
				t22 = i7804de745f772c98(l, lid0, t18, x1, t20, t21);
			}
			let t29: R<1> = R([vceqq_u32(t22[0], t2[0])]);
			let t30: R<1> = R([vandq_u32(t18[0], t29[0])]);
			{
				let t31 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t30[0], t31[0], res[0])]);
				live = R([vbicq_u32(live[0], t30[0])]);
			}
			let t32: R<1> = R([vbicq_u32(vandq_u32(t18[0], live[0]), t4[0])]);
			if any(&t32) {
				let t33 = Z1;
				x11 = i2cb668d942dbcb3e(l, lid0, t32, x0, x2, x3, x7, x8, t33);
				let t34: R<1> = R([vceqq_u32(x11[0], t2[0])]);
				let t35: R<1> = R([vandq_u32(t32[0], t34[0])]);
				{
					let t36 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t35[0], t36[0], res[0])]);
					live = R([vbicq_u32(live[0], t35[0])]);
				}
				let t37: R<1> = R([vbicq_u32(vandq_u32(t32[0], live[0]), t4[0])]);
				if any(&t37) {
					let t38 = cat_w(lo(x11), Z1);
					let t39 = i025c8d8432461b26(l, lid0, t37, x0, x2, t38, &mut x12);
					let t40 = splat(1u32);
					let t41: R<1> = R([vcneq_u32(t39[0], t40[0])]);
					let t42: R<1> = R([vandq_u32(t37[0], t41[0])]);
					{
						let t43 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t42[0], t43[0], res[0])]);
						live = R([vbicq_u32(live[0], t42[0])]);
					}
					let t44: R<1> = R([vbicq_u32(vandq_u32(t37[0], live[0]), t4[0])]);
					if any(&t44) {
						let t45 = ne64(x9, x12);
						let t46: R<1> = R([vandq_u32(x6[0], t45[0])]);
						let t47: R<1> = R([vandq_u32(t44[0], t46[0])]);
						{
							let t48 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							res = R([vbslq_u32(t47[0], t48[0], res[0])]);
							live = R([vbicq_u32(live[0], t47[0])]);
						}
						let t49: R<1> = R([vbicq_u32(vandq_u32(t44[0], live[0]), t4[0])]);
						if any(&t49) {
							let t50 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x4 = R([vbslq_u32(t49[0], t50[0], x4[0])]);
							let t51 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x6 = R([vbslq_u32(t49[0], t51[0], x6[0])]);
							x9 = R(core::array::from_fn(|r| vbslq_u32(t49[0], x12[r], x9[r])));
						}
					}
				}
			}
		}
		let t52: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t53 = ic854306bd4237f31(l, lid0, t52, x0, x2, x3, x5, x7, x8);
		x10 = R([vbslq_u32(t52[0], t53[0], x10[0])]);
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	if any(&live) {
		res = R([vbslq_u32(live[0], x4[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `order_passes_again_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2dfcafc4a2603797(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			x7 = 0u32;
			't4: loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				't5: {
					x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if !((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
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
						t6 = t7;
					}
					let t12: R<1> = R([vandq_u32(t6[0], live[0])]);
					if any(&t12) {
						let t13 = bits(&live);
						let mut t14 = t13;
						while t14 != 0 {
							let j = t14.trailing_zeros() as usize;
							t14 &= t14 - 1;
							i64171258a33c2bed(l, lid0, x8, x3, 0u32);
						}
						break 't5;
					}
					let t15: R<1>;
					let t16 = bits(&live);
					let mut t17 = [0u32; 16];
					let mut t18 = t16;
					while t18 != 0 {
						let j = t18.trailing_zeros() as usize;
						t18 &= t18 - 1;
						let t19: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t20: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t21: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t22: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23 = ia8b2df14cf17a28e(l, lid0, arg0, t19, t20, x3, t21, t22);
						t17[j] = if t23 { u32::MAX } else { 0 };
					}
					t15 = core::mem::transmute::<[u32; 16], R<1>>(t17);
					x10 = t15;
					let mut t24 = Z1;
					let t25: R<1> = R([vandq_u32(live[0], x10[0])]);
					let t26: R<1> = R([vbicq_u32(live[0], x10[0])]);
					{
						let t27 = splat(1u32);
						t24 = R([vbslq_u32(t25[0], t27[0], t24[0])]);
					}
					{
						t24 = R([vbslq_u32(t26[0], t1[0], t24[0])]);
					}
					let t28 = bits(&live);
					if t28 != 0 {
					    let j = 31 - t28.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t24)[j]);
					}
					let t29: R<1> = R([vandq_u32(x10[0], live[0])]);
					if any(&t29) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t30 = Z1;
					let t31: R<1> = R([vandq_u32(live[0], x10[0])]);
					let t32: R<1> = R([vbicq_u32(live[0], x10[0])]);
					if any(&t31) {
						let t33: R<1>;
						let t34 = bits(&t31);
						if t34.count_ones() <= 2 {
							let mut t35 = [0u32; 16];
							let mut t36 = t34;
							while t36 != 0 {
								let j = t36.trailing_zeros() as usize;
								t36 &= t36 - 1;
								let t37: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t38: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t39: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t40: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41 = i0164eb24be01000b(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = core::mem::transmute::<[u32; 16], R<1>>(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = i0164eb24be01000b(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
							t33 = splat(t46);
						}
						t30 = R([vbslq_u32(t31[0], t33[0], t30[0])]);
					}
					{
						t30 = R([vbslq_u32(t32[0], t1[0], t30[0])]);
					}
					let t47 = bits(&live);
					let t48 = core::mem::transmute::<R<1>, [u32; 16]>(t30);
					let mut t49 = t47;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						i64171258a33c2bed(l, lid0, x8, x3, t48[j]);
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

/// `own_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2e1200d76c359199(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 112);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 112);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t9, 112);
		let t11 = splat(4u32);
		let t12: R<1> = R([vmulq_u32(t11[0], x1[0])]);
		let t13: R<1> = R([vaddq_u32(t10[0], t12[0])]);
		let t14: R<1> = R([t13[0]]);
		let t15 = t8 + cat_w(t14, Z1);
		let t16 = lda_u32(t15, t5);
		let t17 = ifaba7d5af93e6f82(l, lid0, t5, x0b.wrapping_add(32u64 as usize), x0i, t16, x2);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t17[r], t4[r])));
	}
	if any(&t6) {
		let t18 = ix_on(t6, t0);
		let t19 = ld_u64(x0b as *const u8, t18, 112);
		let t20 = ix_on(t6, t0);
		let t21 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 112);
		let t22: R<2>;
		let t23 = bits(&t6);
		if t23.count_ones() <= 2 {
			let t24 = core::mem::transmute::<R<2>, [u32; 32]>(t19);
			let t25 = core::mem::transmute::<R<1>, [u32; 16]>(t21);
			let t26 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t27 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t28 = [0u32; 32];
			let mut t29 = t23;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i7e5ffe48d8d65498(l, lid0, splat(u32::MAX), ((t24[16 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], t26[j], t27[j]);
				t28[j] = vgetq_lane_u32::<0>(t30[0]);
				t28[16 + j] = vgetq_lane_u32::<0>(t30[1]);
			}
			t22 = core::mem::transmute::<[u32; 32], R<2>>(t28);
		} else {
			t22 = ic3bf9e2590c16834(l, lid0, t6, t19, t21, x1, x2);
		}
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t22[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `bloom_x`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2e7ff3d92a83bab7(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, mut x1: R<1>) -> R<1> {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = x0 + splat64(24u64);
		let t2 = lda_u32(t1, t0);
		let t3 = splat(x2);
		let t4: R<1> = R([vcltq_u32(t3[0], t2[0])]);
		t0 = R([vandq_u32(t0[0], t4[0])]);
		if !any(&t0) { break; }
		let t5: R<1>;
		let t6 = bits(&t0);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t8 = [0u32; 16];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i369924d78e255c9f(l, lid0, splat(u32::MAX), ((t7[16 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, x2);
				t8[j] = t10;
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			t5 = ib506404988dba191(l, lid0, t0, x0, x2);
		}
		let t11 = splat(16u32);
		let t12: R<1> = R([vceqq_u32(t5[0], t11[0])]);
		let t13: R<1> = R([vandq_u32(t0[0], t12[0])]);
		let mut t14: R<1> = t12;
		if any(&t13) {
			let t15 = x1;
			x1 = R([vaddq_u32(x1[0], t13[0])]);
			let t16 = Z1;
			let t17: R<1> = R([vceqq_u32(t15[0], t16[0])]);
			t14 = R([vbslq_u32(t13[0], t17[0], t14[0])]);
		}
		let t18: R<1> = R([vandq_u32(t0[0], t14[0])]);
		{
			let t19 = splat(x2);
			res = R([vbslq_u32(t18[0], t19[0], res[0])]);
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		let t20: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t21 = x2;
		x2 = x2.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t22 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t22[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `k0_walk`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2e85a4a2790db336(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1b: *const u8, x1i: u32, x2: R<1>, x3: &mut R<1>) -> R<1> {
	let mut x4: *const u8 = core::ptr::null();
	let mut x20: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x21, mut x22] = [Z1; 16];
	let mut x8 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i48ac1d62708cd6e7(l, lid0, live, &mut (*x0), x2);
	let t1 = splat(21u32);
	let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let mut t4 = t3;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t4[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
			let t5 = splat(4u32);
			res = R([vbslq_u32(t4[0], t5[0], res[0])]);
			live = R([vbicq_u32(live[0], t4[0])]);
			t4 = R([vandq_u32(t4[0], live[0])]);
			if any(&t4) {
				let t6 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t4 = R([vandq_u32(t4[0], t6[0])]);
			}
			if !any(&t4) { break; }
		}
	}
	if any(&live) {
		let t7 = splat(4294967295u32);
		x5 = t7;
		let t8 = Z1;
		x6 = t8;
		x7 = ie19e89d2597f780d(l, lid0, live, &mut (*x0), x2);
		let mut t9 = live;
		loop {
			let t10: R<1> = R([vcneq_u32(x7[0], t7[0])]);
			t9 = R([vandq_u32(t9[0], t10[0])]);
			if !any(&t9) { break; }
			let t11 = i3fb7dcb080539139(l, lid0, t9, &mut (*x0), x7);
			let t12 = splat(26u32);
			let t13: R<1> = R([vceqq_u32(t11[0], t12[0])]);
			let t14: R<1> = R([vandq_u32(t9[0], t13[0])]);
			{
				let t15: R<1> = R([vceqq_u32(x6[0], t8[0])]);
				let mut t16 = Z1;
				let t17: R<1> = R([vandq_u32(t14[0], t15[0])]);
				let t18: R<1> = R([vbicq_u32(t14[0], t15[0])]);
				{
					t16 = R([vbslq_u32(t17[0], x7[0], t16[0])]);
				}
				{
					t16 = R([vbslq_u32(t18[0], x5[0], t16[0])]);
				}
				x5 = R([vbslq_u32(t14[0], t16[0], x5[0])]);
				let t19 = x6;
				x6 = R([vsubq_u32(x6[0], t14[0])]);
			}
			let t20: R<1> = R([vandq_u32(t9[0], live[0])]);
			x7 = i503ec0dac976738b(l, lid0, t20, &mut (*x0), x2, x7);
		}
		let t21 = splat(1u32);
		let t22: R<1> = R([vcneq_u32(x6[0], t21[0])]);
		let t23: R<1> = R([vandq_u32(live[0], t22[0])]);
		if any(&t23) {
			let mut t24 = t23;
			loop {
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t24[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
				let t25 = splat(5u32);
				res = R([vbslq_u32(t24[0], t25[0], res[0])]);
				live = R([vbicq_u32(live[0], t24[0])]);
				t24 = R([vandq_u32(t24[0], live[0])]);
				if any(&t24) {
					let t26 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t24 = R([vandq_u32(t24[0], t26[0])]);
				}
				if !any(&t24) { break; }
			}
		}
		if any(&live) {
			let t27 = id092bc5219ac56b3(l, lid0, live, &mut (*x0), x5, 29u32);
			let t28: R<1> = R([vcneq_u32(t27[0], t7[0])]);
			let t29: R<1> = R([vandq_u32(live[0], t28[0])]);
			if any(&t29) {
				let mut t30 = t29;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t30[0], x5[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
					let t31 = splat(6u32);
					res = R([vbslq_u32(t30[0], t31[0], res[0])]);
					live = R([vbicq_u32(live[0], t30[0])]);
					t30 = R([vandq_u32(t30[0], live[0])]);
					if any(&t30) {
						let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t30 = R([vandq_u32(t30[0], t32[0])]);
					}
					if !any(&t30) { break; }
				}
			}
			if any(&live) {
				let t33 = id092bc5219ac56b3(l, lid0, live, &mut (*x0), x2, 28u32);
				let t34: R<1> = R([vcneq_u32(t33[0], t7[0])]);
				let t35: R<1> = R([vandq_u32(live[0], t34[0])]);
				if any(&t35) {
					let mut t36 = t35;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t36[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
						let t37 = splat(7u32);
						res = R([vbslq_u32(t36[0], t37[0], res[0])]);
						live = R([vbicq_u32(live[0], t36[0])]);
						t36 = R([vandq_u32(t36[0], live[0])]);
						if any(&t36) {
							let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t36 = R([vandq_u32(t36[0], t38[0])]);
						}
						if !any(&t36) { break; }
					}
				}
				if any(&live) {
					let mut t39 = live;
					loop {
						x9 = i38f59717401ff75a(l, lid0, t39, &mut (*x0), x5, &mut x8, &mut (*x3));
						let t40: R<1> = R([vcneq_u32(x9[0], t7[0])]);
						let t41: R<1> = R([vandq_u32(t39[0], t40[0])]);
						{
							res = R([vbslq_u32(t41[0], x9[0], res[0])]);
							live = R([vbicq_u32(live[0], t41[0])]);
						}
						t39 = R([vandq_u32(t39[0], live[0])]);
						if any(&t39) {
							let t42 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t39 = R([vandq_u32(t39[0], t42[0])]);
						}
						if !any(&t39) { break; }
					}
					if any(&live) {
						let t43 = cat_w(lo(x2), Z1);
						let t44 = splat64(0i64 as u64);
						i514e9e3a3740e4cd(l, lid0, live, x1b, x1i, 0u32, (*x0)[21], t43, x8, 0i64, t44, t44);
						x10 = id092bc5219ac56b3(l, lid0, live, &mut (*x0), x5, 30u32);
						let t45: R<1> = R([vcneq_u32(x10[0], t7[0])]);
						let t46: R<1> = R([vandq_u32(live[0], t45[0])]);
						if any(&t46) {
							let mut t47 = t46;
							loop {
								let t48 = splat((-1i32) as u32);
								x11 = ib9c4a063fa40d473(l, lid0, t47, &mut (*x0), x1b, x1i, x2, t48, x10, &mut (*x3));
								let t49: R<1> = R([vcneq_u32(x11[0], t7[0])]);
								let t50: R<1> = R([vandq_u32(t47[0], t49[0])]);
								{
									res = R([vbslq_u32(t50[0], x11[0], res[0])]);
									live = R([vbicq_u32(live[0], t50[0])]);
								}
								t47 = R([vandq_u32(t47[0], live[0])]);
								if any(&t47) {
									let t51 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									t47 = R([vandq_u32(t47[0], t51[0])]);
								}
								if !any(&t47) { break; }
							}
						}
						if any(&live) {
							x12 = id092bc5219ac56b3(l, lid0, live, &mut (*x0), x2, 27u32);
							let t52: R<1> = R([vceqq_u32(x12[0], t7[0])]);
							let t53: R<1> = R([vandq_u32(live[0], t52[0])]);
							{
								res = R([vbslq_u32(t53[0], t7[0], res[0])]);
								live = R([vbicq_u32(live[0], t53[0])]);
							}
							if any(&live) {
								let t54 = i48ac1d62708cd6e7(l, lid0, live, &mut (*x0), x12);
								let t55 = splat(23u32);
								let t56: R<1> = R([vcneq_u32(t54[0], t55[0])]);
								let t57: R<1> = R([vandq_u32(live[0], t56[0])]);
								if any(&t57) {
									let mut t58 = t57;
									loop {
										(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t58[0], x12[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
										let t59 = splat(8u32);
										res = R([vbslq_u32(t58[0], t59[0], res[0])]);
										live = R([vbicq_u32(live[0], t58[0])]);
										t58 = R([vandq_u32(t58[0], live[0])]);
										if any(&t58) {
											let t60 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t58 = R([vandq_u32(t58[0], t60[0])]);
										}
										if !any(&t58) { break; }
									}
								}
								if any(&live) {
									x13 = splat(0i32 as u32);
									x14 = ie19e89d2597f780d(l, lid0, live, &mut (*x0), x12);
									let mut t61 = live;
									loop {
										let t62: R<1> = R([vcneq_u32(x14[0], t7[0])]);
										t61 = R([vandq_u32(t61[0], t62[0])]);
										if !any(&t61) { break; }
										let mut t63 = Z1;
										let t64 = i724363eeb1150a66(l, lid0, t61, &mut (*x0), x14);
										let t65: R<1> = R([vmvnq_u32(t64[0])]);
										let t66: R<1> = R([vandq_u32(t61[0], t65[0])]);
										if any(&t66) {
											t63 = R([vorrq_u32(t63[0], t66[0])]);
										}
										let t67: R<1> = R([vbicq_u32(vandq_u32(t61[0], live[0]), t63[0])]);
										if any(&t67) {
											x15 = i48ac1d62708cd6e7(l, lid0, t67, &mut (*x0), x14);
											let t68 = splat(25u32);
											let t69: R<1> = R([vceqq_u32(x15[0], t68[0])]);
											let t70: R<1> = R([vandq_u32(t67[0], t69[0])]);
											if any(&t70) {
												let mut t71 = t70;
												loop {
													let t72 = (*x0)[22];
													x16 = i619d9ffbac67ea8f(l, lid0, t71, &mut (*x0), x1b, x1i, x2, x13, t72, x14, &mut (*x3));
													let t73: R<1> = R([vcneq_u32(x16[0], t7[0])]);
													let t74: R<1> = R([vandq_u32(t71[0], t73[0])]);
													{
														res = R([vbslq_u32(t74[0], x16[0], res[0])]);
														live = R([vbicq_u32(live[0], t74[0])]);
													}
													t71 = R([vandq_u32(t71[0], live[0])]);
													if any(&t71) {
														let t75 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t71 = R([vandq_u32(t71[0], t75[0])]);
													}
													if !any(&t71) { break; }
												}
											}
											let t76: R<1> = R([vbicq_u32(t67[0], t69[0])]);
											if any(&t76) {
												let t77 = splat(26u32);
												let t78: R<1> = R([vceqq_u32(x15[0], t77[0])]);
												let t79: R<1> = R([vandq_u32(t76[0], t78[0])]);
												if any(&t79) {
													x17 = id092bc5219ac56b3(l, lid0, t79, &mut (*x0), x14, 33u32);
													let t80: R<1> = R([vceqq_u32(x17[0], t7[0])]);
													let t81: R<1> = R([vandq_u32(t79[0], t80[0])]);
													if any(&t81) {
														let mut t82 = t81;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t82[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
															let t83 = splat(9u32);
															res = R([vbslq_u32(t82[0], t83[0], res[0])]);
															live = R([vbicq_u32(live[0], t82[0])]);
															t82 = R([vandq_u32(t82[0], live[0])]);
															if any(&t82) {
																let t84 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t82 = R([vandq_u32(t82[0], t84[0])]);
															}
															if !any(&t82) { break; }
														}
													}
													let t85: R<1> = R([vbicq_u32(vandq_u32(t79[0], live[0]), t63[0])]);
													if any(&t85) {
														let t86 = i48ac1d62708cd6e7(l, lid0, t85, &mut (*x0), x17);
														let t87: R<1> = R([vcneq_u32(t86[0], t68[0])]);
														let t88: R<1> = R([vandq_u32(t85[0], t87[0])]);
														if any(&t88) {
															let mut t89 = t88;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t89[0], x17[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																let t90 = splat(10u32);
																res = R([vbslq_u32(t89[0], t90[0], res[0])]);
																live = R([vbicq_u32(live[0], t89[0])]);
																t89 = R([vandq_u32(t89[0], live[0])]);
																if any(&t89) {
																	let t91 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t89 = R([vandq_u32(t89[0], t91[0])]);
																}
																if !any(&t89) { break; }
															}
														}
														let t92: R<1> = R([vbicq_u32(vandq_u32(t85[0], live[0]), t63[0])]);
														if any(&t92) {
															let mut t93 = t92;
															loop {
																let t94 = (*x0)[23];
																x18 = i619d9ffbac67ea8f(l, lid0, t93, &mut (*x0), x1b, x1i, x2, x13, t94, x17, &mut (*x3));
																let t95: R<1> = R([vcneq_u32(x18[0], t7[0])]);
																let t96: R<1> = R([vandq_u32(t93[0], t95[0])]);
																{
																	res = R([vbslq_u32(t96[0], x18[0], res[0])]);
																	live = R([vbicq_u32(live[0], t96[0])]);
																}
																t93 = R([vandq_u32(t93[0], live[0])]);
																if any(&t93) {
																	let t97 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t93 = R([vandq_u32(t93[0], t97[0])]);
																}
																if !any(&t93) { break; }
															}
														}
													}
												}
												let t98: R<1> = R([vbicq_u32(t76[0], t78[0])]);
												if any(&t98) {
													let t99 = splat(27u32);
													let t100: R<1> = R([vceqq_u32(x15[0], t99[0])]);
													let t101: R<1> = R([vandq_u32(t98[0], t100[0])]);
													if any(&t101) {
														x19 = id092bc5219ac56b3(l, lid0, t101, &mut (*x0), x14, 35u32);
														let t102: R<1> = R([vceqq_u32(x19[0], t7[0])]);
														let t103: R<1> = R([vandq_u32(t101[0], t102[0])]);
														if any(&t103) {
															let mut t104 = t103;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t104[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																let t105 = splat(11u32);
																res = R([vbslq_u32(t104[0], t105[0], res[0])]);
																live = R([vbicq_u32(live[0], t104[0])]);
																t104 = R([vandq_u32(t104[0], live[0])]);
																if any(&t104) {
																	let t106 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t104 = R([vandq_u32(t104[0], t106[0])]);
																}
																if !any(&t104) { break; }
															}
														}
														let t107: R<1> = R([vbicq_u32(vandq_u32(t101[0], live[0]), t63[0])]);
														if any(&t107) {
															let t108 = sx64(x13);
															let t109 = ie8a881b8ff706423(l, lid0, t107, &mut (*x0), x19);
															let t110 = cat_w(lo(x2), Z1);
															i514e9e3a3740e4cd(l, lid0, t107, x1b, x1i, 1u32, (*x0)[21], t110, t108, (-1i32) as i64, (*x0)[24], t109);
															x20 = 0u32;
															let mut t111 = t107;
															loop {
																let t112 = splat(if x20 < 2u32 { u32::MAX } else { 0 });
																t111 = R([vandq_u32(t111[0], t112[0])]);
																if !any(&t111) { break; }
																let t113: u32;
																if ((x20) == (0u32)) {
																	t113 = 34u32;
																} else {
																	t113 = 36u32;
																}
																x21 = id092bc5219ac56b3(l, lid0, t111, &mut (*x0), x14, t113);
																let t114: R<1> = R([vceqq_u32(x21[0], t7[0])]);
																let t115: R<1> = R([vandq_u32(t111[0], t114[0])]);
																if any(&t115) {
																	let mut t116 = t115;
																	loop {
																		(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t116[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																		let t117 = splat(12u32);
																		res = R([vbslq_u32(t116[0], t117[0], res[0])]);
																		live = R([vbicq_u32(live[0], t116[0])]);
																		t116 = R([vandq_u32(t116[0], live[0])]);
																		if any(&t116) {
																			let t118 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t116 = R([vandq_u32(t116[0], t118[0])]);
																		}
																		if !any(&t116) { break; }
																	}
																}
																let t119: R<1> = R([vandq_u32(t111[0], live[0])]);
																if any(&t119) {
																	let t120 = sx64(x13);
																	let t121 = cat_w(lo(x2), Z1);
																	let t122 = splat64((x20 as i64) as u64);
																	let t123 = cat_w(lo(x21), Z1);
																	i514e9e3a3740e4cd(l, lid0, t119, x1b, x1i, 2u32, (*x0)[21], t121, t120, (-1i32) as i64, t122, t123);
																	let mut t124 = t119;
																	loop {
																		x22 = idfe51f8f18251e12(l, lid0, t124, &mut (*x0), x1b, x1i, x21, &mut (*x3));
																		let t125: R<1> = R([vcneq_u32(x22[0], t7[0])]);
																		let t126: R<1> = R([vandq_u32(t124[0], t125[0])]);
																		{
																			res = R([vbslq_u32(t126[0], x22[0], res[0])]);
																			live = R([vbicq_u32(live[0], t126[0])]);
																		}
																		t124 = R([vandq_u32(t124[0], live[0])]);
																		if any(&t124) {
																			let t127 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t124 = R([vandq_u32(t124[0], t127[0])]);
																		}
																		if !any(&t124) { break; }
																	}
																}
																let t128: R<1> = R([vandq_u32(t111[0], live[0])]);
																let t129 = x20;
																x20 = x20.wrapping_add(1u32);
																t111 = R([vandq_u32(t111[0], live[0])]);
															}
														}
													}
													let t130: R<1> = R([vbicq_u32(t98[0], t100[0])]);
													if any(&t130) {
														let mut t131 = t130;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t131[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
															let t132 = splat(13u32);
															res = R([vbslq_u32(t131[0], t132[0], res[0])]);
															live = R([vbicq_u32(live[0], t131[0])]);
															t131 = R([vandq_u32(t131[0], live[0])]);
															if any(&t131) {
																let t133 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t131 = R([vandq_u32(t131[0], t133[0])]);
															}
															if !any(&t131) { break; }
														}
													}
												}
											}
											let t134: R<1> = R([vbicq_u32(vandq_u32(t67[0], live[0]), t63[0])]);
											if any(&t134) {
												let t135 = x13;
												x13 = R([vsubq_u32(x13[0], t134[0])]);
											}
										}
										let t136: R<1> = R([vandq_u32(t61[0], live[0])]);
										let t137 = i503ec0dac976738b(l, lid0, t136, &mut (*x0), x12, x14);
										x14 = R([vbslq_u32(t136[0], t137[0], x14[0])]);
										t61 = R([vandq_u32(t61[0], live[0])]);
									}
									if any(&live) {
										res = R([vbslq_u32(live[0], t7[0], res[0])]);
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
	res
}

/// `ic_len`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2e9b44fd035b876b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	res = lda_u32(t0, live);
	return res;
}

/// `st_view`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2eefbc2c77567abc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() & 255u32;
	return res;
}

/// `sk_decode_in`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f27decf6a296e40(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: bool) -> bool {
	let mut x5 = [0u8; 24];
	let mut x16 = [0u8; 24];
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u64 = 0;
	let mut x13: u64 = 0;
	let mut x14: u64 = 0;
	let mut x15: u64 = 0;
	let mut x17: u64 = 0;
	let mut x18: i64 = 0;
	let mut x19: u64 = 0;
	let mut x20: i64 = 0;
	let mut x21: u64 = 0;
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	if true { core::ptr::write_bytes((x5.as_mut_ptr() as *const u8) as *mut u8, 0, 24); }
	((x5.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x1);
	((x5.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(x2);
	((x5.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(x3);
	((x5.as_mut_ptr() as *const u8).wrapping_add(16) as *mut bool).write_unaligned(1i32 != 0);
	let t0 = i0f21845251b93e01(l, lid0, x5.as_mut_ptr() as *const u8);
	if ((((t0) as u32)) != (1u32)) {
		res = 0i32 != 0;
		return res;
	}
	let t1 = i0f21845251b93e01(l, lid0, x5.as_mut_ptr() as *const u8);
	x6 = t1 as u32;
	iea1a89895a6ffe6b(l, lid0, x0);
	let t2 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
	(x0 as *mut u64).write_unaligned(t2);
	x7 = 0u32;
	loop {
		if !(x7 < 256u32) { break; }
		let t3 = i0f21845251b93e01(l, lid0, x5.as_mut_ptr() as *const u8);
		(x0.wrapping_add(80usize).wrapping_add((x7 as u64) as usize) as *mut u8).write_unaligned(t3);
		let t4 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x8 = 0u32;
	loop {
		if !(x8 < 256u32) { break; }
		let t5 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
		let t6 = i8b094cc3a77ea835(l, lid0, t5);
		(x0.wrapping_add(336usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *mut i32).write_unaligned(t6 as i32);
		let t7 = x8;
		x8 = x8.wrapping_add(1u32);
	}
	x9 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
	if !(((x5.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const bool).read_unaligned()) {
		res = 0i32 != 0;
		return res;
	}
	if ((x6) == (0u32)) {
		if ((x9) > (64u64)) {
			res = 0i32 != 0;
			return res;
		}
		x10 = 0u32;
		loop {
			if !((x10 as u64) < x9) { break; }
			let t8 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
			let t9 = i8b094cc3a77ea835(l, lid0, t8);
			(x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(t9);
			let t10 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
			(x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(t10 as i64);
			(x0.wrapping_add(16usize) as *mut u64).write_unaligned(x10.wrapping_add(1u32) as u64);
			let t11 = x10;
			x10 = x10.wrapping_add(1u32);
		}
	} else {
		if ((x6) == (1u32)) {
			let t12 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
			let t13 = i8b094cc3a77ea835(l, lid0, t12);
			(x0.wrapping_add(24usize) as *mut i64).write_unaligned(t13);
			if !(x4) {
				x11 = 0u32;
				loop {
					if !(x11 < 4096u32) { break; }
					(x0.wrapping_add(2384usize).wrapping_add((x11 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
					let t14 = x11;
					x11 = x11.wrapping_add(1u32);
				}
			}
			(x0.wrapping_add(40usize) as *mut u64).write_unaligned(0u64);
			(x0.wrapping_add(32usize) as *mut u64).write_unaligned(0u64);
			x12 = 0u64;
			x13 = 0u64;
			't15: loop {
				if !(x13 < x9) { break; }
				x14 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
				x12 = x12.wrapping_add(x14);
				let mut t16: bool = x13 > 0u64;
				if t16 {
					t16 = x14 == 0u64;
				}
				let mut t17: bool = t16;
				if !t17 {
					t17 = x12 >= 4096u64;
				}
				if t17 {
					res = 0i32 != 0;
					return res;
				}
				x15 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
				(x0.wrapping_add(2384usize).wrapping_add(x12.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x15 as u32);
				let t18 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
				(x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(1u64));
				(x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(x15.wrapping_mul(x15)));
				let t19 = x13;
				x13 = x13.wrapping_add(1u64);
			}
			(x0.wrapping_add(8usize) as *mut u64).write_unaligned(1u64);
			(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
		} else {
			if ((x6) == (2u32)) {
				if true { core::ptr::copy(x5.as_mut_ptr() as *const u8, (x16.as_mut_ptr() as *const u8) as *mut u8, 24); }
				x17 = 0u64;
				't20: loop {
					if !(x17 < x9) { break; }
					let t21 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
					x18 = t21 as i64;
					let t22 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
					let t23 = i0811a12302195364(l, lid0, splat(u32::MAX), x18);
					if !(t23) {
						res = 0i32 != 0;
						return res;
					}
					let t24 = x17;
					x17 = x17.wrapping_add(1u64);
				}
				let mut t25: bool = x9 > 1024u64;
				if !t25 {
					t25 = !((x5.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const bool).read_unaligned();
				}
				if t25 {
					res = 0i32 != 0;
					return res;
				}
				i81cd153d6211179d(l, lid0, splat(u32::MAX), x0);
				x19 = 0u64;
				loop {
					if !(x19 < x9) { break; }
					let t26 = i5ad7abb50c6bcaf2(l, lid0, x16.as_mut_ptr() as *const u8);
					x20 = t26 as i64;
					let t27 = i5ad7abb50c6bcaf2(l, lid0, x16.as_mut_ptr() as *const u8);
					i35b2ba8b658743f1(l, lid0, splat(u32::MAX), x0, x20, t27);
					let t28 = x19;
					x19 = x19.wrapping_add(1u64);
				}
			} else {
				if ((x6) == (3u32)) {
					if !(x4) {
						i799eab891560be4c(l, lid0, splat(u32::MAX), x0);
					}
					x21 = 0u64;
					x22 = 0u64;
					't29: loop {
						if !(x22 < x9) { break; }
						x23 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
						x21 = x21.wrapping_add(x23);
						let mut t30: bool = x22 > 0u64;
						if t30 {
							t30 = x23 == 0u64;
						}
						let mut t31: bool = t30;
						if !t31 {
							t31 = x21 >= 8192u64;
						}
						if t31 {
							res = 0i32 != 0;
							return res;
						}
						let t32 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
						(x0.wrapping_add(51536usize).wrapping_add(x21.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t32 as u32);
						let t33 = x22;
						x22 = x22.wrapping_add(1u64);
					}
					(x0.wrapping_add(8usize) as *mut u64).write_unaligned(3u64);
					(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
				} else {
					res = 0i32 != 0;
					return res;
				}
			}
		}
	}
	let mut t34: bool = ((x5.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const bool).read_unaligned();
	if t34 {
		t34 = ((x5.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const u32).read_unaligned() == x3;
	}
	res = t34;
	return res;
}

/// `text_byte`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f52beb2f64fcf7d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	if !any(&live) { return res; }
	if (((x0.wrapping_add(36usize) as *const u32).read_unaligned()) == ((x0.wrapping_add(32usize) as *const u32).read_unaligned())) {
		let t0 = i129d2bda71099435(l, lid0, live, x0, x0.wrapping_add(24usize), x0.wrapping_add(28usize));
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

/// `sk_register`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f6b5b8a9d68cfaf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u8 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u8 = 0;
	if !any(&live) { return res; }
	x2 = 32u32;
	't0: loop {
		if !(x2 > 0u32) { break; }
		if (((x0.wrapping_add(51536usize).wrapping_add(((((((x1).wrapping_mul(32u32)).wrapping_add(x2)).wrapping_sub(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) > (0u32)) {
			res = x2 as u8;
			return res;
		}
		let t1 = x2;
		x2 = x2.wrapping_sub(1u32);
	}
	res = 0u8;
	return res;
}


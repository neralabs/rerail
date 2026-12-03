//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `text_unicode`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac49cdf20c3b26c1(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: &mut R<1>) -> R<1> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 56);
	let t3: R<1> = R([vcltq_u32(x2[0], t2[0])]);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 56);
	let t6: R<1> = R([x2[0]]);
	let t7 = t5 + cat_w(t6, Z1);
	let t8 = lda_u8(t7, live);
	let t9 = splat(123i32 as u32);
	let t10: R<1> = R([vceqq_u32(t8[0], t9[0])]);
	let t11: R<1> = R([vandq_u32(t3[0], t10[0])]);
	let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
	if any(&t12) {
		let t13 = splat(1u32);
		let t14: R<1> = R([vaddq_u32(x2[0], t13[0])]);
		x3 = R([vbslq_u32(t12[0], t14[0], x3[0])]);
		x4 = R([vbslq_u32(t12[0], x3[0], x4[0])]);
		let mut t15 = t12;
		loop {
			let t16 = ix_on(t15, t0);
			let t17 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t16, 56);
			let t18: R<1> = R([vcltq_u32(x4[0], t17[0])]);
			let t19 = ix_on(t15, t0);
			let t20 = ld_u64(x0b as *const u8, t19, 56);
			let t21: R<1> = R([x4[0]]);
			let t22 = t20 + cat_w(t21, Z1);
			let t23 = lda_u8(t22, t15);
			let t24 = splat(125i32 as u32);
			let t25: R<1> = R([vcneq_u32(t23[0], t24[0])]);
			let t26: R<1> = R([vandq_u32(t18[0], t25[0])]);
			t15 = R([vandq_u32(t15[0], t26[0])]);
			if !any(&t15) { break; }
			let t27 = bits(&t15);
			if t27.count_ones() <= 2 {
				let mut t28 = t27;
				while t28 != 0 {
					let j = t28.trailing_zeros() as usize;
					t28 &= t28 - 1;
					let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut x4_j: u32 = t29[j];
					loop {
						let mut t30: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(56)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t30 {
							t30 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(56)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t30 { break; }
						let t31 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t32 = words1(x4);
					t32[j] = x4_j as u32;
					x4 = regs1(t32);
				}
				break;
			}
			let t33: R<1> = R([vandq_u32(t15[0], live[0])]);
			let t34 = x4;
			x4 = R([vsubq_u32(x4[0], t33[0])]);
		}
		let t35 = ix_on(t12, t0);
		let t36 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t35, 56);
		let t37: R<1> = R([vcltq_u32(x4[0], t36[0])]);
		let mut t38 = Z1;
		let t39: R<1> = R([vandq_u32(t12[0], t37[0])]);
		let t40: R<1> = R([vbicq_u32(t12[0], t37[0])]);
		{
			let t41: R<1> = R([vaddq_u32(x4[0], t13[0])]);
			t38 = R([vbslq_u32(t39[0], t41[0], t38[0])]);
		}
		{
			t38 = R([vbslq_u32(t40[0], x4[0], t38[0])]);
		}
		x5 = R([vbslq_u32(t12[0], t38[0], x5[0])]);
	}
	let t42: R<1> = R([vbicq_u32(live[0], t11[0])]);
	if any(&t42) {
		x3 = R([vbslq_u32(t42[0], x2[0], x3[0])]);
		let t43 = ix_on(t42, t0);
		let t44 = ld_u64(x0b as *const u8, t43, 56);
		let t45 = ix_on(t42, t0);
		let t46 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t45, 56);
		let t47: R<1>;
		let t48 = bits(&t42);
		if t48.count_ones() <= 2 {
			let t49 = core::mem::transmute::<R<2>, [u32; 16]>(t44);
			let t50 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let t51 = core::mem::transmute::<R<1>, [u32; 8]>(t46);
			let mut t52 = [0u32; 8];
			let mut t53 = t48;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				let t54 = i46bc823a217b297b(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j], 4u32);
				t52[j] = t54;
			}
			t47 = core::mem::transmute::<[u32; 8], R<1>>(t52);
		} else {
			t47 = i9ceaed5414d43d49(l, lid0, t42, t44, x2, t46, 4u32);
		}
		x5 = R([vbslq_u32(t42[0], t47[0], x5[0])]);
		x4 = R([vbslq_u32(t42[0], t47[0], x4[0])]);
		let t55 = splat(4294967295u32);
		let t56: R<1> = R([vceqq_u32(x4[0], t55[0])]);
		let t57: R<1> = R([vandq_u32(t42[0], t56[0])]);
		{
			res = R([vbslq_u32(t57[0], t55[0], res[0])]);
			live = R([vbicq_u32(live[0], t57[0])]);
		}
	}
	if any(&live) {
		let t58 = ix_on(live, t0);
		let t59 = ld_u64(x0b as *const u8, t58, 56);
		let t60: R<1>;
		let t61 = bits(&live);
		if t61.count_ones() <= 2 {
			let t62 = core::mem::transmute::<R<2>, [u32; 16]>(t59);
			let t63 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let t64 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t65 = [0u32; 8];
			let mut t66 = t61;
			while t66 != 0 {
				let j = t66.trailing_zeros() as usize;
				t66 &= t66 - 1;
				let t67 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], t64[j]);
				t65[j] = t67;
			}
			t60 = core::mem::transmute::<[u32; 8], R<1>>(t65);
		} else {
			t60 = i44b6451f94dd9343(l, lid0, live, t59, x3, x4);
		}
		x6 = t60;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x5[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t68 = splat(4294967295u32);
		let t69: R<1> = R([vceqq_u32(x6[0], t68[0])]);
		let t70: R<1> = R([vandq_u32(live[0], t69[0])]);
		{
			res = R([vbslq_u32(t70[0], t68[0], res[0])]);
			live = R([vbicq_u32(live[0], t70[0])]);
		}
		if any(&live) {
			let t71 = splat(55296u32);
			let t72: R<1> = R([vcgeq_u32(x6[0], t71[0])]);
			let t73 = splat(56320u32);
			let t74: R<1> = R([vcltq_u32(x6[0], t73[0])]);
			let t75: R<1> = R([vandq_u32(t72[0], t74[0])]);
			let t76 = splat(1u32);
			let t77: R<1> = R([vaddq_u32(x5[0], t76[0])]);
			let t78 = ix_on(live, t0);
			let t79 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t78, 56);
			let t80: R<1> = R([vcltq_u32(t77[0], t79[0])]);
			let t81: R<1> = R([vandq_u32(t75[0], t80[0])]);
			let t82 = ix_on(live, t0);
			let t83 = ld_u64(x0b as *const u8, t82, 56);
			let t84: R<1> = R([x5[0]]);
			let t85 = t83 + cat_w(t84, Z1);
			let t86 = lda_u8(t85, live);
			let t87 = splat(92i32 as u32);
			let t88: R<1> = R([vceqq_u32(t86[0], t87[0])]);
			let t89: R<1> = R([vandq_u32(t81[0], t88[0])]);
			let t90 = ix_on(live, t0);
			let t91 = ld_u64(x0b as *const u8, t90, 56);
			let t92: R<1> = R([vaddq_u32(x5[0], t76[0])]);
			let t93: R<1> = R([t92[0]]);
			let t94 = t91 + cat_w(t93, Z1);
			let t95 = lda_u8(t94, live);
			let t96 = splat(117i32 as u32);
			let t97: R<1> = R([vceqq_u32(t95[0], t96[0])]);
			let t98: R<1> = R([vandq_u32(t89[0], t97[0])]);
			let t99: R<1> = R([vandq_u32(live[0], t98[0])]);
			if any(&t99) {
				let t100 = ix_on(t99, t0);
				let t101 = ld_u64(x0b as *const u8, t100, 56);
				let t102 = splat(2u32);
				let t103: R<1> = R([vaddq_u32(x5[0], t102[0])]);
				let t104 = ix_on(t99, t0);
				let t105 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t104, 56);
				let t106: R<1>;
				let t107 = bits(&t99);
				if t107.count_ones() <= 2 {
					let t108 = core::mem::transmute::<R<2>, [u32; 16]>(t101);
					let t109 = core::mem::transmute::<R<1>, [u32; 8]>(t103);
					let t110 = core::mem::transmute::<R<1>, [u32; 8]>(t105);
					let mut t111 = [0u32; 8];
					let mut t112 = t107;
					while t112 != 0 {
						let j = t112.trailing_zeros() as usize;
						t112 &= t112 - 1;
						let t113 = i46bc823a217b297b(l, lid0, splat(u32::MAX), ((t108[8 + j] as u64) << 32 | t108[j] as u64) as usize as *const u8, t109[j], t110[j], 4u32);
						t111[j] = t113;
					}
					t106 = core::mem::transmute::<[u32; 8], R<1>>(t111);
				} else {
					t106 = i9ceaed5414d43d49(l, lid0, t99, t101, t103, t105, 4u32);
				}
				x7 = t106;
				let t114: R<1> = R([vceqq_u32(x7[0], t68[0])]);
				let mut t115 = Z1;
				let t116: R<1> = R([vandq_u32(t99[0], t114[0])]);
				let t117: R<1> = R([vbicq_u32(t99[0], t114[0])]);
				{
					t115 = R([vbslq_u32(t116[0], t68[0], t115[0])]);
				}
				if any(&t117) {
					let t118 = ix_on(t117, t0);
					let t119 = ld_u64(x0b as *const u8, t118, 56);
					let t120: R<1> = R([vaddq_u32(x5[0], t102[0])]);
					let t121: R<1>;
					let t122 = bits(&t117);
					if t122.count_ones() <= 2 {
						let t123 = core::mem::transmute::<R<2>, [u32; 16]>(t119);
						let t124 = core::mem::transmute::<R<1>, [u32; 8]>(t120);
						let t125 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let mut t126 = [0u32; 8];
						let mut t127 = t122;
						while t127 != 0 {
							let j = t127.trailing_zeros() as usize;
							t127 &= t127 - 1;
							let t128 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t123[8 + j] as u64) << 32 | t123[j] as u64) as usize as *const u8, t124[j], t125[j]);
							t126[j] = t128;
						}
						t121 = core::mem::transmute::<[u32; 8], R<1>>(t126);
					} else {
						t121 = i44b6451f94dd9343(l, lid0, t117, t119, t120, x7);
					}
					t115 = R([vbslq_u32(t117[0], t121[0], t115[0])]);
				}
				x8 = t115;
				let t129: R<1> = R([vcgeq_u32(x8[0], t73[0])]);
				let t130 = splat(57344u32);
				let t131: R<1> = R([vcltq_u32(x8[0], t130[0])]);
				let t132: R<1> = R([vandq_u32(t129[0], t131[0])]);
				let t133: R<1> = R([vandq_u32(t99[0], t132[0])]);
				if any(&t133) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t133[0], x7[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
					let t134: R<1> = R([vsubq_u32(x6[0], t71[0])]);
					let t135: R<1> = R([vshlq_u32(t134[0], vdupq_n_s32((10u32 & 31) as i32))]);
					let t136 = splat(65536u32);
					let t137: R<1> = R([vaddq_u32(t136[0], t135[0])]);
					let t138: R<1> = R([vsubq_u32(x8[0], t73[0])]);
					let t139: R<1> = R([vaddq_u32(t137[0], t138[0])]);
					res = R([vbslq_u32(t133[0], t139[0], res[0])]);
					live = R([vbicq_u32(live[0], t133[0])]);
				}
			}
			if any(&live) {
				let t140: R<1>;
				let t141 = bits(&live);
				if t141.count_ones() <= 2 {
					let t142 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let mut t143 = [0u32; 8];
					let mut t144 = t141;
					while t144 != 0 {
						let j = t144.trailing_zeros() as usize;
						t144 &= t144 - 1;
						let t145 = i79dee5d0bcb56b80(l, lid0, splat(u32::MAX), t142[j]);
						t143[j] = if t145 { u32::MAX } else { 0 };
					}
					t140 = core::mem::transmute::<[u32; 8], R<1>>(t143);
				} else {
					t140 = i917c19a67cad7346(l, lid0, live, x6);
				}
				let mut t146 = Z1;
				let t147: R<1> = R([vandq_u32(live[0], t140[0])]);
				let t148: R<1> = R([vbicq_u32(live[0], t140[0])]);
				{
					t146 = R([vbslq_u32(t147[0], x6[0], t146[0])]);
				}
				{
					t146 = R([vbslq_u32(t148[0], t68[0], t146[0])]);
				}
				res = R([vbslq_u32(live[0], t146[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `ch_loc_col`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iacc2235152d60125(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_shr(16u32 as u32) & 255u32;
	return res;
}

/// `wv_own_set_chain`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iacec1932e6f74520(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let [mut x1, mut x2, mut x3, mut x4] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t1, 256);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t3, 256);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t5, 256);
	let t7 = Z1;
	let t8 = i5eb6b67aede8ef98(l, lid0, live, t4, t6, t7);
	let t9: R<1> = R([t8[0]]);
	let t10 = t2 + cat_w(t9, Z1);
	x1 = lda_u32(t10, live);
	let t11 = ix_on(live, t0);
	let t12 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t11, 256);
	let t13 = ix_on(live, t0);
	let t14 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t13, 256);
	let t15 = ix_on(live, t0);
	let t16 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t15, 256);
	let t17 = i8b008846a4031683(l, lid0, live, t16, x1);
	let t18 = splat(24u32);
	let t19: R<1> = R([vaddq_u32(t17[0], t18[0])]);
	let t20: R<1> = R([t19[0]]);
	let t21 = t14 + cat_w(t20, Z1);
	let t22 = lda_u32(t21, live);
	x2 = i71e0454f40234285(l, lid0, live, t12, x1, t22);
	let t23 = ix_on(live, t0);
	let t24 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t23, 256);
	let t25 = ie3f59bb709e17b41(l, lid0, live, t24, x2);
	let t26 = splat(6u32);
	let t27: R<1> = R([vcneq_u32(t25[0], t26[0])]);
	let t28: R<1> = R([vbicq_u32(live[0], t27[0])]);
	let mut t29: R<1> = t27;
	if any(&t28) {
		let t30 = ix_on(t28, t0);
		let t31 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t30, 256);
		let t32: R<1>;
		let t33 = bits(&t28);
		if t33.count_ones() <= 2 {
			let t34 = core::mem::transmute::<R<2>, [u32; 16]>(t31);
			let t35 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t36 = [0u32; 8];
			let mut t37 = t33;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = if0ed75b927b07bcc(l, lid0, splat(u32::MAX), ((t34[8 + j] as u64) << 32 | t34[j] as u64) as usize as *const u8, t35[j]);
				t36[j] = if t38 { u32::MAX } else { 0 };
			}
			t32 = core::mem::transmute::<[u32; 8], R<1>>(t36);
		} else {
			t32 = ie8d2e14df6c802c5(l, lid0, t28, t31, x2);
		}
		t29 = R([vbslq_u32(t28[0], t32[0], t29[0])]);
	}
	let t39: R<1> = R([vandq_u32(live[0], t29[0])]);
	{
		let t40 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t39[0], t40[0], res[0])]);
		live = R([vbicq_u32(live[0], t39[0])]);
	}
	if any(&live) {
		let t41 = ix_on(live, t0);
		let t42 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t41, 256);
		let t43 = ix_on(live, t0);
		let t44 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t43, 256);
		let t45: R<1>;
		let t46 = bits(&live);
		if t46.count_ones() <= 2 {
			let t47 = core::mem::transmute::<R<2>, [u32; 16]>(t44);
			let t48 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t49 = [0u32; 8];
			let mut t50 = t46;
			while t50 != 0 {
				let j = t50.trailing_zeros() as usize;
				t50 &= t50 - 1;
				let t51 = i45f0b33370fd0a0b(l, lid0, splat(u32::MAX), ((t47[8 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8, t48[j]);
				t49[j] = t51;
			}
			t45 = core::mem::transmute::<[u32; 8], R<1>>(t49);
		} else {
			t45 = i7c06c1558ed043dc(l, lid0, live, t44, x2);
		}
		let t52: R<1>;
		let t53 = bits(&live);
		if t53.count_ones() <= 2 {
			let t54 = core::mem::transmute::<R<2>, [u32; 16]>(t42);
			let t55 = core::mem::transmute::<R<1>, [u32; 8]>(t45);
			let mut t56 = [0u32; 8];
			let mut t57 = t53;
			while t57 != 0 {
				let j = t57.trailing_zeros() as usize;
				t57 &= t57 - 1;
				let t58 = i0eef5517b0747716(l, lid0, splat(u32::MAX), ((t54[8 + j] as u64) << 32 | t54[j] as u64) as usize as *const u8, t55[j]);
				t56[j] = vgetq_lane_u32::<0>(t58[0]);
			}
			t52 = core::mem::transmute::<[u32; 8], R<1>>(t56);
		} else {
			t52 = id5731f759ce68c43(l, lid0, live, t42, t45);
		}
		x3 = t52;
		let t59 = splat(4294967295u32);
		let t60: R<1> = R([vceqq_u32(x3[0], t59[0])]);
		let mut t61 = Z1;
		let t62: R<1> = R([vandq_u32(live[0], t60[0])]);
		let t63: R<1> = R([vbicq_u32(live[0], t60[0])]);
		{
			t61 = R([vbslq_u32(t62[0], t59[0], t61[0])]);
		}
		if any(&t63) {
			let t64 = ix_on(t63, t0);
			let t65 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t64, 256);
			let t66: R<1>;
			let t67 = bits(&t63);
			if t67.count_ones() <= 2 {
				let t68 = core::mem::transmute::<R<2>, [u32; 16]>(t65);
				let t69 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut t70 = [0u32; 8];
				let mut t71 = t67;
				while t71 != 0 {
					let j = t71.trailing_zeros() as usize;
					t71 &= t71 - 1;
					let t72: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
					let t73 = icdb8a3469405e6fc(l, lid0, splat(u32::MAX), ((t68[8 + j] as u64) << 32 | t68[j] as u64) as usize as *const u8, t72, t69[j]);
					t70[j] = t73;
				}
				t66 = core::mem::transmute::<[u32; 8], R<1>>(t70);
			} else {
				t66 = i0cf6bfea34c9fcbb(l, lid0, t63, t65, x0b.wrapping_add(208u64 as usize), x0i, x3);
			}
			t61 = R([vbslq_u32(t63[0], t66[0], t61[0])]);
		}
		x4 = t61;
		let t74: R<1> = R([vcneq_u32(x4[0], t59[0])]);
		let t75: R<1> = R([vandq_u32(live[0], t74[0])]);
		let mut t76: R<1> = t74;
		if any(&t75) {
			let t77 = ix_on(t75, t0);
			let t78 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t77, 256);
			let t79 = ix_on(t75, t0);
			let t80 = ld_u32(x0b.wrapping_add(208u64 as usize).wrapping_add(28u64 as usize) as *const u8, t79, 256);
			let t81 = splat(8u32);
			let t82: R<1> = R([vmulq_u32(t80[0], t81[0])]);
			let t83: R<1> = R([vaddq_u32(t82[0], x4[0])]);
			let t84: R<1>;
			let t85 = bits(&t75);
			if t85.count_ones() <= 2 {
				let t86 = core::mem::transmute::<R<2>, [u32; 16]>(t78);
				let t87 = core::mem::transmute::<R<1>, [u32; 8]>(t83);
				let mut t88 = [0u32; 8];
				let mut t89 = t85;
				while t89 != 0 {
					let j = t89.trailing_zeros() as usize;
					t89 &= t89 - 1;
					let t90 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8, t87[j]);
					t88[j] = if t90 { u32::MAX } else { 0 };
				}
				t84 = core::mem::transmute::<[u32; 8], R<1>>(t88);
			} else {
				t84 = i34384edc517d1117(l, lid0, t75, t78, t83);
			}
			t76 = R([vbslq_u32(t75[0], t84[0], t76[0])]);
		}
		res = R([vbslq_u32(live[0], t76[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `merge_enc_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iacf0854f183983f7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_88: u32 = 0;
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i841aecc0a15585cd(l, lid0, live, x0, x1, x2, 0i32 != 0);
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
	let t5 = if9ee2fac816f33cf(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_88 = (t5.as_ptr().wrapping_add(88) as *const u32).read_unaligned();
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = x9_100.wrapping_mul(x9_88);
	}
	res = t7;
	return res;
}

/// `clif_f16_side`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad011ab2fd400934(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: u32, x4: R<1>) -> R<2> {
	let mut x17: u64 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x19, mut x20, mut x24, mut x25, mut x26, mut x27] = [Z1; 18];
	let [mut x18, mut x21, mut x22, mut x23] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	x5 = i3fdfca3265b8e8ff(l, lid0, live, x0, x1, x2, 44u32.wrapping_add(4u32.wrapping_mul(x3)));
	x6 = i3fdfca3265b8e8ff(l, lid0, live, x0, x1, x2, 60u32.wrapping_add(4u32.wrapping_mul(x3)));
	x7 = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(x7[0], t0[0])]);
	let t2 = core::mem::transmute::<[[u32; 8]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x1)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x2)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x6)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t1)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32))));
	x8 = R([t2[0]]);
	let t3: R<1> = R([vmulq_u32(x7[0], t0[0])]);
	let t4: R<1> = R([vaddq_u32(t3[0], t0[0])]);
	let t5 = core::mem::transmute::<[[u32; 8]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x1)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x2)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x6)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t4)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32))));
	x9 = R([t5[0]]);
	let t6 = i3fdfca3265b8e8ff(l, lid0, live, x0, x1, x2, 4u32);
	let t7 = splat(255u32);
	let t8: R<1> = R([vaddq_u32(t6[0], t7[0])]);
	x10 = R([vshlq_u32(t8[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t9: R<1> = R([vmulq_u32(x7[0], t0[0])]);
	let t10: R<1> = R([vsubq_u32(x10[0], t9[0])]);
	x11 = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t10)))));
	let t11: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t12 = splat(3u32);
	x12 = R([vandq_u32(t11[0], t12[0])]);
	let t13 = Z1;
	let t14: R<1> = R([vceqq_u32(x12[0], t13[0])]);
	let mut t15 = Z1;
	let t16: R<1> = R([vandq_u32(live[0], t14[0])]);
	let t17: R<1> = R([vbicq_u32(live[0], t14[0])]);
	{
		t15 = R([vbslq_u32(t16[0], t13[0], t15[0])]);
	}
	if any(&t17) {
		let t18 = splat(1u32);
		let t19: R<1> = R([vsubq_u32(x12[0], t18[0])]);
		let t20 = splat(2u32);
		let t21: R<1> = R([vmulq_u32(t20[0], t19[0])]);
		let t22: R<1> = R([vaddq_u32(x8[0], t21[0])]);
		let t23 = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(t17)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t22)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x9)))));
		let t24 = core::mem::transmute::<[[u32; 8]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(t17)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x1)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x2)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x5)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t23)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(2u32))));
		let t25: R<1> = R([t24[0]]);
		t15 = R([vbslq_u32(t17[0], t25[0], t15[0])]);
	}
	x13 = t15;
	let t26 = splat(2u32);
	let t27: R<1> = R([vmulq_u32(t26[0], x12[0])]);
	let t28: R<1> = R([vaddq_u32(x8[0], t27[0])]);
	let t29 = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t28)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x9)))));
	let t30 = core::mem::transmute::<[[u32; 8]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x1)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x2)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x5)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t29)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(2u32))));
	x14 = R([t30[0]]);
	let t31: R<1> = R([vmulq_u32(t26[0], x11[0])]);
	x15 = R([vaddq_u32(x8[0], t31[0])]);
	x16 = R([vandq_u32(x4[0], t7[0])]);
	x17 = 9259542123273814144u64;
	let t32: R<1> = R([x16[0]]);
	x18 = cat_w(t32, Z1) * splat64(72340172838076673u64);
	x19 = x13;
	x20 = x13;
	let mut t33 = live;
	loop {
		let t34: R<1> = R([vcltq_u32(x20[0], x14[0])]);
		t33 = R([vandq_u32(t33[0], t34[0])]);
		if !any(&t33) { break; }
		let t35: R<1> = R([vaddq_u32(x15[0], x20[0])]);
		let t36 = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(t33)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t35)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x9)))));
		x21 = core::mem::transmute::<[[u32; 8]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(t33)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x1)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x2)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x5)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t36)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(8u32))));
		let t37 = x21 | splat64(x17);
		let t38 = x18 & splat64(!x17);
		x22 = t37 - t38;
		let t39: R<2> = R(core::array::from_fn(|r| vmvnq_u32(x21[r])));
		let t40 = t39 & x18;
		let t41 = x21 ^ x18;
		let t42 = !t41;
		let t43 = !x22;
		let t44 = t42 & t43;
		let t45 = t40 | t44;
		x23 = splat64(x17) & t45;
		x24 = R([vsubq_u32(x14[0], x20[0])]);
		let t46 = splat(8u32);
		let t47: R<1> = R([vcgeq_u32(x24[0], t46[0])]);
		let mut t48 = Z2;
		let t49: R<1> = R([vandq_u32(t33[0], t47[0])]);
		let t50: R<1> = R([vbicq_u32(t33[0], t47[0])]);
		{
			t48 = R(core::array::from_fn(|r| vbslq_u32(t49[0], x23[r], t48[r])));
		}
		{
			let t51: R<1> = R([vmulq_u32(t46[0], x24[0])]);
			let t52: R<1> = R([t51[0]]);
			let t53 = shlv64(splat64(1u64), t52);
			let t54 = t53 - splat64(1u64);
			let t55 = x23 & t54;
			t48 = R(core::array::from_fn(|r| vbslq_u32(t50[0], t55[r], t48[r])));
		}
		let t56 = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_popcount64(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(t33)), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(t48)))));
		let t57: R<1> = R([vaddq_u32(x19[0], t56[0])]);
		x19 = R([vbslq_u32(t33[0], t57[0], x19[0])]);
		let t58: R<1> = R([vandq_u32(t33[0], live[0])]);
		x20 = R([vaddq_u32(x20[0], t46[0])]);
	}
	x13 = x19;
	let t59 = i3fdfca3265b8e8ff(l, lid0, live, x0, x1, x2, 16u32);
	let t60: R<1> = R([vshlq_u32(t59[0], vnegq_s32(vdupq_n_s32(((4u32.wrapping_mul(x3).wrapping_add(16u32) & 31u32) & 31) as i32)))]);
	let t61 = splat(15u32);
	x25 = R([vandq_u32(t60[0], t61[0])]);
	let t62 = splat(1u32);
	let t63: R<1> = R([vsubq_u32(x11[0], t62[0])]);
	let t64: R<1> = R([vmulq_u32(t26[0], t63[0])]);
	let t65: R<1> = R([vaddq_u32(x8[0], t64[0])]);
	let t66 = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t65)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x9)))));
	let t67 = core::mem::transmute::<[[u32; 8]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x1)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x2)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x5)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t66)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(2u32))));
	x26 = R([t67[0]]);
	let t68: R<1> = R([vaddq_u32(x15[0], x26[0])]);
	let t69: R<1> = R([vmulq_u32(x13[0], x25[0])]);
	let t70: R<1> = R([vaddq_u32(t68[0], t69[0])]);
	x27 = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t70)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x9)))));
	let t71 = core::mem::transmute::<[[u32; 8]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x1)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x2)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x5)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x27)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(8u32))));
	let t72 = core::mem::transmute::<[[u32; 8]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_t_mask(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x25)))));
	res = t71 & t72;
	return res;
}

/// `k0_args`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad26eef56539517d(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>, x4: R<1>, x5: &mut R<1>) -> R<1> {
	let [mut x6, mut x7, mut x8] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = splat(0i32 as u32);
	x7 = i6781c27d460af23d(l, lid0, live, &mut (*x0), x4);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x7[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let mut t3 = Z1;
		let t4 = i47e9c1c09a6b8389(l, lid0, t0, &mut (*x0), x7);
		let t5: R<1> = R([vmvnq_u32(t4[0])]);
		let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
		if any(&t6) {
			t3 = R([vorrq_u32(t3[0], t6[0])]);
		}
		let t7: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t3[0])]);
		if any(&t7) {
			let t8 = sx64(x3);
			let t9 = x6;
			x6 = R([vsubq_u32(x6[0], t7[0])]);
			let t10 = sx64(t9);
			let t11 = cat_w(lo(x2), Z1);
			let t12 = cat_w(lo(x7), Z1);
			ib0638640ec43fe45(l, lid0, t7, x1b, x1i, 2u32, (*x0)[21], t11, t8, (-1i32) as i64, t10, t12);
			let mut t13 = t7;
			loop {
				x8 = i83907c7acd4e7add(l, lid0, t13, &mut (*x0), x1b, x1i, x7, &mut (*x5));
				let t14: R<1> = R([vcneq_u32(x8[0], t1[0])]);
				let t15: R<1> = R([vandq_u32(t13[0], t14[0])]);
				{
					res = R([vbslq_u32(t15[0], x8[0], res[0])]);
					live = R([vbicq_u32(live[0], t15[0])]);
				}
				t13 = R([vandq_u32(t13[0], live[0])]);
				if any(&t13) {
					let t16 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t13 = R([vandq_u32(t13[0], t16[0])]);
				}
				if !any(&t13) { break; }
			}
		}
		let t17: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t18 = ie391e5a30b19159d(l, lid0, t17, &mut (*x0), x4, x7);
		x7 = R([vbslq_u32(t17[0], t18[0], x7[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t19 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t19[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `docs_module`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad27f547e8f12d89(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = Z1;
	let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmulq_u32(t0[0], t3[0])]);
	let t5 = splat(352u32);
	let t6: R<1> = R([vaddq_u32(t5[0], t4[0])]);
	let t7 = ix_on(live, t6);
	res = ld_u64(x0 as *const u8, t7, 1);
	return res;
}

/// `enc_run_start`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad3de707c2e7e9ff(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x11] = [Z1; 7];
	let [mut x3, mut x10, mut x12] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x3 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t1, 352);
	let t2 = addrs_w(x3, live);
	let t3 = Z1;
	x4 = t3;
	let t4 = iota(x1i);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t5, 32);
	let t7 = splat(128u32);
	let t8: R<1> = R([vaddq_u32(t6[0], t7[0])]);
	let t9 = splat(1u32);
	let t10: R<1> = R([vsubq_u32(t8[0], t9[0])]);
	x5 = R([vshlq_u32(t10[0], vdupq_n_s32(-7))]);
	let mut t11 = live;
	loop {
		let t12: R<1> = R([vsubq_u32(x5[0], x4[0])]);
		let t13: R<1> = R([vcgtq_u32(t12[0], t9[0])]);
		t11 = R([vandq_u32(t11[0], t13[0])]);
		if !any(&t11) { break; }
		let t14 = bits(&t11);
		if t14.count_ones() <= 2 {
			let mut t15 = t14;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut x2_j: u32 = t16[j];
				let t17 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
				let mut x3_j: *const u8 = ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8;
				let t18 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut x4_j: u32 = t18[j];
				let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut x5_j: u32 = t19[j];
				let t20 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut x6_j: u32 = t20[j];
				loop {
					if !(x5_j.wrapping_sub(x4_j) > 1u32) { break; }
					x6_j = x4_j.wrapping_add(x5_j).checked_div(2u32).unwrap_or(0);
					if (((x3_j.wrapping_add((((((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(32))) as usize as u64)) as u64)).wrapping_add(24u64) as *const u32).read_unaligned()).wrapping_add((x6_j).wrapping_mul((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(32))) as usize as u64)) as u64)).wrapping_add(28u64) as *const u32).read_unaligned()))).wrapping_add(60u32)) as u64) as usize) as *const u32).read_unaligned()) <= (x2_j)) {
						x4_j = x6_j;
					} else {
						x5_j = x6_j;
					}
				}
				let mut t21 = words1(x4);
				t21[j] = x4_j as u32;
				x4 = regs1(t21);
				let mut t22 = words1(x5);
				t22[j] = x5_j as u32;
				x5 = regs1(t22);
				let mut t23 = words1(x6);
				t23[j] = x6_j as u32;
				x6 = regs1(t23);
			}
			break;
		}
		let t24: R<1> = R([vaddq_u32(x4[0], x5[0])]);
		x6 = R([vshlq_u32(t24[0], vdupq_n_s32(-1))]);
		let t25 = ix_on(t11, t4);
		let t26 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t25, 32);
		let t27 = ix_on(t11, t4);
		let t28 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t27, 32);
		let t29: R<1> = R([vmulq_u32(x6[0], t28[0])]);
		let t30: R<1> = R([vaddq_u32(t26[0], t29[0])]);
		let t31 = splat(60u32);
		let t32: R<1> = R([vaddq_u32(t30[0], t31[0])]);
		let t33: R<1> = R([t32[0]]);
		let t34 = x3 + cat_w(t33, Z1);
		let t35 = lda_u32(t34, t11);
		let t36: R<1> = R([vcleq_u32(t35[0], x2[0])]);
		let t37: R<1> = R([vandq_u32(t11[0], t36[0])]);
		{
			x4 = R([vbslq_u32(t37[0], x6[0], x4[0])]);
		}
		let t38: R<1> = R([vbicq_u32(t11[0], t36[0])]);
		{
			x5 = R([vbslq_u32(t38[0], x6[0], x5[0])]);
		}
	}
	x7 = R([vmulq_u32(x4[0], t7[0])]);
	let t39 = ix_on(live, t4);
	let t40 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t39, 32);
	let t41: R<1> = R([vaddq_u32(x7[0], t7[0])]);
	x8 = i64966da535ac2d9c(l, lid0, live, t40, t41);
	let t42 = ix_on(live, t4);
	let t43 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t42, 32);
	let t44 = ix_on(live, t4);
	let t45 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t44, 32);
	let t46: R<1> = R([vmulq_u32(x4[0], t45[0])]);
	let t47: R<1> = R([vaddq_u32(t43[0], t46[0])]);
	let t48 = splat(60u32);
	let t49: R<1> = R([vaddq_u32(t47[0], t48[0])]);
	let t50: R<1> = R([t49[0]]);
	let t51 = x3 + cat_w(t50, Z1);
	x9 = lda_u32(t51, live);
	let t52: R<1> = R([vcgtq_u32(x7[0], t3[0])]);
	let mut t53 = Z2;
	let t54: R<1> = R([vandq_u32(live[0], t52[0])]);
	let t55: R<1> = R([vbicq_u32(live[0], t52[0])]);
	if any(&t54) {
		let t56: R<1> = R([vsubq_u32(x7[0], t9[0])]);
		let t57 = i67f919bc67d3b07b(l, lid0, t54, x0b, x0i, x1b, x1i, t56);
		t53 = R(core::array::from_fn(|r| vbslq_u32(t54[0], t57[r], t53[r])));
	}
	{
		let t58 = splat64(0i64 as u64);
		t53 = R(core::array::from_fn(|r| vbslq_u32(t55[0], t58[r], t53[r])));
	}
	x10 = t53;
	x11 = x7;
	let mut t59 = live;
	loop {
		let t60: R<1> = R([vcltq_u32(x11[0], x8[0])]);
		t59 = R([vandq_u32(t59[0], t60[0])]);
		if !any(&t59) { break; }
		x12 = i67f919bc67d3b07b(l, lid0, t59, x0b, x0i, x1b, x1i, x11);
		let t61: R<1> = R([vceqq_u32(x11[0], t3[0])]);
		let t62 = ne64(x12, x10);
		let t63: R<1> = R([vorrq_u32(t61[0], t62[0])]);
		let t64: R<1> = R([vandq_u32(t59[0], t63[0])]);
		if any(&t64) {
			let t65: R<1> = R([vceqq_u32(x9[0], x2[0])]);
			let t66: R<1> = R([vandq_u32(t64[0], t65[0])]);
			{
				res = R([vbslq_u32(t66[0], x11[0], res[0])]);
				live = R([vbicq_u32(live[0], t66[0])]);
			}
			let t67: R<1> = R([vandq_u32(t64[0], live[0])]);
			if any(&t67) {
				let t68 = x9;
				x9 = R([vsubq_u32(x9[0], t67[0])]);
			}
		}
		let t69: R<1> = R([vandq_u32(t59[0], live[0])]);
		if any(&t69) {
			x10 = x12;
		}
		let t70: R<1> = R([vandq_u32(t59[0], live[0])]);
		let t71: R<1> = R([vaddq_u32(x11[0], t9[0])]);
		let t72 = x11;
		x11 = t71;
		t59 = R([vandq_u32(t59[0], live[0])]);
	}
	if any(&live) {
		res = R([vbslq_u32(live[0], x8[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `st_adds`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad5df55d7c5124bd(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(24u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	res = lda_u32(t3, live);
	return res;
}

/// `ch_view_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad5eb08a509cbcdc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x3 = 0u32;
	't0: loop {
		if !(x3 < 7u32) { break; }
		let t1 = i33c18fc931fb820f(l, lid0, live, x0, x3);
		let mut t2: bool = t1 != 0i64;
		if t2 {
			let t3 = i33c18fc931fb820f(l, lid0, live, x0, x3);
			t2 = t3 == x1;
		}
		let mut t4: bool = t2;
		if t4 {
			let t5 = ic77ae4622f2e0427(l, lid0, live, x3);
			t4 = t5 == x2;
		}
		if t4 {
			res = x3;
			return res;
		}
		let t6 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = 4294967295u32;
	return res;
}

/// `sk_few_add`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad9818b27a50287b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: i64) -> R<1> {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if (x3 as u64) < (x0.wrapping_add(16usize) as *const u64).read_unaligned() { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2 = eq64(splat64((x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64), x1);
		let t3: R<1> = R([vandq_u32(t0[0], t2[0])]);
		if any(&t3) {
			if any(&t3) { (x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned((x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_add(x2)); }
			let t4 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t3[0], t4[0], res[0])]);
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		let t5: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t6 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		if (((x0.wrapping_add(16usize) as *const u64).read_unaligned()) == (64u64)) {
			let t7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t7[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
		if any(&live) {
			let t8 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t9 = bits(&live);
			if t9 != 0 { let j = 31 - t9.leading_zeros() as usize; (x0.wrapping_add(1360usize).wrapping_add((x0.wrapping_add(16usize) as *const u64).read_unaligned().wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(((t8[8 + j] as u64) << 32 | t8[j] as u64) as i64); }
			if any(&live) { (x0.wrapping_add(1360usize).wrapping_add((x0.wrapping_add(16usize) as *const u64).read_unaligned().wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x2); }
			let t10 = (x0.wrapping_add(16usize) as *const u64).read_unaligned();
			if any(&live) { (x0.wrapping_add(16usize) as *mut u64).write_unaligned((x0.wrapping_add(16usize) as *const u64).read_unaligned().wrapping_add(1u64)); }
			let t11 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t11[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `rel_own_len`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae1f517d99912b43(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(40u32).wrapping_add(0u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `blk`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae3994a2b5c9c5f6(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 280);
	let t3 = ie7baaccf3d7af67f(l, lid0, live, t2, x1);
	let t4 = t3 + splat64(16u64);
	x2 = lda_u64(t4, live);
	let t5 = ix_on(live, t0);
	let t6 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t5, 280);
	let t7 = t6 + splat64(0u64.wrapping_mul(4u64));
	let t8 = lda_u32(t7, live);
	let t9 = shr64(x2, 32u64 as u32);
	let t10: R<1> = R([t9[0]]);
	let t11: R<1> = R([vceqq_u32(t8[0], t10[0])]);
	let mut t12 = Z2;
	let t13: R<1> = R([vandq_u32(live[0], t11[0])]);
	let t14: R<1> = R([vbicq_u32(live[0], t11[0])]);
	if any(&t13) {
		let t15 = ix_on(t13, t0);
		let t16 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t15, 280);
		let t17 = ix_on(t13, t0);
		let t18 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t17, 280);
		let t19 = t18 + splat64(1u64.wrapping_mul(4u64));
		let t20 = lda_u32(t19, t13);
		let t21: R<1> = R([t20[0]]);
		let t22 = t16 - cat_w(t21, Z1);
		t12 = R(core::array::from_fn(|r| vbslq_u32(t13[0], t22[r], t12[r])));
	}
	if any(&t14) {
		let t23 = ix_on(t14, t0);
		let t24 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t23, 280);
		let t25 = t24 + splat64(0u64.wrapping_mul(4u64));
		let t26 = lda_u32(t25, t14);
		let t27 = Z1;
		let t28: R<1> = R([vceqq_u32(t26[0], t27[0])]);
		let mut t29 = Z2;
		let t30: R<1> = R([vandq_u32(t14[0], t28[0])]);
		let t31: R<1> = R([vbicq_u32(t14[0], t28[0])]);
		{
			let t32 = splat64(0u64);
			t29 = R(core::array::from_fn(|r| vbslq_u32(t30[0], t32[r], t29[r])));
		}
		if any(&t31) {
			let t33 = ix_on(t31, t0);
			let t34 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t33, 280);
			let t35 = t34 + splat64(2u64.wrapping_mul(4u64));
			let t36 = lda_u32(t35, t31);
			let t37 = shr64(x2, 32u64 as u32);
			let t38: R<1> = R([t37[0]]);
			let t39: R<1> = R([vceqq_u32(t36[0], t38[0])]);
			let mut t40 = Z2;
			let t41: R<1> = R([vandq_u32(t31[0], t39[0])]);
			let t42: R<1> = R([vbicq_u32(t31[0], t39[0])]);
			if any(&t41) {
				let t43 = ix_on(t41, t0);
				let t44 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(8u64 as usize) as *const u8, t43, 280);
				let t45 = ix_on(t41, t0);
				let t46 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t45, 280);
				let t47 = t46 + splat64(3u64.wrapping_mul(4u64));
				let t48 = lda_u32(t47, t41);
				let t49: R<1> = R([t48[0]]);
				let t50 = t44 - cat_w(t49, Z1);
				t40 = R(core::array::from_fn(|r| vbslq_u32(t41[0], t50[r], t40[r])));
			}
			if any(&t42) {
				let t51 = ix_on(t42, t0);
				let t52 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t51, 280);
				let t53 = t52 + splat64(2u64.wrapping_mul(4u64));
				let t54 = lda_u32(t53, t42);
				let t55: R<1> = R([vceqq_u32(t54[0], t27[0])]);
				let mut t56 = Z2;
				let t57: R<1> = R([vandq_u32(t42[0], t55[0])]);
				let t58: R<1> = R([vbicq_u32(t42[0], t55[0])]);
				{
					let t59 = splat64(0u64);
					t56 = R(core::array::from_fn(|r| vbslq_u32(t57[0], t59[r], t56[r])));
				}
				if any(&t58) {
					let t60 = ix_on(t58, t0);
					let t61 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t60, 280);
					let t62 = t61 + splat64(4u64.wrapping_mul(4u64));
					let t63 = lda_u32(t62, t58);
					let t64 = shr64(x2, 32u64 as u32);
					let t65: R<1> = R([t64[0]]);
					let t66: R<1> = R([vceqq_u32(t63[0], t65[0])]);
					let mut t67 = Z2;
					let t68: R<1> = R([vandq_u32(t58[0], t66[0])]);
					let t69: R<1> = R([vbicq_u32(t58[0], t66[0])]);
					if any(&t68) {
						let t70 = ix_on(t68, t0);
						let t71 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(16u64 as usize) as *const u8, t70, 280);
						let t72 = ix_on(t68, t0);
						let t73 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t72, 280);
						let t74 = t73 + splat64(5u64.wrapping_mul(4u64));
						let t75 = lda_u32(t74, t68);
						let t76: R<1> = R([t75[0]]);
						let t77 = t71 - cat_w(t76, Z1);
						t67 = R(core::array::from_fn(|r| vbslq_u32(t68[0], t77[r], t67[r])));
					}
					if any(&t69) {
						let t78 = ix_on(t69, t0);
						let t79 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t78, 280);
						let t80 = t79 + splat64(4u64.wrapping_mul(4u64));
						let t81 = lda_u32(t80, t69);
						let t82: R<1> = R([vceqq_u32(t81[0], t27[0])]);
						let mut t83 = Z2;
						let t84: R<1> = R([vandq_u32(t69[0], t82[0])]);
						let t85: R<1> = R([vbicq_u32(t69[0], t82[0])]);
						{
							let t86 = splat64(0u64);
							t83 = R(core::array::from_fn(|r| vbslq_u32(t84[0], t86[r], t83[r])));
						}
						if any(&t85) {
							let t87 = ix_on(t85, t0);
							let t88 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t87, 280);
							let t89 = t88 + splat64(6u64.wrapping_mul(4u64));
							let t90 = lda_u32(t89, t85);
							let t91 = shr64(x2, 32u64 as u32);
							let t92: R<1> = R([t91[0]]);
							let t93: R<1> = R([vceqq_u32(t90[0], t92[0])]);
							let mut t94 = Z2;
							let t95: R<1> = R([vandq_u32(t85[0], t93[0])]);
							let t96: R<1> = R([vbicq_u32(t85[0], t93[0])]);
							if any(&t95) {
								let t97 = ix_on(t95, t0);
								let t98 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(24u64 as usize) as *const u8, t97, 280);
								let t99 = ix_on(t95, t0);
								let t100 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t99, 280);
								let t101 = t100 + splat64(7u64.wrapping_mul(4u64));
								let t102 = lda_u32(t101, t95);
								let t103: R<1> = R([t102[0]]);
								let t104 = t98 - cat_w(t103, Z1);
								t94 = R(core::array::from_fn(|r| vbslq_u32(t95[0], t104[r], t94[r])));
							}
							if any(&t96) {
								let t105 = ix_on(t96, t0);
								let t106 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t105, 280);
								let t107 = t106 + splat64(6u64.wrapping_mul(4u64));
								let t108 = lda_u32(t107, t96);
								let t109: R<1> = R([vceqq_u32(t108[0], t27[0])]);
								let mut t110 = Z2;
								let t111: R<1> = R([vandq_u32(t96[0], t109[0])]);
								let t112: R<1> = R([vbicq_u32(t96[0], t109[0])]);
								{
									let t113 = splat64(0u64);
									t110 = R(core::array::from_fn(|r| vbslq_u32(t111[0], t113[r], t110[r])));
								}
								if any(&t112) {
									let t114 = ix_on(t112, t0);
									let t115 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t114, 280);
									let t116 = t115 + splat64(8u64.wrapping_mul(4u64));
									let t117 = lda_u32(t116, t112);
									let t118 = shr64(x2, 32u64 as u32);
									let t119: R<1> = R([t118[0]]);
									let t120: R<1> = R([vceqq_u32(t117[0], t119[0])]);
									let mut t121 = Z2;
									let t122: R<1> = R([vandq_u32(t112[0], t120[0])]);
									let t123: R<1> = R([vbicq_u32(t112[0], t120[0])]);
									if any(&t122) {
										let t124 = ix_on(t122, t0);
										let t125 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(32u64 as usize) as *const u8, t124, 280);
										let t126 = ix_on(t122, t0);
										let t127 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t126, 280);
										let t128 = t127 + splat64(9u64.wrapping_mul(4u64));
										let t129 = lda_u32(t128, t122);
										let t130: R<1> = R([t129[0]]);
										let t131 = t125 - cat_w(t130, Z1);
										t121 = R(core::array::from_fn(|r| vbslq_u32(t122[0], t131[r], t121[r])));
									}
									if any(&t123) {
										let t132 = ix_on(t123, t0);
										let t133 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t132, 280);
										let t134 = t133 + splat64(8u64.wrapping_mul(4u64));
										let t135 = lda_u32(t134, t123);
										let t136: R<1> = R([vceqq_u32(t135[0], t27[0])]);
										let mut t137 = Z2;
										let t138: R<1> = R([vandq_u32(t123[0], t136[0])]);
										let t139: R<1> = R([vbicq_u32(t123[0], t136[0])]);
										{
											let t140 = splat64(0u64);
											t137 = R(core::array::from_fn(|r| vbslq_u32(t138[0], t140[r], t137[r])));
										}
										if any(&t139) {
											let t141 = ix_on(t139, t0);
											let t142 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t141, 280);
											let t143 = t142 + splat64(10u64.wrapping_mul(4u64));
											let t144 = lda_u32(t143, t139);
											let t145 = shr64(x2, 32u64 as u32);
											let t146: R<1> = R([t145[0]]);
											let t147: R<1> = R([vceqq_u32(t144[0], t146[0])]);
											let mut t148 = Z2;
											let t149: R<1> = R([vandq_u32(t139[0], t147[0])]);
											let t150: R<1> = R([vbicq_u32(t139[0], t147[0])]);
											if any(&t149) {
												let t151 = ix_on(t149, t0);
												let t152 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(40u64 as usize) as *const u8, t151, 280);
												let t153 = ix_on(t149, t0);
												let t154 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t153, 280);
												let t155 = t154 + splat64(11u64.wrapping_mul(4u64));
												let t156 = lda_u32(t155, t149);
												let t157: R<1> = R([t156[0]]);
												let t158 = t152 - cat_w(t157, Z1);
												t148 = R(core::array::from_fn(|r| vbslq_u32(t149[0], t158[r], t148[r])));
											}
											if any(&t150) {
												let t159 = ix_on(t150, t0);
												let t160 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t159, 280);
												let t161 = t160 + splat64(10u64.wrapping_mul(4u64));
												let t162 = lda_u32(t161, t150);
												let t163: R<1> = R([vceqq_u32(t162[0], t27[0])]);
												let mut t164 = Z2;
												let t165: R<1> = R([vandq_u32(t150[0], t163[0])]);
												let t166: R<1> = R([vbicq_u32(t150[0], t163[0])]);
												{
													let t167 = splat64(0u64);
													t164 = R(core::array::from_fn(|r| vbslq_u32(t165[0], t167[r], t164[r])));
												}
												if any(&t166) {
													let t168 = ix_on(t166, t0);
													let t169 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t168, 280);
													let t170 = t169 + splat64(12u64.wrapping_mul(4u64));
													let t171 = lda_u32(t170, t166);
													let t172 = shr64(x2, 32u64 as u32);
													let t173: R<1> = R([t172[0]]);
													let t174: R<1> = R([vceqq_u32(t171[0], t173[0])]);
													let mut t175 = Z2;
													let t176: R<1> = R([vandq_u32(t166[0], t174[0])]);
													let t177: R<1> = R([vbicq_u32(t166[0], t174[0])]);
													if any(&t176) {
														let t178 = ix_on(t176, t0);
														let t179 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(48u64 as usize) as *const u8, t178, 280);
														let t180 = ix_on(t176, t0);
														let t181 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t180, 280);
														let t182 = t181 + splat64(13u64.wrapping_mul(4u64));
														let t183 = lda_u32(t182, t176);
														let t184: R<1> = R([t183[0]]);
														let t185 = t179 - cat_w(t184, Z1);
														t175 = R(core::array::from_fn(|r| vbslq_u32(t176[0], t185[r], t175[r])));
													}
													if any(&t177) {
														let t186 = ix_on(t177, t0);
														let t187 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t186, 280);
														let t188 = t187 + splat64(12u64.wrapping_mul(4u64));
														let t189 = lda_u32(t188, t177);
														let t190: R<1> = R([vceqq_u32(t189[0], t27[0])]);
														let mut t191 = Z2;
														let t192: R<1> = R([vandq_u32(t177[0], t190[0])]);
														let t193: R<1> = R([vbicq_u32(t177[0], t190[0])]);
														{
															let t194 = splat64(0u64);
															t191 = R(core::array::from_fn(|r| vbslq_u32(t192[0], t194[r], t191[r])));
														}
														if any(&t193) {
															let t195 = ix_on(t193, t0);
															let t196 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t195, 280);
															let t197 = t196 + splat64(14u64.wrapping_mul(4u64));
															let t198 = lda_u32(t197, t193);
															let t199 = shr64(x2, 32u64 as u32);
															let t200: R<1> = R([t199[0]]);
															let t201: R<1> = R([vceqq_u32(t198[0], t200[0])]);
															let mut t202 = Z2;
															let t203: R<1> = R([vandq_u32(t193[0], t201[0])]);
															let t204: R<1> = R([vbicq_u32(t193[0], t201[0])]);
															if any(&t203) {
																let t205 = ix_on(t203, t0);
																let t206 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(56u64 as usize) as *const u8, t205, 280);
																let t207 = ix_on(t203, t0);
																let t208 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t207, 280);
																let t209 = t208 + splat64(15u64.wrapping_mul(4u64));
																let t210 = lda_u32(t209, t203);
																let t211: R<1> = R([t210[0]]);
																let t212 = t206 - cat_w(t211, Z1);
																t202 = R(core::array::from_fn(|r| vbslq_u32(t203[0], t212[r], t202[r])));
															}
															if any(&t204) {
																let t213 = ix_on(t204, t0);
																let t214 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t213, 280);
																let t215 = t214 + splat64(14u64.wrapping_mul(4u64));
																let t216 = lda_u32(t215, t204);
																let t217: R<1> = R([vceqq_u32(t216[0], t27[0])]);
																let mut t218 = Z2;
																let t219: R<1> = R([vandq_u32(t204[0], t217[0])]);
																let t220: R<1> = R([vbicq_u32(t204[0], t217[0])]);
																{
																	let t221 = splat64(0u64);
																	t218 = R(core::array::from_fn(|r| vbslq_u32(t219[0], t221[r], t218[r])));
																}
																if any(&t220) {
																	let t222 = ix_on(t220, t0);
																	let t223 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t222, 280);
																	let t224 = t223 + splat64(16u64.wrapping_mul(4u64));
																	let t225 = lda_u32(t224, t220);
																	let t226 = shr64(x2, 32u64 as u32);
																	let t227: R<1> = R([t226[0]]);
																	let t228: R<1> = R([vceqq_u32(t225[0], t227[0])]);
																	let mut t229 = Z2;
																	let t230: R<1> = R([vandq_u32(t220[0], t228[0])]);
																	let t231: R<1> = R([vbicq_u32(t220[0], t228[0])]);
																	if any(&t230) {
																		let t232 = ix_on(t230, t0);
																		let t233 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(64u64 as usize) as *const u8, t232, 280);
																		let t234 = ix_on(t230, t0);
																		let t235 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t234, 280);
																		let t236 = t235 + splat64(17u64.wrapping_mul(4u64));
																		let t237 = lda_u32(t236, t230);
																		let t238: R<1> = R([t237[0]]);
																		let t239 = t233 - cat_w(t238, Z1);
																		t229 = R(core::array::from_fn(|r| vbslq_u32(t230[0], t239[r], t229[r])));
																	}
																	if any(&t231) {
																		let t240 = ix_on(t231, t0);
																		let t241 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t240, 280);
																		let t242 = t241 + splat64(16u64.wrapping_mul(4u64));
																		let t243 = lda_u32(t242, t231);
																		let t244: R<1> = R([vceqq_u32(t243[0], t27[0])]);
																		let mut t245 = Z2;
																		let t246: R<1> = R([vandq_u32(t231[0], t244[0])]);
																		let t247: R<1> = R([vbicq_u32(t231[0], t244[0])]);
																		{
																			let t248 = splat64(0u64);
																			t245 = R(core::array::from_fn(|r| vbslq_u32(t246[0], t248[r], t245[r])));
																		}
																		if any(&t247) {
																			let t249 = ix_on(t247, t0);
																			let t250 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t249, 280);
																			let t251 = t250 + splat64(18u64.wrapping_mul(4u64));
																			let t252 = lda_u32(t251, t247);
																			let t253 = shr64(x2, 32u64 as u32);
																			let t254: R<1> = R([t253[0]]);
																			let t255: R<1> = R([vceqq_u32(t252[0], t254[0])]);
																			let mut t256 = Z2;
																			let t257: R<1> = R([vandq_u32(t247[0], t255[0])]);
																			let t258: R<1> = R([vbicq_u32(t247[0], t255[0])]);
																			if any(&t257) {
																				let t259 = ix_on(t257, t0);
																				let t260 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(72u64 as usize) as *const u8, t259, 280);
																				let t261 = ix_on(t257, t0);
																				let t262 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t261, 280);
																				let t263 = t262 + splat64(19u64.wrapping_mul(4u64));
																				let t264 = lda_u32(t263, t257);
																				let t265: R<1> = R([t264[0]]);
																				let t266 = t260 - cat_w(t265, Z1);
																				t256 = R(core::array::from_fn(|r| vbslq_u32(t257[0], t266[r], t256[r])));
																			}
																			if any(&t258) {
																				let t267 = ix_on(t258, t0);
																				let t268 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t267, 280);
																				let t269 = t268 + splat64(18u64.wrapping_mul(4u64));
																				let t270 = lda_u32(t269, t258);
																				let t271: R<1> = R([vceqq_u32(t270[0], t27[0])]);
																				let mut t272 = Z2;
																				let t273: R<1> = R([vandq_u32(t258[0], t271[0])]);
																				let t274: R<1> = R([vbicq_u32(t258[0], t271[0])]);
																				{
																					let t275 = splat64(0u64);
																					t272 = R(core::array::from_fn(|r| vbslq_u32(t273[0], t275[r], t272[r])));
																				}
																				if any(&t274) {
																					let t276 = ix_on(t274, t0);
																					let t277 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t276, 280);
																					let t278 = t277 + splat64(20u64.wrapping_mul(4u64));
																					let t279 = lda_u32(t278, t274);
																					let t280 = shr64(x2, 32u64 as u32);
																					let t281: R<1> = R([t280[0]]);
																					let t282: R<1> = R([vceqq_u32(t279[0], t281[0])]);
																					let mut t283 = Z2;
																					let t284: R<1> = R([vandq_u32(t274[0], t282[0])]);
																					let t285: R<1> = R([vbicq_u32(t274[0], t282[0])]);
																					if any(&t284) {
																						let t286 = ix_on(t284, t0);
																						let t287 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(80u64 as usize) as *const u8, t286, 280);
																						let t288 = ix_on(t284, t0);
																						let t289 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t288, 280);
																						let t290 = t289 + splat64(21u64.wrapping_mul(4u64));
																						let t291 = lda_u32(t290, t284);
																						let t292: R<1> = R([t291[0]]);
																						let t293 = t287 - cat_w(t292, Z1);
																						t283 = R(core::array::from_fn(|r| vbslq_u32(t284[0], t293[r], t283[r])));
																					}
																					if any(&t285) {
																						let t294 = ix_on(t285, t0);
																						let t295 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t294, 280);
																						let t296 = t295 + splat64(20u64.wrapping_mul(4u64));
																						let t297 = lda_u32(t296, t285);
																						let t298: R<1> = R([vceqq_u32(t297[0], t27[0])]);
																						let mut t299 = Z2;
																						let t300: R<1> = R([vandq_u32(t285[0], t298[0])]);
																						let t301: R<1> = R([vbicq_u32(t285[0], t298[0])]);
																						{
																							let t302 = splat64(0u64);
																							t299 = R(core::array::from_fn(|r| vbslq_u32(t300[0], t302[r], t299[r])));
																						}
																						if any(&t301) {
																							let t303 = ix_on(t301, t0);
																							let t304 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t303, 280);
																							let t305 = t304 + splat64(22u64.wrapping_mul(4u64));
																							let t306 = lda_u32(t305, t301);
																							let t307 = shr64(x2, 32u64 as u32);
																							let t308: R<1> = R([t307[0]]);
																							let t309: R<1> = R([vceqq_u32(t306[0], t308[0])]);
																							let mut t310 = Z2;
																							let t311: R<1> = R([vandq_u32(t301[0], t309[0])]);
																							let t312: R<1> = R([vbicq_u32(t301[0], t309[0])]);
																							if any(&t311) {
																								let t313 = ix_on(t311, t0);
																								let t314 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(88u64 as usize) as *const u8, t313, 280);
																								let t315 = ix_on(t311, t0);
																								let t316 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t315, 280);
																								let t317 = t316 + splat64(23u64.wrapping_mul(4u64));
																								let t318 = lda_u32(t317, t311);
																								let t319: R<1> = R([t318[0]]);
																								let t320 = t314 - cat_w(t319, Z1);
																								t310 = R(core::array::from_fn(|r| vbslq_u32(t311[0], t320[r], t310[r])));
																							}
																							if any(&t312) {
																								let t321 = ix_on(t312, t0);
																								let t322 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t321, 280);
																								let t323 = t322 + splat64(22u64.wrapping_mul(4u64));
																								let t324 = lda_u32(t323, t312);
																								let t325: R<1> = R([vceqq_u32(t324[0], t27[0])]);
																								let mut t326 = Z2;
																								let t327: R<1> = R([vandq_u32(t312[0], t325[0])]);
																								let t328: R<1> = R([vbicq_u32(t312[0], t325[0])]);
																								{
																									let t329 = splat64(0u64);
																									t326 = R(core::array::from_fn(|r| vbslq_u32(t327[0], t329[r], t326[r])));
																								}
																								if any(&t328) {
																									let t330 = ix_on(t328, t0);
																									let t331 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t330, 280);
																									let t332 = t331 + splat64(24u64.wrapping_mul(4u64));
																									let t333 = lda_u32(t332, t328);
																									let t334 = shr64(x2, 32u64 as u32);
																									let t335: R<1> = R([t334[0]]);
																									let t336: R<1> = R([vceqq_u32(t333[0], t335[0])]);
																									let mut t337 = Z2;
																									let t338: R<1> = R([vandq_u32(t328[0], t336[0])]);
																									let t339: R<1> = R([vbicq_u32(t328[0], t336[0])]);
																									if any(&t338) {
																										let t340 = ix_on(t338, t0);
																										let t341 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(96u64 as usize) as *const u8, t340, 280);
																										let t342 = ix_on(t338, t0);
																										let t343 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t342, 280);
																										let t344 = t343 + splat64(25u64.wrapping_mul(4u64));
																										let t345 = lda_u32(t344, t338);
																										let t346: R<1> = R([t345[0]]);
																										let t347 = t341 - cat_w(t346, Z1);
																										t337 = R(core::array::from_fn(|r| vbslq_u32(t338[0], t347[r], t337[r])));
																									}
																									if any(&t339) {
																										let t348 = ix_on(t339, t0);
																										let t349 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t348, 280);
																										let t350 = t349 + splat64(24u64.wrapping_mul(4u64));
																										let t351 = lda_u32(t350, t339);
																										let t352: R<1> = R([vceqq_u32(t351[0], t27[0])]);
																										let mut t353 = Z2;
																										let t354: R<1> = R([vandq_u32(t339[0], t352[0])]);
																										let t355: R<1> = R([vbicq_u32(t339[0], t352[0])]);
																										{
																											let t356 = splat64(0u64);
																											t353 = R(core::array::from_fn(|r| vbslq_u32(t354[0], t356[r], t353[r])));
																										}
																										if any(&t355) {
																											let t357 = ix_on(t355, t0);
																											let t358 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t357, 280);
																											let t359 = t358 + splat64(26u64.wrapping_mul(4u64));
																											let t360 = lda_u32(t359, t355);
																											let t361 = shr64(x2, 32u64 as u32);
																											let t362: R<1> = R([t361[0]]);
																											let t363: R<1> = R([vceqq_u32(t360[0], t362[0])]);
																											let mut t364 = Z2;
																											let t365: R<1> = R([vandq_u32(t355[0], t363[0])]);
																											let t366: R<1> = R([vbicq_u32(t355[0], t363[0])]);
																											if any(&t365) {
																												let t367 = ix_on(t365, t0);
																												let t368 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(104u64 as usize) as *const u8, t367, 280);
																												let t369 = ix_on(t365, t0);
																												let t370 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t369, 280);
																												let t371 = t370 + splat64(27u64.wrapping_mul(4u64));
																												let t372 = lda_u32(t371, t365);
																												let t373: R<1> = R([t372[0]]);
																												let t374 = t368 - cat_w(t373, Z1);
																												t364 = R(core::array::from_fn(|r| vbslq_u32(t365[0], t374[r], t364[r])));
																											}
																											if any(&t366) {
																												let t375 = ix_on(t366, t0);
																												let t376 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t375, 280);
																												let t377 = t376 + splat64(26u64.wrapping_mul(4u64));
																												let t378 = lda_u32(t377, t366);
																												let t379: R<1> = R([vceqq_u32(t378[0], t27[0])]);
																												let mut t380 = Z2;
																												let t381: R<1> = R([vandq_u32(t366[0], t379[0])]);
																												let t382: R<1> = R([vbicq_u32(t366[0], t379[0])]);
																												{
																													let t383 = splat64(0u64);
																													t380 = R(core::array::from_fn(|r| vbslq_u32(t381[0], t383[r], t380[r])));
																												}
																												if any(&t382) {
																													let t384 = ix_on(t382, t0);
																													let t385 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t384, 280);
																													let t386 = t385 + splat64(28u64.wrapping_mul(4u64));
																													let t387 = lda_u32(t386, t382);
																													let t388 = shr64(x2, 32u64 as u32);
																													let t389: R<1> = R([t388[0]]);
																													let t390: R<1> = R([vceqq_u32(t387[0], t389[0])]);
																													let mut t391 = Z2;
																													let t392: R<1> = R([vandq_u32(t382[0], t390[0])]);
																													let t393: R<1> = R([vbicq_u32(t382[0], t390[0])]);
																													if any(&t392) {
																														let t394 = ix_on(t392, t0);
																														let t395 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(112u64 as usize) as *const u8, t394, 280);
																														let t396 = ix_on(t392, t0);
																														let t397 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t396, 280);
																														let t398 = t397 + splat64(29u64.wrapping_mul(4u64));
																														let t399 = lda_u32(t398, t392);
																														let t400: R<1> = R([t399[0]]);
																														let t401 = t395 - cat_w(t400, Z1);
																														t391 = R(core::array::from_fn(|r| vbslq_u32(t392[0], t401[r], t391[r])));
																													}
																													if any(&t393) {
																														let t402 = ix_on(t393, t0);
																														let t403 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t402, 280);
																														let t404 = t403 + splat64(28u64.wrapping_mul(4u64));
																														let t405 = lda_u32(t404, t393);
																														let t406: R<1> = R([vceqq_u32(t405[0], t27[0])]);
																														let mut t407 = Z2;
																														let t408: R<1> = R([vandq_u32(t393[0], t406[0])]);
																														let t409: R<1> = R([vbicq_u32(t393[0], t406[0])]);
																														{
																															let t410 = splat64(0u64);
																															t407 = R(core::array::from_fn(|r| vbslq_u32(t408[0], t410[r], t407[r])));
																														}
																														if any(&t409) {
																															let t411 = ix_on(t409, t0);
																															let t412 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t411, 280);
																															let t413 = t412 + splat64(30u64.wrapping_mul(4u64));
																															let t414 = lda_u32(t413, t409);
																															let t415 = shr64(x2, 32u64 as u32);
																															let t416: R<1> = R([t415[0]]);
																															let t417: R<1> = R([vceqq_u32(t414[0], t416[0])]);
																															let mut t418 = Z2;
																															let t419: R<1> = R([vandq_u32(t409[0], t417[0])]);
																															let t420: R<1> = R([vbicq_u32(t409[0], t417[0])]);
																															if any(&t419) {
																																let t421 = ix_on(t419, t0);
																																let t422 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(120u64 as usize) as *const u8, t421, 280);
																																let t423 = ix_on(t419, t0);
																																let t424 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t423, 280);
																																let t425 = t424 + splat64(31u64.wrapping_mul(4u64));
																																let t426 = lda_u32(t425, t419);
																																let t427: R<1> = R([t426[0]]);
																																let t428 = t422 - cat_w(t427, Z1);
																																t418 = R(core::array::from_fn(|r| vbslq_u32(t419[0], t428[r], t418[r])));
																															}
																															if any(&t420) {
																																let t429 = ix_on(t420, t0);
																																let t430 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t429, 280);
																																let t431 = t430 + splat64(30u64.wrapping_mul(4u64));
																																let t432 = lda_u32(t431, t420);
																																let t433: R<1> = R([vceqq_u32(t432[0], t27[0])]);
																																let mut t434 = Z2;
																																let t435: R<1> = R([vandq_u32(t420[0], t433[0])]);
																																let t436: R<1> = R([vbicq_u32(t420[0], t433[0])]);
																																{
																																	let t437 = splat64(0u64);
																																	t434 = R(core::array::from_fn(|r| vbslq_u32(t435[0], t437[r], t434[r])));
																																}
																																if any(&t436) {
																																	let t438 = ix_on(t436, t0);
																																	let t439 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t438, 280);
																																	let t440 = t439 + splat64(32u64.wrapping_mul(4u64));
																																	let t441 = lda_u32(t440, t436);
																																	let t442 = shr64(x2, 32u64 as u32);
																																	let t443: R<1> = R([t442[0]]);
																																	let t444: R<1> = R([vceqq_u32(t441[0], t443[0])]);
																																	let mut t445 = Z2;
																																	let t446: R<1> = R([vandq_u32(t436[0], t444[0])]);
																																	let t447: R<1> = R([vbicq_u32(t436[0], t444[0])]);
																																	if any(&t446) {
																																		let t448 = ix_on(t446, t0);
																																		let t449 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(128u64 as usize) as *const u8, t448, 280);
																																		let t450 = ix_on(t446, t0);
																																		let t451 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t450, 280);
																																		let t452 = t451 + splat64(33u64.wrapping_mul(4u64));
																																		let t453 = lda_u32(t452, t446);
																																		let t454: R<1> = R([t453[0]]);
																																		let t455 = t449 - cat_w(t454, Z1);
																																		t445 = R(core::array::from_fn(|r| vbslq_u32(t446[0], t455[r], t445[r])));
																																	}
																																	if any(&t447) {
																																		let t456 = ix_on(t447, t0);
																																		let t457 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t456, 280);
																																		let t458 = t457 + splat64(32u64.wrapping_mul(4u64));
																																		let t459 = lda_u32(t458, t447);
																																		let t460: R<1> = R([vceqq_u32(t459[0], t27[0])]);
																																		let mut t461 = Z2;
																																		let t462: R<1> = R([vandq_u32(t447[0], t460[0])]);
																																		let t463: R<1> = R([vbicq_u32(t447[0], t460[0])]);
																																		{
																																			let t464 = splat64(0u64);
																																			t461 = R(core::array::from_fn(|r| vbslq_u32(t462[0], t464[r], t461[r])));
																																		}
																																		if any(&t463) {
																																			let t465 = ix_on(t463, t0);
																																			let t466 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t465, 280);
																																			let t467 = t466 + splat64(34u64.wrapping_mul(4u64));
																																			let t468 = lda_u32(t467, t463);
																																			let t469 = shr64(x2, 32u64 as u32);
																																			let t470: R<1> = R([t469[0]]);
																																			let t471: R<1> = R([vceqq_u32(t468[0], t470[0])]);
																																			let mut t472 = Z2;
																																			let t473: R<1> = R([vandq_u32(t463[0], t471[0])]);
																																			let t474: R<1> = R([vbicq_u32(t463[0], t471[0])]);
																																			if any(&t473) {
																																				let t475 = ix_on(t473, t0);
																																				let t476 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(136u64 as usize) as *const u8, t475, 280);
																																				let t477 = ix_on(t473, t0);
																																				let t478 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t477, 280);
																																				let t479 = t478 + splat64(35u64.wrapping_mul(4u64));
																																				let t480 = lda_u32(t479, t473);
																																				let t481: R<1> = R([t480[0]]);
																																				let t482 = t476 - cat_w(t481, Z1);
																																				t472 = R(core::array::from_fn(|r| vbslq_u32(t473[0], t482[r], t472[r])));
																																			}
																																			if any(&t474) {
																																				let t483 = ix_on(t474, t0);
																																				let t484 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t483, 280);
																																				let t485 = t484 + splat64(34u64.wrapping_mul(4u64));
																																				let t486 = lda_u32(t485, t474);
																																				let t487: R<1> = R([vceqq_u32(t486[0], t27[0])]);
																																				let mut t488 = Z2;
																																				let t489: R<1> = R([vandq_u32(t474[0], t487[0])]);
																																				let t490: R<1> = R([vbicq_u32(t474[0], t487[0])]);
																																				{
																																					let t491 = splat64(0u64);
																																					t488 = R(core::array::from_fn(|r| vbslq_u32(t489[0], t491[r], t488[r])));
																																				}
																																				if any(&t490) {
																																					let t492 = ix_on(t490, t0);
																																					let t493 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t492, 280);
																																					let t494 = t493 + splat64(36u64.wrapping_mul(4u64));
																																					let t495 = lda_u32(t494, t490);
																																					let t496 = shr64(x2, 32u64 as u32);
																																					let t497: R<1> = R([t496[0]]);
																																					let t498: R<1> = R([vceqq_u32(t495[0], t497[0])]);
																																					let mut t499 = Z2;
																																					let t500: R<1> = R([vandq_u32(t490[0], t498[0])]);
																																					let t501: R<1> = R([vbicq_u32(t490[0], t498[0])]);
																																					if any(&t500) {
																																						let t502 = ix_on(t500, t0);
																																						let t503 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(144u64 as usize) as *const u8, t502, 280);
																																						let t504 = ix_on(t500, t0);
																																						let t505 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t504, 280);
																																						let t506 = t505 + splat64(37u64.wrapping_mul(4u64));
																																						let t507 = lda_u32(t506, t500);
																																						let t508: R<1> = R([t507[0]]);
																																						let t509 = t503 - cat_w(t508, Z1);
																																						t499 = R(core::array::from_fn(|r| vbslq_u32(t500[0], t509[r], t499[r])));
																																					}
																																					if any(&t501) {
																																						let t510 = ix_on(t501, t0);
																																						let t511 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t510, 280);
																																						let t512 = t511 + splat64(36u64.wrapping_mul(4u64));
																																						let t513 = lda_u32(t512, t501);
																																						let t514: R<1> = R([vceqq_u32(t513[0], t27[0])]);
																																						let mut t515 = Z2;
																																						let t516: R<1> = R([vandq_u32(t501[0], t514[0])]);
																																						let t517: R<1> = R([vbicq_u32(t501[0], t514[0])]);
																																						{
																																							let t518 = splat64(0u64);
																																							t515 = R(core::array::from_fn(|r| vbslq_u32(t516[0], t518[r], t515[r])));
																																						}
																																						if any(&t517) {
																																							let t519 = ix_on(t517, t0);
																																							let t520 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t519, 280);
																																							let t521 = t520 + splat64(38u64.wrapping_mul(4u64));
																																							let t522 = lda_u32(t521, t517);
																																							let t523 = shr64(x2, 32u64 as u32);
																																							let t524: R<1> = R([t523[0]]);
																																							let t525: R<1> = R([vceqq_u32(t522[0], t524[0])]);
																																							let mut t526 = Z2;
																																							let t527: R<1> = R([vandq_u32(t517[0], t525[0])]);
																																							let t528: R<1> = R([vbicq_u32(t517[0], t525[0])]);
																																							if any(&t527) {
																																								let t529 = ix_on(t527, t0);
																																								let t530 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(152u64 as usize) as *const u8, t529, 280);
																																								let t531 = ix_on(t527, t0);
																																								let t532 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t531, 280);
																																								let t533 = t532 + splat64(39u64.wrapping_mul(4u64));
																																								let t534 = lda_u32(t533, t527);
																																								let t535: R<1> = R([t534[0]]);
																																								let t536 = t530 - cat_w(t535, Z1);
																																								t526 = R(core::array::from_fn(|r| vbslq_u32(t527[0], t536[r], t526[r])));
																																							}
																																							if any(&t528) {
																																								let t537 = ix_on(t528, t0);
																																								let t538 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t537, 280);
																																								let t539 = t538 + splat64(38u64.wrapping_mul(4u64));
																																								let t540 = lda_u32(t539, t528);
																																								let t541: R<1> = R([vceqq_u32(t540[0], t27[0])]);
																																								let mut t542 = Z2;
																																								let t543: R<1> = R([vandq_u32(t528[0], t541[0])]);
																																								let t544: R<1> = R([vbicq_u32(t528[0], t541[0])]);
																																								{
																																									let t545 = splat64(0u64);
																																									t542 = R(core::array::from_fn(|r| vbslq_u32(t543[0], t545[r], t542[r])));
																																								}
																																								{
																																									let t546 = splat64(0u64);
																																									t542 = R(core::array::from_fn(|r| vbslq_u32(t544[0], t546[r], t542[r])));
																																								}
																																								t526 = R(core::array::from_fn(|r| vbslq_u32(t528[0], t542[r], t526[r])));
																																							}
																																							t515 = R(core::array::from_fn(|r| vbslq_u32(t517[0], t526[r], t515[r])));
																																						}
																																						t499 = R(core::array::from_fn(|r| vbslq_u32(t501[0], t515[r], t499[r])));
																																					}
																																					t488 = R(core::array::from_fn(|r| vbslq_u32(t490[0], t499[r], t488[r])));
																																				}
																																				t472 = R(core::array::from_fn(|r| vbslq_u32(t474[0], t488[r], t472[r])));
																																			}
																																			t461 = R(core::array::from_fn(|r| vbslq_u32(t463[0], t472[r], t461[r])));
																																		}
																																		t445 = R(core::array::from_fn(|r| vbslq_u32(t447[0], t461[r], t445[r])));
																																	}
																																	t434 = R(core::array::from_fn(|r| vbslq_u32(t436[0], t445[r], t434[r])));
																																}
																																t418 = R(core::array::from_fn(|r| vbslq_u32(t420[0], t434[r], t418[r])));
																															}
																															t407 = R(core::array::from_fn(|r| vbslq_u32(t409[0], t418[r], t407[r])));
																														}
																														t391 = R(core::array::from_fn(|r| vbslq_u32(t393[0], t407[r], t391[r])));
																													}
																													t380 = R(core::array::from_fn(|r| vbslq_u32(t382[0], t391[r], t380[r])));
																												}
																												t364 = R(core::array::from_fn(|r| vbslq_u32(t366[0], t380[r], t364[r])));
																											}
																											t353 = R(core::array::from_fn(|r| vbslq_u32(t355[0], t364[r], t353[r])));
																										}
																										t337 = R(core::array::from_fn(|r| vbslq_u32(t339[0], t353[r], t337[r])));
																									}
																									t326 = R(core::array::from_fn(|r| vbslq_u32(t328[0], t337[r], t326[r])));
																								}
																								t310 = R(core::array::from_fn(|r| vbslq_u32(t312[0], t326[r], t310[r])));
																							}
																							t299 = R(core::array::from_fn(|r| vbslq_u32(t301[0], t310[r], t299[r])));
																						}
																						t283 = R(core::array::from_fn(|r| vbslq_u32(t285[0], t299[r], t283[r])));
																					}
																					t272 = R(core::array::from_fn(|r| vbslq_u32(t274[0], t283[r], t272[r])));
																				}
																				t256 = R(core::array::from_fn(|r| vbslq_u32(t258[0], t272[r], t256[r])));
																			}
																			t245 = R(core::array::from_fn(|r| vbslq_u32(t247[0], t256[r], t245[r])));
																		}
																		t229 = R(core::array::from_fn(|r| vbslq_u32(t231[0], t245[r], t229[r])));
																	}
																	t218 = R(core::array::from_fn(|r| vbslq_u32(t220[0], t229[r], t218[r])));
																}
																t202 = R(core::array::from_fn(|r| vbslq_u32(t204[0], t218[r], t202[r])));
															}
															t191 = R(core::array::from_fn(|r| vbslq_u32(t193[0], t202[r], t191[r])));
														}
														t175 = R(core::array::from_fn(|r| vbslq_u32(t177[0], t191[r], t175[r])));
													}
													t164 = R(core::array::from_fn(|r| vbslq_u32(t166[0], t175[r], t164[r])));
												}
												t148 = R(core::array::from_fn(|r| vbslq_u32(t150[0], t164[r], t148[r])));
											}
											t137 = R(core::array::from_fn(|r| vbslq_u32(t139[0], t148[r], t137[r])));
										}
										t121 = R(core::array::from_fn(|r| vbslq_u32(t123[0], t137[r], t121[r])));
									}
									t110 = R(core::array::from_fn(|r| vbslq_u32(t112[0], t121[r], t110[r])));
								}
								t94 = R(core::array::from_fn(|r| vbslq_u32(t96[0], t110[r], t94[r])));
							}
							t83 = R(core::array::from_fn(|r| vbslq_u32(t85[0], t94[r], t83[r])));
						}
						t67 = R(core::array::from_fn(|r| vbslq_u32(t69[0], t83[r], t67[r])));
					}
					t56 = R(core::array::from_fn(|r| vbslq_u32(t58[0], t67[r], t56[r])));
				}
				t40 = R(core::array::from_fn(|r| vbslq_u32(t42[0], t56[r], t40[r])));
			}
			t29 = R(core::array::from_fn(|r| vbslq_u32(t31[0], t40[r], t29[r])));
		}
		t12 = R(core::array::from_fn(|r| vbslq_u32(t14[0], t29[r], t12[r])));
	}
	let t547: R<1> = R([x2[0]]);
	let t548: R<1> = R([t547[0]]);
	res = t12 + cat_w(t548, Z1);
	return res;
}

/// `k0_is_statement`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae7ce85f73780549(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> R<1> {
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	let mut t0 = splat(if x1 != 0u32 { u32::MAX } else { 0 });
	if (((x1) != (0u32))) {
		let t1 = ic7bb96b1f3a56aa2(l, lid0, splat(u32::MAX), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x1);
		let t2 = Z1;
		t0 = R([vceqq_u32(t1[0], t2[0])]);
	}
	let mut t3: R<1> = t0;
	if any(&t0) {
		let t4: R<1>;
		let t5 = bits(&t0);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i2ed67d2d22053cbd(l, lid0, splat(u32::MAX), x0, x1);
				t6[j] = vgetq_lane_u32::<0>(t8[0]);
			}
			t4 = core::mem::transmute::<[u32; 8], R<1>>(t6);
		} else {
			t4 = i2ed67d2d22053cbd(l, lid0, t0, x0, x1);
		}
		t3 = R([vbslq_u32(t0[0], t4[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `ukl_sg_inclusive_sum_ref`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaea1e11abd58ac4f(l: &Launch, lid0: u32, k: R<1>, mut x0: R<1>, x1: R<1>) -> R<1> {
	let mut x2: u32 = 0;
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x2 = 1u32;
	loop {
		if !(x2 < 8u32) { break; }
		x3 = ia43c7531c8b189b5(l, lid0, live, x0, x2);
		let t0 = splat(x2);
		let t1: R<1> = R([vcgeq_u32(x1[0], t0[0])]);
		let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
		{
			let t3: R<1> = R([vaddq_u32(x0[0], x3[0])]);
			x0 = R([vbslq_u32(t2[0], t3[0], x0[0])]);
		}
		x2 = x2.wrapping_shl(1u32 as u32);
	}
	res = x0;
	return res;
}


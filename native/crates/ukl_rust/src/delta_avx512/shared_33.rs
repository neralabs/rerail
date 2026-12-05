//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `text_unicode`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia3a1eb616e082023(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: &mut R<1>) -> R<1> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 32);
	let t3: R<1> = R([vcltq_u32(x2[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6 = ix_on(t4, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 32);
		let t8: R<1> = R([x2[0]]);
		let t9 = t7 + cat_w(t8, Z1);
		let t10 = lda_u8(t9, t4);
		let t11 = splat(123i32 as u32);
		let t12: R<1> = R([vceqq_u32(t10[0], t11[0])]);
		t5 = R([vbslq_u32(t4[0], t12[0], t5[0])]);
	}
	let t13: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t13) {
		let t14 = splat(1u32);
		let t15: R<1> = R([vaddq_u32(x2[0], t14[0])]);
		x3 = R([vbslq_u32(t13[0], t15[0], x3[0])]);
		x4 = R([vbslq_u32(t13[0], x3[0], x4[0])]);
		let mut t16 = t13;
		loop {
			let t17 = bits(&t16);
			if t17.count_ones() <= 2 {
				let mut t18 = t17;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut x4_j: u32 = t19[j];
					loop {
						let mut t20: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(32)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t20 {
							t20 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(32)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t20 { break; }
						let t21 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t22 = words1(x4);
					t22[j] = x4_j as u32;
					x4 = regs1(t22);
				}
				break;
			}
			let t23 = ix_on(t16, t0);
			let t24 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t23, 32);
			let t25: R<1> = R([vcltq_u32(x4[0], t24[0])]);
			let t26: R<1> = R([vandq_u32(t16[0], t25[0])]);
			let mut t27: R<1> = t25;
			if any(&t26) {
				let t28 = ix_on(t26, t0);
				let t29 = ld_u64(x0b as *const u8, t28, 32);
				let t30: R<1> = R([x4[0]]);
				let t31 = t29 + cat_w(t30, Z1);
				let t32 = lda_u8(t31, t26);
				let t33 = splat(125i32 as u32);
				let t34: R<1> = R([vcneq_u32(t32[0], t33[0])]);
				t27 = R([vbslq_u32(t26[0], t34[0], t27[0])]);
			}
			t16 = R([vandq_u32(t16[0], t27[0])]);
			if !any(&t16) { break; }
			let t35: R<1> = R([vandq_u32(t16[0], live[0])]);
			let t36 = x4;
			x4 = R([vsubq_u32(x4[0], t35[0])]);
		}
		let t37 = ix_on(t13, t0);
		let t38 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t37, 32);
		let t39: R<1> = R([vcltq_u32(x4[0], t38[0])]);
		let mut t40 = Z1;
		let t41: R<1> = R([vandq_u32(t13[0], t39[0])]);
		let t42: R<1> = R([vbicq_u32(t13[0], t39[0])]);
		{
			let t43: R<1> = R([vaddq_u32(x4[0], t14[0])]);
			t40 = R([vbslq_u32(t41[0], t43[0], t40[0])]);
		}
		{
			t40 = R([vbslq_u32(t42[0], x4[0], t40[0])]);
		}
		x5 = R([vbslq_u32(t13[0], t40[0], x5[0])]);
	}
	let t44: R<1> = R([vbicq_u32(live[0], t5[0])]);
	if any(&t44) {
		x3 = R([vbslq_u32(t44[0], x2[0], x3[0])]);
		let t45 = ix_on(t44, t0);
		let t46 = ld_u64(x0b as *const u8, t45, 32);
		let t47 = ix_on(t44, t0);
		let t48 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t47, 32);
		let t49: R<1>;
		let t50 = bits(&t44);
		if t50.count_ones() <= 2 {
			let t51 = core::mem::transmute::<R<2>, [u32; 32]>(t46);
			let t52 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let t53 = core::mem::transmute::<R<1>, [u32; 16]>(t48);
			let mut t54 = [0u32; 16];
			let mut t55 = t50;
			while t55 != 0 {
				let j = t55.trailing_zeros() as usize;
				t55 &= t55 - 1;
				let t56 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), ((t51[16 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, t52[j], t53[j], 4u32);
				t54[j] = t56;
			}
			t49 = core::mem::transmute::<[u32; 16], R<1>>(t54);
		} else {
			t49 = i10dfb54ebaf6a1b2(l, lid0, t44, t46, x2, t48, 4u32);
		}
		x5 = R([vbslq_u32(t44[0], t49[0], x5[0])]);
		x4 = R([vbslq_u32(t44[0], t49[0], x4[0])]);
		let t57 = splat(4294967295u32);
		let t58: R<1> = R([vceqq_u32(x4[0], t57[0])]);
		let t59: R<1> = R([vandq_u32(t44[0], t58[0])]);
		{
			res = R([vbslq_u32(t59[0], t57[0], res[0])]);
			live = R([vbicq_u32(live[0], t59[0])]);
		}
	}
	if any(&live) {
		let t60 = ix_on(live, t0);
		let t61 = ld_u64(x0b as *const u8, t60, 32);
		let t62: R<1>;
		let t63 = bits(&live);
		if t63.count_ones() <= 2 {
			let t64 = core::mem::transmute::<R<2>, [u32; 32]>(t61);
			let t65 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let t66 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t67 = [0u32; 16];
			let mut t68 = t63;
			while t68 != 0 {
				let j = t68.trailing_zeros() as usize;
				t68 &= t68 - 1;
				let t69 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t64[16 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t65[j], t66[j]);
				t67[j] = t69;
			}
			t62 = core::mem::transmute::<[u32; 16], R<1>>(t67);
		} else {
			t62 = ibf118471dbc77c47(l, lid0, live, t61, x3, x4);
		}
		x6 = t62;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x5[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t70 = splat(4294967295u32);
		let t71: R<1> = R([vceqq_u32(x6[0], t70[0])]);
		let t72: R<1> = R([vandq_u32(live[0], t71[0])]);
		{
			res = R([vbslq_u32(t72[0], t70[0], res[0])]);
			live = R([vbicq_u32(live[0], t72[0])]);
		}
		if any(&live) {
			let t73 = splat(55296u32);
			let t74: R<1> = R([vcgeq_u32(x6[0], t73[0])]);
			let t75 = splat(56320u32);
			let t76: R<1> = R([vcltq_u32(x6[0], t75[0])]);
			let t77: R<1> = R([vandq_u32(t74[0], t76[0])]);
			let t78: R<1> = R([vandq_u32(live[0], t77[0])]);
			let mut t79: R<1> = t77;
			if any(&t78) {
				let t80 = splat(1u32);
				let t81: R<1> = R([vaddq_u32(x5[0], t80[0])]);
				let t82 = ix_on(t78, t0);
				let t83 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t82, 32);
				let t84: R<1> = R([vcltq_u32(t81[0], t83[0])]);
				t79 = R([vbslq_u32(t78[0], t84[0], t79[0])]);
			}
			let t85: R<1> = R([vandq_u32(live[0], t79[0])]);
			let mut t86: R<1> = t79;
			if any(&t85) {
				let t87 = ix_on(t85, t0);
				let t88 = ld_u64(x0b as *const u8, t87, 32);
				let t89: R<1> = R([x5[0]]);
				let t90 = t88 + cat_w(t89, Z1);
				let t91 = lda_u8(t90, t85);
				let t92 = splat(92i32 as u32);
				let t93: R<1> = R([vceqq_u32(t91[0], t92[0])]);
				t86 = R([vbslq_u32(t85[0], t93[0], t86[0])]);
			}
			let t94: R<1> = R([vandq_u32(live[0], t86[0])]);
			let mut t95: R<1> = t86;
			if any(&t94) {
				let t96 = ix_on(t94, t0);
				let t97 = ld_u64(x0b as *const u8, t96, 32);
				let t98 = splat(1u32);
				let t99: R<1> = R([vaddq_u32(x5[0], t98[0])]);
				let t100: R<1> = R([t99[0]]);
				let t101 = t97 + cat_w(t100, Z1);
				let t102 = lda_u8(t101, t94);
				let t103 = splat(117i32 as u32);
				let t104: R<1> = R([vceqq_u32(t102[0], t103[0])]);
				t95 = R([vbslq_u32(t94[0], t104[0], t95[0])]);
			}
			let t105: R<1> = R([vandq_u32(live[0], t95[0])]);
			if any(&t105) {
				let t106 = ix_on(t105, t0);
				let t107 = ld_u64(x0b as *const u8, t106, 32);
				let t108 = splat(2u32);
				let t109: R<1> = R([vaddq_u32(x5[0], t108[0])]);
				let t110 = ix_on(t105, t0);
				let t111 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t110, 32);
				let t112: R<1>;
				let t113 = bits(&t105);
				if t113.count_ones() <= 2 {
					let t114 = core::mem::transmute::<R<2>, [u32; 32]>(t107);
					let t115 = core::mem::transmute::<R<1>, [u32; 16]>(t109);
					let t116 = core::mem::transmute::<R<1>, [u32; 16]>(t111);
					let mut t117 = [0u32; 16];
					let mut t118 = t113;
					while t118 != 0 {
						let j = t118.trailing_zeros() as usize;
						t118 &= t118 - 1;
						let t119 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), ((t114[16 + j] as u64) << 32 | t114[j] as u64) as usize as *const u8, t115[j], t116[j], 4u32);
						t117[j] = t119;
					}
					t112 = core::mem::transmute::<[u32; 16], R<1>>(t117);
				} else {
					t112 = i10dfb54ebaf6a1b2(l, lid0, t105, t107, t109, t111, 4u32);
				}
				x7 = t112;
				let t120: R<1> = R([vceqq_u32(x7[0], t70[0])]);
				let mut t121 = Z1;
				let t122: R<1> = R([vandq_u32(t105[0], t120[0])]);
				let t123: R<1> = R([vbicq_u32(t105[0], t120[0])]);
				{
					t121 = R([vbslq_u32(t122[0], t70[0], t121[0])]);
				}
				if any(&t123) {
					let t124 = ix_on(t123, t0);
					let t125 = ld_u64(x0b as *const u8, t124, 32);
					let t126: R<1> = R([vaddq_u32(x5[0], t108[0])]);
					let t127: R<1>;
					let t128 = bits(&t123);
					if t128.count_ones() <= 2 {
						let t129 = core::mem::transmute::<R<2>, [u32; 32]>(t125);
						let t130 = core::mem::transmute::<R<1>, [u32; 16]>(t126);
						let t131 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
						let mut t132 = [0u32; 16];
						let mut t133 = t128;
						while t133 != 0 {
							let j = t133.trailing_zeros() as usize;
							t133 &= t133 - 1;
							let t134 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t129[16 + j] as u64) << 32 | t129[j] as u64) as usize as *const u8, t130[j], t131[j]);
							t132[j] = t134;
						}
						t127 = core::mem::transmute::<[u32; 16], R<1>>(t132);
					} else {
						t127 = ibf118471dbc77c47(l, lid0, t123, t125, t126, x7);
					}
					t121 = R([vbslq_u32(t123[0], t127[0], t121[0])]);
				}
				x8 = t121;
				let t135: R<1> = R([vcgeq_u32(x8[0], t75[0])]);
				let t136 = splat(57344u32);
				let t137: R<1> = R([vcltq_u32(x8[0], t136[0])]);
				let t138: R<1> = R([vandq_u32(t135[0], t137[0])]);
				let t139: R<1> = R([vandq_u32(t105[0], t138[0])]);
				if any(&t139) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t139[0], x7[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
					let t140: R<1> = R([vsubq_u32(x6[0], t73[0])]);
					let t141: R<1> = R([vshlq_u32(t140[0], vdupq_n_s32((10u32 & 31) as i32))]);
					let t142 = splat(65536u32);
					let t143: R<1> = R([vaddq_u32(t142[0], t141[0])]);
					let t144: R<1> = R([vsubq_u32(x8[0], t75[0])]);
					let t145: R<1> = R([vaddq_u32(t143[0], t144[0])]);
					res = R([vbslq_u32(t139[0], t145[0], res[0])]);
					live = R([vbicq_u32(live[0], t139[0])]);
				}
			}
			if any(&live) {
				let t146: R<1>;
				let t147 = bits(&live);
				if t147.count_ones() <= 2 {
					let t148 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
					let mut t149 = [0u32; 16];
					let mut t150 = t147;
					while t150 != 0 {
						let j = t150.trailing_zeros() as usize;
						t150 &= t150 - 1;
						let t151 = i79dee5d0bcb56b80(l, lid0, splat(u32::MAX), t148[j]);
						t149[j] = if t151 { u32::MAX } else { 0 };
					}
					t146 = core::mem::transmute::<[u32; 16], R<1>>(t149);
				} else {
					t146 = i917c19a67cad7346(l, lid0, live, x6);
				}
				let mut t152 = Z1;
				let t153: R<1> = R([vandq_u32(live[0], t146[0])]);
				let t154: R<1> = R([vbicq_u32(live[0], t146[0])]);
				{
					t152 = R([vbslq_u32(t153[0], x6[0], t152[0])]);
				}
				{
					t152 = R([vbslq_u32(t154[0], t70[0], t152[0])]);
				}
				res = R([vbslq_u32(live[0], t152[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `wave_filter_write_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia3b2d0e72a7b9b2b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x13, mut x15, mut x17, mut x19, mut x20, mut x21, mut x22, mut x23] = [Z1; 8];
	let mut x18 = Z2;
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = splat64(x12 as usize as u64);
		let t12 = splat(3u32);
		let t13 = i5eb6b67aede8ef98(l, lid0, live, t11, t0, t12);
		let t14 = ix_on(live, t13);
		x13 = ld_u32(x12 as *const u8, t14, 1);
		x14 = (arg2 as *const u32).read_unaligned();
		let t15: R<1> = R([vshlq_u32(x13[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
		let t16 = splat(5u32);
		let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
		{
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		if any(&live) {
			let t19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = if080c8f993050596(l, lid0, live, x11, t19, x12, x10, x14, 5u32);
			let t20 = splat(4294967295u32);
			let t21: R<1> = R([vceqq_u32(x15[0], t20[0])]);
			let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
			{
				live = R([vbicq_u32(live[0], t22[0])]);
			}
			if any(&live) {
				let t23 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(18u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t26 = ie9b6294900e29a40(l, lid0, live, arg1, t23, t24, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned(), t25);
				x17 = i87a738be9cda9282(l, lid0, live, x11, x12, x10, x14);
				let mut t27 = Z2;
				let t28: R<1> = R([vandq_u32(live[0], x17[0])]);
				let t29: R<1> = R([vbicq_u32(live[0], x17[0])]);
				if any(&t28) {
					let t30: R<2>;
					let t31 = bits(&t28);
					if t31.count_ones() <= 2 {
						let mut t32 = [0u32; 32];
						let mut t33 = t31;
						while t33 != 0 {
							let j = t33.trailing_zeros() as usize;
							t33 &= t33 - 1;
							let t34 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t35: u64 = t34 as usize as u64;
							t32[j] = t35 as u32;
							t32[16 + j] = (t35 >> 32) as u32;
						}
						t30 = core::mem::transmute::<[u32; 32], R<2>>(t32);
					} else {
						let t36 = i23fa898e87babca6(l, lid0, t28, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t30 = splat64(t36 as usize as u64);
					}
					t27 = R(core::array::from_fn(|r| vbslq_u32(t28[0], t30[r], t27[r])));
				}
				if any(&t29) {
					let t37: R<2>;
					let t38 = bits(&t29);
					if t38.count_ones() <= 2 {
						let mut t39 = [0u32; 32];
						let mut t40 = t38;
						while t40 != 0 {
							let j = t40.trailing_zeros() as usize;
							t40 &= t40 - 1;
							let t41 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t42: u64 = t41 as usize as u64;
							t39[j] = t42 as u32;
							t39[16 + j] = (t42 >> 32) as u32;
						}
						t37 = core::mem::transmute::<[u32; 32], R<2>>(t39);
					} else {
						let t43 = i23fa898e87babca6(l, lid0, t29, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t37 = splat64(t43 as usize as u64);
					}
					t27 = R(core::array::from_fn(|r| vbslq_u32(t29[0], t37[r], t27[r])));
				}
				x18 = t27;
				let t44 = addrs_w(x18, live);
				let t45 = splat(268435455u32);
				x19 = R([vandq_u32(x13[0], t45[0])]);
				let t46 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t47 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t48 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t49 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				x20 = ia0fd505886845a12(l, lid0, live, arg0, x11, t46, t47, t48, t49, t26.as_ptr(), x12, x10, x15, 5u32);
				let t50 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t51 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t52 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t53 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				x21 = i71a7e0b8ca97c7c2(l, lid0, live, arg0, x11, t50, t51, t52, t53, t26.as_ptr(), x12, x10, x15, 5u32, x18, x19);
				x22 = R([vaddq_u32(x19[0], x21[0])]);
				let mut t54 = live;
				loop {
					let t55: R<1> = R([vaddq_u32(x19[0], x20[0])]);
					let t56: R<1> = R([vcltq_u32(x22[0], t55[0])]);
					t54 = R([vandq_u32(t54[0], t56[0])]);
					if !any(&t54) { break; }
					let t57 = bits(&t54);
					if t57.count_ones() <= 2 {
						let t58 = core::mem::transmute::<R<2>, [u32; 32]>(x18);
						let t59 = core::mem::transmute::<R<1>, [u32; 16]>(x22);
						let mut t60 = t57;
						while t60 != 0 {
							let j = t60.trailing_zeros() as usize;
							t60 &= t60 - 1;
							ia4d682d569154817(l, lid0, splat(u32::MAX), ((t58[16 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, t59[j]);
						}
					} else {
						i5ac83b123c673d8f(l, lid0, t54, x18, x22);
					}
					let t61: R<1> = R([vandq_u32(t54[0], live[0])]);
					let t62 = splat(1u32);
					let t63: R<1> = R([vaddq_u32(x22[0], t62[0])]);
					let t64 = x22;
					x22 = t63;
				}
				let mut t65: bool = 5u32 == 1u32;
				if !t65 {
					t65 = 5u32 == 2u32;
				}
				let t66: R<1> = R([vmvnq_u32(x17[0])]);
				let t67: R<1> = R([vandq_u32(vdupq_n_u32(if t65 { u32::MAX } else { 0 }), t66[0])]);
				let t68 = Z1;
				let t69: R<1> = R([vcneq_u32(x21[0], t68[0])]);
				let t70: R<1> = R([vandq_u32(t67[0], t69[0])]);
				let t71: R<1> = R([vandq_u32(live[0], t70[0])]);
				{
					let t72: R<2>;
					let t73 = bits(&t71);
					if t73.count_ones() <= 2 {
						let mut t74 = [0u32; 32];
						let mut t75 = t73;
						while t75 != 0 {
							let j = t75.trailing_zeros() as usize;
							t75 &= t75 - 1;
							let t76 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t77: u64 = t76 as usize as u64;
							t74[j] = t77 as u32;
							t74[16 + j] = (t77 >> 32) as u32;
						}
						t72 = core::mem::transmute::<[u32; 32], R<2>>(t74);
					} else {
						let t78 = i23fa898e87babca6(l, lid0, t71, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t72 = splat64(t78 as usize as u64);
					}
					i67e7875b22669271(l, lid0, t71, t72, 328u32, x21);
				}
				let mut t79: bool = 5u32 == 1u32;
				if !t79 {
					t79 = 5u32 == 2u32;
				}
				let t80: R<1> = R([vmvnq_u32(x17[0])]);
				let t81: R<1> = R([vandq_u32(vdupq_n_u32(if t79 { u32::MAX } else { 0 }), t80[0])]);
				let t82: R<1> = R([vcneq_u32(x21[0], t68[0])]);
				let t83: R<1> = R([vandq_u32(t81[0], t82[0])]);
				let t84: R<1> = R([vandq_u32(live[0], t83[0])]);
				let mut t85: R<1> = t83;
				if any(&t84) {
					let t86: R<1>;
					let t87 = bits(&t84);
					if t87.count_ones() <= 2 {
						let t88 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
						let mut t89 = [0u32; 16];
						let mut t90 = t87;
						while t90 != 0 {
							let j = t90.trailing_zeros() as usize;
							t90 &= t90 - 1;
							let t91 = ice186aa41091bec4(l, lid0, splat(u32::MAX), x11, t88[j]);
							t89[j] = if t91 { u32::MAX } else { 0 };
						}
						t86 = core::mem::transmute::<[u32; 16], R<1>>(t89);
					} else {
						t86 = if83438c425ead4a2(l, lid0, t84, x11, x15);
					}
					t85 = R([vbslq_u32(t84[0], t86[0], t85[0])]);
				}
				let t92: R<1> = R([vandq_u32(live[0], t85[0])]);
				{
					let t93: R<2>;
					let t94 = bits(&t92);
					if t94.count_ones() <= 2 {
						let mut t95 = [0u32; 32];
						let mut t96 = t94;
						while t96 != 0 {
							let j = t96.trailing_zeros() as usize;
							t96 &= t96 - 1;
							let t97 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t98: u64 = t97 as usize as u64;
							t95[j] = t98 as u32;
							t95[16 + j] = (t98 >> 32) as u32;
						}
						t93 = core::mem::transmute::<[u32; 32], R<2>>(t95);
					} else {
						let t99 = i23fa898e87babca6(l, lid0, t92, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t93 = splat64(t99 as usize as u64);
					}
					i67e7875b22669271(l, lid0, t92, t93, 376u32, x21);
				}
				let t100: R<1> = R([vmvnq_u32(x17[0])]);
				let t101: R<1> = R([vandq_u32(vdupq_n_u32(if 5u32 == 2u32 { u32::MAX } else { 0 }), t100[0])]);
				let mut t102 = Z1;
				let t103: R<1> = R([vandq_u32(live[0], t101[0])]);
				let t104: R<1> = R([vbicq_u32(live[0], t101[0])]);
				if any(&t103) {
					let t105: R<2>;
					let t106 = bits(&t103);
					if t106.count_ones() <= 2 {
						let mut t107 = [0u32; 32];
						let mut t108 = t106;
						while t108 != 0 {
							let j = t108.trailing_zeros() as usize;
							t108 &= t108 - 1;
							let t109 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t110: u64 = t109 as usize as u64;
							t107[j] = t110 as u32;
							t107[16 + j] = (t110 >> 32) as u32;
						}
						t105 = core::mem::transmute::<[u32; 32], R<2>>(t107);
					} else {
						let t111 = i23fa898e87babca6(l, lid0, t103, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t105 = splat64(t111 as usize as u64);
					}
					let t112 = ie80d95f4b0583146(l, lid0, t103, arg0, x11, t105, t26.as_ptr(), x12, x10, x15);
					t102 = R([vbslq_u32(t103[0], t112[0], t102[0])]);
				}
				{
					t102 = R([vbslq_u32(t104[0], t68[0], t102[0])]);
				}
				x23 = t102;
				let t113: R<1> = R([vcneq_u32(x23[0], t68[0])]);
				let t114: R<1> = R([vandq_u32(live[0], t113[0])]);
				{
					let t115: R<2>;
					let t116 = bits(&t114);
					if t116.count_ones() <= 2 {
						let mut t117 = [0u32; 32];
						let mut t118 = t116;
						while t118 != 0 {
							let j = t118.trailing_zeros() as usize;
							t118 &= t118 - 1;
							let t119 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t120: u64 = t119 as usize as u64;
							t117[j] = t120 as u32;
							t117[16 + j] = (t120 >> 32) as u32;
						}
						t115 = core::mem::transmute::<[u32; 32], R<2>>(t117);
					} else {
						let t121 = i23fa898e87babca6(l, lid0, t114, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t115 = splat64(t121 as usize as u64);
					}
					i67e7875b22669271(l, lid0, t114, t115, 336u32, x23);
				}
			}
		}
	}
}

/// `state_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia3d6e9f8a3a38fb6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x1[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		let t5 = Z1;
		t2 = R([vbslq_u32(t3[0], t5[0], t2[0])]);
	}
	if any(&t4) {
		let t6 = ibd24a4e49c91b470(l, lid0, t4, x0, x1);
		let t7 = iota(0u32);
		let t8 = ix_on(t4, t7);
		let t9 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t8, 80);
		t2 = R([vbslq_u32(t4[0], t9[0], t2[0])]);
	}
	res = t2;
	return res;
}

/// `consolidate_xpasses_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4022c08b8617b37(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ie2f9603e21f5946c(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie2f9603e21f5946c(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wave_head_header_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4360e3f4d00b0d2(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `clif_rows_len`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia453644f7f2680f4(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) -> R<1> {
	let mut x2: u32 = 0;
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = 0u32;
	x2 = x1;
	let t0 = x0 + splat64(x2 as u64);
	x3 = lda_u32(t0, live);
	res = x3;
	return res;
}

/// `rr_field`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia45a258e9a0bef35(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i5b3cdf1b7f03a38b(l, lid0, live, x0, x1);
	let t1 = splat(!2147483648u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	res = R([vshlq_u32(t2[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	return res;
}

/// `wv_index`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia46e7fd041c8b358(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x4 = Z1;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = splat64(0i64 as u64);
	x4 = i270dee02b6e87822(l, lid0, live, x0, x1);
	let mut t0 = live;
	let mut t1 = Z1;
	loop {
		let t2 = splat(4294967295u32);
		let t3: R<1> = R([vcneq_u32(x4[0], t2[0])]);
		t0 = R([vandq_u32(vbicq_u32(t0[0], t1[0]), t3[0])]);
		if !any(&t0) { break; }
		let t4: R<1> = R([vceqq_u32(x4[0], x2[0])]);
		let t5: R<1> = R([vandq_u32(t0[0], t4[0])]);
		if any(&t5) {
			t1 = R([vorrq_u32(t1[0], t5[0])]);
		}
		let t6: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t1[0])]);
		if any(&t6) {
			let t7: R<1>;
			let t8 = bits(&t6);
			if t8.count_ones() <= 2 {
				let t9 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let mut t11 = [0u32; 16];
				let mut t12 = t8;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					let t13 = i37b98ec467f6fefb(l, lid0, splat(u32::MAX), ((t9[16 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
					t11[j] = vgetq_lane_u32::<0>(t13[0]);
				}
				t7 = core::mem::transmute::<[u32; 16], R<1>>(t11);
			} else {
				t7 = i51349644ca46459e(l, lid0, t6, x0, x4);
			}
			let t14: R<1> = R([vandq_u32(t6[0], t7[0])]);
			{
				let t15 = x3 + splat64(1i64 as u64);
				let t16 = x3;
				x3 = R(core::array::from_fn(|r| vbslq_u32(t14[0], t15[r], x3[r])));
			}
		}
		let t17: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t1[0])]);
		let t18: R<1>;
		let t19 = bits(&t17);
		if t19.count_ones() <= 2 {
			let t20 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t21 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t23 = [0u32; 16];
			let mut t24 = t19;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = i3f69060f908daa37(l, lid0, splat(u32::MAX), ((t20[16 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, t21[j], t22[j]);
				t23[j] = vgetq_lane_u32::<0>(t25[0]);
			}
			t18 = core::mem::transmute::<[u32; 16], R<1>>(t23);
		} else {
			t18 = i4cd3f952feb2586f(l, lid0, t17, x0, x1, x4);
		}
		x4 = t18;
	}
	res = x3;
	return res;
}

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

/// `k0_atom`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4f2afcd1209078a(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>, x4: R<2>, x5: R<1>, x6: &mut R<1>) -> R<1> {
	let [mut x8, mut x9] = [Z1; 2];
	let mut x7 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		x8 = i6194ff9173253194(l, lid0, t0, x0b, x0i, x5, &mut x7, &mut (*x6));
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x8[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(t0[0], t2[0])]);
		{
			res = R([vbslq_u32(t3[0], x8[0], res[0])]);
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		t0 = R([vandq_u32(t0[0], live[0])]);
		if any(&t0) {
			let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			t0 = R([vandq_u32(t0[0], t4[0])]);
		}
		if !any(&t0) { break; }
	}
	if any(&live) {
		let t5 = iota(x0i);
		let t6 = ix_on(live, t5);
		let t7 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t6, 272);
		let t8 = sx64(x3);
		let t9 = cat_w(lo(x2), Z1);
		let t10 = splat64(((-1i32) as i64) as u64);
		ie111cecce1a06da3(l, lid0, live, x1b, x1i, 1u32, t7, t9, t8, t10, x4, x7);
		let t11: R<1>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
			let mut t14 = [0u32; 16];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = icf57b15e9e57f911(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(272)), t13[j], 30u32);
				t14[j] = vgetq_lane_u32::<0>(t16[0]);
			}
			t11 = core::mem::transmute::<[u32; 16], R<1>>(t14);
		} else {
			let t17: R<1> = R([vmulq_u32(t5[0], vdupq_n_u32(272))]);
			let t18: R<1> = R([vmulhiq_u32(t5[0], vdupq_n_u32(272))]);
			let t19 = cat_w(lo(t17), lo(t18));
			let t20 = splat64(x0b as usize as u64) + t19;
			let t21 = cat_w(lo(t20), hi(t20));
			t11 = i407712e04a9c783a(l, lid0, live, t21, x5, 30u32);
		}
		x9 = t11;
		let t22 = splat(4294967295u32);
		let t23: R<1> = R([vceqq_u32(x9[0], t22[0])]);
		let mut t24 = Z1;
		let t25: R<1> = R([vandq_u32(live[0], t23[0])]);
		let t26: R<1> = R([vbicq_u32(live[0], t23[0])]);
		{
			t24 = R([vbslq_u32(t25[0], t22[0], t24[0])]);
		}
		if any(&t26) {
			let t27 = ifd33ec7eada374e1(l, lid0, t26, x0b, x0i, x1b, x1i, x2, x3, x9, &mut (*x6));
			t24 = R([vbslq_u32(t26[0], t27[0], t24[0])]);
		}
		res = R([vbslq_u32(live[0], t24[0], res[0])]);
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

/// `po_estimate`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia632bb1be4acebb6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>, x4: R<1>, x5: R<2>, x6: &mut R<1>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x18: [R<2>; 3] = [Z2; 3];
	let mut x20: [R<2>; 3] = [Z2; 3];
	let mut x12: u32 = 0;
	let mut x19: u32 = 0;
	let [mut x7, mut x10, mut x11, mut x14, mut x17] = [Z1; 5];
	let [mut x8, mut x9, mut x13, mut x15, mut x16, mut x21] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x7 = iaaf37e9fb59020a7(l, lid0, live, x0, x1b, x1i, x2);
	let t0 = splat(3u32);
	(*(core::ptr::addr_of_mut!(*x6) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t0[0], (*(core::ptr::addr_of_mut!(*x6) as *mut [R<1>; 1]))[0].0[0])]);
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(x4[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let t4: R<2>;
		let t5 = bits(&t3);
		if t5.count_ones() <= 2 {
			let t6 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
			let mut t7 = [0u32; 32];
			let mut t8 = t5;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t6[16 + j] as u64) << 32 | t6[j] as u64, 65536u64);
				let t10: u64 = t9;
				t7[j] = t10 as u32;
				t7[16 + j] = (t10 >> 32) as u32;
			}
			t4 = core::mem::transmute::<[u32; 32], R<2>>(t7);
		} else {
			let t11 = splat64(65536u64);
			t4 = i10d091c8a05d7d02(l, lid0, t3, x5, t11);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t3[0], t4[r], res[r])));
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		x8 = splat64(0u64);
		x10 = t1;
		let t12 = splat(4294967295u32);
		x11 = t12;
		x12 = 0u32;
		let mut t13 = live;
		loop {
			let t14 = splat(x12);
			let t15: R<1> = R([vcltq_u32(t14[0], x7[0])]);
			let t16 = splat(if x12 < 16u32 { u32::MAX } else { 0 });
			let t17: R<1> = R([vandq_u32(t15[0], t16[0])]);
			t13 = R([vandq_u32(t13[0], t17[0])]);
			if !any(&t13) { break; }
			let mut t18 = Z1;
			let t19: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((x12 & 31) as i32)))]);
			let t20 = splat(1u32);
			let t21: R<1> = R([vandq_u32(t19[0], t20[0])]);
			let t22: R<1> = R([vceqq_u32(t21[0], t1[0])]);
			let t23: R<1> = R([vandq_u32(t13[0], t22[0])]);
			if any(&t23) {
				t18 = R([vorrq_u32(t18[0], t23[0])]);
			}
			let t24: R<1> = R([vbicq_u32(vandq_u32(t13[0], live[0]), t18[0])]);
			if any(&t24) {
				x14 = ieaef541e9b24163f(l, lid0, t24, x0, x1b, x1i, x2, x12, &mut x13);
				ic665a6575418501c(l, lid0, t24, a0, x3, x12, &mut x18);
				let t25 = splat(4u32);
				let t26: R<1> = R([vceqq_u32(x14[0], t25[0])]);
				let t27 = splat(5u32);
				let t28: R<1> = R([vceqq_u32(x14[0], t27[0])]);
				let t29: R<1> = R([vorrq_u32(t26[0], t28[0])]);
				let t30: R<1> = R([vandq_u32(t24[0], t29[0])]);
				let mut t31: R<1> = t29;
				if any(&t30) {
					let t32 = i024ba36ed90663af(l, lid0, t30, a0, x3, x12, x13, &mut x15);
					t31 = R([vbslq_u32(t30[0], t32[0], t31[0])]);
				}
				let t33: R<1> = R([vandq_u32(t24[0], t31[0])]);
				{
					let t34: R<2>;
					let t35 = bits(&t33);
					if t35.count_ones() <= 2 {
						let t36 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
						let mut t37 = [0u32; 32];
						let mut t38 = t35;
						while t38 != 0 {
							let j = t38.trailing_zeros() as usize;
							t38 &= t38 - 1;
							let t39 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t36[16 + j] as u64) << 32 | t36[j] as u64, 65536u64);
							let t40: u64 = t39;
							t37[j] = t40 as u32;
							t37[16 + j] = (t40 >> 32) as u32;
						}
						t34 = core::mem::transmute::<[u32; 32], R<2>>(t37);
					} else {
						let t41 = splat64(65536u64);
						t34 = i10d091c8a05d7d02(l, lid0, t33, x15, t41);
					}
					x16 = R(core::array::from_fn(|r| vbslq_u32(t33[0], t34[r], x16[r])));
					x17 = R([vbslq_u32(t33[0], t20[0], x17[0])]);
				}
				let t42: R<1> = R([vbicq_u32(t24[0], t31[0])]);
				{
					let t43 = eq64(x18[0], splat64(0u64));
					let t44: R<1> = R([vandq_u32(t42[0], t43[0])]);
					{
						let t45: R<2>;
						let t46 = bits(&t44);
						if t46.count_ones() <= 2 {
							let t47 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
							let mut t48 = [0u32; 32];
							let mut t49 = t46;
							while t49 != 0 {
								let j = t49.trailing_zeros() as usize;
								t49 &= t49 - 1;
								let t50 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t47[16 + j] as u64) << 32 | t47[j] as u64, 65536u64);
								let t51: u64 = t50;
								t48[j] = t51 as u32;
								t48[16 + j] = (t51 >> 32) as u32;
							}
							t45 = core::mem::transmute::<[u32; 32], R<2>>(t48);
						} else {
							let t52 = splat64(65536u64);
							t45 = i10d091c8a05d7d02(l, lid0, t44, x5, t52);
						}
						x16 = R(core::array::from_fn(|r| vbslq_u32(t44[0], t45[r], x16[r])));
						x17 = R([vbslq_u32(t44[0], t25[0], x17[0])]);
					}
					let t53: R<1> = R([vbicq_u32(t42[0], t43[0])]);
					{
						let t54: R<2>;
						let t55 = bits(&t53);
						if t55.count_ones() <= 2 {
							let t56 = core::mem::transmute::<R<2>, [u32; 32]>(x18[2]);
							let mut t57 = [0u32; 32];
							let mut t58 = t55;
							while t58 != 0 {
								let j = t58.trailing_zeros() as usize;
								t58 &= t58 - 1;
								let t59 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t56[16 + j] as u64) << 32 | t56[j] as u64, 65536u64);
								let t60: u64 = t59;
								t57[j] = t60 as u32;
								t57[16 + j] = (t60 >> 32) as u32;
							}
							t54 = core::mem::transmute::<[u32; 32], R<2>>(t57);
						} else {
							let t61 = splat64(65536u64);
							t54 = i10d091c8a05d7d02(l, lid0, t53, x18[2], t61);
						}
						let (mut t62xl, mut t62xh, mut t62yl, mut t62yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
						vst1q_u32(t62xl.as_mut_ptr().add(0), t54[0]); vst1q_u32(t62xh.as_mut_ptr().add(0), t54[1]); vst1q_u32(t62yl.as_mut_ptr().add(0), x18[0][0]); vst1q_u32(t62yh.as_mut_ptr().add(0), x18[0][1]);
						for j in 0..16 { let q = (((t62xh[j] as u64) << 32 | t62xl[j] as u64) as u64).checked_div(((t62yh[j] as u64) << 32 | t62yl[j] as u64) as u64).unwrap_or(0) as u64; t62xl[j] = q as u32; t62xh[j] = (q >> 32) as u32; }
						let t63: R<1> = R([vld1q_u32(t62xl.as_ptr().add(0))]);
						let t64: R<1> = R([vld1q_u32(t62xh.as_ptr().add(0))]);
						let t65 = cat_w(t63, t64);
						x16 = R(core::array::from_fn(|r| vbslq_u32(t53[0], t65[r], x16[r])));
						let t66 = splat(2u32);
						x17 = R([vbslq_u32(t53[0], t66[0], x17[0])]);
					}
				}
				let t67: R<1> = R([vceqq_u32(x11[0], t12[0])]);
				let t68 = lt64(x16, x8);
				let t69: R<1> = R([vorrq_u32(t67[0], t68[0])]);
				let t70: R<1> = R([vandq_u32(t24[0], t69[0])]);
				{
					x8 = R(core::array::from_fn(|r| vbslq_u32(t70[0], x16[r], x8[r])));
					x10 = R([vbslq_u32(t70[0], x17[0], x10[0])]);
					let t71 = splat(x12);
					x11 = R([vbslq_u32(t70[0], t71[0], x11[0])]);
				}
			}
			let t72: R<1> = R([vandq_u32(t13[0], live[0])]);
			let t73 = x12;
			x12 = x12.wrapping_add(1u32);
		}
		x9 = x8;
		(*(core::ptr::addr_of_mut!(*x6) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x10[0], (*(core::ptr::addr_of_mut!(*x6) as *mut [R<1>; 1]))[0].0[0])]);
		x19 = 0u32;
		let mut t74 = live;
		loop {
			let t75 = splat(x19);
			let t76: R<1> = R([vcltq_u32(t75[0], x7[0])]);
			let t77 = splat(if x19 < 16u32 { u32::MAX } else { 0 });
			let t78: R<1> = R([vandq_u32(t76[0], t77[0])]);
			t74 = R([vandq_u32(t74[0], t78[0])]);
			if !any(&t74) { break; }
			let mut t79 = Z1;
			let t80: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((x19 & 31) as i32)))]);
			let t81 = splat(1u32);
			let t82: R<1> = R([vandq_u32(t80[0], t81[0])]);
			let t83: R<1> = R([vceqq_u32(t82[0], t1[0])]);
			let t84 = splat(x19);
			let t85: R<1> = R([vceqq_u32(t84[0], x11[0])]);
			let t86: R<1> = R([vorrq_u32(t83[0], t85[0])]);
			let t87: R<1> = R([vandq_u32(t74[0], t86[0])]);
			if any(&t87) {
				t79 = R([vorrq_u32(t79[0], t87[0])]);
			}
			let t88: R<1> = R([vbicq_u32(vandq_u32(t74[0], live[0]), t79[0])]);
			if any(&t88) {
				ic665a6575418501c(l, lid0, t88, a0, x3, x19, &mut x20);
				x21 = x20[1];
				let t89 = lt64(splat64(1u64), x21);
				let mut t90 = Z2;
				let t91: R<1> = R([vandq_u32(t88[0], t89[0])]);
				let t92: R<1> = R([vbicq_u32(t88[0], t89[0])]);
				{
					t90 = R(core::array::from_fn(|r| vbslq_u32(t91[0], x21[r], t90[r])));
				}
				{
					let t93 = splat64(1u64);
					t90 = R(core::array::from_fn(|r| vbslq_u32(t92[0], t93[r], t90[r])));
				}
				let (mut t94xl, mut t94xh, mut t94yl, mut t94yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
				vst1q_u32(t94xl.as_mut_ptr().add(0), x9[0]); vst1q_u32(t94xh.as_mut_ptr().add(0), x9[1]); vst1q_u32(t94yl.as_mut_ptr().add(0), t90[0]); vst1q_u32(t94yh.as_mut_ptr().add(0), t90[1]);
				for j in 0..16 { let q = (((t94xh[j] as u64) << 32 | t94xl[j] as u64) as u64).checked_div(((t94yh[j] as u64) << 32 | t94yl[j] as u64) as u64).unwrap_or(0) as u64; t94xl[j] = q as u32; t94xh[j] = (q >> 32) as u32; }
				let t95: R<1> = R([vld1q_u32(t94xl.as_ptr().add(0))]);
				let t96: R<1> = R([vld1q_u32(t94xh.as_ptr().add(0))]);
				let t97 = cat_w(t95, t96);
				x9 = R(core::array::from_fn(|r| vbslq_u32(t88[0], t97[r], x9[r])));
			}
			let t98: R<1> = R([vandq_u32(t74[0], live[0])]);
			let t99 = x19;
			x19 = x19.wrapping_add(1u32);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], x9[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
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

/// `clif_f16_ld`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia675ffb6a2305f66(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 29], x2: R<1>, x3: R<1>, x4: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = id5de6e8fea7fc899(l, lid0, live, x0, x2, x3, x4);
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


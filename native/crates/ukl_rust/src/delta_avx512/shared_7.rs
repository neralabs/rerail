//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `text_unicode`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1da042293aaab877(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: &mut R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
	let t0 = splat(a0);
	let t1: R<1> = R([vcltq_u32(x2[0], t0[0])]);
	let t2 = ix_on(live, x2);
	let t3 = ld_u8(a1 as *const u8, t2, 1);
	let t4 = splat(123i32 as u32);
	let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t1[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	if any(&t7) {
		let t8 = splat(1u32);
		let t9: R<1> = R([vaddq_u32(x2[0], t8[0])]);
		x3 = R([vbslq_u32(t7[0], t9[0], x3[0])]);
		x4 = R([vbslq_u32(t7[0], x3[0], x4[0])]);
		let mut t10 = t7;
		loop {
			let t11 = bits(&t10);
			if t11.count_ones() <= 2 {
				let mut t12 = t11;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut x4_j: u32 = t13[j];
					loop {
						let mut t14: bool = x4_j < a0;
						if t14 {
							t14 = ((a1.wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t14 { break; }
						let t15 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t16 = words1(x4);
					t16[j] = x4_j as u32;
					x4 = regs1(t16);
				}
				break;
			}
			let t17: R<1> = R([vcltq_u32(x4[0], t0[0])]);
			let t18 = ix_on(t10, x4);
			let t19 = ld_u8(a1 as *const u8, t18, 1);
			let t20 = splat(125i32 as u32);
			let t21: R<1> = R([vcneq_u32(t19[0], t20[0])]);
			let t22: R<1> = R([vandq_u32(t17[0], t21[0])]);
			t10 = R([vandq_u32(t10[0], t22[0])]);
			if !any(&t10) { break; }
			let t23: R<1> = R([vandq_u32(t10[0], live[0])]);
			let t24 = x4;
			x4 = R([vsubq_u32(x4[0], t23[0])]);
		}
		let t25: R<1> = R([vcltq_u32(x4[0], t0[0])]);
		let mut t26 = Z1;
		let t27: R<1> = R([vandq_u32(t7[0], t25[0])]);
		let t28: R<1> = R([vbicq_u32(t7[0], t25[0])]);
		{
			let t29: R<1> = R([vaddq_u32(x4[0], t8[0])]);
			t26 = R([vbslq_u32(t27[0], t29[0], t26[0])]);
		}
		{
			t26 = R([vbslq_u32(t28[0], x4[0], t26[0])]);
		}
		x5 = R([vbslq_u32(t7[0], t26[0], x5[0])]);
	}
	let t30: R<1> = R([vbicq_u32(live[0], t6[0])]);
	if any(&t30) {
		x3 = R([vbslq_u32(t30[0], x2[0], x3[0])]);
		let t31: R<1>;
		let t32 = bits(&t30);
		if t32.count_ones() <= 2 {
			let t33 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t34 = [0u32; 16];
			let mut t35 = t32;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				let t36 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), a1, t33[j], a0, 4u32);
				t34[j] = t36;
			}
			t31 = core::mem::transmute::<[u32; 16], R<1>>(t34);
		} else {
			let t37 = splat64(a1 as usize as u64);
			t31 = i10dfb54ebaf6a1b2(l, lid0, t30, t37, x2, t0, 4u32);
		}
		x5 = R([vbslq_u32(t30[0], t31[0], x5[0])]);
		x4 = R([vbslq_u32(t30[0], t31[0], x4[0])]);
		let t38 = splat(4294967295u32);
		let t39: R<1> = R([vceqq_u32(x4[0], t38[0])]);
		let t40: R<1> = R([vandq_u32(t30[0], t39[0])]);
		{
			res = R([vbslq_u32(t40[0], t38[0], res[0])]);
			live = R([vbicq_u32(live[0], t40[0])]);
		}
	}
	if any(&live) {
		let t41: R<1>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let t44 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t45 = [0u32; 16];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), a1, t43[j], t44[j]);
				t45[j] = t47;
			}
			t41 = core::mem::transmute::<[u32; 16], R<1>>(t45);
		} else {
			let t48 = splat64(a1 as usize as u64);
			t41 = i44b6451f94dd9343(l, lid0, live, t48, x3, x4);
		}
		x6 = t41;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x5[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t49 = splat(4294967295u32);
		let t50: R<1> = R([vceqq_u32(x6[0], t49[0])]);
		let t51: R<1> = R([vandq_u32(live[0], t50[0])]);
		{
			res = R([vbslq_u32(t51[0], t49[0], res[0])]);
			live = R([vbicq_u32(live[0], t51[0])]);
		}
		if any(&live) {
			let t52 = splat(55296u32);
			let t53: R<1> = R([vcgeq_u32(x6[0], t52[0])]);
			let t54 = splat(56320u32);
			let t55: R<1> = R([vcltq_u32(x6[0], t54[0])]);
			let t56: R<1> = R([vandq_u32(t53[0], t55[0])]);
			let t57 = splat(1u32);
			let t58: R<1> = R([vaddq_u32(x5[0], t57[0])]);
			let t59: R<1> = R([vcltq_u32(t58[0], t0[0])]);
			let t60: R<1> = R([vandq_u32(t56[0], t59[0])]);
			let t61 = ix_on(live, x5);
			let t62 = ld_u8(a1 as *const u8, t61, 1);
			let t63 = splat(92i32 as u32);
			let t64: R<1> = R([vceqq_u32(t62[0], t63[0])]);
			let t65: R<1> = R([vandq_u32(t60[0], t64[0])]);
			let t66: R<1> = R([vaddq_u32(x5[0], t57[0])]);
			let t67 = ix_on(live, t66);
			let t68 = ld_u8(a1 as *const u8, t67, 1);
			let t69 = splat(117i32 as u32);
			let t70: R<1> = R([vceqq_u32(t68[0], t69[0])]);
			let t71: R<1> = R([vandq_u32(t65[0], t70[0])]);
			let t72: R<1> = R([vandq_u32(live[0], t71[0])]);
			if any(&t72) {
				let t73 = splat(2u32);
				let t74: R<1> = R([vaddq_u32(x5[0], t73[0])]);
				let t75: R<1>;
				let t76 = bits(&t72);
				if t76.count_ones() <= 2 {
					let t77 = core::mem::transmute::<R<1>, [u32; 16]>(t74);
					let mut t78 = [0u32; 16];
					let mut t79 = t76;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), a1, t77[j], a0, 4u32);
						t78[j] = t80;
					}
					t75 = core::mem::transmute::<[u32; 16], R<1>>(t78);
				} else {
					let t81 = splat64(a1 as usize as u64);
					t75 = i10dfb54ebaf6a1b2(l, lid0, t72, t81, t74, t0, 4u32);
				}
				x7 = t75;
				let t82: R<1> = R([vceqq_u32(x7[0], t49[0])]);
				let mut t83 = Z1;
				let t84: R<1> = R([vandq_u32(t72[0], t82[0])]);
				let t85: R<1> = R([vbicq_u32(t72[0], t82[0])]);
				{
					t83 = R([vbslq_u32(t84[0], t49[0], t83[0])]);
				}
				if any(&t85) {
					let t86: R<1> = R([vaddq_u32(x5[0], t73[0])]);
					let t87: R<1>;
					let t88 = bits(&t85);
					if t88.count_ones() <= 2 {
						let t89 = core::mem::transmute::<R<1>, [u32; 16]>(t86);
						let t90 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
						let mut t91 = [0u32; 16];
						let mut t92 = t88;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), a1, t89[j], t90[j]);
							t91[j] = t93;
						}
						t87 = core::mem::transmute::<[u32; 16], R<1>>(t91);
					} else {
						let t94 = splat64(a1 as usize as u64);
						t87 = i44b6451f94dd9343(l, lid0, t85, t94, t86, x7);
					}
					t83 = R([vbslq_u32(t85[0], t87[0], t83[0])]);
				}
				x8 = t83;
				let t95: R<1> = R([vcgeq_u32(x8[0], t54[0])]);
				let t96 = splat(57344u32);
				let t97: R<1> = R([vcltq_u32(x8[0], t96[0])]);
				let t98: R<1> = R([vandq_u32(t95[0], t97[0])]);
				let t99: R<1> = R([vandq_u32(t72[0], t98[0])]);
				if any(&t99) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t99[0], x7[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
					let t100: R<1> = R([vsubq_u32(x6[0], t52[0])]);
					let t101: R<1> = R([vshlq_u32(t100[0], vdupq_n_s32((10u32 & 31) as i32))]);
					let t102 = splat(65536u32);
					let t103: R<1> = R([vaddq_u32(t102[0], t101[0])]);
					let t104: R<1> = R([vsubq_u32(x8[0], t54[0])]);
					let t105: R<1> = R([vaddq_u32(t103[0], t104[0])]);
					res = R([vbslq_u32(t99[0], t105[0], res[0])]);
					live = R([vbicq_u32(live[0], t99[0])]);
				}
			}
			if any(&live) {
				let t106: R<1>;
				let t107 = bits(&live);
				if t107.count_ones() <= 2 {
					let t108 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
					let mut t109 = [0u32; 16];
					let mut t110 = t107;
					while t110 != 0 {
						let j = t110.trailing_zeros() as usize;
						t110 &= t110 - 1;
						let t111 = i79dee5d0bcb56b80(l, lid0, splat(u32::MAX), t108[j]);
						t109[j] = if t111 { u32::MAX } else { 0 };
					}
					t106 = core::mem::transmute::<[u32; 16], R<1>>(t109);
				} else {
					t106 = i917c19a67cad7346(l, lid0, live, x6);
				}
				let mut t112 = Z1;
				let t113: R<1> = R([vandq_u32(live[0], t106[0])]);
				let t114: R<1> = R([vbicq_u32(live[0], t106[0])]);
				{
					t112 = R([vbslq_u32(t113[0], x6[0], t112[0])]);
				}
				{
					t112 = R([vbslq_u32(t114[0], t49[0], t112[0])]);
				}
				res = R([vbslq_u32(live[0], t112[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `merge_segments_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1da309614d7326d2(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_44);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = x6_44;
	return res;
}

/// `ch_lower`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1db2ccb582ecfb30(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<1>, x5: *const u8, x6: R<1>, x7: bool) -> R<1> {
	let mut x8 = [[0u8; 56]; 16];
	let mut x21: u32 = 0;
	let mut x29: u32 = 0;
	let mut x35: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x42: u32 = 0;
	let mut x56: u32 = 0;
	let mut x64: u32 = 0;
	let mut x77: u32 = 0;
	let mut x85: u32 = 0;
	let [mut x11, mut x12, mut x14, mut x15, mut x19, mut x20, mut x22, mut x23, mut x24, mut x25, mut x26, mut x28, mut x31, mut x32, mut x33, mut x34, mut x36, mut x37, mut x41, mut x43, mut x44, mut x49, mut x50, mut x51, mut x52, mut x53, mut x54, mut x55, mut x58, mut x59, mut x60, mut x61, mut x62, mut x63, mut x65, mut x66, mut x67, mut x68, mut x69, mut x71, mut x72, mut x73, mut x74, mut x75, mut x76, mut x79, mut x80, mut x81, mut x82, mut x83, mut x84, mut x87, mut x88, mut x89, mut x90] = [Z1; 55];
	let [mut x9, mut x10, mut x13, mut x16, mut x17, mut x18, mut x27, mut x30, mut x45, mut x46, mut x47, mut x48, mut x57, mut x70, mut x78, mut x86] = [Z2; 16];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(56))]);
	let t2: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(56))]);
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	let t6 = i6aec957f80e13e49(l, lid0, live, x0, x1, x2, x3, t5);
	let t7: R<1> = R([vmvnq_u32(t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	{
		let t9 = Z1;
		res = R([vbslq_u32(t8[0], t9[0], res[0])]);
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		x9 = ld_u64((x8.as_mut_ptr() as *const u8) as *const u8, t10, 56);
		let t11 = ix_on(live, t0);
		x10 = ld_u64((x8.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t11, 56);
		let t12 = ix_on(live, t0);
		x11 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t12, 56);
		x12 = i1d33a09eb1e0495d(l, lid0, live, x0, x1, x9, x10);
		let t13: R<2>;
		let t14 = bits(&live);
		if t14.count_ones() <= 2 {
			let mut t15 = [0u32; 32];
			let mut t16 = t14;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17: *const u8 = ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
				let t18 = i4342e5dcb58e215a(l, lid0, x1, t17);
				let t19: u64 = t18 as u64;
				t15[j] = t19 as u32;
				t15[16 + j] = (t19 >> 32) as u32;
			}
			t13 = core::mem::transmute::<[u32; 32], R<2>>(t15);
		} else {
			t13 = i515ae27f6ea122fc(l, lid0, live, x1, x8.as_mut_ptr() as *const u8, 0u32);
		}
		x13 = t13;
		x14 = i3e5793b42d4ec65c(l, lid0, live, x0, x1, x8.as_mut_ptr() as *const u8, 0u32);
		let t20: R<1>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let mut t22 = [0u32; 16];
			let mut t23 = t21;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24: *const u8 = ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
				let t25 = idf96ffcdaae2c774(l, lid0, x1, t24);
				t22[j] = t25;
			}
			t20 = core::mem::transmute::<[u32; 16], R<1>>(t22);
		} else {
			t20 = idb8d9abf34e8f3b0(l, lid0, live, x1, x8.as_mut_ptr() as *const u8, 0u32);
		}
		x15 = t20;
		let t26: R<2>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let mut t28 = [0u32; 32];
			let mut t29 = t27;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 26u32);
				let t31: u64 = t30 as u64;
				t28[j] = t31 as u32;
				t28[16 + j] = (t31 >> 32) as u32;
			}
			t26 = core::mem::transmute::<[u32; 32], R<2>>(t28);
		} else {
			let t32 = i33c18fc931fb820f(l, lid0, live, x1, 26u32);
			t26 = splat64(t32 as u64);
		}
		x16 = t26;
		let t33: R<2>;
		let t34 = bits(&live);
		if t34.count_ones() <= 2 {
			let mut t35 = [0u32; 32];
			let mut t36 = t34;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				let t37 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 25u32);
				let t38: u64 = t37 as u64;
				t35[j] = t38 as u32;
				t35[16 + j] = (t38 >> 32) as u32;
			}
			t33 = core::mem::transmute::<[u32; 32], R<2>>(t35);
		} else {
			let t39 = i33c18fc931fb820f(l, lid0, live, x1, 25u32);
			t33 = splat64(t39 as u64);
		}
		x17 = t33;
		let t40: R<2>;
		let t41 = bits(&live);
		if t41.count_ones() <= 2 {
			let mut t42 = [0u32; 32];
			let mut t43 = t41;
			while t43 != 0 {
				let j = t43.trailing_zeros() as usize;
				t43 &= t43 - 1;
				let t44 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 27u32);
				let t45: u64 = t44 as u64;
				t42[j] = t45 as u32;
				t42[16 + j] = (t45 >> 32) as u32;
			}
			t40 = core::mem::transmute::<[u32; 32], R<2>>(t42);
		} else {
			let t46 = i33c18fc931fb820f(l, lid0, live, x1, 27u32);
			t40 = splat64(t46 as u64);
		}
		x18 = t40;
		let t47 = splat(4294967295u32);
		x19 = t47;
		let t48 = Z1;
		x20 = t48;
		x21 = 0u32;
		let mut t49 = live;
		loop {
			let t50 = splat(x21);
			let t51: R<1> = R([vcltq_u32(t50[0], x11[0])]);
			t49 = R([vandq_u32(t49[0], t51[0])]);
			if !any(&t49) { break; }
			let t52 = splat64(x1 as usize as u64);
			let t53 = splat(x21);
			let t54 = i62c60b48dd37f709(l, lid0, t49, x0, t52, x8.as_mut_ptr() as *const u8, 0u32, t53);
			let t55 = splat64(x1 as usize as u64);
			let t56 = i1467b72aca7ebddf(l, lid0, t49, x0, t55, x8.as_mut_ptr() as *const u8, 0u32, t54);
			let t57: R<1>;
			let t58 = bits(&t49);
			if t58.count_ones() <= 2 {
				let t59 = core::mem::transmute::<R<2>, [u32; 32]>(t56);
				let mut t60 = [0u32; 16];
				let mut t61 = t58;
				while t61 != 0 {
					let j = t61.trailing_zeros() as usize;
					t61 &= t61 - 1;
					let t62 = i2010b12be95456c5(l, lid0, splat(u32::MAX), x1, ((t59[16 + j] as u64) << 32 | t59[j] as u64) as i64);
					t60[j] = if t62 { u32::MAX } else { 0 };
				}
				t57 = core::mem::transmute::<[u32; 16], R<1>>(t60);
			} else {
				let t63 = splat64(x1 as usize as u64);
				t57 = iff1fc6988d50357f(l, lid0, t49, t63, t56);
			}
			let t64: R<1> = R([vmvnq_u32(t57[0])]);
			let t65: R<1> = R([vandq_u32(t49[0], t64[0])]);
			if any(&t65) {
				let t66 = x20;
				x20 = R([vsubq_u32(x20[0], t65[0])]);
				let t67 = ix_on(t65, t0);
				let t68 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t67, 56);
				let t69: R<1> = R([vcgtq_u32(t68[0], t48[0])]);
				let t70 = ix_on(t65, t0);
				let t71 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t70, 56);
				let t72: R<1> = R([vceqq_u32(x20[0], t71[0])]);
				let t73: R<1> = R([vandq_u32(t69[0], t72[0])]);
				let t74: R<1> = R([vandq_u32(t65[0], t73[0])]);
				{
					let t75 = splat(x21);
					x19 = R([vbslq_u32(t74[0], t75[0], x19[0])]);
				}
			}
			let t76: R<1> = R([vandq_u32(t49[0], live[0])]);
			let t77 = x21;
			x21 = x21.wrapping_add(1u32);
		}
		let t78 = ix_on(live, t0);
		let t79 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t78, 56);
		let t80: R<1> = R([vceqq_u32(t79[0], t48[0])]);
		let t81: R<1> = R([vmvnq_u32(x12[0])]);
		let t82: R<1> = R([vandq_u32(t80[0], t81[0])]);
		let t83 = ix_on(live, t0);
		let t84 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t83, 56);
		let t85 = splat(1u32);
		let t86: R<1> = R([vaddq_u32(x20[0], t85[0])]);
		let t87: R<1> = R([vceqq_u32(t84[0], t86[0])]);
		x22 = R([vandq_u32(t82[0], t87[0])]);
		let t88: R<1> = R([x9[0]]);
		let t89: R<1> = R([vaddq_u32(x4[0], t48[0])]);
		let t90 = words1(t89);
		stj_u32(live, t88, |j| (x1 as *mut u8).add(t90[j] as usize * 1));
		let t91: R<1> = R([x10[0]]);
		let t92 = splat(4u32);
		let t93: R<1> = R([vaddq_u32(x4[0], t92[0])]);
		let t94 = words1(t93);
		stj_u32(live, t91, |j| (x1 as *mut u8).add(t94[j] as usize * 1));
		let t95: R<1> = R([x13[0]]);
		let t96 = splat(8u32);
		let t97: R<1> = R([vaddq_u32(x4[0], t96[0])]);
		let t98 = words1(t97);
		stj_u32(live, t95, |j| (x1 as *mut u8).add(t98[j] as usize * 1));
		let t99 = ic0441c12ffbcc719(l, lid0, live, x0, x9);
		let t100 = splat(12u32);
		let t101: R<1> = R([vaddq_u32(x4[0], t100[0])]);
		let t102 = words1(t101);
		stj_u32(live, t99, |j| (x1 as *mut u8).add(t102[j] as usize * 1));
		let t103 = splat(16u32);
		let t104: R<1> = R([vaddq_u32(x4[0], t103[0])]);
		let t105 = words1(t104);
		stj_u32(live, x19, |j| (x1 as *mut u8).add(t105[j] as usize * 1));
		let mut t106 = Z1;
		let t107: R<1> = R([vandq_u32(live[0], x12[0])]);
		let t108: R<1> = R([vbicq_u32(live[0], x12[0])]);
		{
			t106 = R([vbslq_u32(t107[0], t48[0], t106[0])]);
		}
		{
			let mut t109 = Z1;
			let t110: R<1> = R([vandq_u32(t108[0], x22[0])]);
			let t111: R<1> = R([vbicq_u32(t108[0], x22[0])]);
			{
				let t112 = splat(2u32);
				t109 = R([vbslq_u32(t110[0], t112[0], t109[0])]);
			}
			{
				t109 = R([vbslq_u32(t111[0], t85[0], t109[0])]);
			}
			t106 = R([vbslq_u32(t108[0], t109[0], t106[0])]);
		}
		x23 = t106;
		let t113 = ix_on(live, t0);
		let t114 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t113, 56);
		let t115: R<1> = R([vceqq_u32(t114[0], t85[0])]);
		let t116: R<1> = R([vandq_u32(live[0], t115[0])]);
		{
			let mut t117 = Z1;
			let t118: R<1> = R([vandq_u32(t116[0], x12[0])]);
			let t119: R<1> = R([vbicq_u32(t116[0], x12[0])]);
			{
				let t120 = splat(5u32);
				t117 = R([vbslq_u32(t118[0], t120[0], t117[0])]);
			}
			{
				let t121 = splat(3u32);
				t117 = R([vbslq_u32(t119[0], t121[0], t117[0])]);
			}
			x23 = R([vbslq_u32(t116[0], t117[0], x23[0])]);
		}
		let t122 = ix_on(live, t0);
		let t123 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t122, 56);
		let t124 = splat(2u32);
		let t125: R<1> = R([vceqq_u32(t123[0], t124[0])]);
		let t126: R<1> = R([vandq_u32(live[0], t125[0])]);
		{
			let mut t127 = Z1;
			let t128: R<1> = R([vandq_u32(t126[0], x12[0])]);
			let t129: R<1> = R([vbicq_u32(t126[0], x12[0])]);
			{
				let t130 = splat(6u32);
				t127 = R([vbslq_u32(t128[0], t130[0], t127[0])]);
			}
			{
				t127 = R([vbslq_u32(t129[0], t92[0], t127[0])]);
			}
			x23 = R([vbslq_u32(t126[0], t127[0], x23[0])]);
		}
		let t131 = splat(20u32);
		let t132: R<1> = R([vaddq_u32(x4[0], t131[0])]);
		let t133 = words1(t132);
		stj_u32(live, x23, |j| (x1 as *mut u8).add(t133[j] as usize * 1));
		let mut t134 = Z1;
		let t135: R<1> = R([vandq_u32(live[0], x22[0])]);
		let t136: R<1> = R([vbicq_u32(live[0], x22[0])]);
		{
			t134 = R([vbslq_u32(t135[0], t85[0], t134[0])]);
		}
		{
			t134 = R([vbslq_u32(t136[0], t48[0], t134[0])]);
		}
		let t137: R<1> = R([vaddq_u32(x11[0], t134[0])]);
		let t138 = splat(24u32);
		let t139: R<1> = R([vaddq_u32(x4[0], t138[0])]);
		let t140 = words1(t139);
		stj_u32(live, t137, |j| (x1 as *mut u8).add(t140[j] as usize * 1));
		let t141 = splat(28u32);
		let t142: R<1> = R([vaddq_u32(x4[0], t141[0])]);
		let t143 = words1(t142);
		stj_u32(live, t48, |j| (x1 as *mut u8).add(t143[j] as usize * 1));
		let t144 = splat(32u32);
		let t145: R<1> = R([vaddq_u32(x4[0], t144[0])]);
		let t146 = words1(t145);
		stj_u32(live, x14, |j| (x1 as *mut u8).add(t146[j] as usize * 1));
		let t147 = splat(36u32);
		let t148: R<1> = R([vaddq_u32(x4[0], t147[0])]);
		let t149 = words1(t148);
		stj_u32(live, x2, |j| (x1 as *mut u8).add(t149[j] as usize * 1));
		let t150 = splat(40u32);
		let t151: R<1> = R([vaddq_u32(x4[0], t150[0])]);
		let t152 = words1(t151);
		stj_u32(live, x3, |j| (x1 as *mut u8).add(t152[j] as usize * 1));
		let t153 = splat(44u32);
		let t154: R<1> = R([vaddq_u32(x4[0], t153[0])]);
		let t155 = words1(t154);
		stj_u32(live, t48, |j| (x1 as *mut u8).add(t155[j] as usize * 1));
		x24 = t100;
		x25 = t48;
		x26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x27 = splat64(0u64);
		let t156: R<1> = R([vandq_u32(live[0], x22[0])]);
		if any(&t156) {
			let t157: R<1> = R([vmulq_u32(t92[0], x24[0])]);
			let t158: R<1> = R([vaddq_u32(x4[0], t157[0])]);
			let t159 = splat(7u32);
			let t160 = words1(t158);
			stj_u32(t156, t159, |j| (x1 as *mut u8).add(t160[j] as usize * 1));
			let t161: R<1> = R([x13[0]]);
			let t162: R<1> = R([vaddq_u32(x24[0], t85[0])]);
			let t163: R<1> = R([vmulq_u32(t92[0], t162[0])]);
			let t164: R<1> = R([vaddq_u32(x4[0], t163[0])]);
			let t165 = words1(t164);
			stj_u32(t156, t161, |j| (x1 as *mut u8).add(t165[j] as usize * 1));
			let t166: R<1> = R([vaddq_u32(x24[0], t124[0])]);
			let t167: R<1> = R([vmulq_u32(t92[0], t166[0])]);
			let t168: R<1> = R([vaddq_u32(x4[0], t167[0])]);
			let t169 = words1(t168);
			stj_u32(t156, x14, |j| (x1 as *mut u8).add(t169[j] as usize * 1));
			let t170 = splat(3u32);
			let t171: R<1> = R([vaddq_u32(x24[0], t170[0])]);
			let t172: R<1> = R([vmulq_u32(t92[0], t171[0])]);
			let t173: R<1> = R([vaddq_u32(x4[0], t172[0])]);
			let t174 = splat(511u32);
			let t175 = words1(t173);
			stj_u32(t156, t174, |j| (x1 as *mut u8).add(t175[j] as usize * 1));
			let t176: R<1> = R([vaddq_u32(x24[0], t92[0])]);
			let t177: R<1> = R([vmulq_u32(t92[0], t176[0])]);
			let t178: R<1> = R([vaddq_u32(x4[0], t177[0])]);
			let t179 = words1(t178);
			stj_u32(t156, t47, |j| (x1 as *mut u8).add(t179[j] as usize * 1));
			let t180 = splat(5u32);
			let t181: R<1> = R([vaddq_u32(x24[0], t180[0])]);
			let t182: R<1> = R([vmulq_u32(t92[0], t181[0])]);
			let t183: R<1> = R([vaddq_u32(x4[0], t182[0])]);
			let t184 = words1(t183);
			stj_u32(t156, t47, |j| (x1 as *mut u8).add(t184[j] as usize * 1));
			let t185 = splat(6u32);
			let t186: R<1> = R([vaddq_u32(x24[0], t185[0])]);
			let t187: R<1> = R([vmulq_u32(t92[0], t186[0])]);
			let t188: R<1> = R([vaddq_u32(x4[0], t187[0])]);
			let t189 = words1(t188);
			stj_u32(t156, t48, |j| (x1 as *mut u8).add(t189[j] as usize * 1));
			x28 = t48;
			x29 = 0u32;
			let mut t190 = t156;
			loop {
				let t191 = splat(x29);
				let t192: R<1> = R([vcltq_u32(t191[0], x14[0])]);
				t190 = R([vandq_u32(t190[0], t192[0])]);
				if !any(&t190) { break; }
				let t193 = x8.as_mut_ptr() as *const u8;
				x31 = i4b131356b3a0861f(l, lid0, t190, x0, x1, t193, 0u32, x29, &mut x30);
				x32 = t48;
				let t194: R<1> = R([vaddq_u32(x24[0], t96[0])]);
				let t195 = splat(4u32.wrapping_mul(x29));
				x33 = R([vaddq_u32(t194[0], t195[0])]);
				let t196: R<1> = R([vmulq_u32(t92[0], x33[0])]);
				let t197: R<1> = R([vaddq_u32(x4[0], t196[0])]);
				let t198 = words1(t197);
				stj_u32(t190, t48, |j| (x1 as *mut u8).add(t198[j] as usize * 1));
				let t199: R<1> = R([vceqq_u32(x31[0], t85[0])]);
				let t200: R<1> = R([vandq_u32(t190[0], t199[0])]);
				if any(&t200) {
					let t201: R<1>;
					let t202 = bits(&t200);
					if t202.count_ones() <= 2 {
						let t203 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
						let t204 = core::mem::transmute::<R<1>, [u32; 16]>(x33);
						let t205 = core::mem::transmute::<R<2>, [u32; 32]>(x30);
						let mut t206 = [0u32; 16];
						let mut t207 = t202;
						while t207 != 0 {
							let j = t207.trailing_zeros() as usize;
							t207 &= t207 - 1;
							let t208 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t203[j], t204[j], ((t205[16 + j] as u64) << 32 | t205[j] as u64) as i64);
							t206[j] = t208;
						}
						t201 = core::mem::transmute::<[u32; 16], R<1>>(t206);
					} else {
						t201 = ib4ba6d4e10d9f135(l, lid0, t200, x1, x4, x33, x30);
					}
					x34 = t201;
					let t209: R<1> = R([vcneq_u32(x34[0], t47[0])]);
					let t210: R<1> = R([vandq_u32(t200[0], t209[0])]);
					if any(&t210) {
						x31 = R([vbslq_u32(t210[0], t170[0], x31[0])]);
						let t211: R<1> = R([vaddq_u32(x34[0], t85[0])]);
						let t212: R<1> = R([vmulq_u32(t92[0], t211[0])]);
						let t213: R<1> = R([vaddq_u32(x4[0], t212[0])]);
						let t214 = ix_on(t210, t213);
						let t215 = ld_u32(x1 as *const u8, t214, 1);
						x32 = R([vbslq_u32(t210[0], t215[0], x32[0])]);
					}
					let t216: R<1> = R([vbicq_u32(t200[0], t209[0])]);
					{
						let t217: R<1>;
						let t218 = bits(&t216);
						if t218.count_ones() <= 2 {
							let mut t219 = [0u32; 16];
							let mut t220 = t218;
							while t220 != 0 {
								let j = t220.trailing_zeros() as usize;
								t220 &= t220 - 1;
								let t221 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 0u32, 254u32, x29);
								t219[j] = t221;
							}
							t217 = core::mem::transmute::<[u32; 16], R<1>>(t219);
						} else {
							let t222 = ia74b283322bfa4b0(l, lid0, t216, 0u32, 254u32, x29);
							t217 = splat(t222);
						}
						x32 = R([vbslq_u32(t216[0], t217[0], x32[0])]);
					}
				}
				let t223: R<1> = R([vbicq_u32(t190[0], t199[0])]);
				if any(&t223) {
					let t224: R<1> = R([vceqq_u32(x31[0], t185[0])]);
					let t225: R<1> = R([vandq_u32(t223[0], t224[0])]);
					{
						res = R([vbslq_u32(t225[0], t185[0], res[0])]);
						live = R([vbicq_u32(live[0], t225[0])]);
					}
					let t226: R<1> = R([vbicq_u32(t223[0], t224[0])]);
					if any(&t226) {
						let t227: R<1> = R([vceqq_u32(x31[0], t48[0])]);
						let t228: R<1> = R([vandq_u32(t226[0], t227[0])]);
						{
							res = R([vbslq_u32(t228[0], t96[0], res[0])]);
							live = R([vbicq_u32(live[0], t228[0])]);
						}
					}
				}
				let t229: R<1> = R([vandq_u32(t190[0], live[0])]);
				if any(&t229) {
					let t230: R<1> = R([vceqq_u32(x31[0], t92[0])]);
					let t231: R<1> = R([vceqq_u32(x31[0], t180[0])]);
					let t232: R<1> = R([vorrq_u32(t230[0], t231[0])]);
					let t233: R<1> = R([vandq_u32(t229[0], t232[0])]);
					{
						let t234 = splat(1u32.wrapping_shl(x29 as u32));
						let t235: R<1> = R([vorrq_u32(x28[0], t234[0])]);
						x28 = R([vbslq_u32(t233[0], t235[0], x28[0])]);
					}
					let t236: R<1> = R([vmulq_u32(t92[0], x33[0])]);
					let t237: R<1> = R([vaddq_u32(x4[0], t236[0])]);
					let t238 = words1(t237);
					stj_u32(t229, x31, |j| (x1 as *mut u8).add(t238[j] as usize * 1));
					let t239: R<1> = R([vaddq_u32(x33[0], t85[0])]);
					let t240: R<1> = R([vmulq_u32(t92[0], t239[0])]);
					let t241: R<1> = R([vaddq_u32(x4[0], t240[0])]);
					let t242 = words1(t241);
					stj_u32(t229, x32, |j| (x1 as *mut u8).add(t242[j] as usize * 1));
					let t243: R<1> = R([x30[0]]);
					let t244: R<1> = R([vaddq_u32(x33[0], t124[0])]);
					let t245: R<1> = R([vmulq_u32(t92[0], t244[0])]);
					let t246: R<1> = R([vaddq_u32(x4[0], t245[0])]);
					let t247 = words1(t246);
					stj_u32(t229, t243, |j| (x1 as *mut u8).add(t247[j] as usize * 1));
					let t248 = shr64(x30, 32u64 as u32);
					let t249: R<1> = R([t248[0]]);
					let t250: R<1> = R([vaddq_u32(x33[0], t170[0])]);
					let t251: R<1> = R([vmulq_u32(t92[0], t250[0])]);
					let t252: R<1> = R([vaddq_u32(x4[0], t251[0])]);
					let t253 = words1(t252);
					stj_u32(t229, t249, |j| (x1 as *mut u8).add(t253[j] as usize * 1));
				}
				let t254: R<1> = R([vandq_u32(t190[0], live[0])]);
				let t255 = x29;
				x29 = x29.wrapping_add(1u32);
				t190 = R([vandq_u32(t190[0], live[0])]);
			}
			let t256: R<1> = R([vandq_u32(t156[0], live[0])]);
			if any(&t256) {
				let t257: R<1> = R([vaddq_u32(x24[0], t159[0])]);
				let t258: R<1> = R([vmulq_u32(t92[0], t257[0])]);
				let t259: R<1> = R([vaddq_u32(x4[0], t258[0])]);
				let t260 = words1(t259);
				stj_u32(t256, x28, |j| (x1 as *mut u8).add(t260[j] as usize * 1));
				let t261: R<1> = R([vmulq_u32(t92[0], x14[0])]);
				let t262: R<1> = R([vaddq_u32(t96[0], t261[0])]);
				let t263: R<1> = R([vaddq_u32(x24[0], t262[0])]);
				x24 = R([vbslq_u32(t256[0], t263[0], x24[0])]);
				x25 = R([vbslq_u32(t256[0], t85[0], x25[0])]);
				let t264 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x26 = R([vbslq_u32(t256[0], t264[0], x26[0])]);
			}
		}
		if any(&live) {
			x35 = 0u32;
			let mut t265 = live;
			loop {
				let t266 = splat(x35);
				let t267: R<1> = R([vcltq_u32(t266[0], x11[0])]);
				t265 = R([vandq_u32(t265[0], t267[0])]);
				if !any(&t265) { break; }
				let mut t268 = Z1;
				x36 = t47;
				let t269: R<1> = R([vcneq_u32(x19[0], t47[0])]);
				let t270: R<1> = R([vandq_u32(vdupq_n_u32(if x35 == 0u32 { u32::MAX } else { 0 }), t269[0])]);
				let t271: R<1> = R([vandq_u32(t265[0], t270[0])]);
				{
					x36 = R([vbslq_u32(t271[0], x19[0], x36[0])]);
				}
				let t272: R<1> = R([vbicq_u32(t265[0], t270[0])]);
				if any(&t272) {
					let t273: R<1> = R([vcneq_u32(x19[0], t47[0])]);
					let t274: R<1> = R([vorrq_u32(vdupq_n_u32(if x35 > 0u32 { u32::MAX } else { 0 }), t273[0])]);
					x37 = R([vorrq_u32(t274[0], x22[0])]);
					x38 = 0u32;
					let mut t275 = t272;
					loop {
						let t276 = splat(x38);
						let t277: R<1> = R([vcltq_u32(t276[0], x11[0])]);
						let t278: R<1> = R([vceqq_u32(x36[0], t47[0])]);
						let t279: R<1> = R([vandq_u32(t277[0], t278[0])]);
						let t280: R<1> = R([vandq_u32(t279[0], x37[0])]);
						t275 = R([vandq_u32(t275[0], t280[0])]);
						if !any(&t275) { break; }
						let t281 = shr64(x27, (x38 as u64) as u32);
						let t282: R<1> = R([vandq_u32(t281[0], t85[0])]);
						let t283 = eq64(cat_w(t282, Z1), splat64(0u64));
						let t284: R<1> = R([vandq_u32(t275[0], t283[0])]);
						let mut t285: R<1> = t283;
						if any(&t284) {
							let t286 = i9e92ae662c1f0617(l, lid0, t284, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x4, x24, x38, x12, x22, x13);
							t285 = R([vbslq_u32(t284[0], t286[0], t285[0])]);
						}
						let t287: R<1> = R([vandq_u32(t275[0], t285[0])]);
						{
							let t288 = splat(x38);
							x36 = R([vbslq_u32(t287[0], t288[0], x36[0])]);
						}
						let t289: R<1> = R([vandq_u32(t275[0], live[0])]);
						let t290 = x38;
						x38 = x38.wrapping_add(1u32);
					}
					let t291: R<1> = R([vceqq_u32(x36[0], t47[0])]);
					let t292: R<1> = R([vandq_u32(t272[0], t291[0])]);
					if any(&t292) {
						x39 = 0u32;
						let mut t293 = t292;
						loop {
							let t294 = splat(x39);
							let t295: R<1> = R([vcltq_u32(t294[0], x11[0])]);
							let t296: R<1> = R([vceqq_u32(x36[0], t47[0])]);
							let t297: R<1> = R([vandq_u32(t295[0], t296[0])]);
							t293 = R([vandq_u32(t293[0], t297[0])]);
							if !any(&t293) { break; }
							let t298 = shr64(x27, (x39 as u64) as u32);
							let t299: R<1> = R([vandq_u32(t298[0], t85[0])]);
							let t300 = eq64(cat_w(t299, Z1), splat64(0u64));
							let t301: R<1> = R([vandq_u32(t293[0], t300[0])]);
							let mut t302: R<1> = t300;
							if any(&t301) {
								let t303 = splat(x39);
								let t304 = iffe6ca09836da897(l, lid0, t301, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, t303, x27, x4, x24);
								let t305: R<1> = R([vmvnq_u32(t304[0])]);
								t302 = R([vbslq_u32(t301[0], t305[0], t302[0])]);
							}
							let t306: R<1> = R([vandq_u32(t293[0], t302[0])]);
							{
								let t307 = splat(x39);
								x36 = R([vbslq_u32(t306[0], t307[0], x36[0])]);
							}
							let t308: R<1> = R([vandq_u32(t293[0], live[0])]);
							let t309 = x39;
							x39 = x39.wrapping_add(1u32);
						}
						x40 = 0u32;
						let mut t310 = t292;
						loop {
							let t311 = bits(&t310);
							if t311.count_ones() <= 2 {
								let mut t312 = t311;
								while t312 != 0 {
									let j = t312.trailing_zeros() as usize;
									t312 &= t312 - 1;
									let t313 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
									let mut x11_j: u32 = t313[j];
									let t314 = core::mem::transmute::<R<2>, [u32; 32]>(x27);
									let mut x27_j: u64 = (t314[16 + j] as u64) << 32 | t314[j] as u64;
									let t315 = core::mem::transmute::<R<1>, [u32; 16]>(x36);
									let mut x36_j: u32 = t315[j];
									let mut x40_j: u32 = x40;
									loop {
										let mut t316: bool = x40_j < x11_j;
										if t316 {
											t316 = x36_j == 4294967295u32;
										}
										if !t316 { break; }
										if (((((x27_j).wrapping_shr((((x40_j) as u64)) as u32)) & (1u64))) == (0u64)) {
											x36_j = x40_j;
										}
										let t317 = x40_j;
										x40_j = x40_j.wrapping_add(1u32);
									}
									let mut t318 = words1(x36);
									t318[j] = x36_j as u32;
									x36 = regs1(t318);
								}
								break;
							}
							let t319 = splat(x40);
							let t320: R<1> = R([vcltq_u32(t319[0], x11[0])]);
							let t321: R<1> = R([vceqq_u32(x36[0], t47[0])]);
							let t322: R<1> = R([vandq_u32(t320[0], t321[0])]);
							t310 = R([vandq_u32(t310[0], t322[0])]);
							if !any(&t310) { break; }
							let t323 = shr64(x27, (x40 as u64) as u32);
							let t324: R<1> = R([vandq_u32(t323[0], t85[0])]);
							let t325 = eq64(cat_w(t324, Z1), splat64(0u64));
							let t326: R<1> = R([vandq_u32(t310[0], t325[0])]);
							{
								let t327 = splat(x40);
								x36 = R([vbslq_u32(t326[0], t327[0], x36[0])]);
							}
							let t328: R<1> = R([vandq_u32(t310[0], live[0])]);
							let t329 = x40;
							x40 = x40.wrapping_add(1u32);
						}
						let mut t330 = splat(if x7 { u32::MAX } else { 0 });
						if (x7) {
							t330 = i0f7e77c6786f2eaf(l, lid0, t292, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x36);
						}
						let t331: R<1> = R([vandq_u32(t292[0], t330[0])]);
						if any(&t331) {
							x41 = t47;
							x42 = 0u32;
							let mut t332 = t331;
							loop {
								let t333: R<1> = R([vceqq_u32(x41[0], t47[0])]);
								let t334: R<1> = R([vandq_u32(vdupq_n_u32(if x42 < 64u32 { u32::MAX } else { 0 }), t333[0])]);
								t332 = R([vandq_u32(t332[0], t334[0])]);
								if !any(&t332) { break; }
								let t335 = splat(x42);
								let t336: R<1> = R([vaddq_u32(x6[0], t335[0])]);
								let t337 = ix_on(t332, t336);
								x43 = ld_u8(x5 as *const u8, t337, 1);
								let t338: R<1> = R([vcltq_u32(x43[0], x11[0])]);
								let t339: R<1> = R([x43[0]]);
								let t340 = shrv64(x27, t339);
								let t341: R<1> = R([vandq_u32(t340[0], t85[0])]);
								let t342 = eq64(cat_w(t341, Z1), splat64(0u64));
								let t343: R<1> = R([vandq_u32(t338[0], t342[0])]);
								let t344: R<1> = R([vandq_u32(t332[0], t343[0])]);
								let mut t345: R<1> = t343;
								if any(&t344) {
									let t346 = i0f7e77c6786f2eaf(l, lid0, t344, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x43);
									t345 = R([vbslq_u32(t344[0], t346[0], t345[0])]);
								}
								let t347: R<1> = R([vandq_u32(t332[0], t345[0])]);
								let mut t348: R<1> = t345;
								if any(&t347) {
									let t349 = iffe6ca09836da897(l, lid0, t347, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x43, x27, x4, x24);
									let t350: R<1> = R([vmvnq_u32(t349[0])]);
									t348 = R([vbslq_u32(t347[0], t350[0], t348[0])]);
								}
								let t351: R<1> = R([vandq_u32(t332[0], t348[0])]);
								{
									x41 = R([vbslq_u32(t351[0], x43[0], x41[0])]);
								}
								let t352: R<1> = R([vandq_u32(t332[0], live[0])]);
								let t353 = x42;
								x42 = x42.wrapping_add(1u32);
							}
							let t354: R<1> = R([vcneq_u32(x41[0], t47[0])]);
							let t355: R<1> = R([vandq_u32(t331[0], t354[0])]);
							{
								x36 = R([vbslq_u32(t355[0], x41[0], x36[0])]);
							}
						}
					}
				}
				let t356: R<1> = R([x36[0]]);
				let t357 = shlv64(splat64(1u64), t356);
				let t358 = x27 | t357;
				x27 = R(core::array::from_fn(|r| vbslq_u32(t265[0], t358[r], x27[r])));
				let t359 = splat64(x1 as usize as u64);
				x44 = i62c60b48dd37f709(l, lid0, t265, x0, t359, x8.as_mut_ptr() as *const u8, 0u32, x36);
				let t360 = splat64(x1 as usize as u64);
				let t361 = x8.as_mut_ptr() as *const u8;
				i523da98b349c06f2(l, lid0, t265, x0, t360, t361, 0u32, x44, &mut x45, &mut x46);
				let t362 = splat64(x1 as usize as u64);
				x47 = i1467b72aca7ebddf(l, lid0, t265, x0, t362, x8.as_mut_ptr() as *const u8, 0u32, x44);
				let t363 = splat64(x1 as usize as u64);
				x48 = i6afcca9afe7f7ad1(l, lid0, t265, x0, t363, x8.as_mut_ptr() as *const u8, 0u32, x44);
				let t364 = splat64(x1 as usize as u64);
				x49 = ic1020d51748e2a6b(l, lid0, t265, x0, t364, x8.as_mut_ptr() as *const u8, 0u32, x44);
				let t365 = eq64(x47, x18);
				let t366: R<1> = R([vandq_u32(t265[0], t365[0])]);
				if any(&t366) {
					x50 = x24;
					x51 = i28e5fe6ed2c6152d(l, lid0, t366, x0, x1, x4, x24, x9, x10, x44, &mut x25, &mut x50);
					let t367: R<1> = R([vcneq_u32(x51[0], t48[0])]);
					let t368: R<1> = R([vandq_u32(t366[0], t367[0])]);
					{
						res = R([vbslq_u32(t368[0], x51[0], res[0])]);
						live = R([vbicq_u32(live[0], t368[0])]);
					}
					let t369: R<1> = R([vbicq_u32(vandq_u32(t366[0], live[0]), t268[0])]);
					if any(&t369) {
						x24 = R([vbslq_u32(t369[0], x50[0], x24[0])]);
						t268 = R([vorrq_u32(t268[0], t369[0])]);
					}
				}
				let t370: R<1> = R([vbicq_u32(vandq_u32(t265[0], live[0]), t268[0])]);
				if any(&t370) {
					let t371: R<1> = R([vcneq_u32(x19[0], t47[0])]);
					x52 = R([vandq_u32(vdupq_n_u32(if x35 == 0u32 { u32::MAX } else { 0 }), t371[0])]);
					let t372: R<1> = R([vceqq_u32(x19[0], t47[0])]);
					let t373 = eq64(x47, x16);
					let t374: R<1> = R([vorrq_u32(t372[0], t373[0])]);
					let mut t375 = Z1;
					let t376: R<1> = R([vandq_u32(t370[0], t374[0])]);
					let t377: R<1> = R([vbicq_u32(t370[0], t374[0])]);
					{
						t375 = R([vbslq_u32(t376[0], t48[0], t375[0])]);
					}
					{
						let mut t378 = Z1;
						let t379: R<1> = R([vandq_u32(t377[0], x52[0])]);
						let t380: R<1> = R([vbicq_u32(t377[0], x52[0])]);
						{
							t378 = R([vbslq_u32(t379[0], t124[0], t378[0])]);
						}
						{
							let t381: R<1> = R([vcltq_u32(x36[0], x19[0])]);
							let mut t382 = Z1;
							let t383: R<1> = R([vandq_u32(t380[0], t381[0])]);
							let t384: R<1> = R([vbicq_u32(t380[0], t381[0])]);
							{
								t382 = R([vbslq_u32(t383[0], t92[0], t382[0])]);
							}
							{
								let t385 = splat(3u32);
								t382 = R([vbslq_u32(t384[0], t385[0], t382[0])]);
							}
							t378 = R([vbslq_u32(t380[0], t382[0], t378[0])]);
						}
						t375 = R([vbslq_u32(t377[0], t378[0], t375[0])]);
					}
					x53 = t375;
					x54 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x55 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x56 = 0u32;
					let mut t386 = t370;
					loop {
						let t387 = splat(x56);
						let t388: R<1> = R([vcltq_u32(t387[0], x49[0])]);
						t386 = R([vandq_u32(t386[0], t388[0])]);
						if !any(&t386) { break; }
						let t389 = splat64(x1 as usize as u64);
						let t390 = splat(x56);
						let t391 = x8.as_mut_ptr() as *const u8;
						x58 = i7920be82249ba97d(l, lid0, t386, x0, t389, t391, 0u32, x44, t390, &mut x57);
						let t392: R<1> = R([vceqq_u32(x58[0], t48[0])]);
						let t393: R<1> = R([vandq_u32(t386[0], t392[0])]);
						{
							res = R([vbslq_u32(t393[0], t96[0], res[0])]);
							live = R([vbicq_u32(live[0], t393[0])]);
						}
						let t394: R<1> = R([vandq_u32(t386[0], live[0])]);
						if any(&t394) {
							let t395: R<1> = R([vceqq_u32(x58[0], t85[0])]);
							let t396: R<1> = R([vandq_u32(t394[0], t395[0])]);
							let mut t397: R<1> = t395;
							if any(&t396) {
								let t398: R<1>;
								let t399 = bits(&t396);
								if t399.count_ones() <= 2 {
									let t400 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let t401 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
									let t402 = core::mem::transmute::<R<2>, [u32; 32]>(x57);
									let mut t403 = [0u32; 16];
									let mut t404 = t399;
									while t404 != 0 {
										let j = t404.trailing_zeros() as usize;
										t404 &= t404 - 1;
										let t405 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t400[j], t401[j], ((t402[16 + j] as u64) << 32 | t402[j] as u64) as i64);
										t403[j] = t405;
									}
									t398 = core::mem::transmute::<[u32; 16], R<1>>(t403);
								} else {
									t398 = ib4ba6d4e10d9f135(l, lid0, t396, x1, x4, x24, x57);
								}
								let t406: R<1> = R([vceqq_u32(t398[0], t47[0])]);
								t397 = R([vbslq_u32(t396[0], t406[0], t397[0])]);
							}
							let t407: R<1> = R([vandq_u32(t394[0], t397[0])]);
							{
								let t408 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x54 = R([vbslq_u32(t407[0], t408[0], x54[0])]);
							}
							let t409 = splat(6u32);
							let t410: R<1> = R([vceqq_u32(x58[0], t409[0])]);
							let t411: R<1> = R([vandq_u32(t394[0], t410[0])]);
							{
								let t412 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x55 = R([vbslq_u32(t411[0], t412[0], x55[0])]);
							}
						}
						let t413: R<1> = R([vandq_u32(t386[0], live[0])]);
						let t414 = x56;
						x56 = x56.wrapping_add(1u32);
						t386 = R([vandq_u32(t386[0], live[0])]);
					}
					let t415: R<1> = R([vbicq_u32(vandq_u32(t370[0], live[0]), t268[0])]);
					if any(&t415) {
						let t416 = eq64(x47, x16);
						let mut t417 = Z1;
						let t418: R<1> = R([vandq_u32(t415[0], t416[0])]);
						let t419: R<1> = R([vbicq_u32(t415[0], t416[0])]);
						{
							t417 = R([vbslq_u32(t418[0], t47[0], t417[0])]);
						}
						if any(&t419) {
							let t420: R<1>;
							let t421 = bits(&t419);
							if t421.count_ones() <= 2 {
								let t422 = core::mem::transmute::<R<2>, [u32; 32]>(x48);
								let t423 = core::mem::transmute::<R<1>, [u32; 16]>(x49);
								let mut t424 = [0u32; 16];
								let mut t425 = t421;
								while t425 != 0 {
									let j = t425.trailing_zeros() as usize;
									t425 &= t425 - 1;
									let t426 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), x1, ((t422[16 + j] as u64) << 32 | t422[j] as u64) as i64, t423[j]);
									t424[j] = t426;
								}
								t420 = core::mem::transmute::<[u32; 16], R<1>>(t424);
							} else {
								let t427 = splat64(x1 as usize as u64);
								t420 = i038018cbe473ba35(l, lid0, t419, t427, x48, x49);
							}
							t417 = R([vbslq_u32(t419[0], t420[0], t417[0])]);
						}
						x59 = t417;
						x62 = t48;
						let t428 = eq64(x47, x16);
						let t429: R<1> = R([vandq_u32(t415[0], t428[0])]);
						if any(&t429) {
							x63 = t47;
							x64 = 0u32;
							let mut t430 = t429;
							loop {
								let t431: R<1> = R([vceqq_u32(x63[0], t47[0])]);
								let t432: R<1> = R([vandq_u32(vdupq_n_u32(if x64 < 6u32 { u32::MAX } else { 0 }), t431[0])]);
								t430 = R([vandq_u32(t430[0], t432[0])]);
								if !any(&t430) { break; }
								let t433: R<2>;
								let t434 = bits(&t430);
								if t434.count_ones() <= 2 {
									let mut t435 = [0u32; 32];
									let mut t436 = t434;
									while t436 != 0 {
										let j = t436.trailing_zeros() as usize;
										t436 &= t436 - 1;
										let t437 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x64));
										let t438: u64 = t437 as u64;
										t435[j] = t438 as u32;
										t435[16 + j] = (t438 >> 32) as u32;
									}
									t433 = core::mem::transmute::<[u32; 32], R<2>>(t435);
								} else {
									let t439 = i33c18fc931fb820f(l, lid0, t430, x1, 7u32.wrapping_add(x64));
									t433 = splat64(t439 as u64);
								}
								let t440 = ne64(t433, splat64(0i64 as u64));
								let t441: R<1> = R([vandq_u32(t430[0], t440[0])]);
								let mut t442: R<1> = t440;
								if any(&t441) {
									let t443: R<2>;
									let t444 = bits(&t441);
									if t444.count_ones() <= 2 {
										let mut t445 = [0u32; 32];
										let mut t446 = t444;
										while t446 != 0 {
											let j = t446.trailing_zeros() as usize;
											t446 &= t446 - 1;
											let t447 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x64));
											let t448: u64 = t447 as u64;
											t445[j] = t448 as u32;
											t445[16 + j] = (t448 >> 32) as u32;
										}
										t443 = core::mem::transmute::<[u32; 32], R<2>>(t445);
									} else {
										let t449 = i33c18fc931fb820f(l, lid0, t441, x1, 7u32.wrapping_add(x64));
										t443 = splat64(t449 as u64);
									}
									let t450 = eq64(t443, x48);
									t442 = R([vbslq_u32(t441[0], t450[0], t442[0])]);
								}
								let t451: R<1> = R([vandq_u32(t430[0], t442[0])]);
								{
									let t452 = splat(x64);
									x63 = R([vbslq_u32(t451[0], t452[0], x63[0])]);
								}
								let t453: R<1> = R([vandq_u32(t430[0], live[0])]);
								let t454 = x64;
								x64 = x64.wrapping_add(1u32);
							}
							let t455: R<1> = R([vceqq_u32(x63[0], t47[0])]);
							let t456: R<1> = R([vandq_u32(t429[0], t455[0])]);
							{
								let t457 = splat(7u32);
								res = R([vbslq_u32(t456[0], t457[0], res[0])]);
								live = R([vbicq_u32(live[0], t456[0])]);
							}
							let t458: R<1> = R([vbicq_u32(vandq_u32(t429[0], live[0]), t268[0])]);
							if any(&t458) {
								let t459: R<1> = R([vorrq_u32(x54[0], x55[0])]);
								let t460: R<1> = R([vandq_u32(t458[0], t459[0])]);
								{
									let t461 = splat(5u32);
									res = R([vbslq_u32(t460[0], t461[0], res[0])]);
									live = R([vbicq_u32(live[0], t460[0])]);
								}
								let t462: R<1> = R([vbicq_u32(vandq_u32(t458[0], live[0]), t268[0])]);
								if any(&t462) {
									let t463 = splat(5u32);
									x60 = R([vbslq_u32(t462[0], t463[0], x60[0])]);
									x61 = R([vbslq_u32(t462[0], x63[0], x61[0])]);
								}
							}
						}
						let t464: R<1> = R([vbicq_u32(t415[0], t428[0])]);
						if any(&t464) {
							let t465 = eq64(x47, x17);
							let t466: R<1> = R([vandq_u32(t464[0], t465[0])]);
							if any(&t466) {
								let t467: R<1> = R([vmvnq_u32(x52[0])]);
								let t468: R<1> = R([vandq_u32(t467[0], x54[0])]);
								let t469: R<1> = R([vandq_u32(t466[0], t468[0])]);
								{
									res = R([vbslq_u32(t469[0], t92[0], res[0])]);
									live = R([vbicq_u32(live[0], t469[0])]);
								}
								let t470: R<1> = R([vbicq_u32(vandq_u32(t466[0], live[0]), t268[0])]);
								if any(&t470) {
									let mut t471 = Z1;
									let t472: R<1> = R([vandq_u32(t470[0], x52[0])]);
									let t473: R<1> = R([vbicq_u32(t470[0], x52[0])]);
									{
										t471 = R([vbslq_u32(t472[0], t85[0], t471[0])]);
									}
									{
										t471 = R([vbslq_u32(t473[0], t92[0], t471[0])]);
									}
									x60 = R([vbslq_u32(t470[0], t471[0], x60[0])]);
									let t474: R<1> = R([vceqq_u32(x59[0], t47[0])]);
									let mut t475 = Z1;
									let t476: R<1> = R([vandq_u32(t470[0], t474[0])]);
									let t477: R<1> = R([vbicq_u32(t470[0], t474[0])]);
									{
										let t478 = splat(255u32);
										t475 = R([vbslq_u32(t476[0], t478[0], t475[0])]);
									}
									{
										t475 = R([vbslq_u32(t477[0], x59[0], t475[0])]);
									}
									x61 = R([vbslq_u32(t470[0], t475[0], x61[0])]);
									x62 = R([vbslq_u32(t470[0], t85[0], x62[0])]);
								}
							}
							let t479: R<1> = R([vbicq_u32(t464[0], t465[0])]);
							if any(&t479) {
								let t480: R<1> = R([vmvnq_u32(x12[0])]);
								let t481: R<1> = R([vandq_u32(x55[0], t480[0])]);
								let t482: R<1> = R([vmvnq_u32(x22[0])]);
								let t483: R<1> = R([vandq_u32(t481[0], t482[0])]);
								let t484: R<1> = R([vorrq_u32(x54[0], t483[0])]);
								let t485: R<1> = R([vbicq_u32(t479[0], t484[0])]);
								let mut t486: R<1> = t484;
								if any(&t485) {
									let t487: R<1> = R([vmvnq_u32(x12[0])]);
									let t488: R<1> = R([vandq_u32(t485[0], t487[0])]);
									let mut t489: R<1> = t487;
									if any(&t488) {
										let t490 = eq64(x48, x13);
										let t491: R<1> = R([vbicq_u32(t488[0], t490[0])]);
										let mut t492: R<1> = t490;
										if any(&t491) {
											let t493 = ia1123f684fd932c7(l, lid0, t491, x0, x48);
											t492 = R([vbslq_u32(t491[0], t493[0], t492[0])]);
										}
										t489 = R([vbslq_u32(t488[0], t492[0], t489[0])]);
									}
									t486 = R([vbslq_u32(t485[0], t489[0], t486[0])]);
								}
								x65 = t486;
								let t494: R<1> = R([vandq_u32(x65[0], x26[0])]);
								let t495: R<1> = R([vorrq_u32(x52[0], t494[0])]);
								let mut t496 = Z1;
								let t497: R<1> = R([vandq_u32(t479[0], t495[0])]);
								let t498: R<1> = R([vbicq_u32(t479[0], t495[0])]);
								{
									t496 = R([vbslq_u32(t497[0], t85[0], t496[0])]);
								}
								{
									let mut t499 = Z1;
									let t500: R<1> = R([vandq_u32(t498[0], x65[0])]);
									let t501: R<1> = R([vbicq_u32(t498[0], x65[0])]);
									{
										t499 = R([vbslq_u32(t500[0], t124[0], t499[0])]);
									}
									{
										let t502 = splat(3u32);
										t499 = R([vbslq_u32(t501[0], t502[0], t499[0])]);
									}
									t496 = R([vbslq_u32(t498[0], t499[0], t496[0])]);
								}
								x60 = R([vbslq_u32(t479[0], t496[0], x60[0])]);
								let t503: R<1> = R([vceqq_u32(x59[0], t47[0])]);
								let mut t504 = Z1;
								let t505: R<1> = R([vandq_u32(t479[0], t503[0])]);
								let t506: R<1> = R([vbicq_u32(t479[0], t503[0])]);
								{
									let t507 = splat(255u32);
									t504 = R([vbslq_u32(t505[0], t507[0], t504[0])]);
								}
								{
									t504 = R([vbslq_u32(t506[0], x59[0], t504[0])]);
								}
								x61 = R([vbslq_u32(t479[0], t504[0], x61[0])]);
							}
						}
						let t508: R<1> = R([vbicq_u32(vandq_u32(t415[0], live[0]), t268[0])]);
						if any(&t508) {
							x66 = t47;
							x67 = splat(255u32);
							let t509: R<1> = R([vceqq_u32(x60[0], t85[0])]);
							let t510: R<1> = R([vceqq_u32(x60[0], t124[0])]);
							let t511: R<1> = R([vorrq_u32(t509[0], t510[0])]);
							let t512: R<1> = R([vandq_u32(t508[0], t511[0])]);
							if any(&t512) {
								let t513: R<1> = R([vceqq_u32(x59[0], t47[0])]);
								let mut t514 = Z1;
								let t515: R<1> = R([vandq_u32(t512[0], t513[0])]);
								let t516: R<1> = R([vbicq_u32(t512[0], t513[0])]);
								{
									t514 = R([vbslq_u32(t515[0], t47[0], t514[0])]);
								}
								if any(&t516) {
									let t517: R<1>;
									let t518 = bits(&t516);
									if t518.count_ones() <= 2 {
										let t519 = core::mem::transmute::<R<1>, [u32; 16]>(x59);
										let mut t520 = [0u32; 16];
										let mut t521 = t518;
										while t521 != 0 {
											let j = t521.trailing_zeros() as usize;
											t521 &= t521 - 1;
											let t522 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t519[j]);
											t520[j] = t522;
										}
										t517 = core::mem::transmute::<[u32; 16], R<1>>(t520);
									} else {
										t517 = i353605ab1b6da8e1(l, lid0, t516, x59);
									}
									t514 = R([vbslq_u32(t516[0], t517[0], t514[0])]);
								}
								x68 = t514;
								x69 = t47;
								let t523: R<1> = R([vcneq_u32(x68[0], t47[0])]);
								let t524: R<1> = R([vandq_u32(t512[0], t523[0])]);
								if any(&t524) {
									let t525 = splat64(x1 as usize as u64);
									let t526 = x8.as_mut_ptr() as *const u8;
									let t527 = i7920be82249ba97d(l, lid0, t524, x0, t525, t526, 0u32, x44, x68, &mut x70);
									let t528: R<1> = R([vceqq_u32(t527[0], t85[0])]);
									let t529: R<1> = R([vandq_u32(t524[0], t528[0])]);
									if any(&t529) {
										let t530: R<1>;
										let t531 = bits(&t529);
										if t531.count_ones() <= 2 {
											let t532 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
											let t533 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
											let t534 = core::mem::transmute::<R<2>, [u32; 32]>(x70);
											let mut t535 = [0u32; 16];
											let mut t536 = t531;
											while t536 != 0 {
												let j = t536.trailing_zeros() as usize;
												t536 &= t536 - 1;
												let t537 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t532[j], t533[j], ((t534[16 + j] as u64) << 32 | t534[j] as u64) as i64);
												t535[j] = t537;
											}
											t530 = core::mem::transmute::<[u32; 16], R<1>>(t535);
										} else {
											t530 = ib4ba6d4e10d9f135(l, lid0, t529, x1, x4, x24, x70);
										}
										x71 = t530;
										let t538: R<1> = R([vcneq_u32(x71[0], t47[0])]);
										let t539: R<1> = R([vandq_u32(t529[0], t538[0])]);
										if any(&t539) {
											let t540: R<1> = R([vaddq_u32(x71[0], t85[0])]);
											let t541: R<1> = R([vmulq_u32(t92[0], t540[0])]);
											let t542: R<1> = R([vaddq_u32(x4[0], t541[0])]);
											let t543 = ix_on(t539, t542);
											x72 = ld_u32(x1 as *const u8, t543, 1);
											let t544: R<1>;
											let t545 = bits(&t539);
											if t545.count_ones() <= 2 {
												let t546 = core::mem::transmute::<R<1>, [u32; 16]>(x72);
												let mut t547 = [0u32; 16];
												let mut t548 = t545;
												while t548 != 0 {
													let j = t548.trailing_zeros() as usize;
													t548 &= t548 - 1;
													let t549 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t546[j]);
													t547[j] = t549;
												}
												t544 = core::mem::transmute::<[u32; 16], R<1>>(t547);
											} else {
												t544 = i417e6678c131dda1(l, lid0, t539, x72);
											}
											let t550 = splat(6u32);
											let t551: R<1> = R([vcltq_u32(t544[0], t550[0])]);
											let t552: R<1> = R([vandq_u32(t539[0], t551[0])]);
											let mut t553: R<1> = t551;
											if any(&t552) {
												let t554: R<1>;
												let t555 = bits(&t552);
												if t555.count_ones() <= 2 {
													let t556 = core::mem::transmute::<R<1>, [u32; 16]>(x72);
													let mut t557 = [0u32; 16];
													let mut t558 = t555;
													while t558 != 0 {
														let j = t558.trailing_zeros() as usize;
														t558 &= t558 - 1;
														let t559 = iacc2235152d60125(l, lid0, splat(u32::MAX), t556[j]);
														t557[j] = t559;
													}
													t554 = core::mem::transmute::<[u32; 16], R<1>>(t557);
												} else {
													t554 = i8befe95a94bef25a(l, lid0, t552, x72);
												}
												let t560: R<1>;
												let t561 = bits(&t552);
												if t561.count_ones() <= 2 {
													let t562 = core::mem::transmute::<R<1>, [u32; 16]>(x72);
													let mut t563 = [0u32; 16];
													let mut t564 = t561;
													while t564 != 0 {
														let j = t564.trailing_zeros() as usize;
														t564 &= t564 - 1;
														let t565 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t562[j]);
														t563[j] = t565;
													}
													t560 = core::mem::transmute::<[u32; 16], R<1>>(t563);
												} else {
													t560 = i417e6678c131dda1(l, lid0, t552, x72);
												}
												let t566: R<1>;
												let t567 = bits(&t552);
												if t567.count_ones() <= 2 {
													let t568 = core::mem::transmute::<R<1>, [u32; 16]>(t560);
													let mut t569 = [0u32; 16];
													let mut t570 = t567;
													while t570 != 0 {
														let j = t570.trailing_zeros() as usize;
														t570 &= t570 - 1;
														let t571 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t568[j]);
														t569[j] = t571;
													}
													t566 = core::mem::transmute::<[u32; 16], R<1>>(t569);
												} else {
													t566 = i353605ab1b6da8e1(l, lid0, t552, t560);
												}
												let t572: R<1> = R([vceqq_u32(t554[0], t566[0])]);
												t553 = R([vbslq_u32(t552[0], t572[0], t553[0])]);
											}
											let t573: R<1> = R([vandq_u32(t539[0], t553[0])]);
											{
												x69 = R([vbslq_u32(t573[0], x72[0], x69[0])]);
											}
										}
									}
								}
								let t574: R<1> = R([vcneq_u32(x69[0], t47[0])]);
								let t575: R<1> = R([vandq_u32(t512[0], t574[0])]);
								{
									let t576: R<1>;
									let t577 = bits(&t575);
									if t577.count_ones() <= 2 {
										let t578 = core::mem::transmute::<R<1>, [u32; 16]>(x69);
										let mut t579 = [0u32; 16];
										let mut t580 = t577;
										while t580 != 0 {
											let j = t580.trailing_zeros() as usize;
											t580 &= t580 - 1;
											let t581 = i7e6f951f51af87ab(l, lid0, splat(u32::MAX), t578[j]);
											t579[j] = t581;
										}
										t576 = core::mem::transmute::<[u32; 16], R<1>>(t579);
									} else {
										t576 = iede3aa064b7dd162(l, lid0, t575, x69);
									}
									x67 = R([vbslq_u32(t575[0], t576[0], x67[0])]);
								}
								let t582: R<1> = R([vbicq_u32(t512[0], t574[0])]);
								{
									let t583 = splat(6u32);
									let t584: R<1> = R([vceqq_u32(x59[0], t583[0])]);
									let t585: R<1> = R([vandq_u32(x12[0], t584[0])]);
									let t586: R<1> = R([vmvnq_u32(t585[0])]);
									let t587: R<1> = R([vorrq_u32(t586[0], x52[0])]);
									let t588: R<1> = R([vandq_u32(t582[0], t587[0])]);
									{
										x66 = R([vbslq_u32(t588[0], x25[0], x66[0])]);
										x67 = R([vbslq_u32(t588[0], x25[0], x67[0])]);
										let t589 = x25;
										x25 = R([vsubq_u32(x25[0], t588[0])]);
									}
								}
							}
							let t590 = splat64(x1 as usize as u64);
							x73 = i94b091a4b31f8c70(l, lid0, t508, x0, t590, x8.as_mut_ptr() as *const u8, 0u32, x44);
							let t591: R<1> = R([vceqq_u32(x73[0], t47[0])]);
							let mut t592 = Z1;
							let t593: R<1> = R([vandq_u32(t508[0], t591[0])]);
							let t594: R<1> = R([vbicq_u32(t508[0], t591[0])]);
							{
								t592 = R([vbslq_u32(t593[0], t48[0], t592[0])]);
							}
							if any(&t594) {
								let t595: R<1>;
								let t596 = bits(&t594);
								if t596.count_ones() <= 2 {
									let t597 = core::mem::transmute::<R<1>, [u32; 16]>(x73);
									let mut t598 = [0u32; 16];
									let mut t599 = t596;
									while t599 != 0 {
										let j = t599.trailing_zeros() as usize;
										t599 &= t599 - 1;
										let t600 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t597[j], 12u32);
										t598[j] = t600;
									}
									t595 = core::mem::transmute::<[u32; 16], R<1>>(t598);
								} else {
									let t601 = splat64(x1 as usize as u64);
									t595 = ie9dee7158312ecf0(l, lid0, t594, t601, x73, 12u32);
								}
								t592 = R([vbslq_u32(t594[0], t595[0], t592[0])]);
							}
							x74 = t592;
							let t602 = splat64(x1 as usize as u64);
							x75 = i9236c21d2ef5fb38(l, lid0, t508, x0, t602, x8.as_mut_ptr() as *const u8, 0u32, x44);
							let t603: R<1> = R([vmulq_u32(t92[0], x24[0])]);
							let t604: R<1> = R([vaddq_u32(x4[0], t603[0])]);
							let t605 = words1(t604);
							stj_u32(t508, x60, |j| (x1 as *mut u8).add(t605[j] as usize * 1));
							let t606: R<1> = R([x48[0]]);
							let t607: R<1> = R([vaddq_u32(x24[0], t85[0])]);
							let t608: R<1> = R([vmulq_u32(t92[0], t607[0])]);
							let t609: R<1> = R([vaddq_u32(x4[0], t608[0])]);
							let t610 = words1(t609);
							stj_u32(t508, t606, |j| (x1 as *mut u8).add(t610[j] as usize * 1));
							let t611: R<1> = R([vaddq_u32(x24[0], t124[0])]);
							let t612: R<1> = R([vmulq_u32(t92[0], t611[0])]);
							let t613: R<1> = R([vaddq_u32(x4[0], t612[0])]);
							let t614 = words1(t613);
							stj_u32(t508, x49, |j| (x1 as *mut u8).add(t614[j] as usize * 1));
							let t615: R<1> = R([x45[0]]);
							let t616: R<1> = R([vaddq_u32(x24[0], t92[0])]);
							let t617: R<1> = R([vmulq_u32(t92[0], t616[0])]);
							let t618: R<1> = R([vaddq_u32(x4[0], t617[0])]);
							let t619 = words1(t618);
							stj_u32(t508, t615, |j| (x1 as *mut u8).add(t619[j] as usize * 1));
							let t620: R<1> = R([x46[0]]);
							let t621 = splat(5u32);
							let t622: R<1> = R([vaddq_u32(x24[0], t621[0])]);
							let t623: R<1> = R([vmulq_u32(t92[0], t622[0])]);
							let t624: R<1> = R([vaddq_u32(x4[0], t623[0])]);
							let t625 = words1(t624);
							stj_u32(t508, t620, |j| (x1 as *mut u8).add(t625[j] as usize * 1));
							let t626 = splat(6u32);
							let t627: R<1> = R([vaddq_u32(x24[0], t626[0])]);
							let t628: R<1> = R([vmulq_u32(t92[0], t627[0])]);
							let t629: R<1> = R([vaddq_u32(x4[0], t628[0])]);
							let t630 = words1(t629);
							stj_u32(t508, x66, |j| (x1 as *mut u8).add(t630[j] as usize * 1));
							x76 = t48;
							x77 = 0u32;
							let mut t631 = t508;
							loop {
								let t632 = splat(x77);
								let t633: R<1> = R([vcltq_u32(t632[0], x49[0])]);
								t631 = R([vandq_u32(t631[0], t633[0])]);
								if !any(&t631) { break; }
								let t634 = splat64(x1 as usize as u64);
								let t635 = splat(x77);
								let t636 = x8.as_mut_ptr() as *const u8;
								x79 = i7920be82249ba97d(l, lid0, t631, x0, t634, t636, 0u32, x44, t635, &mut x78);
								x80 = t48;
								let t637: R<1> = R([vaddq_u32(x24[0], t96[0])]);
								let t638 = splat(4u32.wrapping_mul(x77));
								x81 = R([vaddq_u32(t637[0], t638[0])]);
								let t639: R<1> = R([vmulq_u32(t92[0], x81[0])]);
								let t640: R<1> = R([vaddq_u32(x4[0], t639[0])]);
								let t641 = words1(t640);
								stj_u32(t631, t48, |j| (x1 as *mut u8).add(t641[j] as usize * 1));
								let t642: R<1> = R([vceqq_u32(x79[0], t85[0])]);
								let t643: R<1> = R([vandq_u32(t631[0], t642[0])]);
								if any(&t643) {
									let t644: R<1>;
									let t645 = bits(&t643);
									if t645.count_ones() <= 2 {
										let t646 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
										let t647 = core::mem::transmute::<R<1>, [u32; 16]>(x81);
										let t648 = core::mem::transmute::<R<2>, [u32; 32]>(x78);
										let mut t649 = [0u32; 16];
										let mut t650 = t645;
										while t650 != 0 {
											let j = t650.trailing_zeros() as usize;
											t650 &= t650 - 1;
											let t651 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t646[j], t647[j], ((t648[16 + j] as u64) << 32 | t648[j] as u64) as i64);
											t649[j] = t651;
										}
										t644 = core::mem::transmute::<[u32; 16], R<1>>(t649);
									} else {
										t644 = ib4ba6d4e10d9f135(l, lid0, t643, x1, x4, x81, x78);
									}
									x82 = t644;
									let t652: R<1> = R([vcneq_u32(x82[0], t47[0])]);
									let t653: R<1> = R([vcgeq_u32(x82[0], x24[0])]);
									let t654: R<1> = R([vandq_u32(t652[0], t653[0])]);
									let t655: R<1> = R([vandq_u32(t643[0], t654[0])]);
									if any(&t655) {
										let t656 = splat(3u32);
										x79 = R([vbslq_u32(t655[0], t656[0], x79[0])]);
										let t657: R<1> = R([vaddq_u32(x82[0], t85[0])]);
										let t658: R<1> = R([vmulq_u32(t92[0], t657[0])]);
										let t659: R<1> = R([vaddq_u32(x4[0], t658[0])]);
										let t660 = ix_on(t655, t659);
										let t661 = ld_u32(x1 as *const u8, t660, 1);
										x80 = R([vbslq_u32(t655[0], t661[0], x80[0])]);
									}
									let t662: R<1> = R([vbicq_u32(t643[0], t654[0])]);
									if any(&t662) {
										let t663: R<1> = R([vcneq_u32(x82[0], t47[0])]);
										let t664: R<1> = R([vandq_u32(t662[0], t663[0])]);
										if any(&t664) {
											x79 = R([vbslq_u32(t664[0], t124[0], x79[0])]);
											let t665: R<1> = R([vaddq_u32(x82[0], t85[0])]);
											let t666: R<1> = R([vmulq_u32(t92[0], t665[0])]);
											let t667: R<1> = R([vaddq_u32(x4[0], t666[0])]);
											let t668 = ix_on(t664, t667);
											let t669 = ld_u32(x1 as *const u8, t668, 1);
											x80 = R([vbslq_u32(t664[0], t669[0], x80[0])]);
										}
										let t670: R<1> = R([vbicq_u32(t662[0], t663[0])]);
										{
											let t671: R<1> = R([vcneq_u32(x59[0], t47[0])]);
											let t672: R<1> = R([vandq_u32(x12[0], t671[0])]);
											let t673 = splat(if x77 == 0u32 { u32::MAX } else { 0 });
											let t674: R<1> = R([vandq_u32(t672[0], t673[0])]);
											let t675: R<1> = R([vandq_u32(t670[0], t674[0])]);
											{
												let t676: R<1>;
												let t677 = bits(&t675);
												if t677.count_ones() <= 2 {
													let mut t678 = [0u32; 16];
													let mut t679 = t677;
													while t679 != 0 {
														let j = t679.trailing_zeros() as usize;
														t679 &= t679 - 1;
														let t680 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
														t678[j] = t680;
													}
													t676 = core::mem::transmute::<[u32; 16], R<1>>(t678);
												} else {
													let t681 = ia74b283322bfa4b0(l, lid0, t675, 255u32, 255u32, 0u32);
													t676 = splat(t681);
												}
												x80 = R([vbslq_u32(t675[0], t676[0], x80[0])]);
											}
											let t682: R<1> = R([vbicq_u32(t670[0], t674[0])]);
											{
												let t683: R<1> = R([vceqq_u32(x59[0], t47[0])]);
												let mut t684 = Z1;
												let t685: R<1> = R([vandq_u32(t682[0], t683[0])]);
												let t686: R<1> = R([vbicq_u32(t682[0], t683[0])]);
												{
													let t687 = splat(254u32);
													t684 = R([vbslq_u32(t685[0], t687[0], t684[0])]);
												}
												{
													t684 = R([vbslq_u32(t686[0], x59[0], t684[0])]);
												}
												let t688: R<1>;
												let t689 = bits(&t682);
												if t689.count_ones() <= 2 {
													let t690 = core::mem::transmute::<R<1>, [u32; 16]>(x67);
													let t691 = core::mem::transmute::<R<1>, [u32; 16]>(t684);
													let mut t692 = [0u32; 16];
													let mut t693 = t689;
													while t693 != 0 {
														let j = t693.trailing_zeros() as usize;
														t693 &= t693 - 1;
														let t694 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), t690[j], t691[j], x77);
														t692[j] = t694;
													}
													t688 = core::mem::transmute::<[u32; 16], R<1>>(t692);
												} else {
													t688 = i0ccbb6aa19eaf48c(l, lid0, t682, x67, t684, x77);
												}
												x80 = R([vbslq_u32(t682[0], t688[0], x80[0])]);
											}
										}
									}
								}
								let t695: R<1> = R([vceqq_u32(x79[0], t124[0])]);
								let t696: R<1> = R([vceqq_u32(x79[0], t92[0])]);
								let t697: R<1> = R([vorrq_u32(t695[0], t696[0])]);
								let t698: R<1> = R([vceqq_u32(x79[0], t621[0])]);
								let t699: R<1> = R([vorrq_u32(t697[0], t698[0])]);
								let t700: R<1> = R([vandq_u32(t631[0], t699[0])]);
								{
									let t701 = splat(1u32.wrapping_shl(x77 as u32));
									let t702: R<1> = R([vorrq_u32(x76[0], t701[0])]);
									x76 = R([vbslq_u32(t700[0], t702[0], x76[0])]);
								}
								let t703: R<1> = R([vmulq_u32(t92[0], x81[0])]);
								let t704: R<1> = R([vaddq_u32(x4[0], t703[0])]);
								let t705 = words1(t704);
								stj_u32(t631, x79, |j| (x1 as *mut u8).add(t705[j] as usize * 1));
								let t706: R<1> = R([vaddq_u32(x81[0], t85[0])]);
								let t707: R<1> = R([vmulq_u32(t92[0], t706[0])]);
								let t708: R<1> = R([vaddq_u32(x4[0], t707[0])]);
								let t709 = words1(t708);
								stj_u32(t631, x80, |j| (x1 as *mut u8).add(t709[j] as usize * 1));
								let t710: R<1> = R([x78[0]]);
								let t711: R<1> = R([vaddq_u32(x81[0], t124[0])]);
								let t712: R<1> = R([vmulq_u32(t92[0], t711[0])]);
								let t713: R<1> = R([vaddq_u32(x4[0], t712[0])]);
								let t714 = words1(t713);
								stj_u32(t631, t710, |j| (x1 as *mut u8).add(t714[j] as usize * 1));
								let t715 = shr64(x78, 32u64 as u32);
								let t716: R<1> = R([t715[0]]);
								let t717 = splat(3u32);
								let t718: R<1> = R([vaddq_u32(x81[0], t717[0])]);
								let t719: R<1> = R([vmulq_u32(t92[0], t718[0])]);
								let t720: R<1> = R([vaddq_u32(x4[0], t719[0])]);
								let t721 = words1(t720);
								stj_u32(t631, t716, |j| (x1 as *mut u8).add(t721[j] as usize * 1));
								let t722: R<1> = R([vandq_u32(t631[0], live[0])]);
								let t723 = x77;
								x77 = x77.wrapping_add(1u32);
							}
							let t724: R<1> = R([vshlq_u32(t85[0], vreinterpretq_s32_u32(vandq_u32(x74[0], vdupq_n_u32(31))))]);
							x83 = R([vsubq_u32(t724[0], t85[0])]);
							let t725: R<1> = R([vshlq_u32(x53[0], vdupq_n_s32((8u32 & 31) as i32))]);
							let t726: R<1> = R([vorrq_u32(x61[0], t725[0])]);
							let t727: R<1> = R([vshlq_u32(x62[0], vdupq_n_s32((16u32 & 31) as i32))]);
							let t728: R<1> = R([vorrq_u32(t726[0], t727[0])]);
							let t729: R<1> = R([vandq_u32(x76[0], x83[0])]);
							let t730: R<1> = R([vceqq_u32(t729[0], x83[0])]);
							let t731: R<1> = R([vceqq_u32(x53[0], t124[0])]);
							let t732: R<1> = R([vorrq_u32(t730[0], t731[0])]);
							let t733: R<1> = R([vandq_u32(x75[0], t732[0])]);
							let mut t734 = Z1;
							let t735: R<1> = R([vandq_u32(t508[0], t733[0])]);
							let t736: R<1> = R([vbicq_u32(t508[0], t733[0])]);
							{
								let t737 = splat(536870912u32);
								t734 = R([vbslq_u32(t735[0], t737[0], t734[0])]);
							}
							{
								t734 = R([vbslq_u32(t736[0], t48[0], t734[0])]);
							}
							let t738: R<1> = R([vorrq_u32(t728[0], t734[0])]);
							let t739 = splat(3u32);
							let t740: R<1> = R([vaddq_u32(x24[0], t739[0])]);
							let t741: R<1> = R([vmulq_u32(t92[0], t740[0])]);
							let t742: R<1> = R([vaddq_u32(x4[0], t741[0])]);
							let t743 = words1(t742);
							stj_u32(t508, t738, |j| (x1 as *mut u8).add(t743[j] as usize * 1));
							let t744 = splat(7u32);
							let t745: R<1> = R([vaddq_u32(x24[0], t744[0])]);
							let t746: R<1> = R([vmulq_u32(t92[0], t745[0])]);
							let t747: R<1> = R([vaddq_u32(x4[0], t746[0])]);
							let t748 = words1(t747);
							stj_u32(t508, x76, |j| (x1 as *mut u8).add(t748[j] as usize * 1));
							let t749: R<1> = R([vmulq_u32(t92[0], x49[0])]);
							let t750: R<1> = R([vaddq_u32(t96[0], t749[0])]);
							let t751: R<1> = R([vaddq_u32(x24[0], t750[0])]);
							x24 = R([vbslq_u32(t508[0], t751[0], x24[0])]);
							let t752 = ne64(x47, x16);
							let t753: R<1> = R([vandq_u32(t508[0], t752[0])]);
							{
								let t754 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								x26 = R([vbslq_u32(t753[0], t754[0], x26[0])]);
							}
						}
					}
				}
				let t755: R<1> = R([vandq_u32(t265[0], live[0])]);
				let t756 = x35;
				x35 = x35.wrapping_add(1u32);
				t265 = R([vandq_u32(t265[0], live[0])]);
			}
			if any(&live) {
				let t757: R<1> = R([vandq_u32(live[0], x22[0])]);
				if any(&t757) {
					let t758: R<1> = R([vmulq_u32(t92[0], x24[0])]);
					let t759: R<1> = R([vaddq_u32(x4[0], t758[0])]);
					let t760 = words1(t759);
					stj_u32(t757, t96, |j| (x1 as *mut u8).add(t760[j] as usize * 1));
					let t761: R<1> = R([x13[0]]);
					let t762: R<1> = R([vaddq_u32(x24[0], t85[0])]);
					let t763: R<1> = R([vmulq_u32(t92[0], t762[0])]);
					let t764: R<1> = R([vaddq_u32(x4[0], t763[0])]);
					let t765 = words1(t764);
					stj_u32(t757, t761, |j| (x1 as *mut u8).add(t765[j] as usize * 1));
					let t766: R<1> = R([vaddq_u32(x24[0], t124[0])]);
					let t767: R<1> = R([vmulq_u32(t92[0], t766[0])]);
					let t768: R<1> = R([vaddq_u32(x4[0], t767[0])]);
					let t769 = words1(t768);
					stj_u32(t757, t48, |j| (x1 as *mut u8).add(t769[j] as usize * 1));
					let t770 = splat(3u32);
					let t771: R<1> = R([vaddq_u32(x24[0], t770[0])]);
					let t772: R<1> = R([vmulq_u32(t92[0], t771[0])]);
					let t773: R<1> = R([vaddq_u32(x4[0], t772[0])]);
					let t774 = splat(255u32);
					let t775 = words1(t773);
					stj_u32(t757, t774, |j| (x1 as *mut u8).add(t775[j] as usize * 1));
					let t776: R<1> = R([vaddq_u32(x24[0], t92[0])]);
					let t777: R<1> = R([vmulq_u32(t92[0], t776[0])]);
					let t778: R<1> = R([vaddq_u32(x4[0], t777[0])]);
					let t779 = words1(t778);
					stj_u32(t757, t47, |j| (x1 as *mut u8).add(t779[j] as usize * 1));
					let t780 = splat(5u32);
					let t781: R<1> = R([vaddq_u32(x24[0], t780[0])]);
					let t782: R<1> = R([vmulq_u32(t92[0], t781[0])]);
					let t783: R<1> = R([vaddq_u32(x4[0], t782[0])]);
					let t784 = words1(t783);
					stj_u32(t757, t47, |j| (x1 as *mut u8).add(t784[j] as usize * 1));
					let t785 = splat(6u32);
					let t786: R<1> = R([vaddq_u32(x24[0], t785[0])]);
					let t787: R<1> = R([vmulq_u32(t92[0], t786[0])]);
					let t788: R<1> = R([vaddq_u32(x4[0], t787[0])]);
					let t789 = words1(t788);
					stj_u32(t757, t47, |j| (x1 as *mut u8).add(t789[j] as usize * 1));
					let t790 = splat(7u32);
					let t791: R<1> = R([vaddq_u32(x24[0], t790[0])]);
					let t792: R<1> = R([vmulq_u32(t92[0], t791[0])]);
					let t793: R<1> = R([vaddq_u32(x4[0], t792[0])]);
					let t794 = words1(t793);
					stj_u32(t757, t48, |j| (x1 as *mut u8).add(t794[j] as usize * 1));
					let t795: R<1> = R([vaddq_u32(x4[0], t141[0])]);
					let t796 = words1(t795);
					stj_u32(t757, x25, |j| (x1 as *mut u8).add(t796[j] as usize * 1));
					res = R([vbslq_u32(t757[0], t48[0], res[0])]);
					live = R([vbicq_u32(live[0], t757[0])]);
				}
				if any(&live) {
					let t797: R<1> = R([vmulq_u32(t92[0], x24[0])]);
					let t798: R<1> = R([vaddq_u32(x4[0], t797[0])]);
					let t799 = splat(6u32);
					let t800 = words1(t798);
					stj_u32(live, t799, |j| (x1 as *mut u8).add(t800[j] as usize * 1));
					let t801: R<1> = R([x13[0]]);
					let t802: R<1> = R([vaddq_u32(x24[0], t85[0])]);
					let t803: R<1> = R([vmulq_u32(t92[0], t802[0])]);
					let t804: R<1> = R([vaddq_u32(x4[0], t803[0])]);
					let t805 = words1(t804);
					stj_u32(live, t801, |j| (x1 as *mut u8).add(t805[j] as usize * 1));
					let t806: R<1> = R([vaddq_u32(x24[0], t124[0])]);
					let t807: R<1> = R([vmulq_u32(t92[0], t806[0])]);
					let t808: R<1> = R([vaddq_u32(x4[0], t807[0])]);
					let t809 = words1(t808);
					stj_u32(live, x14, |j| (x1 as *mut u8).add(t809[j] as usize * 1));
					let t810 = splat(255u32);
					let t811: R<1> = R([vorrq_u32(t810[0], x15[0])]);
					let t812 = splat(3u32);
					let t813: R<1> = R([vaddq_u32(x24[0], t812[0])]);
					let t814: R<1> = R([vmulq_u32(t92[0], t813[0])]);
					let t815: R<1> = R([vaddq_u32(x4[0], t814[0])]);
					let t816 = words1(t815);
					stj_u32(live, t811, |j| (x1 as *mut u8).add(t816[j] as usize * 1));
					let t817: R<1> = R([vaddq_u32(x24[0], t92[0])]);
					let t818: R<1> = R([vmulq_u32(t92[0], t817[0])]);
					let t819: R<1> = R([vaddq_u32(x4[0], t818[0])]);
					let t820 = words1(t819);
					stj_u32(live, t47, |j| (x1 as *mut u8).add(t820[j] as usize * 1));
					let t821 = splat(5u32);
					let t822: R<1> = R([vaddq_u32(x24[0], t821[0])]);
					let t823: R<1> = R([vmulq_u32(t92[0], t822[0])]);
					let t824: R<1> = R([vaddq_u32(x4[0], t823[0])]);
					let t825 = words1(t824);
					stj_u32(live, t47, |j| (x1 as *mut u8).add(t825[j] as usize * 1));
					let t826: R<1> = R([vaddq_u32(x24[0], t799[0])]);
					let t827: R<1> = R([vmulq_u32(t92[0], t826[0])]);
					let t828: R<1> = R([vaddq_u32(x4[0], t827[0])]);
					let t829 = words1(t828);
					stj_u32(live, t47, |j| (x1 as *mut u8).add(t829[j] as usize * 1));
					x84 = R([vbslq_u32(live[0], t48[0], x84[0])]);
					x85 = 0u32;
					let mut t830 = live;
					loop {
						let t831 = splat(x85);
						let t832: R<1> = R([vcltq_u32(t831[0], x14[0])]);
						t830 = R([vandq_u32(t830[0], t832[0])]);
						if !any(&t830) { break; }
						let t833 = x8.as_mut_ptr() as *const u8;
						x87 = i4b131356b3a0861f(l, lid0, t830, x0, x1, t833, 0u32, x85, &mut x86);
						x88 = t48;
						let t834: R<1> = R([vaddq_u32(x24[0], t96[0])]);
						let t835 = splat(4u32.wrapping_mul(x85));
						x89 = R([vaddq_u32(t834[0], t835[0])]);
						let t836: R<1> = R([vceqq_u32(x87[0], t85[0])]);
						let t837: R<1> = R([vandq_u32(t830[0], t836[0])]);
						if any(&t837) {
							let t838: R<1>;
							let t839 = bits(&t837);
							if t839.count_ones() <= 2 {
								let t840 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
								let t841 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
								let t842 = core::mem::transmute::<R<2>, [u32; 32]>(x86);
								let mut t843 = [0u32; 16];
								let mut t844 = t839;
								while t844 != 0 {
									let j = t844.trailing_zeros() as usize;
									t844 &= t844 - 1;
									let t845 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t840[j], t841[j], ((t842[16 + j] as u64) << 32 | t842[j] as u64) as i64);
									t843[j] = t845;
								}
								t838 = core::mem::transmute::<[u32; 16], R<1>>(t843);
							} else {
								t838 = ib4ba6d4e10d9f135(l, lid0, t837, x1, x4, x24, x86);
							}
							x90 = t838;
							let t846: R<1> = R([vceqq_u32(x90[0], t47[0])]);
							let t847: R<1> = R([vandq_u32(t837[0], t846[0])]);
							{
								res = R([vbslq_u32(t847[0], t799[0], res[0])]);
								live = R([vbicq_u32(live[0], t847[0])]);
							}
							let t848: R<1> = R([vandq_u32(t837[0], live[0])]);
							if any(&t848) {
								x87 = R([vbslq_u32(t848[0], t124[0], x87[0])]);
								let t849: R<1> = R([vaddq_u32(x90[0], t85[0])]);
								let t850: R<1> = R([vmulq_u32(t92[0], t849[0])]);
								let t851: R<1> = R([vaddq_u32(x4[0], t850[0])]);
								let t852 = ix_on(t848, t851);
								let t853 = ld_u32(x1 as *const u8, t852, 1);
								x88 = R([vbslq_u32(t848[0], t853[0], x88[0])]);
							}
						}
						let t854: R<1> = R([vbicq_u32(t830[0], t836[0])]);
						if any(&t854) {
							let t855: R<1> = R([vceqq_u32(x87[0], t799[0])]);
							let t856: R<1> = R([vandq_u32(t854[0], t855[0])]);
							{
								res = R([vbslq_u32(t856[0], t799[0], res[0])]);
								live = R([vbicq_u32(live[0], t856[0])]);
							}
							let t857: R<1> = R([vbicq_u32(t854[0], t855[0])]);
							if any(&t857) {
								let t858: R<1> = R([vceqq_u32(x87[0], t48[0])]);
								let t859: R<1> = R([vandq_u32(t857[0], t858[0])]);
								{
									res = R([vbslq_u32(t859[0], t96[0], res[0])]);
									live = R([vbicq_u32(live[0], t859[0])]);
								}
							}
						}
						let t860: R<1> = R([vandq_u32(t830[0], live[0])]);
						if any(&t860) {
							let t861 = splat(1u32.wrapping_shl(x85 as u32));
							let t862: R<1> = R([vorrq_u32(x84[0], t861[0])]);
							x84 = R([vbslq_u32(t860[0], t862[0], x84[0])]);
							let t863: R<1> = R([vmulq_u32(t92[0], x89[0])]);
							let t864: R<1> = R([vaddq_u32(x4[0], t863[0])]);
							let t865 = words1(t864);
							stj_u32(t860, x87, |j| (x1 as *mut u8).add(t865[j] as usize * 1));
							let t866: R<1> = R([vaddq_u32(x89[0], t85[0])]);
							let t867: R<1> = R([vmulq_u32(t92[0], t866[0])]);
							let t868: R<1> = R([vaddq_u32(x4[0], t867[0])]);
							let t869 = words1(t868);
							stj_u32(t860, x88, |j| (x1 as *mut u8).add(t869[j] as usize * 1));
							let t870: R<1> = R([x86[0]]);
							let t871: R<1> = R([vaddq_u32(x89[0], t124[0])]);
							let t872: R<1> = R([vmulq_u32(t92[0], t871[0])]);
							let t873: R<1> = R([vaddq_u32(x4[0], t872[0])]);
							let t874 = words1(t873);
							stj_u32(t860, t870, |j| (x1 as *mut u8).add(t874[j] as usize * 1));
							let t875 = shr64(x86, 32u64 as u32);
							let t876: R<1> = R([t875[0]]);
							let t877: R<1> = R([vaddq_u32(x89[0], t812[0])]);
							let t878: R<1> = R([vmulq_u32(t92[0], t877[0])]);
							let t879: R<1> = R([vaddq_u32(x4[0], t878[0])]);
							let t880 = words1(t879);
							stj_u32(t860, t876, |j| (x1 as *mut u8).add(t880[j] as usize * 1));
						}
						let t881: R<1> = R([vandq_u32(t830[0], live[0])]);
						let t882 = x85;
						x85 = x85.wrapping_add(1u32);
						t830 = R([vandq_u32(t830[0], live[0])]);
					}
					if any(&live) {
						let t883 = splat(7u32);
						let t884: R<1> = R([vaddq_u32(x24[0], t883[0])]);
						let t885: R<1> = R([vmulq_u32(t92[0], t884[0])]);
						let t886: R<1> = R([vaddq_u32(x4[0], t885[0])]);
						let t887 = words1(t886);
						stj_u32(live, x84, |j| (x1 as *mut u8).add(t887[j] as usize * 1));
						let t888: R<1> = R([vaddq_u32(x4[0], t141[0])]);
						let t889 = words1(t888);
						stj_u32(live, x25, |j| (x1 as *mut u8).add(t889[j] as usize * 1));
						res = R([vbslq_u32(live[0], t48[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `wave_seed_seed_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1dda657462184dc3(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iae3a4d9b02ca37b2(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iae3a4d9b02ca37b2(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wave_join_write_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e1f07c9b3ff9b4f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t16 = splat(2u32);
		let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
		{
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		if any(&live) {
			let t19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = ie913de6356173402(l, lid0, live, x11, t19, x12, x10, x14, 2u32, (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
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
				x17 = i2acb8f294f42495f(l, lid0, live, x11, x12, x10, x14);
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
				x20 = i5facf2bbb3e0ef98(l, lid0, live, arg0, x11, t46, t47, t48, t49, t26.as_ptr(), x12, x10, x15, 2u32);
				let t50 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t51 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t52 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t53 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				x21 = i55168a720ef4b2ba(l, lid0, live, arg0, x11, t50, t51, t52, t53, t26.as_ptr(), x12, x10, x15, 2u32, x18, x19);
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
				let mut t65: bool = 2u32 == 1u32;
				if !t65 {
					t65 = 2u32 == 2u32;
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
				let mut t79: bool = 2u32 == 1u32;
				if !t79 {
					t79 = 2u32 == 2u32;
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
				let t101: R<1> = R([vandq_u32(vdupq_n_u32(if 2u32 == 2u32 { u32::MAX } else { 0 }), t100[0])]);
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
					let t112 = i5444dfcf592f3874(l, lid0, t103, arg0, x11, t105, t26.as_ptr(), x12, x10, x15);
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

/// `i128_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e400aeec2aaaa2b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> [[u8; 16]; 16] {
	let [mut x1_0, mut x1_8] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 16]; 16] = [[0u8; 16]; 16];
	if !any(&live) { return res; }
	x1_0 = x0;
	x1_8 = sar64(x0, 63i64 as u32);
	let mut t0 = [[0u8; 16]; 16];
	let t1 = core::mem::transmute::<R<2>, [u32; 32]>(x1_0);
	let t2 = core::mem::transmute::<R<2>, [u32; 32]>(x1_8);
	for j in 0..16 { (t0[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t1[16 + j] as u64) << 32 | t1[j] as u64); (t0[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t2[16 + j] as u64) << 32 | t2[j] as u64) as i64); }
	for j in 0..16 { { res[j] = (((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `clif_f16_parent_step`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e4ab50ce1c36d56(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<2> {
	let [mut x3, mut x5, mut x6] = [Z1; 3];
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x2[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat64(4294967295u64);
		res = R(core::array::from_fn(|r| vbslq_u32(t2[0], t3[r], res[r])));
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = splat(1u32);
		x3 = R([vsubq_u32(x2[0], t4[0])]);
		let t5: R<2>;
		let t6 = bits(&live);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t8 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t9 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t10 = [0u32; 32];
			let mut t11 = t6;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = id3957cb2441e3f89(l, lid0, splat(u32::MAX), ((t7[16 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, ((t8[16 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j]);
				t10[j] = vgetq_lane_u32::<0>(t12[0]);
				t10[16 + j] = vgetq_lane_u32::<0>(t12[1]);
			}
			t5 = core::mem::transmute::<[u32; 32], R<2>>(t10);
		} else {
			t5 = i211a70d81bde2a6a(l, lid0, live, x0, x1, x3);
		}
		x4 = t5;
		let t13: R<1> = R([vandq_u32(x4[0], t4[0])]);
		let t14 = eq64(cat_w(t13, Z1), splat64(0u64));
		let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
		{
			let t16 = cat_w(lo(x3), Z1);
			res = R(core::array::from_fn(|r| vbslq_u32(t15[0], t16[r], res[r])));
			live = R([vbicq_u32(live[0], t15[0])]);
		}
		if any(&live) {
			let t17 = shr64(x4, 2u64 as u32);
			x5 = R([t17[0]]);
			let t18: R<1> = R([vsubq_u32(x5[0], t4[0])]);
			let t19: R<1> = R([vcgeq_u32(t18[0], x2[0])]);
			let t20: R<1> = R([vandq_u32(live[0], t19[0])]);
			{
				let t21 = splat64(4294967295u64);
				res = R(core::array::from_fn(|r| vbslq_u32(t20[0], t21[r], res[r])));
				live = R([vbicq_u32(live[0], t20[0])]);
			}
			if any(&live) {
				x6 = R([vsubq_u32(x2[0], x5[0])]);
				let t22 = splat(2u32);
				let t23: R<1> = R([vandq_u32(x4[0], t22[0])]);
				let t24 = ne64(cat_w(t23, Z1), splat64(0u64));
				let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
				{
					let t26 = cat_w(lo(x6), Z1);
					res = R(core::array::from_fn(|r| vbslq_u32(t25[0], t26[r], res[r])));
					live = R([vbicq_u32(live[0], t25[0])]);
				}
				if any(&live) {
					let t27: R<1> = R([vceqq_u32(x6[0], t0[0])]);
					let t28: R<1> = R([vandq_u32(live[0], t27[0])]);
					{
						let t29 = splat64(4294967295u64);
						res = R(core::array::from_fn(|r| vbslq_u32(t28[0], t29[r], res[r])));
						live = R([vbicq_u32(live[0], t28[0])]);
					}
					if any(&live) {
						let t30: u64 = 1u64.wrapping_shl(32u64 as u32);
						let t31 = splat(t30 as u32);
						let t32 = splat((t30 >> 32) as u32);
						let t33: R<1> = R([vorrq_u32(t31[0], x6[0])]);
						let t34 = cat_w(t33, lo(t32));
						res = R(core::array::from_fn(|r| vbslq_u32(live[0], t34[r], res[r])));
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `consolidate_stats_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e6f7aa00d7381df(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i5a061f7614d159da(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i5a061f7614d159da(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `blob_find`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e7da2c64915faa1(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: &mut [R<2>; 4], x3: &mut [R<1>; 3]) -> R<1> {
	let mut x4 = [0u8; 208];
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = ifc5f4532ed387681(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
	if any(&live) { core::ptr::copy(t1.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 208); }
	x5 = i142ab68c755211de(l, lid0, live, x4.as_mut_ptr() as *const u8);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4: R<1> = R([vcneq_u32(x5[0], t3[0])]);
		t2 = R([vandq_u32(t2[0], t4[0])]);
		if !any(&t2) { break; }
		let mut t5 = Z1;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t6 = t2;
		loop {
			let t7: R<1> = R([vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[0])]);
			t6 = R([vandq_u32(t6[0], t7[0])]);
			if !any(&t6) { break; }
			let t8 = splat(x7);
			let t9 = i3bf13aff7ca7e8c9(l, lid0, t6, x0, x1, x5, t8);
			let t10 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t11 = eq64(t9, (*x2)[t10]);
			x6 = R([vbslq_u32(t6[0], t11[0], x6[0])]);
			let t12: R<1> = R([vandq_u32(t6[0], live[0])]);
			let t13 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t14: R<1> = R([vmvnq_u32(x6[0])]);
		let t15: R<1> = R([vandq_u32(t2[0], t14[0])]);
		if any(&t15) {
			t5 = R([vorrq_u32(t5[0], t15[0])]);
		}
		let t16: R<1> = R([vbicq_u32(vandq_u32(t2[0], live[0]), t5[0])]);
		if any(&t16) {
			let t17 = splat(4u32);
			let t18 = i3bf13aff7ca7e8c9(l, lid0, t16, x0, x1, x5, t17);
			let t19: R<1> = R([t18[0]]);
			(*x3)[0] = R([vbslq_u32(t16[0], t19[0], (*x3)[0][0])]);
			let t20 = splat(5u32);
			let t21 = i3bf13aff7ca7e8c9(l, lid0, t16, x0, x1, x5, t20);
			let t22: R<1> = R([t21[0]]);
			(*x3)[1] = R([vbslq_u32(t16[0], t22[0], (*x3)[1][0])]);
			let t23 = splat(6u32);
			let t24 = i3bf13aff7ca7e8c9(l, lid0, t16, x0, x1, x5, t23);
			let t25: R<1> = R([t24[0]]);
			(*x3)[2] = R([vbslq_u32(t16[0], t25[0], (*x3)[2][0])]);
			let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t16[0], t26[0], res[0])]);
			live = R([vbicq_u32(live[0], t16[0])]);
		}
		let t27: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t28 = i142ab68c755211de(l, lid0, t27, x4.as_mut_ptr() as *const u8);
		x5 = R([vbslq_u32(t27[0], t28[0], x5[0])]);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		let t29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t29[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `order_passes_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e83c40ea9d3f2ab(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t13 = i5251d5b53e91f8ab(l, lid0, live, t11.as_ptr());
		ibf7542800b223c64(l, lid0, live, t11.as_ptr(), x12, (t11.as_ptr().wrapping_add(128usize) as *const u32).read_unaligned(), x12, t12, t13, (t11.as_ptr().wrapping_add(108usize) as *const u32).read_unaligned(), x10);
	}
}

/// `wave_map_count_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1eb34e55893f8a91(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `probe_built`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ec5a06ee26613ba(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u64, x3: u32, x4: *const u8) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6 = Z1;
	let mut x5 = Z2;
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	(x4 as *mut u64).write_unaligned(0u64);
	if ((x3) == (0u32)) {
		res = id2125bb75ce53e17(l, lid0, splat(u32::MAX), x0, x1, x2, x3);
		return res;
	}
	x5 = splat64(0u64);
	x6 = splat(x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x6[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = splat64(x0 as usize as u64);
		let t4 = i134db8613b1ab0de(l, lid0, t0, t3, x6);
		let t5 = x5 + splat64(1u64);
		x5 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t5[r], x5[r])));
		let t6: R<1>;
		let t7 = bits(&t0);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10: *const u8 = ((t4.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t11 = ib057a6b042aa3e15(l, lid0, splat(u32::MAX), t10, x2, x3);
				t8[j] = if t11 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			let t12 = splat64(x2);
			let t13 = splat(x3);
			t6 = i7c4a209fa4d65fa7(l, lid0, t0, t4.as_ptr() as *const u8, 0u32, t12, t13);
		}
		let t14: R<1> = R([vmvnq_u32(t6[0])]);
		let t15: R<1> = R([vandq_u32(t0[0], t14[0])]);
		if any(&t15) {
			let t16 = iota(0u32);
			let t17 = ix_on(t15, t16);
			let t18 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t17, 80);
			let t19 = ix_on(t15, t16);
			let t20 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t19, 80);
			let t21: R<1> = R([vsubq_u32(t18[0], t20[0])]);
			let t22 = core::mem::transmute::<R<1>, [u32; 16]>(t21);
			let t23 = bits(&t15);
			if t23 != 0 { let j = 31 - t23.leading_zeros() as usize; (x4 as *mut u64).write_unaligned((((x4 as *const u64).read_unaligned() as usize as *const u8) as *const u8).wrapping_add((t22[j] as usize).wrapping_mul(1)) as usize as u64); }
		}
		let t24 = iota(0u32);
		let t25 = ix_on(t0, t24);
		x6 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t25, 80);
		let t26: R<1> = R([vandq_u32(t0[0], live[0])]);
	}
	res = x5;
	return res;
}


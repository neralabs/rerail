//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `consolidate_count_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if71a3ae27a02737e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i45ec392597444c18(l, lid0, arg0);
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
							let t24 = i533b64a8d4790a2b(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i533b64a8d4790a2b(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `house_adds`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if7afd648f86515ce(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> R<1> {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x7, mut x10, mut x13, mut x14] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x5);
		let t2 = splat(x6);
		let t3: R<1> = R([vcgtq_u32(t1[0], t2[0])]);
		t0 = R([vandq_u32(t0[0], t3[0])]);
		if !any(&t0) { break; }
		x7 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x8 = 0u32;
		loop {
			if !(x8 < 4u32) { break; }
			let t4: R<1> = R([vandq_u32(t0[0], x7[0])]);
			let mut t5: R<1> = x7;
			if any(&t4) {
				let t6: R<2>;
				let t7 = bits(&t4);
				if t7.count_ones() <= 2 {
					let mut t8 = [0u32; 16];
					let mut t9 = t7;
					while t9 != 0 {
						let j = t9.trailing_zeros() as usize;
						t9 &= t9 - 1;
						let t10 = i9289edb44abadcb5(l, lid0, splat(u32::MAX), x1, x6, x8);
						let t11: u64 = t10 as u64;
						t8[j] = t11 as u32;
						t8[8 + j] = (t11 >> 32) as u32;
					}
					t6 = core::mem::transmute::<[u32; 16], R<2>>(t8);
				} else {
					let t12 = i9289edb44abadcb5(l, lid0, t4, x1, x6, x8);
					t6 = splat64(t12 as u64);
				}
				let t13: R<2>;
				let t14 = bits(&t4);
				if t14.count_ones() <= 2 {
					let mut t15 = [0u32; 16];
					let mut t16 = t14;
					while t16 != 0 {
						let j = t16.trailing_zeros() as usize;
						t16 &= t16 - 1;
						let t17 = i9289edb44abadcb5(l, lid0, splat(u32::MAX), x1, x5.wrapping_add(j as u32), x8);
						let t18: u64 = t17 as u64;
						t15[j] = t18 as u32;
						t15[8 + j] = (t18 >> 32) as u32;
					}
					t13 = core::mem::transmute::<[u32; 16], R<2>>(t15);
				} else {
					t13 = i762bee3b00dd7ed0(l, lid0, t4, x1, x5, x8);
				}
				let t19 = eq64(t6, t13);
				t5 = R([vbslq_u32(t4[0], t19[0], t5[0])]);
			}
			x7 = t5;
			let t20 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t21: R<1> = R([vandq_u32(t0[0], x7[0])]);
		{
			let t22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t21[0], t22[0], res[0])]);
			live = R([vbicq_u32(live[0], t21[0])]);
		}
		let t23: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t24 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		x9 = 0u32;
		let mut t25 = live;
		loop {
			let t26 = splat(if x9 < x3 { u32::MAX } else { 0 });
			t25 = R([vandq_u32(t25[0], t26[0])]);
			if !any(&t25) { break; }
			let t27: R<1>;
			let t28 = bits(&t25);
			if t28.count_ones() <= 2 {
				let mut t29 = [0u32; 8];
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					let t31 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), x2, x9);
					t29[j] = t31 as u32;
				}
				t27 = core::mem::transmute::<[u32; 8], R<1>>(t29);
			} else {
				let t32 = i831f1dd950df02ec(l, lid0, t25, x2, x9);
				t27 = splat(t32 as u32);
			}
			let t33 = splat(0i32 as u32);
			x10 = R([vcgtq_s32(vreinterpretq_s32_u32(t27[0]), vreinterpretq_s32_u32(t33[0]))]);
			x11 = 0u32;
			loop {
				if !(x11 < 4u32) { break; }
				let t34: R<1> = R([vandq_u32(t25[0], x10[0])]);
				let mut t35: R<1> = x10;
				if any(&t34) {
					let t36: R<2>;
					let t37 = bits(&t34);
					if t37.count_ones() <= 2 {
						let mut t38 = [0u32; 16];
						let mut t39 = t37;
						while t39 != 0 {
							let j = t39.trailing_zeros() as usize;
							t39 &= t39 - 1;
							let t40 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x2, x9, x11);
							let t41: u64 = t40 as u64;
							t38[j] = t41 as u32;
							t38[8 + j] = (t41 >> 32) as u32;
						}
						t36 = core::mem::transmute::<[u32; 16], R<2>>(t38);
					} else {
						let t42 = i4f183bad7316eb74(l, lid0, t34, x2, x9, x11);
						t36 = splat64(t42 as u64);
					}
					let t43: R<2>;
					let t44 = bits(&t34);
					if t44.count_ones() <= 2 {
						let mut t45 = [0u32; 16];
						let mut t46 = t44;
						while t46 != 0 {
							let j = t46.trailing_zeros() as usize;
							t46 &= t46 - 1;
							let t47 = i9289edb44abadcb5(l, lid0, splat(u32::MAX), x1, x5.wrapping_add(j as u32), x11);
							let t48: u64 = t47 as u64;
							t45[j] = t48 as u32;
							t45[8 + j] = (t48 >> 32) as u32;
						}
						t43 = core::mem::transmute::<[u32; 16], R<2>>(t45);
					} else {
						t43 = i762bee3b00dd7ed0(l, lid0, t34, x1, x5, x11);
					}
					let t49 = eq64(t36, t43);
					t35 = R([vbslq_u32(t34[0], t49[0], t35[0])]);
				}
				x10 = t35;
				let t50 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t51: R<1> = R([vandq_u32(t25[0], x10[0])]);
			{
				let t52 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t51[0], t52[0], res[0])]);
				live = R([vbicq_u32(live[0], t51[0])]);
			}
			let t53: R<1> = R([vandq_u32(t25[0], live[0])]);
			let t54 = x9;
			x9 = x9.wrapping_add(1u32);
			t25 = R([vandq_u32(t25[0], live[0])]);
		}
		if any(&live) {
			if ((x4) == (4294967295u32)) {
				let t55 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(live[0], t55[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
			if any(&live) {
				let t56: R<2>;
				let t57 = bits(&live);
				if t57.count_ones() <= 2 {
					let mut t58 = [0u32; 16];
					let mut t59 = t57;
					while t59 != 0 {
						let j = t59.trailing_zeros() as usize;
						t59 &= t59 - 1;
						let t60 = i9289edb44abadcb5(l, lid0, splat(u32::MAX), x1, x5.wrapping_add(j as u32), 0u32);
						let t61: u64 = t60 as u64;
						t58[j] = t61 as u32;
						t58[8 + j] = (t61 >> 32) as u32;
					}
					t56 = core::mem::transmute::<[u32; 16], R<2>>(t58);
				} else {
					t56 = i762bee3b00dd7ed0(l, lid0, live, x1, x5, 0u32);
				}
				let t62 = i60a9ff06d8ea9dd8(l, lid0, live, arg0, x4, 0u32, t56);
				x13 = i4eb6db1120770198(l, lid0, live, t62.as_ptr() as *const u8, 0u32);
				let mut t63 = live;
				loop {
					let t64 = splat(4294967295u32);
					let t65: R<1> = R([vcneq_u32(x13[0], t64[0])]);
					t63 = R([vandq_u32(t63[0], t65[0])]);
					if !any(&t63) { break; }
					x14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					x15 = 1u32;
					loop {
						if !(x15 < 4u32) { break; }
						let t66: R<1> = R([vandq_u32(t63[0], x14[0])]);
						let mut t67: R<1> = x14;
						if any(&t66) {
							let t68 = splat(x4);
							let t69 = splat(x15);
							let t70 = i6050cb7505f316b0(l, lid0, t66, arg0, t68, x13, t69);
							let t71: R<2>;
							let t72 = bits(&t66);
							if t72.count_ones() <= 2 {
								let mut t73 = [0u32; 16];
								let mut t74 = t72;
								while t74 != 0 {
									let j = t74.trailing_zeros() as usize;
									t74 &= t74 - 1;
									let t75 = i9289edb44abadcb5(l, lid0, splat(u32::MAX), x1, x5.wrapping_add(j as u32), x15);
									let t76: u64 = t75 as u64;
									t73[j] = t76 as u32;
									t73[8 + j] = (t76 >> 32) as u32;
								}
								t71 = core::mem::transmute::<[u32; 16], R<2>>(t73);
							} else {
								t71 = i762bee3b00dd7ed0(l, lid0, t66, x1, x5, x15);
							}
							let t77 = eq64(t70, t71);
							t67 = R([vbslq_u32(t66[0], t77[0], t67[0])]);
						}
						x14 = t67;
						let t78 = x15;
						x15 = x15.wrapping_add(1u32);
					}
					let t79: R<1> = R([vandq_u32(t63[0], x14[0])]);
					{
						let t80 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t79[0], t80[0], res[0])]);
						live = R([vbicq_u32(live[0], t79[0])]);
					}
					let t81: R<1> = R([vandq_u32(t63[0], live[0])]);
					x13 = i4eb6db1120770198(l, lid0, t81, t62.as_ptr() as *const u8, 0u32);
					t63 = R([vandq_u32(t63[0], live[0])]);
				}
				if any(&live) {
					let t82 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(live[0], t82[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `sw_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if7cc912f7ddd430a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: R<1>) -> [[u8; 40]; 8] {
	let mut x5: u32 = 0;
	let mut x3_0: *const u8 = core::ptr::null();
	let mut x3_36: u32 = 0;
	let [mut x4, mut x3_8, mut x3_12, mut x3_16, mut x3_20, mut x3_24, mut x3_28, mut x3_32] = [Z1; 8];
	let mut live = k;
	let mut res: [[u8; 40]; 8] = [[0u8; 40]; 8];
	if !any(&live) { return res; }
	x3_0 = x0;
	let t0 = i90a502af94061c4f(l, lid0, live, 320u32);
	x4 = splat(t0.wrapping_add(4194304u32));
	x5 = x1.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	x3_8 = x4;
	let t1 = splat(8u32.wrapping_mul(x1));
	let t2: R<1> = R([vaddq_u32(x4[0], t1[0])]);
	x4 = icf62698554079511(l, lid0, live, t2);
	x3_12 = x4;
	let t3 = splat(8u32.wrapping_mul(x5.wrapping_add(1u32)));
	let t4: R<1> = R([vaddq_u32(x4[0], t3[0])]);
	x4 = icf62698554079511(l, lid0, live, t4);
	x3_16 = x4;
	let t5 = iff5b739eb61316d8(l, lid0, live, x1);
	let t6 = splat(16u32.wrapping_mul(t5));
	let t7: R<1> = R([vaddq_u32(x4[0], t6[0])]);
	x4 = icf62698554079511(l, lid0, live, t7);
	x3_20 = x4;
	let t8 = splat(8u32);
	let t9: R<1> = R([vmulq_u32(t8[0], x2[0])]);
	let t10: R<1> = R([vaddq_u32(x4[0], t9[0])]);
	x4 = icf62698554079511(l, lid0, live, t10);
	x3_24 = x4;
	let t11 = splat(4u32);
	let t12: R<1> = R([vmulq_u32(t11[0], x2[0])]);
	let t13: R<1> = R([vaddq_u32(x4[0], t12[0])]);
	x4 = icf62698554079511(l, lid0, live, t13);
	x3_28 = x4;
	let t14: R<1> = R([vmulq_u32(t11[0], x2[0])]);
	let t15: R<1> = R([vaddq_u32(x4[0], t14[0])]);
	x4 = icf62698554079511(l, lid0, live, t15);
	x3_32 = x4;
	let mut t16 = [[0u8; 40]; 8];
	let t17 = core::mem::transmute::<R<1>, [u32; 8]>(x3_8);
	let t18 = core::mem::transmute::<R<1>, [u32; 8]>(x3_12);
	let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x3_16);
	let t20 = core::mem::transmute::<R<1>, [u32; 8]>(x3_20);
	let t21 = core::mem::transmute::<R<1>, [u32; 8]>(x3_24);
	let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x3_28);
	let t23 = core::mem::transmute::<R<1>, [u32; 8]>(x3_32);
	for j in 0..8 { (t16[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x3_0); (t16[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t17[j]); (t16[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t18[j]); (t16[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t19[j]); (t16[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t20[j]); (t16[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t21[j]); (t16[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t22[j]); (t16[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t23[j]); (t16[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x3_36); }
	for j in 0..8 { { res[j] = (((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `ukl_sg_inclusive_sum_total`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if7de10d30ee36032(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>, x2: &mut R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = idcc264b50ac979e0(l, lid0, live, x0, x1);
	let t0 = splat(7u32);
	let t1 = idb2b372f05ad580c(l, lid0, live, x3, t0);
	(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t1[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
	res = x3;
	return res;
}

/// `delta_touch`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if7e9bece56f26c96(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = splat(x1);
		let t3 = i71bb1b75f391f696(l, lid0, t1, x0, t2);
	}
}

/// `sk_label_slot`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if83b8e17a12650f2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = ((x0.wrapping_add(48usize) as *const u64).read_unaligned() as u32).wrapping_sub(1u32);
	let t0 = i39a4a961c3a90a2e(l, lid0, live, x1);
	x3 = (t0 as u32) & x2;
	loop {
		let mut t1: bool = (x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
		if t1 {
			t1 = (x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != x1;
		}
		if !t1 { break; }
		x3 = x3.wrapping_add(1u32) & x2;
	}
	res = x3;
	return res;
}

/// `ix_rank`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8594c1f9580ade8(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: u32) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	let t0 = iota(x2);
	let t1 = splat(!63u32);
	x3 = R([vandq_u32(t0[0], t1[0])]);
	let t2 = splat(64u32);
	let t3: R<1> = R([vaddq_u32(x3[0], t2[0])]);
	let t4: R<1> = R([vcltq_u32(t3[0], x1[0])]);
	let mut t5 = Z1;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t8: R<1> = R([vaddq_u32(x3[0], t2[0])]);
		t5 = R([vbslq_u32(t6[0], t8[0], t5[0])]);
	}
	{
		t5 = R([vbslq_u32(t7[0], x1[0], t5[0])]);
	}
	x4 = t5;
	x5 = x3;
	x6 = x3;
	let mut t9 = live;
	loop {
		let t10: R<1> = R([vcltq_u32(x6[0], x4[0])]);
		t9 = R([vandq_u32(t9[0], t10[0])]);
		if !any(&t9) { break; }
		let t11: R<1> = R([vcneq_u32(x6[0], t0[0])]);
		let t12: R<1> = R([vandq_u32(t9[0], t11[0])]);
		let mut t13: R<1> = t11;
		if any(&t12) {
			let t14: R<1>;
			let t15 = bits(&t12);
			if t15.count_ones() <= 2 {
				let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t17 = [0u32; 8];
				let mut t18 = t15;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = i67e67ec057dc7eec(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)), t16[j], x2.wrapping_add(j as u32));
					t17[j] = vgetq_lane_u32::<0>(t19[0]);
				}
				t14 = core::mem::transmute::<[u32; 8], R<1>>(t17);
			} else {
				t14 = i3efe76dcadad43f8(l, lid0, t12, x0b, x0i, x6, t0);
			}
			t13 = R([vbslq_u32(t12[0], t14[0], t13[0])]);
		}
		let mut t20 = Z1;
		let t21: R<1> = R([vandq_u32(t9[0], t13[0])]);
		let t22: R<1> = R([vbicq_u32(t9[0], t13[0])]);
		{
			let t23 = splat(1u32);
			t20 = R([vbslq_u32(t21[0], t23[0], t20[0])]);
		}
		{
			let t24 = Z1;
			t20 = R([vbslq_u32(t22[0], t24[0], t20[0])]);
		}
		let t25: R<1> = R([vaddq_u32(x5[0], t20[0])]);
		x5 = R([vbslq_u32(t9[0], t25[0], x5[0])]);
		let t26: R<1> = R([vandq_u32(t9[0], live[0])]);
		let t27 = splat(1u32);
		let t28: R<1> = R([vaddq_u32(x6[0], t27[0])]);
		let t29 = x6;
		x6 = t28;
	}
	res = x5;
	return res;
}

/// `order_rank_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8666d9edfdc0bdb(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_92: u32 = 0;
	let mut x6_120: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i97f7710cbab7ed0c(l, lid0, live, arg0, x1, x2);
	x6_92 = (t0.as_ptr().wrapping_add(92) as *const u32).read_unaligned();
	x6_120 = (t0.as_ptr().wrapping_add(120) as *const bool).read_unaligned();
	x7 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if x6_120 {
		t1 = 0u32;
	} else {
		t1 = x6_92;
	}
	res = t1;
	return res;
}

/// `delta_set_grid`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if86a1b14a932516f(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32) {
	let mut live = splat(u32::MAX);
	(x0.wrapping_add((0u32.wrapping_add((x1 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x2);
	let t0: u32;
	if (((x1.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
		t0 = x2;
	} else {
		t0 = x2.wrapping_add(8u32).wrapping_sub(1u32).checked_div(8u32).unwrap_or(0);
	}
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t0);
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())).wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `order_passes_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8df7593f9c97367(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_92: u32 = 0;
	let mut x6_112: u32 = 0;
	let mut x6_120: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i97f7710cbab7ed0c(l, lid0, live, arg0, x1, x2);
	x6_92 = (t0.as_ptr().wrapping_add(92) as *const u32).read_unaligned();
	x6_112 = (t0.as_ptr().wrapping_add(112) as *const u32).read_unaligned();
	x6_120 = (t0.as_ptr().wrapping_add(120) as *const bool).read_unaligned();
	x7 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if x6_120 {
		t1 = 0u32;
	} else {
		t1 = ia4a1ab86f8177c7b(l, lid0, live, x7, x6_112, x6_92);
	}
	res = t1;
	return res;
}

/// `sk_atomic_less`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if95734dc60f87a8b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>) {
	let [mut x2, mut x3] = [Z1; 2];
	let mut x1 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0: R<1> = R([vshlq_n_u32::<2>(x0i[0])]);
	let t1: R<1> = R([vshrq_n_u32::<30>(x0i[0])]);
	let t2 = cat_w(t0, t1);
	let t3 = splat64(x0b as usize as u64) + t2;
	x1 = cat_w(lo(t3), hi(t3));
	x2 = lda_u32(x1, live);
	let mut t4 = live;
	loop {
		let t5 = Z1;
		let t6: R<1> = R([vcneq_u32(x2[0], t5[0])]);
		t4 = R([vandq_u32(t4[0], t6[0])]);
		if !any(&t4) { break; }
		let t7 = splat(1u32);
		let t8: R<1> = R([vsubq_u32(x2[0], t7[0])]);
		x3 = ifa235788f3a6c942(l, lid0, t4, x1, x2, t8);
		let t9: R<1> = R([vceqq_u32(x3[0], x2[0])]);
		let t10: R<1> = R([vandq_u32(t4[0], t9[0])]);
		{
			live = R([vbicq_u32(live[0], t10[0])]);
		}
		let t11: R<1> = R([vandq_u32(t4[0], live[0])]);
		if any(&t11) {
			x2 = x3;
		}
		let t12: R<1> = R([vandq_u32(t4[0], live[0])]);
		t4 = R([vandq_u32(t4[0], live[0])]);
	}
}

/// `src_less`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if95b6c7d88b8272d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = i4b4b37ea54ba2456(l, lid0, live, x0, x1, x2);
	let t0 = splat(0i32 as u32);
	let t1: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x3[0]), vreinterpretq_s32_u32(t0[0]))]);
	let t2: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let t3: R<1> = R([vcltq_u32(x1[0], x2[0])]);
	let t4: R<1> = R([vandq_u32(t2[0], t3[0])]);
	res = R([vorrq_u32(t1[0], t4[0])]);
	return res;
}

/// `named_blocks_named_blocks_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if984483fd4c3f8d9(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `rr_extra`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9974456b211fede(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i65225fd7f82dc69b(l, lid0, live, x0, x1);
	let t1 = splat(2147483648u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	let t3 = Z1;
	res = R([vcneq_u32(t2[0], t3[0])]);
	return res;
}

/// `refused`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9cb0dc09e4ef856(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> bool {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(8usize) as *const u32).read_unaligned() != 0u32;
	return res;
}

/// `same_cols`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa15c3ddd4d311e8(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32, x2: R<1>, x3: *const u8, x4: R<1>, x5: u32) -> R<1> {
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x6 < x5 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2 = splat(x1);
		let t3 = splat(x6);
		let t4 = i6050cb7505f316b0(l, lid0, t0, arg0, t2, x2, t3);
		let t5: R<2>;
		let t6 = bits(&t0);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t8 = [0u32; 16];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x3, t7[j], x6);
				let t11: u64 = t10 as u64;
				t8[j] = t11 as u32;
				t8[8 + j] = (t11 >> 32) as u32;
			}
			t5 = core::mem::transmute::<[u32; 16], R<2>>(t8);
		} else {
			let t12 = splat64(x3 as usize as u64);
			let t13 = splat(x6);
			t5 = ida10d64194e4ab8c(l, lid0, t0, t12, x4, t13);
		}
		let t14 = ne64(t4, t5);
		let t15: R<1> = R([vandq_u32(t0[0], t14[0])]);
		{
			let t16 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t15[0], t16[0], res[0])]);
			live = R([vbicq_u32(live[0], t15[0])]);
		}
		let t17: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t18 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t19 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t19[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ukl_atomic_cas`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa235788f3a6c942(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
	let t2 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
	let mut t3 = [0u32; 8];
	let t4 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t4[j] != 0 { t3[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).compare_exchange(t1[j] as u32, t2[j] as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	res = R([vld1q_u32(t3.as_ptr().add(0))]);
	return res;
}

/// `src_item`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa3d1dd3f7b54084(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, mut x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> [[u8; 64]; 8] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(24usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x4_0: u32 = 0;
	let mut x4_4: u32 = 0;
	let mut x4_8: u32 = 0;
	let mut x4_12: u32 = 0;
	let mut x4_16: *const u8 = core::ptr::null();
	let mut x4_24: u32 = 0;
	let mut x4_28: u32 = 0;
	let mut x4_32: u32 = 0;
	let mut x4_36: u32 = 0;
	let mut x4_40: u32 = 0;
	let mut x4_44: u32 = 0;
	let mut x4_48: u32 = 0;
	let mut x4_52: u32 = 0;
	let mut x4_56: u32 = 0;
	let mut x4_60: u32 = 0;
	let mut x7 = Z1;
	let mut live = k;
	let mut res: [[u8; 64]; 8] = [[0u8; 64]; 8];
	if !any(&live) { return res; }
	let t0 = i3ce86c3b986e7f5e(l, lid0, live, a0, a1);
	x4_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x4_4 = (t0.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	x4_8 = (t0.as_ptr().wrapping_add(8) as *const u32).read_unaligned();
	x4_12 = (t0.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
	x4_16 = (t0.as_ptr().wrapping_add(16) as *const *const u8).read_unaligned();
	x4_24 = (t0.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
	x4_28 = (t0.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
	x4_32 = (t0.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
	x4_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	x4_40 = (t0.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
	x4_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	x4_48 = (t0.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
	x4_52 = (t0.as_ptr().wrapping_add(52) as *const u32).read_unaligned();
	x4_56 = (t0.as_ptr().wrapping_add(56) as *const u32).read_unaligned();
	x4_60 = (t0.as_ptr().wrapping_add(60) as *const u32).read_unaligned();
	x5 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(if true { u32::MAX } else { 0 });
		t1 = R([vandq_u32(t1[0], t2[0])]);
		if !any(&t1) { break; }
		x6 = x4_36.wrapping_sub(x4_32);
		let mut t3 = [0u8; 64];
		(t3.as_mut_ptr().add(0) as *mut u32).write_unaligned(x4_0);
		(t3.as_mut_ptr().add(4) as *mut u32).write_unaligned(x4_4);
		(t3.as_mut_ptr().add(8) as *mut u32).write_unaligned(x4_8);
		(t3.as_mut_ptr().add(12) as *mut u32).write_unaligned(x4_12);
		(t3.as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16);
		(t3.as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24);
		(t3.as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28);
		(t3.as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32);
		(t3.as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36);
		(t3.as_mut_ptr().add(40) as *mut u32).write_unaligned(x4_40);
		(t3.as_mut_ptr().add(44) as *mut u32).write_unaligned(x4_44);
		(t3.as_mut_ptr().add(48) as *mut u32).write_unaligned(x4_48);
		(t3.as_mut_ptr().add(52) as *mut u32).write_unaligned(x4_52);
		(t3.as_mut_ptr().add(56) as *mut u32).write_unaligned(x4_56);
		(t3.as_mut_ptr().add(60) as *mut u32).write_unaligned(x4_60);
		let t4: R<1>;
		let t5 = bits(&t1);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i811300fe50024329(l, lid0, splat(u32::MAX), t3.as_ptr());
				t6[j] = t8;
			}
			t4 = core::mem::transmute::<[u32; 8], R<1>>(t6);
		} else {
			let t9 = i811300fe50024329(l, lid0, t1, t3.as_ptr());
			t4 = splat(t9);
		}
		x7 = t4;
		let t10 = splat(x6);
		let t11: R<1> = R([vaddq_u32(t10[0], x7[0])]);
		let t12: R<1> = R([vcltq_u32(x1[0], t11[0])]);
		let t13 = splat(if x5.wrapping_add(1u32) == a2 { u32::MAX } else { 0 });
		let t14: R<1> = R([vorrq_u32(t12[0], t13[0])]);
		let t15: R<1> = R([vandq_u32(t1[0], t14[0])]);
		if any(&t15) {
			let t16 = splat(x6);
			let t17: R<1> = R([vcgeq_u32(x1[0], t16[0])]);
			(*x3) = R([vbslq_u32(t15[0], t17[0], (*x3)[0])]);
			let mut t18 = Z1;
			let t19: R<1> = R([vandq_u32(t15[0], (*x3)[0])]);
			let t20: R<1> = R([vbicq_u32(t15[0], (*x3)[0])]);
			if any(&t19) {
				let t21: R<1>;
				let t22 = bits(&t19);
				if t22.count_ones() <= 2 {
					let mut t23 = [0u32; 8];
					let mut t24 = t22;
					while t24 != 0 {
						let j = t24.trailing_zeros() as usize;
						t24 &= t24 - 1;
						let t25 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), x4_16);
						t23[j] = t25;
					}
					t21 = core::mem::transmute::<[u32; 8], R<1>>(t23);
				} else {
					let t26 = ie713fe6cb41d6eb5(l, lid0, t19, x4_16);
					t21 = splat(t26);
				}
				let t27: R<1> = R([vaddq_u32(t21[0], x1[0])]);
				let t28 = splat(x6);
				let t29: R<1> = R([vsubq_u32(t27[0], t28[0])]);
				let t30: R<2>;
				let t31 = bits(&t19);
				if t31.count_ones() <= 2 {
					let t32 = core::mem::transmute::<R<1>, [u32; 8]>(t29);
					let mut t33 = [0u32; 16];
					let mut t34 = t31;
					while t34 != 0 {
						let j = t34.trailing_zeros() as usize;
						t34 &= t34 - 1;
						let t35 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), x4_16, t32[j], 1u32);
						t33[j] = vgetq_lane_u32::<0>(t35[0]);
						t33[8 + j] = vgetq_lane_u32::<0>(t35[1]);
					}
					t30 = core::mem::transmute::<[u32; 16], R<2>>(t33);
				} else {
					let t36 = splat64(x4_16 as usize as u64);
					let t37 = splat(1u32);
					t30 = i8662c43f4e55a1aa(l, lid0, t19, t36, t29, t37);
				}
				let t38: R<1> = R([t30[0]]);
				t18 = R([vbslq_u32(t19[0], t38[0], t18[0])]);
			}
			{
				let t39 = splat(x4_32);
				let t40: R<1> = R([vaddq_u32(t39[0], x1[0])]);
				t18 = R([vbslq_u32(t20[0], t40[0], t18[0])]);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t15[0], t18[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			let mut t41 = [0u8; 64];
			(t41.as_mut_ptr().add(0) as *mut u32).write_unaligned(x4_0);
			(t41.as_mut_ptr().add(4) as *mut u32).write_unaligned(x4_4);
			(t41.as_mut_ptr().add(8) as *mut u32).write_unaligned(x4_8);
			(t41.as_mut_ptr().add(12) as *mut u32).write_unaligned(x4_12);
			(t41.as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16);
			(t41.as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24);
			(t41.as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28);
			(t41.as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32);
			(t41.as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36);
			(t41.as_mut_ptr().add(40) as *mut u32).write_unaligned(x4_40);
			(t41.as_mut_ptr().add(44) as *mut u32).write_unaligned(x4_44);
			(t41.as_mut_ptr().add(48) as *mut u32).write_unaligned(x4_48);
			(t41.as_mut_ptr().add(52) as *mut u32).write_unaligned(x4_52);
			(t41.as_mut_ptr().add(56) as *mut u32).write_unaligned(x4_56);
			(t41.as_mut_ptr().add(60) as *mut u32).write_unaligned(x4_60);
			let t42 = core::mem::transmute::<R<1>, [u32; 8]>(t15);
			for j in 0..8 { if t42[j] != 0 { res[j] = (t41.as_ptr() as *const [u8; 64]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t15[0])]);
		}
		let t43: R<1> = R([vandq_u32(t1[0], live[0])]);
		if any(&t43) {
			let t44 = splat(x6);
			let t45: R<1> = R([vaddq_u32(t44[0], x7[0])]);
			x1 = R([vsubq_u32(x1[0], t45[0])]);
			let t46 = i3ce86c3b986e7f5e(l, lid0, t43, a0, x4_40);
			x4_0 = (t46.as_ptr() as *const u32).read_unaligned();
			x4_4 = (t46.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
			x4_8 = (t46.as_ptr().wrapping_add(8) as *const u32).read_unaligned();
			x4_12 = (t46.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
			x4_16 = (t46.as_ptr().wrapping_add(16) as *const *const u8).read_unaligned();
			x4_24 = (t46.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
			x4_28 = (t46.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
			x4_32 = (t46.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
			x4_36 = (t46.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
			x4_40 = (t46.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
			x4_44 = (t46.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
			x4_48 = (t46.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
			x4_52 = (t46.as_ptr().wrapping_add(52) as *const u32).read_unaligned();
			x4_56 = (t46.as_ptr().wrapping_add(56) as *const u32).read_unaligned();
			x4_60 = (t46.as_ptr().wrapping_add(60) as *const u32).read_unaligned();
		}
		let t47: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t48 = x5;
		x5 = x5.wrapping_add(1u32);
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	res
}

/// `change_rows_header_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa758b5c08dc570e(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `k0_places`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifaeaa7447b81b56f(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 400u32.wrapping_add(4u32.wrapping_mul(x0.wrapping_add(1u32)));
	return res;
}

/// `own_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifaf7e4ed3d0b389d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>) -> R<1> {
    let a0: u32 = (x1.wrapping_add(36usize) as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(32usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x1 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x5, mut x6, mut x8, mut x9, mut x10, mut x15] = [Z1; 6];
	let [mut x4, mut x7, mut x11, mut x13] = [Z2; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((a0) == (a1)) {
		res = splat(4294967295u32);
		return res;
	}
	if (((a2.wrapping_add(36usize) as *const u32).read_unaligned()) == (0u32)) {
		x3 = a1;
		let mut t0 = live;
		loop {
			let t1 = splat(if x3 < a0 { u32::MAX } else { 0 });
			t0 = R([vandq_u32(t0[0], t1[0])]);
			if !any(&t0) { break; }
			let t2 = splat(x3);
			let t3 = i308a1441272fa1c6(l, lid0, t0, x0, x1, t2, x2);
			let t4: R<1> = R([vandq_u32(t0[0], t3[0])]);
			{
				let t5 = splat(x3);
				res = R([vbslq_u32(t4[0], t5[0], res[0])]);
				live = R([vbicq_u32(live[0], t4[0])]);
			}
			let t6: R<1> = R([vandq_u32(t0[0], live[0])]);
			let t7 = x3;
			x3 = x3.wrapping_add(1u32);
			t0 = R([vandq_u32(t0[0], live[0])]);
		}
		if any(&live) {
			let t8 = splat(4294967295u32);
			res = R([vbslq_u32(live[0], t8[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	if any(&live) {
		let t9: R<1>;
		let t10 = bits(&live);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 8];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), a2, 112u32, 8u32);
				t11[j] = t13;
			}
			t9 = core::mem::transmute::<[u32; 8], R<1>>(t11);
		} else {
			let t14 = idbd574e8f70b9cd0(l, lid0, live, a2, 112u32, 8u32);
			t9 = splat(t14);
		}
		let t15: R<1> = R([t9[0]]);
		let t16 = splat64(a2 as usize as u64) + cat_w(t15, Z1);
		x4 = cat_w(lo(t16), hi(t16));
		let t17 = addrs_w(x4, live);
		let t18 = x4 + splat64(0u64);
		let t19: [usize; 8] = core::array::from_fn(|j| t17[j].wrapping_add(0u64 as u64 as usize));
		x5 = ldj_u32(|j| (t19[j] as *const u8) as *const u8);
		let t20 = x4 + splat64(4u64);
		let t21: [usize; 8] = core::array::from_fn(|j| t17[j].wrapping_add(4u64 as u64 as usize));
		let t22 = ldj_u32(|j| (t21[j] as *const u8) as *const u8);
		let t23 = Z1;
		let t24: R<1> = R([vcneq_u32(t22[0], t23[0])]);
		let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
		if any(&t25) {
			let t26 = x4 + splat64(8u64);
			let t27: [usize; 8] = core::array::from_fn(|j| t17[j].wrapping_add(8u64 as u64 as usize));
			x6 = ldj_u16(|j| (t27[j] as *const u8) as *const u8);
			x7 = i79b740f5965d3573(l, lid0, t25, x0, x2, x6);
			x8 = splat(a1);
			let t28 = splat(a0);
			x9 = t28;
			let mut t29 = t25;
			loop {
				let t30: R<1> = R([vcltq_u32(x8[0], x9[0])]);
				t29 = R([vandq_u32(t29[0], t30[0])]);
				if !any(&t29) { break; }
				let t31: R<1> = R([vaddq_u32(x8[0], x9[0])]);
				x10 = R([vshlq_u32(t31[0], vdupq_n_s32(-1))]);
				let t32 = id96c45255dbd2c14(l, lid0, t29, x1, x10, x6);
				let t33 = lt64s(t32, x7);
				let t34: R<1> = R([vandq_u32(t29[0], t33[0])]);
				{
					let t35 = splat(1u32);
					let t36: R<1> = R([vaddq_u32(x10[0], t35[0])]);
					x8 = R([vbslq_u32(t34[0], t36[0], x8[0])]);
				}
				let t37: R<1> = R([vbicq_u32(t29[0], t33[0])]);
				{
					x9 = R([vbslq_u32(t37[0], x10[0], x9[0])]);
				}
			}
			let mut t38 = t25;
			loop {
				let t39: R<1> = R([vcltq_u32(x8[0], t28[0])]);
				let t40: R<1> = R([vandq_u32(t38[0], t39[0])]);
				let mut t41: R<1> = t39;
				if any(&t40) {
					let t42 = id96c45255dbd2c14(l, lid0, t40, x1, x8, x6);
					let t43 = eq64(t42, x7);
					t41 = R([vbslq_u32(t40[0], t43[0], t41[0])]);
				}
				t38 = R([vandq_u32(t38[0], t41[0])]);
				if !any(&t38) { break; }
				let t44 = i308a1441272fa1c6(l, lid0, t38, x0, x1, x8, x2);
				let t45: R<1> = R([vandq_u32(t38[0], t44[0])]);
				{
					res = R([vbslq_u32(t45[0], x8[0], res[0])]);
					live = R([vbicq_u32(live[0], t45[0])]);
				}
				let t46: R<1> = R([vandq_u32(t38[0], live[0])]);
				let t47 = splat(1u32);
				let t48: R<1> = R([vaddq_u32(x8[0], t47[0])]);
				let t49 = x8;
				x8 = t48;
				t38 = R([vandq_u32(t38[0], live[0])]);
			}
			let t50: R<1> = R([vandq_u32(t25[0], live[0])]);
			if any(&t50) {
				let t51 = splat(4294967295u32);
				res = R([vbslq_u32(t50[0], t51[0], res[0])]);
				live = R([vbicq_u32(live[0], t50[0])]);
			}
		}
		if any(&live) {
			x11 = splat64(2611923443488327891u64);
			x12 = 0u32;
			let mut t52 = live;
			loop {
				let t53 = splat(x12);
				let t54: R<1> = R([vcltq_u32(t53[0], x5[0])]);
				t52 = R([vandq_u32(t52[0], t54[0])]);
				if !any(&t52) { break; }
				let t55 = x4 + splat64(8u64);
				let t56: [usize; 8] = core::array::from_fn(|j| t17[j].wrapping_add(8u64 as u64 as usize));
				let t57 = t55 + splat64(2u32.wrapping_mul(x12) as u64);
				let t58: [usize; 8] = core::array::from_fn(|j| t56[j].wrapping_add((2u32.wrapping_mul(x12) as u64) as u64 as usize));
				let t59 = ldj_u16(|j| (t58[j] as *const u8) as *const u8);
				let t60 = i79b740f5965d3573(l, lid0, t52, x0, x2, t59);
				let t61: R<2>;
				let t62 = bits(&t52);
				if t62.count_ones() <= 2 {
					let t63 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
					let t64 = core::mem::transmute::<R<2>, [u32; 16]>(t60);
					let mut t65 = [0u32; 16];
					let mut t66 = t62;
					while t66 != 0 {
						let j = t66.trailing_zeros() as usize;
						t66 &= t66 - 1;
						let t67 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), a2, 0u32, (t63[8 + j] as u64) << 32 | t63[j] as u64, (t64[8 + j] as u64) << 32 | t64[j] as u64);
						let t68: u64 = t67;
						t65[j] = t68 as u32;
						t65[8 + j] = (t68 >> 32) as u32;
					}
					t61 = core::mem::transmute::<[u32; 16], R<2>>(t65);
				} else {
					let t69 = splat64(a2 as usize as u64);
					t61 = i9746db4fcee249a6(l, lid0, t52, t69, 0u32, x11, t60);
				}
				x11 = R(core::array::from_fn(|r| vbslq_u32(t52[0], t61[r], x11[r])));
				let t70: R<1> = R([vandq_u32(t52[0], live[0])]);
				let t71 = x12;
				x12 = x12.wrapping_add(1u32);
			}
			let t72: R<2>;
			let t73 = bits(&live);
			if t73.count_ones() <= 2 {
				let t74 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
				let mut t75 = [0u32; 16];
				let mut t76 = t73;
				while t76 != 0 {
					let j = t76.trailing_zeros() as usize;
					t76 &= t76 - 1;
					let t77 = i3d892b08e7df27b8(l, lid0, splat(u32::MAX), a2, 0u32, 0u32, (t74[8 + j] as u64) << 32 | t74[j] as u64);
					let t78: u64 = t77;
					t75[j] = t78 as u32;
					t75[8 + j] = (t78 >> 32) as u32;
				}
				t72 = core::mem::transmute::<[u32; 16], R<2>>(t75);
			} else {
				let t79 = splat64(a2 as usize as u64);
				t72 = ic27d7adb93d375ca(l, lid0, live, t79, 0u32, 0u32, x11);
			}
			x13 = t72;
			x14 = 0u32;
			let mut t80 = live;
			loop {
				let t81: R<1> = R([x13[0]]);
				let t82 = splat(x14);
				let t83: R<1> = R([vcltq_u32(t82[0], t81[0])]);
				t80 = R([vandq_u32(t80[0], t83[0])]);
				if !any(&t80) { break; }
				let t84 = shr64(x13, 32u64 as u32);
				let t85: R<1> = R([t84[0]]);
				let t86 = splat(x14);
				let t87: R<1> = R([vaddq_u32(t85[0], t86[0])]);
				let t88: R<1>;
				let t89 = bits(&t80);
				if t89.count_ones() <= 2 {
					let t90 = core::mem::transmute::<R<1>, [u32; 8]>(t87);
					let mut t91 = [0u32; 8];
					let mut t92 = t89;
					while t92 != 0 {
						let j = t92.trailing_zeros() as usize;
						t92 &= t92 - 1;
						let t93 = i865fa900732b7e2f(l, lid0, splat(u32::MAX), a2, 0u32, 0u32, t90[j]);
						t91[j] = t93;
					}
					t88 = core::mem::transmute::<[u32; 8], R<1>>(t91);
				} else {
					let t94 = splat64(a2 as usize as u64);
					t88 = ibaa008ab1e0cd56f(l, lid0, t80, t94, 0u32, t23, t87);
				}
				x15 = t88;
				let t95 = i308a1441272fa1c6(l, lid0, t80, x0, x1, x15, x2);
				let t96: R<1> = R([vandq_u32(t80[0], t95[0])]);
				{
					res = R([vbslq_u32(t96[0], x15[0], res[0])]);
					live = R([vbicq_u32(live[0], t96[0])]);
				}
				let t97: R<1> = R([vandq_u32(t80[0], live[0])]);
				let t98 = x14;
				x14 = x14.wrapping_add(1u32);
				t80 = R([vandq_u32(t80[0], live[0])]);
			}
			if any(&live) {
				let t99 = splat(4294967295u32);
				res = R([vbslq_u32(live[0], t99[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `bi_kept`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb1ab97687e57d4d(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: R<1>) -> R<1> {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i5ccf39f2474fd27d(l, lid0, live, arg0, a0, x2);
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	let mut t2: R<1> = t0;
	if any(&t1) {
		let t3 = i5ccf39f2474fd27d(l, lid0, t1, arg0, a1, x2);
		t2 = R([vbslq_u32(t1[0], t3[0], t2[0])]);
	}
	res = t2;
	return res;
}

/// `claim`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifbf29e6a87ce9f48(l: &Launch, lid0: u32, k: R<1>, arg5: *const u8, x1: u32, x2: u32, x3: u32) -> R<1> {
	let mut x4: *const u8 = core::ptr::null();
	let [mut x5, mut x6, mut x7] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = arg5.wrapping_add((60u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize);
	x5 = splat((x4 as *const u32).read_unaligned());
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2 = splat(x3);
		let t3: R<1> = R([vaddq_u32(x5[0], t2[0])]);
		let t4 = splat(1u32);
		let t5: R<1> = R([vsubq_u32(t3[0], t4[0])]);
		let t6 = splat(!x3.wrapping_sub(1u32));
		x6 = R([vandq_u32(t5[0], t6[0])]);
		let t7: R<1> = R([x6[0]]);
		let t8 = splat64(((x2 as u64) as usize as *const u8) as usize as u64) + cat_w(t7, Z1);
		let t9 = cat_w(lo(t8), hi(t8));
		let t10 = i33e515bd44c9eac0(l, lid0, t0, arg5, x1, t9);
		let t11: R<1> = R([vmvnq_u32(t10[0])]);
		let t12: R<1> = R([vandq_u32(t0[0], t11[0])]);
		{
			let t13 = splat(4294967295u32);
			res = R([vbslq_u32(t12[0], t13[0], res[0])]);
			live = R([vbicq_u32(live[0], t12[0])]);
		}
		let t14: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t14) {
			let t15 = splat(x2);
			let t16: R<1> = R([vaddq_u32(x6[0], t15[0])]);
			let t17 = splat64(x4 as usize as u64);
			x7 = ifa235788f3a6c942(l, lid0, t14, t17, x5, t16);
			let t18: R<1> = R([vceqq_u32(x7[0], x5[0])]);
			let t19: R<1> = R([vandq_u32(t14[0], t18[0])]);
			{
				res = R([vbslq_u32(t19[0], x6[0], res[0])]);
				live = R([vbicq_u32(live[0], t19[0])]);
			}
			let t20: R<1> = R([vandq_u32(t14[0], live[0])]);
			if any(&t20) {
				x5 = x7;
			}
		}
		let t21: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	res
}

/// `sk_page_at`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc23fee657993e91(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>) -> R<1> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = x1 - splat64((x0.wrapping_add(24usize) as *const i64).read_unaligned() as u64);
	let t0 = ge64s(x1, splat64((x0.wrapping_add(24usize) as *const i64).read_unaligned() as u64));
	let t1 = ge64s(x2, splat64(0i64 as u64));
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	let t3 = lt64s(x2, splat64(4096i64 as u64));
	let t4: R<1> = R([vandq_u32(t2[0], t3[0])]);
	let mut t5 = Z1;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t8: R<1> = R([x2[0]]);
		t5 = R([vbslq_u32(t6[0], t8[0], t5[0])]);
	}
	{
		let t9 = splat(4294967295u32);
		t5 = R([vbslq_u32(t7[0], t9[0], t5[0])]);
	}
	res = t5;
	return res;
}

/// `rr_sym_text`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc5701b07e11cba0(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = i1a98d90487dd19e9(l, lid0, splat(u32::MAX), x0, x1);
	res = ((x0.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(t0 as usize) as *const u32).read_unaligned();
	return res;
}

/// `ukl_atomic_max`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd5f964c25f260ff(l: &Launch, lid0: u32, k: R<1>, arg5_x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let mut t0 = [0u32; 8];
	for r in 0..1 { vst1q_u32(t0.as_mut_ptr().add(8 * r), live[r]); }
	let mut t1 = [0u32; 8];
	for j in 0..8 { if t0[j] != 0 { t1[j] = AtomicU32::from_ptr(arg5_x0 as *mut u32).fetch_max(x1, Relaxed); } }
	res = R([vld1q_u32(t1.as_ptr().add(0))]);
	return res;
}

/// `atoms_set`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd980862627f80c9(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) {
	let mut live = splat(u32::MAX);
	((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(8usize) as *const u32).read_unaligned().wrapping_add(x1) as u64) as usize) as *mut u64).write_unaligned(x2 as u64);
}

/// `phase_digests`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdc59e33995c88cd(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2b: *const u8, x2i: u32, x3: u32, x4: u32, x5: u32, arg8_x6: *const u8) {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x1.wrapping_add(36usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11 = Z1;
	let [mut x8, mut x12, mut x13_0, mut x13_8] = [Z2; 4];
	let mut live = splat(u32::MAX);
	x7 = i31094903b6b44f74(l, lid0, splat(u32::MAX), x1);
	let t0 = splat64(0u64);
	x8 = t0;
	x9 = 0u32;
	loop {
		if !(x9 < 64u32) { break; }
		x10 = x4.wrapping_add(x3.wrapping_mul(64u32).wrapping_add(x9));
		let t1 = iota(x4.wrapping_add(x9));
		let t2 = splat(64u32);
		let t3: R<1> = R([vcltq_u32(t1[0], t2[0])]);
		let t4 = iota(x10);
		let t5 = splat(x7);
		let t6: R<1> = R([vcltq_u32(t4[0], t5[0])]);
		x11 = R([vandq_u32(t3[0], t6[0])]);
		x12 = t0;
		if any(&x11) {
			let t7: R<1>;
			if (4u32) == 4u32 && ((x10.wrapping_mul(4u32).wrapping_add(a1)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&x11) {
				let t8 = (a0 as *const u8).add((x10.wrapping_mul(4u32).wrapping_add(a1) as usize) * 1);
				t7 = R(core::array::from_fn(|r| vld1q_u32((t8 as *const u32).add(8 * r))));
			} else {
				let mut t9 = Z1;
				if ((x10.wrapping_mul(4u32).wrapping_add(a1)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&x11) {
					let t10 = (a0 as *const u8).add((x10.wrapping_mul(4u32).wrapping_add(a1) as usize) * 1);
					let t11 = (4u32 as usize) * 1;
					t9 = ldj_u32(|j| t10.add(j * t11) as *const u8);
				} else {
					let t12: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32).wrapping_add(a1)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
					let t13 = ix_on(x11, t12);
					t9 = ld_u32(a0 as *const u8, t13, 1);
				}
				t7 = t9;
			}
			let t14 = ie312fd24f79c5495(l, lid0, x11, x0, t7);
			x12 = R(core::array::from_fn(|r| vbslq_u32(x11[0], t14[r], x12[r])));
			let t15: R<1>;
			if (4u32) == 4u32 && ((x10.wrapping_mul(4u32).wrapping_add(a2)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&x11) {
				let t16 = (a0 as *const u8).add((x10.wrapping_mul(4u32).wrapping_add(a2) as usize) * 1);
				t15 = R(core::array::from_fn(|r| vld1q_u32((t16 as *const u32).add(8 * r))));
			} else {
				let mut t17 = Z1;
				if ((x10.wrapping_mul(4u32).wrapping_add(a2)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&x11) {
					let t18 = (a0 as *const u8).add((x10.wrapping_mul(4u32).wrapping_add(a2) as usize) * 1);
					let t19 = (4u32 as usize) * 1;
					t17 = ldj_u32(|j| t18.add(j * t19) as *const u8);
				} else {
					let t20: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32).wrapping_add(a2)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
					let t21 = ix_on(x11, t20);
					t17 = ld_u32(a0 as *const u8, t21, 1);
				}
				t15 = t17;
			}
			let t22 = splat(1u32);
			let t23: R<1> = R([vceqq_u32(t15[0], t22[0])]);
			let mut t24 = Z2;
			let t25: R<1> = R([vandq_u32(x11[0], t23[0])]);
			let t26: R<1> = R([vbicq_u32(x11[0], t23[0])]);
			{
				t24 = R(core::array::from_fn(|r| vbslq_u32(t25[0], x12[r], t24[r])));
			}
			{
				let t27 = splat64(0u64) - x12;
				t24 = R(core::array::from_fn(|r| vbslq_u32(t26[0], t27[r], t24[r])));
			}
			x12 = R(core::array::from_fn(|r| vbslq_u32(x11[0], t24[r], x12[r])));
		}
		let t28 = i39744ced93c9e87a(l, lid0, x12, x4, x5, arg8_x6);
		let t29 = iota(0u32);
		x13_0 = ld_u64((t28.as_ptr() as *const u8) as *const u8, t29, 16);
		x13_8 = ld_u64((t28.as_ptr() as *const u8).wrapping_add(8) as *const u8, t29, 16);
		if any(&x11) {
			let t30 = x8 + x13_0;
			let t31 = iota(x2i);
			let t32 = ix_on(x11, t31);
			let t33 = ld_u64(x2b as *const u8, t32, 40);
			let t34 = ix_on(x11, t31);
			let t35 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t34, 40);
			let t36: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
			let t37: R<1> = R([vaddq_u32(t35[0], t36[0])]);
			let t38: R<1> = R([t37[0]]);
			let t39 = t33 + cat_w(t38, Z1);
			sta_u64(t39, x11, t30);
		}
		x8 = x8 + x13_8;
		x9 = x9.wrapping_add(x5);
	}
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t40 = iota(x4);
		let t41 = Z1;
		let t42: R<1> = R([vceqq_u32(t40[0], t41[0])]);
		let t43: R<1> = R([vandq_u32(live[0], t42[0])]);
		if any(&t43) {
			let t44 = iota(x2i);
			let t45 = ix_on(t43, t44);
			let t46 = ld_u64(x2b as *const u8, t45, 40);
			let t47 = ix_on(t43, t44);
			let t48 = ld_u32(x2b.wrapping_add(12u64 as usize) as *const u8, t47, 40);
			let t49 = splat(8u32.wrapping_mul(x3));
			let t50: R<1> = R([vaddq_u32(t48[0], t49[0])]);
			let t51: R<1> = R([t50[0]]);
			let t52 = t46 + cat_w(t51, Z1);
			sta_u64(t52, t43, x8);
		}
	}
}

/// `ord_place_pass`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdcd418145e885cf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x8 = ied48224a11c59d7f(l, lid0, live, x1, x2, x4, x5);
	x9 = icbb71b0266e4bfc8(l, lid0, live, x1, x2, x4, x5);
	let t0: R<1>;
	if (4u32) == 4u32 && ((x7.wrapping_mul(4u32).wrapping_add(x8)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x3 as *const u8).add((x7.wrapping_mul(4u32).wrapping_add(x8) as usize) * 1);
		t0 = R(core::array::from_fn(|r| vld1q_u32((t1 as *const u32).add(8 * r))));
	} else {
		let mut t2 = Z1;
		if ((x7.wrapping_mul(4u32).wrapping_add(x8)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t3 = (x3 as *const u8).add((x7.wrapping_mul(4u32).wrapping_add(x8) as usize) * 1);
			let t4 = (4u32 as usize) * 1;
			t2 = ldj_u32(|j| t3.add(j * t4) as *const u8);
		} else {
			let t5: R<1> = R([vmlaq_u32(vdupq_n_u32(x7.wrapping_mul(4u32).wrapping_add(x8)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t6 = ix_on(live, t5);
			t2 = ld_u32(x3 as *const u8, t6, 1);
		}
		t0 = t2;
	}
	let t7 = i91a6c1b13337ca4e(l, lid0, live, x0, x3, x8, x6, (x1.wrapping_add((x2 as u64) as usize) as *const u32).read_unaligned(), x7);
	let t8 = splat(4u32);
	let t9: R<1> = R([vmulq_u32(t8[0], t7[0])]);
	let t10 = splat(x9);
	let t11: R<1> = R([vaddq_u32(t10[0], t9[0])]);
	let t12 = words1(t11);
	stj_u32(live, t0, |j| (x3 as *mut u8).add(t12[j] as usize * 1));
}

/// `runs_index`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdd0dc4f49de63e6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) {
	let mut x9: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x12, mut x14, mut x16, mut x18, mut x19, mut x21, mut x22, mut x24, mut x25] = [Z1; 14];
	let [mut x3, mut x4, mut x11, mut x15, mut x17, mut x20, mut x23] = [Z2; 7];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i114086e47bc78d80(l, lid0, live, x0, x1);
	i072aa7279677628a(l, lid0, live);
	x4 = i57147dbb4485bbdb(l, lid0, live, x0);
	let t0 = addrs_w(x4, live);
	let t1 = x0 + splat64(632u64);
	x5 = lda_u32(t1, live);
	let t2: R<1> = R([x3[0]]);
	x6 = R([vandq_u32(t2[0], x5[0])]);
	x7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	let mut t3 = live;
	let mut t4 = Z1;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t3 = R([vandq_u32(vbicq_u32(t3[0], t4[0]), t5[0])]);
		if !any(&t3) { break; }
		let mut t6 = Z1;
		let t7: R<1> = R([vshlq_n_u32::<2>(x6[0])]);
		let t8: R<1> = R([vshrq_n_u32::<30>(x6[0])]);
		let t9 = cat_w(t7, t8);
		let t10 = x4 + t9;
		let t11: R<1>;
		let t12 = bits(&t3);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<2>, [u32; 16]>(t10);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as u64 as usize as *const u8);
				t14[j] = t16;
			}
			t11 = core::mem::transmute::<[u32; 8], R<1>>(t14);
		} else {
			t11 = i37864869d0862691(l, lid0, t3, t10);
		}
		x8 = t11;
		let t17 = Z1;
		let t18: R<1> = R([vceqq_u32(x8[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(t3[0], t18[0])]);
		if any(&t19) {
			let t20: R<1> = R([vshlq_n_u32::<2>(x6[0])]);
			let t21: R<1> = R([vshrq_n_u32::<30>(x6[0])]);
			let t22 = cat_w(t20, t21);
			let t23 = x4 + t22;
			let t24 = splat(1u32);
			let t25: R<1> = R([vaddq_u32(x1[0], t24[0])]);
			let t26 = ifa235788f3a6c942(l, lid0, t19, t23, t17, t25);
			x8 = R([vbslq_u32(t19[0], t26[0], x8[0])]);
			let t27: R<1> = R([vceqq_u32(x8[0], t17[0])]);
			let t28: R<1> = R([vandq_u32(t19[0], t27[0])]);
			if any(&t28) {
				let t29 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				x7 = R([vbslq_u32(t28[0], t29[0], x7[0])]);
				t4 = R([vorrq_u32(t4[0], t28[0])]);
			}
			let t30: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t19[0], live[0]), t4[0]), t6[0])]);
			if any(&t30) {
				let t31 = splat(4294967295u32);
				let t32: R<1> = R([vceqq_u32(x8[0], t31[0])]);
				let t33: R<1> = R([vandq_u32(t30[0], t32[0])]);
				if any(&t33) {
					t6 = R([vorrq_u32(t6[0], t33[0])]);
				}
			}
		}
		let t34: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t3[0], live[0]), t4[0]), t6[0])]);
		if any(&t34) {
			let t35 = bits(&t34);
			if t35.count_ones() <= 2 {
				let mut t36 = t35;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					i072aa7279677628a(l, lid0, splat(u32::MAX));
				}
			} else {
				i072aa7279677628a(l, lid0, t34);
			}
			let t37 = splat(1u32);
			let t38: R<1> = R([vsubq_u32(x8[0], t37[0])]);
			let t39: R<1>;
			let t40 = bits(&t34);
			if t40.count_ones() <= 2 {
				let t41 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t42 = core::mem::transmute::<R<1>, [u32; 8]>(t38);
				let t43 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t44 = [0u32; 8];
				let mut t45 = t40;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i796fff9e652aac03(l, lid0, splat(u32::MAX), ((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, t42[j], t43[j]);
					t44[j] = if t46 { u32::MAX } else { 0 };
				}
				t39 = core::mem::transmute::<[u32; 8], R<1>>(t44);
			} else {
				t39 = i39d22d4a3cbc8516(l, lid0, t34, x0, t38, x1);
			}
			let t47: R<1> = R([vandq_u32(t34[0], t39[0])]);
			if any(&t47) {
				t4 = R([vorrq_u32(t4[0], t47[0])]);
			}
			let t48: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t34[0], live[0]), t4[0]), t6[0])]);
			if any(&t48) {
				let t49: R<1> = R([vaddq_u32(x6[0], t37[0])]);
				let t50: R<1> = R([vandq_u32(t49[0], x5[0])]);
				x6 = R([vbslq_u32(t48[0], t50[0], x6[0])]);
			}
		}
		let t51: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t4[0])]);
	}
	let t52 = x0 + splat64(608u64);
	let t53 = lda_u64(t52, live);
	let t54 = splat(4u32);
	let t55: R<1> = R([vmulq_u32(t54[0], x1[0])]);
	let t56: R<1> = R([t55[0]]);
	let t57 = t53 + cat_w(t56, Z1);
	let t58 = x0 + t57;
	sta_u32(t58, live, x6);
	let t59: R<1> = R([vandq_u32(live[0], x7[0])]);
	if any(&t59) {
		x9 = 0u32;
		let t60: R<1>;
		let t61 = bits(&t59);
		if t61.count_ones() <= 2 {
			let t62 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t63 = [0u32; 8];
			let mut t64 = t61;
			while t64 != 0 {
				let j = t64.trailing_zeros() as usize;
				t64 &= t64 - 1;
				let t65 = i26a8d1968575724a(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8);
				t63[j] = t65;
			}
			t60 = core::mem::transmute::<[u32; 8], R<1>>(t63);
		} else {
			t60 = i6cd760f636978dbc(l, lid0, t59, x0);
		}
		x10 = t60;
		let mut t66 = t59;
		loop {
			let t67 = splat(x9);
			let t68: R<1> = R([vcltq_u32(t67[0], x10[0])]);
			t66 = R([vandq_u32(t66[0], t68[0])]);
			if !any(&t66) { break; }
			let mut t69 = Z1;
			let t70 = x0 + splat64(648u32.wrapping_add(8u32.wrapping_mul(x9)) as u64);
			x11 = lda_u64(t70, t66);
			let t71 = eq64(x11, splat64(0u64));
			let t72: R<1> = R([vandq_u32(t66[0], t71[0])]);
			if any(&t72) {
				t69 = R([vorrq_u32(t69[0], t72[0])]);
			}
			let t73: R<1> = R([vbicq_u32(vandq_u32(t66[0], live[0]), t69[0])]);
			if any(&t73) {
				let t74 = x0 + x11;
				let t75: R<2>;
				let t76 = bits(&t73);
				if t76.count_ones() <= 2 {
					let t77 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
					let t78 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
					let mut t79 = [0u32; 16];
					let mut t80 = t76;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j], x9);
						let t82: u64 = t81 as u64;
						t79[j] = t82 as u32;
						t79[8 + j] = (t82 >> 32) as u32;
					}
					t75 = core::mem::transmute::<[u32; 16], R<2>>(t79);
				} else {
					let t83 = splat(x9);
					t75 = ida10d64194e4ab8c(l, lid0, t73, x0, x1, t83);
				}
				let t84: R<1>;
				let t85 = bits(&t73);
				if t85.count_ones() <= 2 {
					let t86 = core::mem::transmute::<R<2>, [u32; 16]>(t75);
					let t87 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
					let mut t88 = [0u32; 8];
					let mut t89 = t85;
					while t89 != 0 {
						let j = t89.trailing_zeros() as usize;
						t89 &= t89 - 1;
						let t90 = i87318ad3e22927be(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as i64, t87[j]);
						t88[j] = t90;
					}
					t84 = core::mem::transmute::<[u32; 8], R<1>>(t88);
				} else {
					t84 = i3e5aa0d5c66006d2(l, lid0, t73, t75, x5);
				}
				let t91: R<1> = R([vshlq_n_u32::<2>(t84[0])]);
				let t92: R<1> = R([vshrq_n_u32::<30>(t84[0])]);
				let t93 = cat_w(t91, t92);
				let t94 = t74 + t93;
				let t95 = splat(1u32);
				let t96: R<1> = R([vaddq_u32(x1[0], t95[0])]);
				x12 = ie38ad06321b9039b(l, lid0, t73, t94, t96);
				let t97: R<2>;
				let t98 = bits(&t73);
				if t98.count_ones() <= 2 {
					let t99 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
					let t100 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
					let mut t101 = [0u32; 16];
					let mut t102 = t98;
					while t102 != 0 {
						let j = t102.trailing_zeros() as usize;
						t102 &= t102 - 1;
						let t103 = i76770aa9d4fe605b(l, lid0, splat(u32::MAX), (t99[8 + j] as u64) << 32 | t99[j] as u64, t100[j]);
						let t104: u64 = t103;
						t101[j] = t104 as u32;
						t101[8 + j] = (t104 >> 32) as u32;
					}
					t97 = core::mem::transmute::<[u32; 16], R<2>>(t101);
				} else {
					t97 = i37f75ddbc29308b4(l, lid0, t73, x11, x5);
				}
				let t105: R<1> = R([vmulq_u32(t54[0], x1[0])]);
				let t106: R<1> = R([t105[0]]);
				let t107 = t97 + cat_w(t106, Z1);
				let t108 = x0 + t107;
				sta_u32(t108, t73, x12);
			}
			let t109: R<1> = R([vandq_u32(t66[0], live[0])]);
			let t110 = x9;
			x9 = x9.wrapping_add(1u32);
		}
	}
	let t111 = splat(0i32 as u32);
	let t112: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x2[0]), vreinterpretq_s32_u32(t111[0]))]);
	let t113: R<1> = R([vandq_u32(t112[0], live[0])]);
	if any(&t113) {
		x13 = 0u32;
		x14 = i6cd760f636978dbc(l, lid0, live, x0);
		let mut t114 = live;
		loop {
			let t115 = splat(x13);
			let t116: R<1> = R([vcltq_u32(t115[0], x14[0])]);
			t114 = R([vandq_u32(t114[0], t116[0])]);
			if !any(&t114) { break; }
			let t117: R<2>;
			let t118 = bits(&t114);
			if t118.count_ones() <= 2 {
				let t119 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t120 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t121 = [0u32; 16];
				let mut t122 = t118;
				while t122 != 0 {
					let j = t122.trailing_zeros() as usize;
					t122 &= t122 - 1;
					let t123 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t119[8 + j] as u64) << 32 | t119[j] as u64) as usize as *const u8, t120[j], x13);
					let t124: u64 = t123 as u64;
					t121[j] = t124 as u32;
					t121[8 + j] = (t124 >> 32) as u32;
				}
				t117 = core::mem::transmute::<[u32; 16], R<2>>(t121);
			} else {
				let t125 = splat(x13);
				t117 = ida10d64194e4ab8c(l, lid0, t114, x0, x1, t125);
			}
			x15 = t117;
			let t126 = x0 + splat64(376u32.wrapping_add(x13) as u64);
			let t127 = lda_u8(t126, t114);
			let t128 = splat(1u32);
			x16 = R([vceqq_u32(t127[0], t128[0])]);
			x17 = x15 ^ splat64(9223372036854775808u64);
			let mut t129 = Z1;
			let t130: R<1> = R([vandq_u32(t114[0], x16[0])]);
			let t131: R<1> = R([vbicq_u32(t114[0], x16[0])]);
			{
				let t132: R<1> = R([x17[0]]);
				t129 = R([vbslq_u32(t130[0], t132[0], t129[0])]);
			}
			{
				let t133: R<1> = R([x15[0]]);
				let t134 = splat(2147483648u32);
				let t135: R<1> = R([veorq_u32(t133[0], t134[0])]);
				t129 = R([vbslq_u32(t131[0], t135[0], t129[0])]);
			}
			x18 = t129;
			let mut t136 = Z1;
			let t137: R<1> = R([vandq_u32(t114[0], x16[0])]);
			let t138: R<1> = R([vbicq_u32(t114[0], x16[0])]);
			{
				let t139 = shr64(x17, 32u64 as u32);
				let t140: R<1> = R([t139[0]]);
				t136 = R([vbslq_u32(t137[0], t140[0], t136[0])]);
			}
			{
				let t141 = Z1;
				t136 = R([vbslq_u32(t138[0], t141[0], t136[0])]);
			}
			x19 = t136;
			let t142 = x0 + splat64(776u64);
			x20 = t142 + splat64(16u32.wrapping_mul(x13) as u64);
			let t143 = addrs_w(x20, t114);
			let t144: R<1>;
			let t145 = bits(&t114);
			if t145.count_ones() <= 2 {
				let t146 = core::mem::transmute::<R<2>, [u32; 16]>(x20);
				let mut t147 = [0u32; 8];
				let mut t148 = t145;
				while t148 != 0 {
					let j = t148.trailing_zeros() as usize;
					t148 &= t148 - 1;
					let t149 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t146[8 + j] as u64) << 32 | t146[j] as u64) as usize as *const u8);
					t147[j] = t149;
				}
				t144 = core::mem::transmute::<[u32; 8], R<1>>(t147);
			} else {
				t144 = i37864869d0862691(l, lid0, t114, x20);
			}
			let t150: R<1> = R([vcltq_u32(x18[0], t144[0])]);
			let t151: R<1> = R([vandq_u32(t114[0], t150[0])]);
			{
				let t152 = ief8cf77f0f135748(l, lid0, t151, x20, x18);
			}
			let t153 = x20 + splat64(1u64.wrapping_mul(4u64));
			let t154: [usize; 8] = core::array::from_fn(|j| t143[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
			let t155: R<1>;
			let t156 = bits(&t114);
			if t156.count_ones() <= 2 {
				let t157 = core::mem::transmute::<R<2>, [u32; 16]>(t153);
				let mut t158 = [0u32; 8];
				let mut t159 = t156;
				while t159 != 0 {
					let j = t159.trailing_zeros() as usize;
					t159 &= t159 - 1;
					let t160 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t157[8 + j] as u64) << 32 | t157[j] as u64) as u64 as usize as *const u8);
					t158[j] = t160;
				}
				t155 = core::mem::transmute::<[u32; 8], R<1>>(t158);
			} else {
				t155 = i37864869d0862691(l, lid0, t114, t153);
			}
			let t161: R<1> = R([vcgtq_u32(x18[0], t155[0])]);
			let t162: R<1> = R([vandq_u32(t114[0], t161[0])]);
			{
				let t163 = x20 + splat64(1u64.wrapping_mul(4u64));
				let t164: [usize; 8] = core::array::from_fn(|j| t143[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
				let t165 = i44b6f6fa60418a4c(l, lid0, t162, t163, x18);
			}
			let t166 = x20 + splat64(2u64.wrapping_mul(4u64));
			let t167: [usize; 8] = core::array::from_fn(|j| t143[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
			let t168: R<1>;
			let t169 = bits(&t114);
			if t169.count_ones() <= 2 {
				let t170 = core::mem::transmute::<R<2>, [u32; 16]>(t166);
				let mut t171 = [0u32; 8];
				let mut t172 = t169;
				while t172 != 0 {
					let j = t172.trailing_zeros() as usize;
					t172 &= t172 - 1;
					let t173 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t170[8 + j] as u64) << 32 | t170[j] as u64) as u64 as usize as *const u8);
					t171[j] = t173;
				}
				t168 = core::mem::transmute::<[u32; 8], R<1>>(t171);
			} else {
				t168 = i37864869d0862691(l, lid0, t114, t166);
			}
			let t174: R<1> = R([vcltq_u32(x19[0], t168[0])]);
			let t175: R<1> = R([vandq_u32(t114[0], t174[0])]);
			{
				let t176 = x20 + splat64(2u64.wrapping_mul(4u64));
				let t177: [usize; 8] = core::array::from_fn(|j| t143[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
				let t178 = ief8cf77f0f135748(l, lid0, t175, t176, x19);
			}
			let t179 = x20 + splat64(3u64.wrapping_mul(4u64));
			let t180: [usize; 8] = core::array::from_fn(|j| t143[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
			let t181: R<1>;
			let t182 = bits(&t114);
			if t182.count_ones() <= 2 {
				let t183 = core::mem::transmute::<R<2>, [u32; 16]>(t179);
				let mut t184 = [0u32; 8];
				let mut t185 = t182;
				while t185 != 0 {
					let j = t185.trailing_zeros() as usize;
					t185 &= t185 - 1;
					let t186 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t183[8 + j] as u64) << 32 | t183[j] as u64) as u64 as usize as *const u8);
					t184[j] = t186;
				}
				t181 = core::mem::transmute::<[u32; 8], R<1>>(t184);
			} else {
				t181 = i37864869d0862691(l, lid0, t114, t179);
			}
			let t187: R<1> = R([vcgtq_u32(x19[0], t181[0])]);
			let t188: R<1> = R([vandq_u32(t114[0], t187[0])]);
			{
				let t189 = x20 + splat64(3u64.wrapping_mul(4u64));
				let t190: [usize; 8] = core::array::from_fn(|j| t143[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
				let t191 = i44b6f6fa60418a4c(l, lid0, t188, t189, x19);
			}
			let t192: R<1> = R([vandq_u32(t114[0], live[0])]);
			let t193 = x13;
			x13 = x13.wrapping_add(1u32);
		}
	}
	let t194 = if3dd915c981a8c52(l, lid0, live, x0);
	let t195: R<1> = R([vshlq_n_u32::<2>(x6[0])]);
	let t196: R<1> = R([vshrq_n_u32::<30>(x6[0])]);
	let t197 = cat_w(t195, t196);
	let t198 = t194 + t197;
	x21 = i71bb1b75f391f696(l, lid0, live, t198, x2);
	let t199: R<1> = R([vceqq_u32(x21[0], t111[0])]);
	let t200: R<1> = R([vcneq_u32(x2[0], t111[0])]);
	let t201: R<1> = R([vandq_u32(t199[0], t200[0])]);
	let mut t202 = Z1;
	let t203: R<1> = R([vandq_u32(live[0], t201[0])]);
	let t204: R<1> = R([vbicq_u32(live[0], t201[0])]);
	{
		let t205 = splat(1i32 as u32);
		t202 = R([vbslq_u32(t203[0], t205[0], t202[0])]);
	}
	{
		t202 = R([vbslq_u32(t204[0], t111[0], t202[0])]);
	}
	let t206: R<1> = R([vcneq_u32(x21[0], t111[0])]);
	let t207: R<1> = R([vaddq_u32(x21[0], x2[0])]);
	let t208: R<1> = R([vceqq_u32(t207[0], t111[0])]);
	let t209: R<1> = R([vandq_u32(t206[0], t208[0])]);
	let mut t210 = Z1;
	let t211: R<1> = R([vandq_u32(live[0], t209[0])]);
	let t212: R<1> = R([vbicq_u32(live[0], t209[0])]);
	{
		let t213 = splat(1i32 as u32);
		t210 = R([vbslq_u32(t211[0], t213[0], t210[0])]);
	}
	{
		t210 = R([vbslq_u32(t212[0], t111[0], t210[0])]);
	}
	x22 = R([vsubq_u32(t202[0], t210[0])]);
	let t214: R<1> = R([vcneq_u32(x22[0], t111[0])]);
	let t215: R<1> = R([vandq_u32(live[0], t214[0])]);
	{
		let t216 = x0 + splat64(644u64);
		let t217 = i71bb1b75f391f696(l, lid0, t215, t216, x22);
	}
	let t218 = sx64(x2);
	x23 = x3 * t218;
	let t219 = x0 + splat64(636u64);
	let t220: R<1> = R([x23[0]]);
	x24 = i71bb1b75f391f696(l, lid0, live, t219, t220);
	let t221: R<1> = R([x23[0]]);
	let t222: R<1> = R([vaddq_u32(x24[0], t221[0])]);
	let t223: R<1> = R([vcltq_u32(t222[0], x24[0])]);
	let mut t224 = Z1;
	let t225: R<1> = R([vandq_u32(live[0], t223[0])]);
	let t226: R<1> = R([vbicq_u32(live[0], t223[0])]);
	{
		let t227 = splat(1u32);
		t224 = R([vbslq_u32(t225[0], t227[0], t224[0])]);
	}
	{
		let t228 = Z1;
		t224 = R([vbslq_u32(t226[0], t228[0], t224[0])]);
	}
	x25 = t224;
	let t229 = x0 + splat64(640u64);
	let t230 = shr64(x23, 32u64 as u32);
	let t231: R<1> = R([t230[0]]);
	let t232: R<1> = R([vaddq_u32(t231[0], x25[0])]);
	let t233 = i71bb1b75f391f696(l, lid0, live, t229, t232);
}

/// `atoms_end`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdd4ef724b8c941a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = if4f8b1f886891105(l, lid0, live, x0, 64u32, 8u32);
	let t1 = splat(8u32);
	let t2: R<1> = R([vmulq_u32(t1[0], x1[0])]);
	let t3 = splat(t0);
	let t4: R<1> = R([vaddq_u32(t3[0], t2[0])]);
	let t5 = ix_on(live, t4);
	res = ld_u32(a0 as *const u8, t5, 1);
	return res;
}

/// `clif_f16_ld`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdf990ae77f4e02b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = i026e828e67d22b49(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `ukl_sg_sum_native`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdfcf46e126f7f02(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = bits(&live);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(x0);
	let mut t2: u32 = 0;
	for j in 0..8 { if (t0 >> j) & 1 != 0 { let (r, x) = (t2, t1[j] as u32); t2 = r.wrapping_add(x); } }
	res = t2 as u32;
	return res;
}

/// `atom_mix`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife2bf14dc6f25c97(l: &Launch, lid0: u32, k: R<1>, mut x0: u64, x1: u64) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	x0 = (x0 ^ x1).wrapping_mul(11400714819323198485u64);
	res = x0 ^ x0.wrapping_shr(29u64 as u32);
	return res;
}

/// `rr_view`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife3eae1a980f51a3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: *const u8) {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = (x0.wrapping_add(36usize) as *const u8).read_unaligned() as u32;
	x4 = (x0.wrapping_add(37usize) as *const u8).read_unaligned() as u32;
	x5 = (x0.wrapping_add(38usize) as *const u8).read_unaligned() as u32;
	x6 = ((x3 | x4.wrapping_shl(4u32 as u32)) | x5.wrapping_shl(8u32 as u32)) | ((x0.wrapping_add(10usize) as *const u8).read_unaligned() as u32).wrapping_shl(12u32 as u32);
	x7 = 0u32;
	loop {
		if !(x7 < 4u32) { break; }
		x6 = x6 | ((x0.wrapping_add((32u32.wrapping_add(x7) as u64) as usize) as *const u8).read_unaligned() as u32).wrapping_shl(16u32.wrapping_add(4u32.wrapping_mul(x7)) as u32);
		let t0 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x8 = i0d692dfd4793cfb8(l, lid0, live, x0, 84u64);
	x9 = 0u32;
	loop {
		if !(x9 < 34u32) { break; }
		(x2.wrapping_add((x9 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
		let t1 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t2 = i0d692dfd4793cfb8(l, lid0, live, x0, 24u64);
	(x2.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t2);
	(x2.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(16u32);
	(x2.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x6);
	let t3 = i0d692dfd4793cfb8(l, lid0, live, x0, 44u64);
	(x2.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t3);
	(x2.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x2.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32.wrapping_add(x3));
	(x2.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32.wrapping_add(x3).wrapping_add(x4));
	(x2.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32.wrapping_add(x3).wrapping_add(x4).wrapping_add(x5));
	let t4 = i0d692dfd4793cfb8(l, lid0, live, x0, 40u64);
	(x2.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t4);
	x10 = 0u32;
	loop {
		if !(x10 < 8u32) { break; }
		let t5 = i0d692dfd4793cfb8(l, lid0, live, x0, 48u32.wrapping_add(4u32.wrapping_mul(x10)) as u64);
		(x2.wrapping_add((11u32.wrapping_add(x10) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t5);
		let t6 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	(x2.wrapping_add(19u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(255u32);
	(x2.wrapping_add(20u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(14641u32);
	let t7 = i0d692dfd4793cfb8(l, lid0, live, x0, 16u64);
	(x2.wrapping_add(23u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t7);
	let t8 = i0d692dfd4793cfb8(l, lid0, live, x0, 80u64);
	(x2.wrapping_add(24u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t8);
	let t9 = i0d692dfd4793cfb8(l, lid0, live, x0, 12u64);
	(x2.wrapping_add(25u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t9.wrapping_add(1u32));
	let t10: u32;
	if ((x1) > (((x8) as u64))) {
		t10 = x8.wrapping_add(7u32).checked_div(8u32).unwrap_or(0).wrapping_mul(8u32);
	} else {
		t10 = 0u32;
	}
	(x2.wrapping_add(30u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t10);
}

/// `replace_rows_header_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife56772a4ee966b6(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `sk_end_few`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife85247994142b6a(l: &Launch, lid0: u32, x0: *const u8, x1: i64, x2: u64) {
	let mut x3: i64 = 0;
	let mut x4: u32 = 0;
	let mut x5: bool = false;
	let mut x6: bool = false;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut live = splat(u32::MAX);
	x3 = x1 & (!4096i64.wrapping_sub(1i64));
	x4 = (x0.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
	x5 = i0811a12302195364(l, lid0, splat(u32::MAX), x1);
	x6 = i0811a12302195364(l, lid0, splat(u32::MAX), x1);
	x7 = 0u32;
	loop {
		if !(x7 < x4) { break; }
		let mut t0: bool = x5;
		if t0 {
			t0 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() >= x3;
		}
		let mut t1: bool = t0;
		if t1 {
			t1 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_sub(x3) < 4096i64;
		}
		x5 = t1;
		let mut t2: bool = x6;
		if t2 {
			let t3: i64 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
			t2 = i0811a12302195364(l, lid0, splat(u32::MAX), t3);
		}
		x6 = t2;
		let t4 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	if x5 {
		x8 = 0u32;
		loop {
			if !(x8 < 4096u32) { break; }
			(x0.wrapping_add(2384usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
			let t5 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		(x0.wrapping_add(24usize) as *mut i64).write_unaligned(x3);
		(x0.wrapping_add(32usize) as *mut u64).write_unaligned(0u64);
		(x0.wrapping_add(40usize) as *mut u64).write_unaligned(0u64);
		x9 = 0u32;
		loop {
			if !(x9 < x4) { break; }
			let t6: u32;
			if (((x0.wrapping_add(1360usize).wrapping_add((((x9) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) > (0i64)) {
				t6 = 1u32;
			} else {
				t6 = 0u32;
			}
			(x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(t6 as u64));
			(x0.wrapping_add(2384usize).wrapping_add((((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_sub(x3) as u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u32);
			(x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64).wrapping_mul((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64)));
			let t7 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t8 = i777848ea7a34f962(l, lid0, x0, x1, x2);
		(x0.wrapping_add(8usize) as *mut u64).write_unaligned(1u64);
		(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
	} else {
		if x6 {
			i81cd153d6211179d(l, lid0, splat(u32::MAX), x0);
			x10 = 0u32;
			loop {
				if !(x10 < x4) { break; }
				let t9: i64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
				let t10: u64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
				i35b2ba8b658743f1(l, lid0, splat(u32::MAX), x0, t9, t10);
				let t11 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t12 = ie7045dc41e6e605c(l, lid0, x0, x1, x2);
		} else {
			i799eab891560be4c(l, lid0, splat(u32::MAX), x0);
			x11 = 0u32;
			loop {
				if !(x11 < x4) { break; }
				let t13: i64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
				let t14: u64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
				i5762d2261d77eb42(l, lid0, splat(u32::MAX), x0, t13, t14);
				let t15 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			i5762d2261d77eb42(l, lid0, splat(u32::MAX), x0, x1, x2);
			id69a61805849c379(l, lid0, splat(u32::MAX), x0);
		}
	}
}

/// `replaced_one`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifef282702c2b8d4b(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32, x2: *const u8, x3: u32, x4: u32, x5: u32, x6: *const u8, x7: R<1>) -> R<1> {
	let mut x13 = [[0u8; 160]; 8];
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let [mut x8, mut x10, mut x14, mut x15, mut x16, mut x19] = [Z1; 6];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x2 as usize as u64);
	let t1 = iota(x3);
	let t2 = i1c16358baa90b734(l, lid0, live, t0, t1);
	let t3 = splat(0i32 as u32);
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		let t6 = Z1;
		res = R([vbslq_u32(t5[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t7: R<1>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let mut t9 = [0u32; 8];
			let mut t10 = t8;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32));
				t9[j] = t11 as u32;
			}
			t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
		} else {
			let t12 = splat64(x2 as usize as u64);
			t7 = i1c16358baa90b734(l, lid0, live, t12, t1);
		}
		let t13: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t7[0]), vreinterpretq_s32_u32(t3[0]))]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		if any(&t14) {
			let mut t15: bool = x1 == 4294967295u32;
			if !t15 {
				t15 = x5 == 0u32;
			}
			if t15 {
				let t16 = Z1;
				res = R([vbslq_u32(t14[0], t16[0], res[0])]);
				live = R([vbicq_u32(live[0], t14[0])]);
			}
			let t17: R<1> = R([vandq_u32(t14[0], live[0])]);
			if any(&t17) {
				x8 = Z1;
				let t18 = ia15a74407f2cd9f0(l, lid0, t17, arg0, x1, x2, t1, x5);
				x10 = i4eb6db1120770198(l, lid0, t17, t18.as_ptr() as *const u8, 0u32);
				let mut t19 = t17;
				loop {
					let t20 = splat(4294967295u32);
					let t21: R<1> = R([vcneq_u32(x10[0], t20[0])]);
					t19 = R([vandq_u32(t19[0], t21[0])]);
					if !any(&t19) { break; }
					let t22 = ifa15c3ddd4d311e8(l, lid0, t19, arg0, x1, x10, x2, t1, x5);
					let t23: R<1> = R([vandq_u32(t19[0], t22[0])]);
					if any(&t23) {
						if ((x6) != (((0u64) as u64 as usize as *const u8))) {
							x11 = 0u32;
							loop {
								if !(x11 < x4) { break; }
								let t24: R<1> = R([vaddq_u32(x7[0], x8[0])]);
								let t25 = splat(x1);
								let t26 = splat(x11);
								let t27 = i6050cb7505f316b0(l, lid0, t23, arg0, t25, x10, t26);
								let t28 = bits(&t23);
								if t28.count_ones() <= 2 {
									let t29 = core::mem::transmute::<R<1>, [u32; 8]>(t24);
									let t30 = core::mem::transmute::<R<2>, [u32; 16]>(t27);
									let mut t31 = t28;
									while t31 != 0 {
										let j = t31.trailing_zeros() as usize;
										t31 &= t31 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t29[j], x11, ((t30[8 + j] as u64) << 32 | t30[j] as u64) as i64);
									}
								} else {
									let t32 = splat64(x6 as usize as u64);
									iafb49baa218721ba(l, lid0, t23, t32, t24, x11, t27);
								}
								let t33 = x11;
								x11 = x11.wrapping_add(1u32);
							}
							let t34: R<1> = R([vaddq_u32(x7[0], x8[0])]);
							let t35 = splat64(x6 as usize as u64);
							let t36 = splat((-1i32) as u32);
							i1795bd3a2d78c4bf(l, lid0, t23, t35, t34, t36);
						}
						let t37 = x8;
						x8 = R([vsubq_u32(x8[0], t23[0])]);
					}
					let t38: R<1> = R([vandq_u32(t19[0], live[0])]);
					x10 = i4eb6db1120770198(l, lid0, t38, t18.as_ptr() as *const u8, 0u32);
				}
				res = R([vbslq_u32(t17[0], x8[0], res[0])]);
				live = R([vbicq_u32(live[0], t17[0])]);
			}
		}
		if any(&live) {
			if ((x1) == (4294967295u32)) {
				if ((x6) != (((0u64) as u64 as usize as *const u8))) {
					x12 = 0u32;
					loop {
						if !(x12 < x4) { break; }
						let t39: R<2>;
						let t40 = bits(&live);
						if t40.count_ones() <= 2 {
							let mut t41 = [0u32; 16];
							let mut t42 = t40;
							while t42 != 0 {
								let j = t42.trailing_zeros() as usize;
								t42 &= t42 - 1;
								let t43 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32), x12);
								let t44: u64 = t43 as u64;
								t41[j] = t44 as u32;
								t41[8 + j] = (t44 >> 32) as u32;
							}
							t39 = core::mem::transmute::<[u32; 16], R<2>>(t41);
						} else {
							let t45 = splat64(x2 as usize as u64);
							let t46 = splat(x12);
							t39 = ida10d64194e4ab8c(l, lid0, live, t45, t1, t46);
						}
						let t47 = bits(&live);
						if t47.count_ones() <= 2 {
							let t48 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
							let t49 = core::mem::transmute::<R<2>, [u32; 16]>(t39);
							let mut t50 = t47;
							while t50 != 0 {
								let j = t50.trailing_zeros() as usize;
								t50 &= t50 - 1;
								ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t48[j], x12, ((t49[8 + j] as u64) << 32 | t49[j] as u64) as i64);
							}
						} else {
							let t51 = splat64(x6 as usize as u64);
							iafb49baa218721ba(l, lid0, live, t51, x7, x12, t39);
						}
						let t52 = x12;
						x12 = x12.wrapping_add(1u32);
					}
					let t53 = splat64(x6 as usize as u64);
					let t54 = splat(1i32 as u32);
					i1795bd3a2d78c4bf(l, lid0, live, t53, x7, t54);
				}
				let t55 = splat(1u32);
				res = R([vbslq_u32(live[0], t55[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
			if any(&live) {
				let t56 = ia15a74407f2cd9f0(l, lid0, live, arg0, x1, x2, t1, x5);
				let t57 = core::mem::transmute::<R<1>, [u32; 8]>(live);
				for j in 0..8 { if t57[j] != 0 { core::ptr::copy(((t56.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(160)), ((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(160)) as *mut u8, 160); } }
				x14 = i4eb6db1120770198(l, lid0, live, x13.as_mut_ptr() as *const u8, 0u32);
				let mut t58 = live;
				loop {
					let t59 = splat(4294967295u32);
					let t60: R<1> = R([vcneq_u32(x14[0], t59[0])]);
					t58 = R([vandq_u32(t58[0], t60[0])]);
					if !any(&t58) { break; }
					let t61 = ifa15c3ddd4d311e8(l, lid0, t58, arg0, x1, x14, x2, t1, x4);
					let t62: R<1> = R([vandq_u32(t58[0], t61[0])]);
					{
						let t63 = Z1;
						res = R([vbslq_u32(t62[0], t63[0], res[0])]);
						live = R([vbicq_u32(live[0], t62[0])]);
					}
					let t64: R<1> = R([vandq_u32(t58[0], live[0])]);
					x14 = i4eb6db1120770198(l, lid0, t64, x13.as_mut_ptr() as *const u8, 0u32);
					t58 = R([vandq_u32(t58[0], live[0])]);
				}
				if any(&live) {
					x15 = Z1;
					if ((x5) > (0u32)) {
						let t65 = ia15a74407f2cd9f0(l, lid0, live, arg0, x1, x2, t1, x5);
						let t66 = core::mem::transmute::<R<1>, [u32; 8]>(live);
						for j in 0..8 { if t66[j] != 0 { core::ptr::copy(((t65.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(160)), ((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(160)) as *mut u8, 160); } }
						x16 = i4eb6db1120770198(l, lid0, live, x13.as_mut_ptr() as *const u8, 0u32);
						let mut t67 = live;
						loop {
							let t68 = splat(4294967295u32);
							let t69: R<1> = R([vcneq_u32(x16[0], t68[0])]);
							t67 = R([vandq_u32(t67[0], t69[0])]);
							if !any(&t67) { break; }
							let t70 = ifa15c3ddd4d311e8(l, lid0, t67, arg0, x1, x16, x2, t1, x5);
							let t71: R<1> = R([vandq_u32(t67[0], t70[0])]);
							if any(&t71) {
								if ((x6) != (((0u64) as u64 as usize as *const u8))) {
									x17 = 0u32;
									loop {
										if !(x17 < x4) { break; }
										let t72: R<1> = R([vaddq_u32(x7[0], x15[0])]);
										let t73 = splat(x1);
										let t74 = splat(x17);
										let t75 = i6050cb7505f316b0(l, lid0, t71, arg0, t73, x16, t74);
										let t76 = bits(&t71);
										if t76.count_ones() <= 2 {
											let t77 = core::mem::transmute::<R<1>, [u32; 8]>(t72);
											let t78 = core::mem::transmute::<R<2>, [u32; 16]>(t75);
											let mut t79 = t76;
											while t79 != 0 {
												let j = t79.trailing_zeros() as usize;
												t79 &= t79 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t77[j], x17, ((t78[8 + j] as u64) << 32 | t78[j] as u64) as i64);
											}
										} else {
											let t80 = splat64(x6 as usize as u64);
											iafb49baa218721ba(l, lid0, t71, t80, t72, x17, t75);
										}
										let t81 = x17;
										x17 = x17.wrapping_add(1u32);
									}
									let t82: R<1> = R([vaddq_u32(x7[0], x15[0])]);
									let t83 = splat64(x6 as usize as u64);
									let t84 = splat((-1i32) as u32);
									i1795bd3a2d78c4bf(l, lid0, t71, t83, t82, t84);
								}
								let t85 = x15;
								x15 = R([vsubq_u32(x15[0], t71[0])]);
							}
							let t86: R<1> = R([vandq_u32(t67[0], live[0])]);
							x16 = i4eb6db1120770198(l, lid0, t86, x13.as_mut_ptr() as *const u8, 0u32);
						}
					} else {
						x18 = 0u32;
						let t87: R<1>;
						let t88 = bits(&live);
						if t88.count_ones() <= 2 {
							let mut t89 = [0u32; 8];
							let mut t90 = t88;
							while t90 != 0 {
								let j = t90.trailing_zeros() as usize;
								t90 &= t90 - 1;
								let t91 = i98acd104ae3a4b06(l, lid0, splat(u32::MAX), arg0, x1);
								t89[j] = t91;
							}
							t87 = core::mem::transmute::<[u32; 8], R<1>>(t89);
						} else {
							let t92 = i98acd104ae3a4b06(l, lid0, live, arg0, x1);
							t87 = splat(t92);
						}
						x19 = t87;
						loop {
							let t93 = splat(x18);
							let t94: R<1> = R([vcltq_u32(t93[0], x19[0])]);
							let t95: R<1> = R([vandq_u32(t94[0], live[0])]);
							if !any(&t95) { break; }
							let t96 = iea29cdd0c2d0963c(l, lid0, live, arg0, x1, x18);
							let t97: R<1> = R([vandq_u32(live[0], t96[0])]);
							{
								if ((x6) != (((0u64) as u64 as usize as *const u8))) {
									x20 = 0u32;
									loop {
										if !(x20 < x4) { break; }
										let t98: R<1> = R([vaddq_u32(x7[0], x15[0])]);
										let t99 = i98ce3111c6351c97(l, lid0, t97, arg0, x1, x18, x20);
										let t100 = bits(&t97);
										if t100.count_ones() <= 2 {
											let t101 = core::mem::transmute::<R<1>, [u32; 8]>(t98);
											let t102 = core::mem::transmute::<R<2>, [u32; 16]>(t99);
											let mut t103 = t100;
											while t103 != 0 {
												let j = t103.trailing_zeros() as usize;
												t103 &= t103 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t101[j], x20, ((t102[8 + j] as u64) << 32 | t102[j] as u64) as i64);
											}
										} else {
											let t104 = splat64(x6 as usize as u64);
											iafb49baa218721ba(l, lid0, t97, t104, t98, x20, t99);
										}
										let t105 = x20;
										x20 = x20.wrapping_add(1u32);
									}
									let t106: R<1> = R([vaddq_u32(x7[0], x15[0])]);
									let t107 = splat64(x6 as usize as u64);
									let t108 = splat((-1i32) as u32);
									i1795bd3a2d78c4bf(l, lid0, t97, t107, t106, t108);
								}
								let t109 = x15;
								x15 = R([vsubq_u32(x15[0], t97[0])]);
							}
							let t110 = x18;
							x18 = x18.wrapping_add(1u32);
						}
					}
					if ((x6) != (((0u64) as u64 as usize as *const u8))) {
						x21 = 0u32;
						loop {
							if !(x21 < x4) { break; }
							let t111: R<1> = R([vaddq_u32(x7[0], x15[0])]);
							let t112: R<2>;
							let t113 = bits(&live);
							if t113.count_ones() <= 2 {
								let mut t114 = [0u32; 16];
								let mut t115 = t113;
								while t115 != 0 {
									let j = t115.trailing_zeros() as usize;
									t115 &= t115 - 1;
									let t116 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32), x21);
									let t117: u64 = t116 as u64;
									t114[j] = t117 as u32;
									t114[8 + j] = (t117 >> 32) as u32;
								}
								t112 = core::mem::transmute::<[u32; 16], R<2>>(t114);
							} else {
								let t118 = splat64(x2 as usize as u64);
								let t119 = splat(x21);
								t112 = ida10d64194e4ab8c(l, lid0, live, t118, t1, t119);
							}
							let t120 = bits(&live);
							if t120.count_ones() <= 2 {
								let t121 = core::mem::transmute::<R<1>, [u32; 8]>(t111);
								let t122 = core::mem::transmute::<R<2>, [u32; 16]>(t112);
								let mut t123 = t120;
								while t123 != 0 {
									let j = t123.trailing_zeros() as usize;
									t123 &= t123 - 1;
									ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t121[j], x21, ((t122[8 + j] as u64) << 32 | t122[j] as u64) as i64);
								}
							} else {
								let t124 = splat64(x6 as usize as u64);
								iafb49baa218721ba(l, lid0, live, t124, t111, x21, t112);
							}
							let t125 = x21;
							x21 = x21.wrapping_add(1u32);
						}
						let t126: R<1> = R([vaddq_u32(x7[0], x15[0])]);
						let t127 = splat64(x6 as usize as u64);
						let t128 = splat(1i32 as u32);
						i1795bd3a2d78c4bf(l, lid0, live, t127, t126, t128);
					}
					let t129 = splat(1u32);
					let t130: R<1> = R([vaddq_u32(x15[0], t129[0])]);
					res = R([vbslq_u32(live[0], t130[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `clif_f16_size`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff269e26c8f9e34e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	x3 = ida58100b7d8436d2(l, lid0, live, x0, x1, x2);
	let t0 = splat(1u32);
	let t1: R<1> = R([vandq_u32(x3[0], t0[0])]);
	let t2 = ne64(cat_w(t1, Z1), splat64(0u64));
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		t3 = R([vbslq_u32(t4[0], t0[0], t3[0])]);
	}
	if any(&t5) {
		let t6 = shr64(x3, 1u64 as u32);
		let t7: R<1> = R([t6[0]]);
		let t8: R<1>;
		let t9 = bits(&t5);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<1>, [u32; 8]>(t7);
			let mut t11 = [0u32; 8];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ic4e8f11043595ce3(l, lid0, splat(u32::MAX), t10[j], 1u32);
				t11[j] = t13;
			}
			t8 = core::mem::transmute::<[u32; 8], R<1>>(t11);
		} else {
			t8 = i1ffe33dbef75b232(l, lid0, t5, t7, t0);
		}
		t3 = R([vbslq_u32(t5[0], t8[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `stat_max`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff5b739eb61316d8(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 24u32.wrapping_mul(x0.checked_div(1024u32).unwrap_or(0).wrapping_add(1u32));
	return res;
}

/// `rel_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff84610868c66a6c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = icb50dad11b4d16d0(l, lid0, live, x0, 0u32, x1, x2, 0u64);
	return res;
}

/// `ukl_mask64`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff8cac079a8055fb(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) >= (64u32)) {
		t0 = !0u64;
	} else {
		t0 = 1u64.wrapping_shl((x0 as u64) as u32).wrapping_sub(1u64);
	}
	res = t0;
	return res;
}

/// `unheld_one`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffb97844a46d3391(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: *const u8, x7: R<1>) -> R<1> {
	let mut x13: u32 = 0;
	let [mut x9, mut x10, mut x11] = [Z1; 3];
	let [mut x8, mut x12] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	let t0 = iota(x2);
	let t1 = idfce6853a8d4e876(l, lid0, live, arg0, x1, t0);
	let t2: R<1> = R([vmvnq_u32(t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = Z1;
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = splat(x1);
		let t6 = splat(x5);
		x8 = i6050cb7505f316b0(l, lid0, live, arg0, t5, t0, t6);
		let t7 = Z1;
		x9 = t7;
		let t8: R<1>;
		let t9 = bits(&live);
		if t9.count_ones() <= 2 {
			let mut t10 = [0u32; 8];
			let mut t11 = t9;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), x3);
				t10[j] = t12;
			}
			t8 = core::mem::transmute::<[u32; 8], R<1>>(t10);
		} else {
			let t13 = idb16c44b2d552bb4(l, lid0, live, x3);
			t8 = splat(t13);
		}
		x10 = t8;
		let mut t14 = live;
		let mut t15 = Z1;
		loop {
			let t16: R<1> = R([vcltq_u32(x9[0], x10[0])]);
			t14 = R([vandq_u32(vbicq_u32(t14[0], t15[0]), t16[0])]);
			if !any(&t14) { break; }
			let t17: R<1> = R([vaddq_u32(x9[0], x10[0])]);
			x11 = R([vshlq_u32(t17[0], vdupq_n_s32(-1))]);
			let t18: R<2>;
			let t19 = bits(&t14);
			if t19.count_ones() <= 2 {
				let t20 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
				let mut t21 = [0u32; 16];
				let mut t22 = t19;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x3, t20[j], 0u32);
					let t24: u64 = t23 as u64;
					t21[j] = t24 as u32;
					t21[8 + j] = (t24 >> 32) as u32;
				}
				t18 = core::mem::transmute::<[u32; 16], R<2>>(t21);
			} else {
				let t25 = splat64(x3 as usize as u64);
				t18 = ida10d64194e4ab8c(l, lid0, t14, t25, x11, t7);
			}
			x12 = t18;
			let t26 = eq64(x12, x8);
			let t27: R<1> = R([vandq_u32(t14[0], t26[0])]);
			if any(&t27) {
				let t28: R<1>;
				let t29 = bits(&t27);
				if t29.count_ones() <= 2 {
					let t30 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
					let mut t31 = [0u32; 8];
					let mut t32 = t29;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), x3, t30[j]);
						t31[j] = t33 as u32;
					}
					t28 = core::mem::transmute::<[u32; 8], R<1>>(t31);
				} else {
					let t34 = splat64(x3 as usize as u64);
					t28 = i1c16358baa90b734(l, lid0, t27, t34, x11);
				}
				let t35 = splat(0i32 as u32);
				let t36: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(t28[0]), vreinterpretq_s32_u32(t35[0]))]);
				let t37: R<1> = R([vandq_u32(t27[0], t36[0])]);
				{
					res = R([vbslq_u32(t37[0], t7[0], res[0])]);
					live = R([vbicq_u32(live[0], t37[0])]);
				}
				let t38: R<1> = R([vbicq_u32(vandq_u32(t27[0], live[0]), t15[0])]);
				if any(&t38) {
					t15 = R([vorrq_u32(t15[0], t38[0])]);
				}
			}
			let t39: R<1> = R([vbicq_u32(vandq_u32(t14[0], live[0]), t15[0])]);
			if any(&t39) {
				let t40 = lt64s(x12, x8);
				let t41: R<1> = R([vandq_u32(t39[0], t40[0])]);
				{
					let t42 = splat(1u32);
					let t43: R<1> = R([vaddq_u32(x11[0], t42[0])]);
					x9 = R([vbslq_u32(t41[0], t43[0], x9[0])]);
				}
				let t44: R<1> = R([vbicq_u32(t39[0], t40[0])]);
				{
					x10 = R([vbslq_u32(t44[0], x11[0], x10[0])]);
				}
			}
			t14 = R([vandq_u32(t14[0], live[0])]);
		}
		if any(&live) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x13 = 0u32;
				loop {
					if !(x13 < x4) { break; }
					let t45 = splat(x1);
					let t46 = splat(x13);
					let t47 = i6050cb7505f316b0(l, lid0, live, arg0, t45, t0, t46);
					let t48 = bits(&live);
					if t48.count_ones() <= 2 {
						let t49 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let t50 = core::mem::transmute::<R<2>, [u32; 16]>(t47);
						let mut t51 = t48;
						while t51 != 0 {
							let j = t51.trailing_zeros() as usize;
							t51 &= t51 - 1;
							ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t49[j], x13, ((t50[8 + j] as u64) << 32 | t50[j] as u64) as i64);
						}
					} else {
						let t52 = splat64(x6 as usize as u64);
						iafb49baa218721ba(l, lid0, live, t52, x7, x13, t47);
					}
					let t53 = x13;
					x13 = x13.wrapping_add(1u32);
				}
				let t54 = splat64(x6 as usize as u64);
				let t55 = splat((-1i32) as u32);
				i1795bd3a2d78c4bf(l, lid0, live, t54, x7, t55);
			}
			let t56 = splat(1u32);
			res = R([vbslq_u32(live[0], t56[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `text_utf8`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffd6f69c934f0972(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1b: *const u8, x1i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1: R<1> = R([vcltq_u32(x0[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3 = iota(x1i);
		let t4 = words1(t3);
		stj_u32(t2, x0, |j| (x1b as *mut u8).add(t4[j] as usize * 40));
		let t5 = splat(1u32);
		res = R([vbslq_u32(t2[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t6 = splat(2048u32);
		let t7: R<1> = R([vcltq_u32(x0[0], t6[0])]);
		let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
		if any(&t8) {
			let t9: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
			let t10 = splat(192u32);
			let t11: R<1> = R([vorrq_u32(t10[0], t9[0])]);
			let t12 = splat(63u32);
			let t13: R<1> = R([vandq_u32(x0[0], t12[0])]);
			let t14: R<1> = R([vorrq_u32(t0[0], t13[0])]);
			let t15: R<1> = R([vshlq_u32(t14[0], vdupq_n_s32((8u32 & 31) as i32))]);
			let t16: R<1> = R([vorrq_u32(t11[0], t15[0])]);
			let t17 = iota(x1i);
			let t18 = words1(t17);
			stj_u32(t8, t16, |j| (x1b as *mut u8).add(t18[j] as usize * 40));
			let t19 = splat(2u32);
			res = R([vbslq_u32(t8[0], t19[0], res[0])]);
			live = R([vbicq_u32(live[0], t8[0])]);
		}
		if any(&live) {
			let t20 = splat(65536u32);
			let t21: R<1> = R([vcltq_u32(x0[0], t20[0])]);
			let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
			if any(&t22) {
				let t23: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
				let t24 = splat(224u32);
				let t25: R<1> = R([vorrq_u32(t24[0], t23[0])]);
				let t26: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
				let t27 = splat(63u32);
				let t28: R<1> = R([vandq_u32(t26[0], t27[0])]);
				let t29: R<1> = R([vorrq_u32(t0[0], t28[0])]);
				let t30: R<1> = R([vshlq_u32(t29[0], vdupq_n_s32((8u32 & 31) as i32))]);
				let t31: R<1> = R([vorrq_u32(t25[0], t30[0])]);
				let t32: R<1> = R([vandq_u32(x0[0], t27[0])]);
				let t33: R<1> = R([vorrq_u32(t0[0], t32[0])]);
				let t34: R<1> = R([vshlq_u32(t33[0], vdupq_n_s32((16u32 & 31) as i32))]);
				let t35: R<1> = R([vorrq_u32(t31[0], t34[0])]);
				let t36 = iota(x1i);
				let t37 = words1(t36);
				stj_u32(t22, t35, |j| (x1b as *mut u8).add(t37[j] as usize * 40));
				let t38 = splat(3u32);
				res = R([vbslq_u32(t22[0], t38[0], res[0])]);
				live = R([vbicq_u32(live[0], t22[0])]);
			}
			if any(&live) {
				let t39: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32)))]);
				let t40 = splat(240u32);
				let t41: R<1> = R([vorrq_u32(t40[0], t39[0])]);
				let t42: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
				let t43 = splat(63u32);
				let t44: R<1> = R([vandq_u32(t42[0], t43[0])]);
				let t45: R<1> = R([vorrq_u32(t0[0], t44[0])]);
				let t46: R<1> = R([vshlq_u32(t45[0], vdupq_n_s32((8u32 & 31) as i32))]);
				let t47: R<1> = R([vorrq_u32(t41[0], t46[0])]);
				let t48: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
				let t49: R<1> = R([vandq_u32(t48[0], t43[0])]);
				let t50: R<1> = R([vorrq_u32(t0[0], t49[0])]);
				let t51: R<1> = R([vshlq_u32(t50[0], vdupq_n_s32((16u32 & 31) as i32))]);
				let t52: R<1> = R([vorrq_u32(t47[0], t51[0])]);
				let t53: R<1> = R([vandq_u32(x0[0], t43[0])]);
				let t54: R<1> = R([vorrq_u32(t0[0], t53[0])]);
				let t55: R<1> = R([vshlq_u32(t54[0], vdupq_n_s32((24u32 & 31) as i32))]);
				let t56: R<1> = R([vorrq_u32(t52[0], t55[0])]);
				let t57 = iota(x1i);
				let t58 = words1(t57);
				stj_u32(live, t56, |j| (x1b as *mut u8).add(t58[j] as usize * 40));
				let t59 = splat(4u32);
				res = R([vbslq_u32(live[0], t59[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `runs_len`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifffd04008e69d207(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let [mut x1, mut x2] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(336u64);
	x1 = lda_u32(t0, live);
	let t1 = x0 + splat64(332u64);
	x2 = lda_u32(t1, live);
	let t2: R<1> = R([vcltq_u32(x1[0], x2[0])]);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		t3 = R([vbslq_u32(t4[0], x1[0], t3[0])]);
	}
	{
		t3 = R([vbslq_u32(t5[0], x2[0], t3[0])]);
	}
	res = t3;
	return res;
}


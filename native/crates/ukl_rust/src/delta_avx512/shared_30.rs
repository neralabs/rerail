//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `state_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86a88a7025391838(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = i322688e35896253d(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4 = i134db8613b1ab0de(l, lid0, t2, x0, x3);
		let t5 = i7f1d3f308074c023(l, lid0, t2, x0, x1, x3, t4.as_ptr() as *const u8, 0u32, x2);
		t3 = R([vbslq_u32(t2[0], t5[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `tr_spec`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86f4558e6ca85366(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8) -> bool {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: bool = false;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: bool = false;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: bool = false;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x4 = 0u32;
	loop {
		if !(x4 < 128u32) { break; }
		(x3.wrapping_add((x4 as u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add((x4 as u64) as usize) as *const u32).read_unaligned());
		x4 = x4.wrapping_add(4u32);
	}
	if ((x2) == (0u32)) {
		res = 1i32 != 0;
		return res;
	}
	x5 = 0u32;
	x6 = (x0.wrapping_add(24usize) as *const u32).read_unaligned();
	x7 = 0u32;
	't0: loop {
		if !(x7 < x6) { break; }
		't1: {
			if (((((x0.wrapping_add((((64u32).wrapping_add((x7).wrapping_mul(16u32))) as u64) as usize) as *const u32).read_unaligned()) & (1u32))) != (0u32)) {
				break 't1;
			}
			x8 = 0u32;
			loop {
				if !(x8 < 16u32) { break; }
				(x3.wrapping_add((64u32.wrapping_add(x5.wrapping_mul(16u32)).wrapping_add(x8) as u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add((64u32.wrapping_add(x7.wrapping_mul(16u32)).wrapping_add(x8) as u64) as usize) as *const u32).read_unaligned());
				x8 = x8.wrapping_add(4u32);
			}
			let t2 = x5;
			x5 = x5.wrapping_add(1u32);
		}
		let t3 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x9 = (x1.wrapping_add(484usize) as *const u32).read_unaligned();
	x10 = (x1.wrapping_add(480usize) as *const u32).read_unaligned();
	x11 = (x0.wrapping_add(0usize) as *const u32).read_unaligned();
	let t4: u32;
	if (((x0.wrapping_add(8usize) as *const u32).read_unaligned()) != (0u32)) {
		t4 = 1u32;
	} else {
		t4 = 0u32;
	}
	x12 = t4;
	x13 = 1i32 != 0;
	x14 = 16u32;
	't5: loop {
		if !(x14 >= 1u32) { break; }
		x15 = 0u32;
		x16 = 0u32;
		't6: loop {
			if !true { break; }
			't7: {
				x17 = 4294967295u32;
				x18 = 0u32;
				't8: loop {
					if !(x18 < x10) { break; }
					't9: {
						if (((x1.wrapping_add((((x9).wrapping_add((8u32).wrapping_mul(x18))) as u64) as usize) as *const u32).read_unaligned()) != (x2)) {
							break 't9;
						}
						x19 = (x1.wrapping_add((x9.wrapping_add(8u32.wrapping_mul(x18)).wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned().wrapping_shr(16u32 as u32);
						let t10 = i0bd5379b4be2d611(l, lid0, live, x19);
						let mut t11: bool = t10 == x14;
						if t11 {
							let mut t12: bool = x16 == 0u32;
							if !t12 {
								t12 = x19 > x15;
							}
							t11 = t12;
						}
						let mut t13: bool = t11;
						if t13 {
							let mut t14: bool = x17 == 4294967295u32;
							if !t14 {
								t14 = x19 < x17;
							}
							t13 = t14;
						}
						if t13 {
							x17 = x19;
						}
					}
					let t15 = x18;
					x18 = x18.wrapping_add(1u32);
				}
				if ((x17) == (4294967295u32)) {
					break 't6;
				}
				x16 = 1u32;
				x15 = x17;
				x20 = x12;
				x21 = 0u32;
				loop {
					if !(x21.wrapping_add(x12) < x11) { break; }
					x20 = x20.wrapping_add(x17.wrapping_shr(x21 as u32) & 1u32);
					let t16 = x21;
					x21 = x21.wrapping_add(1u32);
				}
				x22 = x20 <= x11;
				x23 = 0u32;
				x24 = 0u32;
				't17: loop {
					let mut t18: bool = x24.wrapping_add(x12) < x11;
					if t18 {
						t18 = x22;
					}
					if !t18 { break; }
					't19: {
						if (((((x17).wrapping_shr((x24) as u32)) & (1u32))) == (0u32)) {
							break 't19;
						}
						x22 = ((x3.wrapping_add((48u32.wrapping_add(x23) as u64) as usize) as *const u8).read_unaligned() as u32) == x24;
						let t20 = x23;
						x23 = x23.wrapping_add(1u32);
					}
					let t21 = x24;
					x24 = x24.wrapping_add(1u32);
				}
				let mut t22: bool = x22;
				if t22 {
					t22 = x12 != 0u32;
				}
				if t22 {
					x22 = ((x3.wrapping_add((48u32.wrapping_add(x20).wrapping_sub(1u32) as u64) as usize) as *const u8).read_unaligned() as u32) == x11.wrapping_sub(1u32);
				}
				x25 = 0u32;
				't23: loop {
					let mut t24: bool = x25 < x5;
					if t24 {
						t24 = !x22;
					}
					if !t24 { break; }
					x26 = 64u32.wrapping_add(x25.wrapping_mul(16u32));
					let mut t25: bool = ((x3.wrapping_add((x26 as u64) as usize) as *const u32).read_unaligned() & 1u32) != 0u32;
					if t25 {
						t25 = (x3.wrapping_add((x26.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() >= x20;
					}
					x27 = t25;
					x28 = 0u32;
					x29 = 0u32;
					't26: loop {
						let mut t27: bool = x29.wrapping_add(x12) < x11;
						if t27 {
							t27 = x27;
						}
						if !t27 { break; }
						't28: {
							if (((((x17).wrapping_shr((x29) as u32)) & (1u32))) == (0u32)) {
								break 't28;
							}
							x27 = ((x3.wrapping_add((x26.wrapping_add(8u32).wrapping_add(x28) as u64) as usize) as *const u8).read_unaligned() as u32) == x29;
							let t29 = x28;
							x28 = x28.wrapping_add(1u32);
						}
						let t30 = x29;
						x29 = x29.wrapping_add(1u32);
					}
					let mut t31: bool = x27;
					if t31 {
						t31 = x12 != 0u32;
					}
					if t31 {
						x27 = ((x3.wrapping_add((x26.wrapping_add(8u32).wrapping_add(x20).wrapping_sub(1u32) as u64) as usize) as *const u8).read_unaligned() as u32) == x11.wrapping_sub(1u32);
					}
					x22 = x27;
					let t32 = x25;
					x25 = x25.wrapping_add(1u32);
				}
				if x22 {
					break 't7;
				}
				let mut t33: bool = x5 == 4u32;
				if !t33 {
					t33 = x20 > 8u32;
				}
				if t33 {
					x13 = 0i32 != 0;
					break 't7;
				}
				x30 = 64u32.wrapping_add(x5.wrapping_mul(16u32));
				(x3.wrapping_add((x30 as u64) as usize) as *mut u32).write_unaligned(1u32);
				(x3.wrapping_add((x30.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(x20);
				(x3.wrapping_add((x30.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
				(x3.wrapping_add((x30.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
				x31 = 0u32;
				x32 = 0u32;
				't34: loop {
					if !(x32.wrapping_add(x12) < x11) { break; }
					't35: {
						if (((((x17).wrapping_shr((x32) as u32)) & (1u32))) == (0u32)) {
							break 't35;
						}
						(x3.wrapping_add((x30.wrapping_add(8u32).wrapping_add(x31) as u64) as usize) as *mut u8).write_unaligned(x32 as u8);
						let t36 = x31;
						x31 = x31.wrapping_add(1u32);
					}
					let t37 = x32;
					x32 = x32.wrapping_add(1u32);
				}
				if ((x12) != (0u32)) {
					(x3.wrapping_add((x30.wrapping_add(8u32).wrapping_add(x20).wrapping_sub(1u32) as u64) as usize) as *mut u8).write_unaligned(x11.wrapping_sub(1u32) as u8);
				}
				let t38 = x5;
				x5 = x5.wrapping_add(1u32);
			}
		}
		let t39 = x14;
		x14 = x14.wrapping_sub(1u32);
	}
	x33 = x5;
	loop {
		if !(x33 < 4u32) { break; }
		x34 = 0u32;
		loop {
			if !(x34 < 16u32) { break; }
			(x3.wrapping_add((64u32.wrapping_add(x33.wrapping_mul(16u32)).wrapping_add(x34) as u64) as usize) as *mut u32).write_unaligned(0u32);
			x34 = x34.wrapping_add(4u32);
		}
		let t40 = x33;
		x33 = x33.wrapping_add(1u32);
	}
	(x3.wrapping_add(24usize) as *mut u32).write_unaligned(x5);
	res = x13;
	return res;
}

/// `wv_run_walk`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8722c5a629b52aa6(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: bool, x4: R<2>, x5: R<1>, mut x6: R<1>) -> R<1> {
	let [mut x7, mut x8, mut x11, mut x13, mut x14, mut x15] = [Z1; 6];
	let [mut x9, mut x10, mut x12] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ie8a6bfc112ec349b(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		res = R([vbslq_u32(t1[0], x6[0], res[0])]);
		live = R([vbicq_u32(live[0], t1[0])]);
	}
	if any(&live) {
		let t2 = Z1;
		x7 = t2;
		x8 = i5f69a2920e54e6c0(l, lid0, live, x0b, x0i, x1, x2, &mut x7);
		let t3 = splat(4294967295u32);
		let t4: R<1> = R([vceqq_u32(x8[0], t3[0])]);
		let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
		{
			res = R([vbslq_u32(t5[0], x6[0], res[0])]);
			live = R([vbicq_u32(live[0], t5[0])]);
		}
		if any(&live) {
			let t6 = iota(x0i);
			let t7 = ix_on(live, t6);
			x9 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t7, 120);
			let t8 = addrs_w(x9, live);
			let t9 = ix_on(live, t6);
			let t10 = ld_u64(x0b as *const u8, t9, 120);
			let t11: R<2>;
			let t12 = bits(&live);
			if t12.count_ones() <= 2 {
				let t13 = core::mem::transmute::<R<2>, [u32; 32]>(t10);
				let t14 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t15 = [0u32; 32];
				let mut t16 = t12;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					let t17: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t18 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), ((t13[16 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8, t17, t14[j]);
					let t19: u64 = t18 as usize as u64;
					t15[j] = t19 as u32;
					t15[16 + j] = (t19 >> 32) as u32;
				}
				t11 = core::mem::transmute::<[u32; 32], R<2>>(t15);
			} else {
				t11 = id493316f453e935e(l, lid0, live, t10, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x10 = t11;
			let t20 = addrs_w(x10, live);
			let t21: R<1>;
			let t22 = bits(&live);
			if t22.count_ones() <= 2 {
				let t23 = core::mem::transmute::<R<2>, [u32; 32]>(x10);
				let mut t24 = [0u32; 16];
				let mut t25 = t22;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = i26a8d1968575724a(l, lid0, splat(u32::MAX), ((t23[16 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8);
					t24[j] = t26;
				}
				t21 = core::mem::transmute::<[u32; 16], R<1>>(t24);
			} else {
				t21 = i6cd760f636978dbc(l, lid0, live, x10);
			}
			let t27 = splat(1u32);
			x11 = R([vsubq_u32(t21[0], t27[0])]);
			let t28 = ix_on(live, t6);
			let t29 = ld_u64(x0b as *const u8, t28, 120);
			let t30: R<2>;
			let t31 = bits(&live);
			if t31.count_ones() <= 2 {
				let t32 = core::mem::transmute::<R<2>, [u32; 32]>(t29);
				let mut t33 = [0u32; 32];
				let mut t34 = t31;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = i3190d2aeec91e013(l, lid0, splat(u32::MAX), ((t32[16 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8);
					let t36: u64 = t35 as usize as u64;
					t33[j] = t36 as u32;
					t33[16 + j] = (t36 >> 32) as u32;
				}
				t30 = core::mem::transmute::<[u32; 32], R<2>>(t33);
			} else {
				t30 = i524ceb8a82eb5d04(l, lid0, live, t29);
			}
			x12 = t30;
			let t37 = addrs_w(x12, live);
			let t38: R<1> = R([x8[0]]);
			let t39 = x9 + cat_w(t38, Z1);
			x13 = lda_u32(t39, live);
			let mut t40 = live;
			loop {
				let t41: R<1> = R([vcneq_u32(x13[0], t2[0])]);
				t40 = R([vandq_u32(t40[0], t41[0])]);
				if !any(&t40) { break; }
				let mut t42 = Z1;
				x14 = R([vsubq_u32(x13[0], t27[0])]);
				x15 = i2011baa941a08f54(l, lid0, t40, x0b, x0i, x1, x10, x14);
				let t43: R<1> = R([vandq_u32(t40[0], x15[0])]);
				{
					i3209f188cf4be756(l, lid0, t43, x12, 1u32);
				}
				let t44: R<1>;
				let t45 = bits(&t40);
				if t45.count_ones() <= 2 {
					let t46 = core::mem::transmute::<R<2>, [u32; 32]>(x10);
					let t47 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
					let mut t48 = [0u32; 16];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t46[16 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j]);
						t48[j] = t50 as u32;
					}
					t44 = core::mem::transmute::<[u32; 16], R<1>>(t48);
				} else {
					t44 = i1c16358baa90b734(l, lid0, t40, x10, x14);
				}
				let t51 = splat(0i32 as u32);
				let t52: R<1> = R([vcleq_s32(vreinterpretq_s32_u32(t44[0]), vreinterpretq_s32_u32(t51[0]))]);
				let t53: R<1> = R([vandq_u32(t40[0], t52[0])]);
				if any(&t53) {
					t42 = R([vorrq_u32(t42[0], t53[0])]);
				}
				let t54: R<1> = R([vbicq_u32(vandq_u32(t40[0], live[0]), t42[0])]);
				if any(&t54) {
					let t55: R<1>;
					let t56 = bits(&t54);
					if t56.count_ones() <= 2 {
						let mut t57 = [0u32; 16];
						let mut t58 = t56;
						while t58 != 0 {
							let j = t58.trailing_zeros() as usize;
							t58 &= t58 - 1;
							let t59: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
							let t60 = i007c3db79376a3eb(l, lid0, splat(u32::MAX), t59);
							t57[j] = if t60 { u32::MAX } else { 0 };
						}
						t55 = core::mem::transmute::<[u32; 16], R<1>>(t57);
					} else {
						t55 = ib2e134314fc8d6d6(l, lid0, t54, x0b.wrapping_add(40u64 as usize), x0i);
					}
					let t61: R<1> = R([vandq_u32(t54[0], t55[0])]);
					let mut t62: R<1> = t55;
					if any(&t61) {
						let t63: R<2>;
						let t64 = bits(&t61);
						if t64.count_ones() <= 2 {
							let t65 = core::mem::transmute::<R<2>, [u32; 32]>(x10);
							let t66 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
							let t67 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
							let mut t68 = [0u32; 32];
							let mut t69 = t64;
							while t69 != 0 {
								let j = t69.trailing_zeros() as usize;
								t69 &= t69 - 1;
								let t70 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t65[16 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8, t66[j], t67[j]);
								let t71: u64 = t70 as u64;
								t68[j] = t71 as u32;
								t68[16 + j] = (t71 >> 32) as u32;
							}
							t63 = core::mem::transmute::<[u32; 32], R<2>>(t68);
						} else {
							t63 = ida10d64194e4ab8c(l, lid0, t61, x10, x14, x11);
						}
						let t72 = ix_on(t61, t6);
						let t73 = ld_u32(x0b.wrapping_add(40u64 as usize).wrapping_add(48u64 as usize) as *const u8, t72, 120);
						let t74: R<1> = R([t73[0]]);
						let t75 = lt64s(cat_w(t74, Z1), t63);
						t62 = R([vbslq_u32(t61[0], t75[0], t62[0])]);
					}
					let t76: R<1> = R([vandq_u32(t54[0], t62[0])]);
					if any(&t76) {
						t42 = R([vorrq_u32(t42[0], t76[0])]);
					}
					let t77: R<1> = R([vbicq_u32(vandq_u32(t54[0], live[0]), t42[0])]);
					if any(&t77) {
						let t78 = ibdc9dec2c95c3612(l, lid0, t77, x0b, x0i, x1, x10, x14);
						let t79: R<1> = R([vmvnq_u32(t78[0])]);
						let t80: R<1> = R([vandq_u32(t77[0], t79[0])]);
						if any(&t80) {
							t42 = R([vorrq_u32(t42[0], t80[0])]);
						}
						let t81: R<1> = R([vbicq_u32(vandq_u32(t77[0], live[0]), t42[0])]);
						if any(&t81) {
							let t82 = splat(2147483648u32);
							let t83: R<1> = R([vorrq_u32(x14[0], t82[0])]);
							let t84: R<1>;
							let t85 = bits(&t81);
							if t85.count_ones() <= 2 {
								let t86 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
								let t87 = core::mem::transmute::<R<1>, [u32; 16]>(t83);
								let t88 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
								let t89 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
								let t90 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
								let mut t91 = [0u32; 16];
								let mut t92 = t85;
								while t92 != 0 {
									let j = t92.trailing_zeros() as usize;
									t92 &= t92 - 1;
									let t93 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t86[j], t87[j], 1i32, ((t88[16 + j] as u64) << 32 | t88[j] as u64) as usize as *const u8, t89[j], t90[j]);
									t91[j] = t93;
								}
								t84 = core::mem::transmute::<[u32; 16], R<1>>(t91);
							} else {
								let t94 = splat(1i32 as u32);
								t84 = i7d81c2e89a7e7adf(l, lid0, t81, x0b, x0i, x1, t83, t94, x4, x5, x6);
							}
							x6 = R([vbslq_u32(t81[0], t84[0], x6[0])]);
							if x3 {
								res = R([vbslq_u32(t81[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t81[0])]);
							}
						}
					}
				}
				let t95: R<1> = R([vandq_u32(t40[0], live[0])]);
				if any(&t95) {
					let t96: R<1> = R([vsubq_u32(x13[0], t27[0])]);
					let t97 = splat(4u32);
					let t98: R<1> = R([vmulq_u32(t97[0], t96[0])]);
					let t99: R<1> = R([vaddq_u32(x7[0], t98[0])]);
					let t100: R<1> = R([t99[0]]);
					let t101 = x9 + cat_w(t100, Z1);
					let t102 = lda_u32(t101, t95);
					x13 = R([vbslq_u32(t95[0], t102[0], x13[0])]);
				}
				t40 = R([vandq_u32(t40[0], live[0])]);
			}
			if any(&live) {
				res = R([vbslq_u32(live[0], x6[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `delta_key_slot`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87318ad3e22927be(l: &Launch, lid0: u32, k: R<1>, x0: i64, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = ((x0 as u64).wrapping_mul(11400714819323198485u64).wrapping_shr(32u64 as u32) as u32) & x1;
	return res;
}

/// `sk_log2_q30`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i873b1ba40a39209f(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x1, mut x2, mut x3] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	let t0: R<1> = R([x0i[0]]);
	let t1 = splat64(x0b as usize as u64) + cat_w(t0, Z1);
	let t2 = cat_w(lo(t1), hi(t1));
	let t3 = i61797481f6227663(l, lid0, live, t2);
	let t4: R<1> = R([t3[0]]);
	x1 = splat64(63u64) - cat_w(t4, Z1);
	let t5: R<1> = R([x0i[0]]);
	let t6 = splat64(x0b as usize as u64) + cat_w(t5, Z1);
	let t7 = cat_w(lo(t6), hi(t6));
	let t8 = shl64(t7, 30u64 as u32);
	let t9: R<1> = R([x1[0]]);
	x2 = shrv64(t8, t9);
	x3 = splat64(0u64);
	x4 = 0u32;
	loop {
		if !(x4 < 30u32) { break; }
		let t10 = x2 * x2;
		x2 = shr64(t10, 30u64 as u32);
		x3 = shl64(x3, 1u64 as u32);
		let t11 = ge64(x2, splat64(1u64.wrapping_shl(31u64 as u32)));
		let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
		{
			let t13 = shr64(x2, 1u64 as u32);
			x2 = R(core::array::from_fn(|r| vbslq_u32(t12[0], t13[r], x2[r])));
			let t14 = x3 | splat64(1u64);
			x3 = R(core::array::from_fn(|r| vbslq_u32(t12[0], t14[r], x3[r])));
		}
		let t15 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t16 = shl64(x1, 30u64 as u32);
	res = t16 | x3;
	return res;
}

/// `merge_places_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87929c38e73e6f4c(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		let t6 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t7 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t8 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t9: u32 = (t6.as_ptr() as *const u32).read_unaligned().wrapping_add((t7.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t8);
		let t10 = i3587e9efd9ca59e9(l, lid0, live, t5, t9);
		let t11 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t12 = i224b40db9777a11f(l, lid0, live, t0.as_ptr(), x8);
		let t13: u32 = (t11.as_ptr() as *const u32).read_unaligned().wrapping_mul((t12.as_ptr().wrapping_add(228usize) as *const u32).read_unaligned().wrapping_add(1u32));
		let t14 = i3587e9efd9ca59e9(l, lid0, live, t10, t13);
		let t15 = ic2fb3db72f4cba9e(l, lid0, live, (t0.as_ptr().wrapping_add(16usize) as *const *const u8).read_unaligned());
		let t16 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		t4 = i3587e9efd9ca59e9(l, lid0, live, t14, t15.wrapping_mul(t16));
	}
	res = t4;
	return res;
}

/// `wv_ends_here`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87a738be9cda9282(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = iota(x2);
	let t2 = Z1;
	let t3 = i5eb6b67aede8ef98(l, lid0, live, t0, t1, t2);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x1 as *const u8, t4, 1);
	let t6 = splat64(x0 as usize as u64);
	let t7 = splat(x3);
	let t8 = iec8b658c75863f83(l, lid0, live, t6, t5, t7);
	let t9 = splat64(x0 as usize as u64);
	let t10 = ie3f59bb709e17b41(l, lid0, live, t9, t8);
	res = i432ee795c44c84ee(l, lid0, live, t10);
	return res;
}

/// `wv_count_before`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87c7fe84e6d0d634(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>, x4: R<1>, x5: R<1>) -> R<2> {
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(x1 as usize as u64);
	x6 = i5fc9e3d704c246fd(l, lid0, live, t0, x5, 2u32);
	x7 = i7c8c1a2a7a6a64b3(l, lid0, live, arg0, x2, x3, x4, x6);
	let t1 = splat(4294967295u32);
	let t2: R<1> = R([vceqq_u32(x7[0], t1[0])]);
	let mut t3 = Z2;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		let t6 = splat64(0i64 as u64);
		t3 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t6[r], t3[r])));
	}
	if any(&t5) {
		let t7 = splat64(arg0 as usize as u64);
		let t8 = i35c2d45e0abb7129(l, lid0, t5, t7, x6, x7, x4);
		t3 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t8[r], t3[r])));
	}
	res = t3;
	return res;
}

/// `blob_find`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87ca0020d99ef300(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: &mut [R<2>; 4], x3: &mut [R<1>; 3]) -> R<1> {
	let mut x4 = [[0u8; 200]; 16];
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = ia81eba4c8d929ec7(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
	let t2 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t2[j] != 0 { core::ptr::copy(((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
	x5 = i0261642ae7b464aa(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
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
			let t10 = i35c2d45e0abb7129(l, lid0, t7, x0, x1, x5, t9);
			let t11 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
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
			let t19 = i35c2d45e0abb7129(l, lid0, t17, x0, x1, x5, t18);
			let t20: R<1> = R([t19[0]]);
			(*x3)[0] = R([vbslq_u32(t17[0], t20[0], (*x3)[0][0])]);
			let t21 = splat(5u32);
			let t22 = i35c2d45e0abb7129(l, lid0, t17, x0, x1, x5, t21);
			let t23: R<1> = R([t22[0]]);
			(*x3)[1] = R([vbslq_u32(t17[0], t23[0], (*x3)[1][0])]);
			let t24 = splat(6u32);
			let t25 = i35c2d45e0abb7129(l, lid0, t17, x0, x1, x5, t24);
			let t26: R<1> = R([t25[0]]);
			(*x3)[2] = R([vbslq_u32(t17[0], t26[0], (*x3)[2][0])]);
			let t27 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t17[0], t27[0], res[0])]);
			live = R([vbicq_u32(live[0], t17[0])]);
		}
		let t28: R<1> = R([vandq_u32(t3[0], live[0])]);
		let t29 = i0261642ae7b464aa(l, lid0, t28, x4.as_mut_ptr() as *const u8, 0u32);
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

/// `runs_claim`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87f0f5f340af84f9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut x2: u32 = 0;
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	x3 = i43c26d38fba320c6(l, lid0, live, x0.wrapping_add(336usize), x1);
	let t0 = splat(x1);
	let t1: R<1> = R([vaddq_u32(x3[0], t0[0])]);
	let t2 = splat(x2);
	let t3: R<1> = R([vcgtq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = splat(x1);
		let t6: R<1> = R([vaddq_u32(x3[0], t5[0])]);
		let t7 = splat(x2);
		let t8: R<1> = R([vcgtq_u32(x3[0], t7[0])]);
		let mut t9 = Z1;
		let t10: R<1> = R([vandq_u32(t4[0], t8[0])]);
		let t11: R<1> = R([vbicq_u32(t4[0], t8[0])]);
		{
			t9 = R([vbslq_u32(t10[0], x3[0], t9[0])]);
		}
		{
			let t12 = splat(x2);
			t9 = R([vbslq_u32(t11[0], t12[0], t9[0])]);
		}
		let t13: R<1> = R([vsubq_u32(t6[0], t9[0])]);
		let t14 = splat64(x0.wrapping_add(340usize) as usize as u64);
		let t15 = i0ea53484ad1218db(l, lid0, t4, t14, t13);
		let t16 = splat(4294967295u32);
		res = R([vbslq_u32(t4[0], t16[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		res = R([vbslq_u32(live[0], x3[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `k0_index_for`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i882a268fddb8d7ab(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = icdebbcf750390b4c(l, lid0, live, x0);
	x3 = (x0.wrapping_add(368usize) as *const u64).read_unaligned() as u32;
	let mut t0: bool = x1 == 0u32;
	if !t0 {
		t0 = 2u32.wrapping_mul(x3.wrapping_add(x1)) <= x2;
	}
	if t0 {
		res = x2;
		return res;
	}
	let t1: u32;
	if ((x2) > ((16u32).checked_div(2u32).unwrap_or(0))) {
		t1 = 2u32.wrapping_mul(x2);
	} else {
		t1 = 16u32;
	}
	x2 = t1;
	loop {
		if !(2u32.wrapping_mul(x3.wrapping_add(x1)) > x2) { break; }
		x2 = x2.wrapping_mul(2u32);
	}
	res = x2;
	return res;
}

/// `docs_of_docs_of_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i88695f6667d96aba(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x25: [R<1>; 3] = [Z1; 3];
	let mut x26: [R<1>; 3] = [Z1; 3];
	let mut x27: [R<1>; 3] = [Z1; 3];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x31: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: u32 = 0;
	let mut x15_12: u32 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let [mut x19, mut x28, mut x29, mut x32, mut x30_0, mut x30_4] = [Z1; 6];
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
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x15_12 = (arg2.wrapping_add(12) as *const u32).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	x16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = x15_0 as u32;
	let t15 = Z1;
	x19 = t15;
	x20 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), x16);
	x21 = 4294967295u32;
	x22 = 0u32;
	x23 = 0u32;
	loop {
		if !(x23 < x20) { break; }
		x24 = x9.wrapping_add(x23);
		let t16 = iota(x24);
		let t17 = splat(x20);
		let t18: R<1> = R([vcltq_u32(t16[0], t17[0])]);
		let mut t19: R<1> = t18;
		if any(&t18) {
			let t20: R<1>;
			let t21 = bits(&t18);
			if t21.count_ones() <= 2 {
				let mut t22 = [0u32; 16];
				let mut t23 = t21;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), x16, x24.wrapping_add(j as u32));
					t22[j] = t24 as u32;
				}
				t20 = core::mem::transmute::<[u32; 16], R<1>>(t22);
			} else {
				let t25 = splat64(x16 as usize as u64);
				t20 = i1c16358baa90b734(l, lid0, t18, t25, t16);
			}
			let t26 = splat(0i32 as u32);
			let t27: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(t20[0]), vreinterpretq_s32_u32(t26[0]))]);
			t19 = R([vbslq_u32(t18[0], t27[0], t19[0])]);
		}
		x28 = t19;
		x29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		if any(&x28) {
			let t28 = i97328ddf5a012c22(l, lid0, x28, arg0, x18, x16, t16, x15_12, &mut x25);
			x29 = R([vbslq_u32(x28[0], t28[0], x29[0])]);
			let t29 = i97328ddf5a012c22(l, lid0, x28, arg0, x18, x16, t16, x15_16, &mut x26);
			let t30: R<1> = R([vandq_u32(t29[0], x29[0])]);
			x29 = R([vbslq_u32(x28[0], t30[0], x29[0])]);
			let t31 = i97328ddf5a012c22(l, lid0, x28, arg0, x18, x16, t16, x15_20, &mut x27);
			let t32: R<1> = R([vandq_u32(t31[0], x29[0])]);
			x29 = R([vbslq_u32(x28[0], t32[0], x29[0])]);
		}
		let mut t33 = Z1;
		let t34: R<1> = R([vmvnq_u32(x29[0])]);
		{
			let t35 = splat(1u32);
			t33 = R([vbslq_u32(x29[0], t35[0], t33[0])]);
		}
		{
			t33 = R([vbslq_u32(t34[0], t15[0], t33[0])]);
		}
		let t36 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), t33, x9, x10, arg8);
		let t37 = iota(0u32);
		x30_0 = ld_u32((t36.as_ptr() as *const u8) as *const u8, t37, 8);
		x30_4 = ld_u32((t36.as_ptr() as *const u8).wrapping_add(4) as *const u8, t37, 8);
		let t38: R<1> = R([vmvnq_u32(x29[0])]);
		let t39: R<1> = R([vandq_u32(x28[0], t38[0])]);
		let mut t40 = Z1;
		let t41: R<1> = R([vmvnq_u32(t39[0])]);
		{
			t40 = R([vbslq_u32(t39[0], t16[0], t40[0])]);
		}
		{
			let t42 = splat(4294967295u32);
			t40 = R([vbslq_u32(t41[0], t42[0], t40[0])]);
		}
		x31 = i84c8f47fe652d41b(l, lid0, splat(u32::MAX), t40, x9, x10, arg8);
		let t43: u32;
		if ((x31) < (x21)) {
			t43 = x31;
		} else {
			t43 = x21;
		}
		x21 = t43;
		let mut t44 = Z1;
		let t45: R<1> = R([vmvnq_u32(x29[0])]);
		{
			let t46: R<1> = R([vshlq_u32(x27[2][0], vdupq_n_s32(-3))]);
			t44 = R([vbslq_u32(x29[0], t46[0], t44[0])]);
		}
		{
			t44 = R([vbslq_u32(t45[0], t15[0], t44[0])]);
		}
		let t47 = i1900aeba042390b3(l, lid0, splat(u32::MAX), t44, x9, x10, arg8);
		x22 = x22.wrapping_add(t47);
		{
			x32 = R([vaddq_u32(x19[0], x30_0[0])]);
			let t48: R<2>;
			let t49 = bits(&x29);
			if t49.count_ones() <= 2 {
				let mut t50 = [0u32; 32];
				let mut t51 = t49;
				while t51 != 0 {
					let j = t51.trailing_zeros() as usize;
					t51 &= t51 - 1;
					let t52 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x16, x24.wrapping_add(j as u32), x15_8);
					let t53: u64 = t52 as u64;
					t50[j] = t53 as u32;
					t50[16 + j] = (t53 >> 32) as u32;
				}
				t48 = core::mem::transmute::<[u32; 32], R<2>>(t50);
			} else {
				let t54 = splat64(x16 as usize as u64);
				let t55 = splat(x15_8);
				t48 = ida10d64194e4ab8c(l, lid0, x29, t54, t16, t55);
			}
			let t56 = splat(8u32);
			let t57: R<1> = R([vmulq_u32(t56[0], x32[0])]);
			let t58: R<1> = R([vaddq_u32(t57[0], t15[0])]);
			let t59: R<1> = R([vmulq_u32(t56[0], t58[0])]);
			let t60 = splat(352u32);
			let t61: R<1> = R([vaddq_u32(t60[0], t59[0])]);
			let t62 = words1(t61);
			stj_u64(x29, t48, |j| (x17 as *mut u8).add(t62[j] as usize * 1));
			let t63: R<1> = R([vmulq_u32(t56[0], x32[0])]);
			let t64 = splat(1u32);
			let t65: R<1> = R([vaddq_u32(t63[0], t64[0])]);
			let t66: R<1> = R([vmulq_u32(t56[0], t65[0])]);
			let t67: R<1> = R([vaddq_u32(t60[0], t66[0])]);
			let t68: R<1> = R([x25[0][0]]);
			let t69 = cat_w(t68, Z1);
			let t70 = words1(t67);
			stj_u64(x29, t69, |j| (x17 as *mut u8).add(t70[j] as usize * 1));
			let t71: R<1> = R([vmulq_u32(t56[0], x32[0])]);
			let t72 = splat(2u32);
			let t73: R<1> = R([vaddq_u32(t71[0], t72[0])]);
			let t74: R<1> = R([vmulq_u32(t56[0], t73[0])]);
			let t75: R<1> = R([vaddq_u32(t60[0], t74[0])]);
			let t76: R<1> = R([x26[0][0]]);
			let t77 = cat_w(t76, Z1);
			let t78 = words1(t75);
			stj_u64(x29, t77, |j| (x17 as *mut u8).add(t78[j] as usize * 1));
			let t79: R<1> = R([vmulq_u32(t56[0], x32[0])]);
			let t80 = splat(3u32);
			let t81: R<1> = R([vaddq_u32(t79[0], t80[0])]);
			let t82: R<1> = R([vmulq_u32(t56[0], t81[0])]);
			let t83: R<1> = R([vaddq_u32(t60[0], t82[0])]);
			let t84: R<1> = R([x27[0][0]]);
			let t85 = cat_w(t84, Z1);
			let t86 = words1(t83);
			stj_u64(x29, t85, |j| (x17 as *mut u8).add(t86[j] as usize * 1));
			let t87: R<1> = R([vmulq_u32(t56[0], x32[0])]);
			let t88 = splat(4u32);
			let t89: R<1> = R([vaddq_u32(t87[0], t88[0])]);
			let t90: R<1> = R([vmulq_u32(t56[0], t89[0])]);
			let t91: R<1> = R([vaddq_u32(t60[0], t90[0])]);
			let t92: R<1> = R([x25[1][0]]);
			let t93 = cat_w(t92, Z1);
			let t94 = words1(t91);
			stj_u64(x29, t93, |j| (x17 as *mut u8).add(t94[j] as usize * 1));
			let t95: R<1> = R([vmulq_u32(t56[0], x32[0])]);
			let t96 = splat(5u32);
			let t97: R<1> = R([vaddq_u32(t95[0], t96[0])]);
			let t98: R<1> = R([vmulq_u32(t56[0], t97[0])]);
			let t99: R<1> = R([vaddq_u32(t60[0], t98[0])]);
			let t100: R<1> = R([x25[2][0]]);
			let t101 = cat_w(t100, Z1);
			let t102 = words1(t99);
			stj_u64(x29, t101, |j| (x17 as *mut u8).add(t102[j] as usize * 1));
			let t103: R<1> = R([vmulq_u32(t56[0], x32[0])]);
			let t104 = splat(6u32);
			let t105: R<1> = R([vaddq_u32(t103[0], t104[0])]);
			let t106: R<1> = R([vmulq_u32(t56[0], t105[0])]);
			let t107: R<1> = R([vaddq_u32(t60[0], t106[0])]);
			let t108: R<1> = R([x26[1][0]]);
			let t109 = cat_w(t108, Z1);
			let t110 = words1(t107);
			stj_u64(x29, t109, |j| (x17 as *mut u8).add(t110[j] as usize * 1));
			let t111: R<1> = R([vmulq_u32(t56[0], x32[0])]);
			let t112 = splat(7u32);
			let t113: R<1> = R([vaddq_u32(t111[0], t112[0])]);
			let t114: R<1> = R([vmulq_u32(t56[0], t113[0])]);
			let t115: R<1> = R([vaddq_u32(t60[0], t114[0])]);
			let t116: R<1> = R([x26[2][0]]);
			let t117 = cat_w(t116, Z1);
			let t118 = words1(t115);
			stj_u64(x29, t117, |j| (x17 as *mut u8).add(t118[j] as usize * 1));
		}
		x19 = R([vaddq_u32(x19[0], x30_4[0])]);
		x23 = x23.wrapping_add(x10);
	}
	i1524a186ede64168(l, lid0, splat(u32::MAX));
	if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
		return;
	} else {
		let t119 = iota(x9);
		let t120: R<1> = R([vcneq_u32(t119[0], t15[0])]);
		let t121: R<1> = R([vandq_u32(live[0], t120[0])]);
		{
			live = R([vbicq_u32(live[0], t121[0])]);
		}
		if any(&live) {
			let t122: R<2>;
			if ((x21) != (4294967295u32)) {
				let t123: R<2>;
				let t124 = bits(&live);
				let mut t125 = [0u32; 32];
				let mut t126 = t124;
				while t126 != 0 {
					let j = t126.trailing_zeros() as usize;
					t126 &= t126 - 1;
					let t127 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x16, x21, x15_8);
					let t128: u64 = t127 as u64;
					t125[j] = t128 as u32;
					t125[16 + j] = (t128 >> 32) as u32;
				}
				t123 = core::mem::transmute::<[u32; 32], R<2>>(t125);
				t122 = t123;
			} else {
				t122 = splat64((9223372036854775808u64 as i64) as u64);
			}
			let t129 = core::mem::transmute::<R<2>, [u32; 32]>(t122);
			let t130 = bits(&live);
			if t130 != 0 { let j = 31 - t130.leading_zeros() as usize; (x17.wrapping_add(336usize) as *mut i64).write_unaligned(((t129[16 + j] as u64) << 32 | t129[j] as u64) as i64); }
			let t131 = bits(&live);
			let t132 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
			let mut t133 = t131;
			while t133 != 0 {
				let j = t133.trailing_zeros() as usize;
				t133 &= t133 - 1;
				ie0bf86c1849e04e2(l, lid0, x17, t132[j]);
			}
			(x17.wrapping_add(344usize) as *mut u64).write_unaligned(x22 as u64);
			let t134 = splat(64u32);
			let t135: R<1> = R([vmulq_u32(t134[0], x19[0])]);
			let t136 = splat(32u32);
			let t137: R<1> = R([vaddq_u32(t136[0], t135[0])]);
			let t138 = bits(&live);
			if t138 != 0 {
			    let j = 31 - t138.leading_zeros() as usize;
			    (arg5.wrapping_add(94u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t137)[j]);
			}
		}
	}
}

/// `ic_mask`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i889334a4d0167dda(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) == (0u32)) {
		t0 = 0u64;
	} else {
		let t1: u64;
		if ((x0) >= (64u32)) {
			t1 = !0u64;
		} else {
			t1 = 1u64.wrapping_shl((x0 as u64) as u32).wrapping_sub(1u64);
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `wv_known`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8923314ba697ade8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1> = R([x1[0]]);
	let t1 = x0 + cat_w(t0, Z1);
	x2 = lda_u32(t1, live);
	let t2 = splat(2u32);
	let t3: R<1> = R([vceqq_u32(x2[0], t2[0])]);
	let t4 = splat(4u32);
	let t5: R<1> = R([vceqq_u32(x2[0], t4[0])]);
	let t6: R<1> = R([vorrq_u32(t3[0], t5[0])]);
	let t7 = splat(5u32);
	let t8: R<1> = R([vceqq_u32(x2[0], t7[0])]);
	res = R([vorrq_u32(t6[0], t8[0])]);
	return res;
}

/// `wv_run_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i893eebdda56c701f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>, x4: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i4f45542bc6df6184(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = splat(268435455u32);
	let t2: R<1> = R([vandq_u32(x3[0], t1[0])]);
	res = ida10d64194e4ab8c(l, lid0, live, t0, t2, x4);
	return res;
}

/// `phase_enckeys`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8940d52c41446947(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32) {
	let mut x5: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x15, mut x16, mut x19] = [Z1; 8];
	let [mut x8, mut x9, mut x10, mut x11, mut x12, mut x17, mut x13_0, mut x14_0, mut x13_8, mut x14_8] = [Z2; 10];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(92u64 as usize) as *const u8, t1, 192);
	let t3 = iota(x1);
	let mut t4x = [0u32; 16];
	let mut t4y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(16 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(16 * r), t2[r]); }
	for j in 0..16 { t4x[j] = (t4x[j] as u32).checked_rem(t4y[j] as u32).unwrap_or(0) as u32; }
	x2 = R([vld1q_u32(t4x.as_ptr().add(0))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(92u64 as usize) as *const u8, t5, 192);
	let mut t7x = [0u32; 16];
	let mut t7y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t7x.as_mut_ptr().add(16 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(16 * r), t6[r]); }
	for j in 0..16 { t7x[j] = (t7x[j] as u32).checked_div(t7y[j] as u32).unwrap_or(0) as u32; }
	let t8: R<1> = R([vld1q_u32(t7x.as_ptr().add(0))]);
	x3 = R([vandq_u32(t8[0], vdupq_n_u32(1u32))]);
	let t9 = ix_on(live, t0);
	let t10 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(92u64 as usize) as *const u8, t9, 192);
	let mut t11x = [0u32; 16];
	let mut t11y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t11x.as_mut_ptr().add(16 * r), t3[r]); vst1q_u32(t11y.as_mut_ptr().add(16 * r), t10[r]); }
	for j in 0..16 { t11x[j] = (t11x[j] as u32).checked_div(t11y[j] as u32).unwrap_or(0) as u32; }
	let t12: R<1> = R([vld1q_u32(t11x.as_ptr().add(0))]);
	x4 = R([vshlq_u32(t12[0], vdupq_n_s32(-1))]);
	let t13 = i2a78c601d071267b(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, x4, x3);
	let t14 = splat(128u32);
	x6 = R([vmulq_u32(x2[0], t14[0])]);
	let t15 = iota(0u32);
	let t16 = ix_on(live, t15);
	let t17 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t16, 32);
	let t18: R<1> = R([vaddq_u32(x6[0], t14[0])]);
	x7 = i64966da535ac2d9c(l, lid0, live, t17, t18);
	let t19: R<1> = R([vcgeq_u32(x6[0], x7[0])]);
	let t20: R<1> = R([vandq_u32(live[0], t19[0])]);
	{
		live = R([vbicq_u32(live[0], t20[0])]);
	}
	if any(&live) {
		let t21 = Z1;
		x8 = i0a463f535510b744(l, lid0, live, x0b, x0i, t13.as_ptr() as *const u8, 0u32, t21);
		let t22 = ix_on(live, t15);
		let t23 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t22, 32);
		let t24 = splat(1u32);
		let t25: R<1> = R([vsubq_u32(t23[0], t24[0])]);
		let t26 = i0a463f535510b744(l, lid0, live, x0b, x0i, t13.as_ptr() as *const u8, 0u32, t25);
		let t27 = ix_on(live, t15);
		let t28 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t27, 32);
		x9 = i183e8f1f6f98dd0f(l, lid0, live, x8, t26, t28);
		x10 = splat64(9223372036854775807i64 as u64);
		x11 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
		let t29: R<1> = R([vcgtq_u32(x6[0], t21[0])]);
		let mut t30 = Z2;
		let t31: R<1> = R([vandq_u32(live[0], t29[0])]);
		let t32: R<1> = R([vbicq_u32(live[0], t29[0])]);
		if any(&t31) {
			let t33: R<1> = R([vsubq_u32(x6[0], t24[0])]);
			let t34 = i0a463f535510b744(l, lid0, t31, x0b, x0i, t13.as_ptr() as *const u8, 0u32, t33);
			t30 = R(core::array::from_fn(|r| vbslq_u32(t31[0], t34[r], t30[r])));
		}
		{
			let t35 = splat64(0i64 as u64);
			t30 = R(core::array::from_fn(|r| vbslq_u32(t32[0], t35[r], t30[r])));
		}
		x12 = t30;
		let t36 = i657546445d0f8f16(l, lid0, live);
		x13_0 = splat64((t36.as_ptr() as *const u64).read_unaligned());
		x13_8 = splat64((t36.as_ptr().wrapping_add(8) as *const i64).read_unaligned() as u64);
		let t37 = i80c55c8148687ae7(l, lid0, live);
		x14_0 = splat64((t37.as_ptr() as *const u64).read_unaligned());
		x14_8 = splat64((t37.as_ptr().wrapping_add(8) as *const i64).read_unaligned() as u64);
		x15 = t21;
		x16 = x6;
		let mut t38 = live;
		loop {
			let t39: R<1> = R([vcltq_u32(x16[0], x7[0])]);
			t38 = R([vandq_u32(t38[0], t39[0])]);
			if !any(&t38) { break; }
			x17 = i0a463f535510b744(l, lid0, t38, x0b, x0i, t13.as_ptr() as *const u8, 0u32, x16);
			let t40 = lt64s(x17, x10);
			let mut t41 = Z2;
			let t42: R<1> = R([vandq_u32(t38[0], t40[0])]);
			let t43: R<1> = R([vbicq_u32(t38[0], t40[0])]);
			{
				t41 = R(core::array::from_fn(|r| vbslq_u32(t42[0], x17[r], t41[r])));
			}
			{
				t41 = R(core::array::from_fn(|r| vbslq_u32(t43[0], x10[r], t41[r])));
			}
			x10 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t41[r], x10[r])));
			let t44 = lt64s(x11, x17);
			let mut t45 = Z2;
			let t46: R<1> = R([vandq_u32(t38[0], t44[0])]);
			let t47: R<1> = R([vbicq_u32(t38[0], t44[0])]);
			{
				t45 = R(core::array::from_fn(|r| vbslq_u32(t46[0], x17[r], t45[r])));
			}
			{
				t45 = R(core::array::from_fn(|r| vbslq_u32(t47[0], x11[r], t45[r])));
			}
			x11 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t45[r], x11[r])));
			let t48: R<1> = R([vceqq_u32(x16[0], t21[0])]);
			let t49 = ne64(x17, x12);
			let t50: R<1> = R([vorrq_u32(t48[0], t49[0])]);
			let mut t51 = Z1;
			let t52: R<1> = R([vandq_u32(t38[0], t50[0])]);
			let t53: R<1> = R([vbicq_u32(t38[0], t50[0])]);
			{
				t51 = R([vbslq_u32(t52[0], t24[0], t51[0])]);
			}
			{
				t51 = R([vbslq_u32(t53[0], t21[0], t51[0])]);
			}
			let t54: R<1> = R([vaddq_u32(x15[0], t51[0])]);
			x15 = R([vbslq_u32(t38[0], t54[0], x15[0])]);
			x12 = x17;
			let t55 = i5e7c29f44399daed(l, lid0, t38, x17, x8, x16, x9);
			let mut t56 = [[0u8; 16]; 16];
			let t57 = core::mem::transmute::<R<2>, [u32; 32]>(x13_0);
			let t58 = core::mem::transmute::<R<2>, [u32; 32]>(x13_8);
			for j in 0..16 { (t56[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t57[16 + j] as u64) << 32 | t57[j] as u64); (t56[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t58[16 + j] as u64) << 32 | t58[j] as u64) as i64); }
			let t59 = i76a092ae3b243bfd(l, lid0, t38, t56.as_ptr() as *const u8, 0u32, t55.as_ptr() as *const u8, 0u32);
			let t60 = ix_on(t38, t15);
			let t61 = ld_u64((t59.as_ptr() as *const u8) as *const u8, t60, 16);
			x13_0 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t61[r], x13_0[r])));
			let t62 = ix_on(t38, t15);
			let t63 = ld_u64((t59.as_ptr() as *const u8).wrapping_add(8) as *const u8, t62, 16);
			x13_8 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t63[r], x13_8[r])));
			let mut t64 = [[0u8; 16]; 16];
			let t65 = core::mem::transmute::<R<2>, [u32; 32]>(x14_0);
			let t66 = core::mem::transmute::<R<2>, [u32; 32]>(x14_8);
			for j in 0..16 { (t64[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t65[16 + j] as u64) << 32 | t65[j] as u64); (t64[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t66[16 + j] as u64) << 32 | t66[j] as u64) as i64); }
			let t67 = i651cdee9560b1fbb(l, lid0, t38, t64.as_ptr() as *const u8, 0u32, t55.as_ptr() as *const u8, 0u32);
			let t68 = ix_on(t38, t15);
			let t69 = ld_u64((t67.as_ptr() as *const u8) as *const u8, t68, 16);
			x14_0 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t69[r], x14_0[r])));
			let t70 = ix_on(t38, t15);
			let t71 = ld_u64((t67.as_ptr() as *const u8).wrapping_add(8) as *const u8, t70, 16);
			x14_8 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t71[r], x14_8[r])));
			let t72: R<1> = R([vandq_u32(t38[0], live[0])]);
			let t73: R<1> = R([vaddq_u32(x16[0], t24[0])]);
			let t74 = x16;
			x16 = t73;
		}
		x19 = ibb7674d75d83d8a0(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, x4, x3, x2);
		let t75 = ix_on(live, t0);
		let t76 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t75, 192);
		let t77: R<1> = R([x19[0]]);
		let t78 = t76 + cat_w(t77, Z1);
		sta_u64(t78, live, x10);
		let t79 = ix_on(live, t0);
		let t80 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t79, 192);
		let t81 = splat(8u32);
		let t82: R<1> = R([vaddq_u32(x19[0], t81[0])]);
		let t83: R<1> = R([t82[0]]);
		let t84 = t80 + cat_w(t83, Z1);
		sta_u64(t84, live, x11);
		let t85 = ix_on(live, t0);
		let t86 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t85, 192);
		let t87 = splat(16u32);
		let t88: R<1> = R([vaddq_u32(x19[0], t87[0])]);
		let t89: R<1> = R([t88[0]]);
		let t90 = t86 + cat_w(t89, Z1);
		sta_u64(t90, live, x13_0);
		let t91 = ix_on(live, t0);
		let t92 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t91, 192);
		let t93 = splat(24u32);
		let t94: R<1> = R([vaddq_u32(x19[0], t93[0])]);
		let t95: R<1> = R([t94[0]]);
		let t96 = t92 + cat_w(t95, Z1);
		sta_u64(t96, live, x13_8);
		let t97 = ix_on(live, t0);
		let t98 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t97, 192);
		let t99 = splat(32u32);
		let t100: R<1> = R([vaddq_u32(x19[0], t99[0])]);
		let t101: R<1> = R([t100[0]]);
		let t102 = t98 + cat_w(t101, Z1);
		sta_u64(t102, live, x14_0);
		let t103 = ix_on(live, t0);
		let t104 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t103, 192);
		let t105 = splat(40u32);
		let t106: R<1> = R([vaddq_u32(x19[0], t105[0])]);
		let t107: R<1> = R([t106[0]]);
		let t108 = t104 + cat_w(t107, Z1);
		sta_u64(t108, live, x14_8);
		let t109 = ix_on(live, t0);
		let t110 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t109, 192);
		let t111 = splat(56u32);
		let t112: R<1> = R([vaddq_u32(x19[0], t111[0])]);
		let t113: R<1> = R([t112[0]]);
		let t114 = t110 + cat_w(t113, Z1);
		sta_u32(t114, live, x15);
	}
}

/// `wv_port`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i89467fc391a1afe0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>, x4: u32, x5: u32) -> R<1> {
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = id715e510f5acaaa3(l, lid0, live, x0, x1, x2, x3, x4, x5);
	let t0 = splat64(x2 as usize as u64);
	let t1 = splat(2u32);
	let t2 = i5eb6b67aede8ef98(l, lid0, live, t0, x3, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x2 as *const u8, t3, 1);
	let t5 = splat(0i32 as u32);
	let t6: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t4[0]), vreinterpretq_s32_u32(t5[0]))]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	let mut t8: R<1> = t6;
	if any(&t7) {
		let t9: R<1>;
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t12 = [0u32; 16];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i2112f24cf52d6109(l, lid0, splat(u32::MAX), x0, x1, x2, t11[j], x4);
				t12[j] = vgetq_lane_u32::<0>(t14[0]);
			}
			t9 = core::mem::transmute::<[u32; 16], R<1>>(t12);
		} else {
			t9 = i5edbeee4f68fe844(l, lid0, t7, x0, x1, x2, x3, x4);
		}
		let t15 = splat(4294967295u32);
		let t16: R<1> = R([vceqq_u32(t9[0], t15[0])]);
		t8 = R([vbslq_u32(t7[0], t16[0], t8[0])]);
	}
	x7 = t8;
	let mut t17 = Z1;
	let t18: R<1> = R([vandq_u32(live[0], x7[0])]);
	let t19: R<1> = R([vbicq_u32(live[0], x7[0])]);
	{
		let t20 = splat(2147483648u32);
		t17 = R([vbslq_u32(t18[0], t20[0], t17[0])]);
	}
	{
		let t21 = Z1;
		t17 = R([vbslq_u32(t19[0], t21[0], t17[0])]);
	}
	res = R([vorrq_u32(x6[0], t17[0])]);
	return res;
}

/// `clif_f16_get`.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i89862a7674892ff4(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: u32, x3: R<1>) -> R<2> {
	let [mut x4, mut x5] = [Z1; 2];
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	x4 = ie7b0a19cc4546f6b(l, lid0, live, x0, x1, x2);
	let t0: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	x5 = id5fca817e27ac488(l, lid0, live, x0, x1, 1u32.wrapping_add(x2), t0);
	x6 = i021962cfc8765814(l, lid0, live, x4);
	let t1 = splat(1023u32);
	let t2: R<1> = R([vandq_u32(x3[0], t1[0])]);
	let t3: R<1> = R([vmulq_u32(t2[0], x4[0])]);
	let t4 = id91c8f241d35c9b0(l, lid0, live, x0, x1, x5, t3, 8u32);
	x7 = t4 & x6;
	let t5 = eq64(x7, x6);
	let mut t6 = Z2;
	let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
	if any(&t7) {
		let t9: R<2>;
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t14 = [0u32; 32];
			let mut t15 = t10;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ibda2be0d5585d43e(l, lid0, ((t11[16 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, ((t12[16 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x2.wrapping_add(1u32), t13[j]);
				let t17: u64 = t16;
				t14[j] = t17 as u32;
				t14[16 + j] = (t17 >> 32) as u32;
			}
			t9 = core::mem::transmute::<[u32; 32], R<2>>(t14);
		} else {
			t9 = ib940b9b5d8b706a0(l, lid0, t7, x0, x1, x2.wrapping_add(1u32), x3);
		}
		t6 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t9[r], t6[r])));
	}
	{
		t6 = R(core::array::from_fn(|r| vbslq_u32(t8[0], x7[r], t6[r])));
	}
	res = t6;
	return res;
}

/// `consolidate_enckeys_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a3d8a2070828d12(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i56621dd61f351bb8(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i56621dd61f351bb8(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `delta_wide_grid`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a5db54fa690bdfb(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8) {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = splat(u32::MAX);
	x2 = i17446045e25d06db(l, lid0, arg5, x1);
	x3 = 0u32;
	x4 = 0u32;
	loop {
		if !(x4 < (x1.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
		(x2.wrapping_add((3u32.wrapping_add(x4) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
		x3 = x3.wrapping_add((arg5.wrapping_add((x4.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)).wrapping_add(137u32 & (!15u32)).wrapping_add(64u32).wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	(x2.wrapping_add((3u32.wrapping_add((x1.wrapping_add(8usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x2.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `delta_net_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a6b9dccd7edd325(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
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
		let t3 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t2, 80);
		let t4 = splat(x4);
		let t5: R<1> = R([vcltq_u32(t4[0], t3[0])]);
		t0 = R([vandq_u32(t0[0], t5[0])]);
		if !any(&t0) { break; }
		let t6 = splat(x4);
		let t7 = i81ec57fa4bfb0930(l, lid0, t0, x1b, x1i, x2, t6);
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
				let t49 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t48, 80);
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
				let t67 = i81ec57fa4bfb0930(l, lid0, t46, x1b, x1i, x2, t66);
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

/// `consolidate_open_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a736af0189a1ff8(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `xt_full`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8aac5f208faec6ea(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<1>, x5: *const u8, x6: R<1>, x7: R<1>, x8: R<1>, x9: R<1>, x10: R<1>, x11: R<1>) -> [[u8; 120]; 16] {
	let mut x12 = [[0u8; 120]; 16];
	let mut live = k;
	let mut res: [[u8; 120]; 16] = [[0u8; 120]; 16];
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1 = words1(t0);
	stj_u64(live, x0, |j| ((x12.as_mut_ptr() as *const u8) as *mut u8).add(t1[j] as usize * 120));
	let t2 = words1(t0);
	stj_u64(live, x1, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t2[j] as usize * 120));
	let t3 = words1(t0);
	stj_u64(live, x2, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t3[j] as usize * 120));
	let t4 = words1(t0);
	stj_u64(live, x3, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t4[j] as usize * 120));
	let t5 = words1(t0);
	stj_u32(live, x4, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t5[j] as usize * 120));
	let t6 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t6[j] != 0 { core::ptr::copy(x5, ((x12.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120)) as *mut u8, 56); } }
	let t7 = words1(t0);
	stj_u32(live, x6, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t7[j] as usize * 120));
	let t8 = words1(t0);
	stj_u32(live, x7, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *mut u8).add(t8[j] as usize * 120));
	let t9 = words1(t0);
	stj_u32(live, x8, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t9[j] as usize * 120));
	let t10 = words1(t0);
	stj_u32(live, x9, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(108u64 as usize) as *mut u8).add(t10[j] as usize * 120));
	let t11 = words1(t0);
	stj_u32(live, x10, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t11[j] as usize * 120));
	let t12 = words1(t0);
	stj_u32(live, x11, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(116u64 as usize) as *mut u8).add(t12[j] as usize * 120));
	for j in 0..16 { { res[j] = (((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120)) as *const [u8; 120]).read_unaligned(); } }
	return res;
}

/// `k0_item`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8abb958041194501(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: R<1>, x4: &mut [R<2>; 34], x5: &mut R<1>) -> R<1> {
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
	let t0 = i25b9200fcee4489d(l, lid0, live, x9);
	let t1 = iec67ed22902865fc(l, lid0, live, x6, x9);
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
	let t12 = i6149a585546ca756(l, lid0, live, arg0, x7, x8, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
	let t13 = iota(0u32);
	let t14 = ix_on(live, t13);
	let t15 = ld_u64((t12.as_ptr() as *const u8) as *const u8, t14, 176);
	(*x4)[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t15[r], (*x4)[0][r])));
	let t16 = ix_on(live, t13);
	let t17 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(8) as *const u8, t16, 176);
	(*x4)[1] = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], (*x4)[1][r])));
	let t18 = ix_on(live, t13);
	let t19 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(16) as *const u8, t18, 176);
	(*x4)[2] = R(core::array::from_fn(|r| vbslq_u32(live[0], t19[r], (*x4)[2][r])));
	let t20 = ix_on(live, t13);
	let t21 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(24) as *const u8, t20, 176);
	(*x4)[3] = R(core::array::from_fn(|r| vbslq_u32(live[0], t21[r], (*x4)[3][r])));
	let t22 = ix_on(live, t13);
	let t23 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(32) as *const u8, t22, 176);
	(*x4)[4] = R(core::array::from_fn(|r| vbslq_u32(live[0], t23[r], (*x4)[4][r])));
	let t24 = ix_on(live, t13);
	let t25 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(40) as *const u8, t24, 176);
	(*x4)[5] = R(core::array::from_fn(|r| vbslq_u32(live[0], t25[r], (*x4)[5][r])));
	let t26 = ix_on(live, t13);
	let t27 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(48) as *const u8, t26, 176);
	(*x4)[6] = R(core::array::from_fn(|r| vbslq_u32(live[0], t27[r], (*x4)[6][r])));
	let t28 = ix_on(live, t13);
	let t29 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(56) as *const u8, t28, 176);
	(*x4)[7] = R(core::array::from_fn(|r| vbslq_u32(live[0], t29[r], (*x4)[7][r])));
	let t30 = ix_on(live, t13);
	let t31 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(64) as *const u8, t30, 176);
	(*x4)[8] = R(core::array::from_fn(|r| vbslq_u32(live[0], t31[r], (*x4)[8][r])));
	let t32 = ix_on(live, t13);
	let t33 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(72) as *const u8, t32, 176);
	(*x4)[9] = R(core::array::from_fn(|r| vbslq_u32(live[0], t33[r], (*x4)[9][r])));
	let t34 = ix_on(live, t13);
	let t35 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(80) as *const u8, t34, 176);
	(*x4)[10] = R(core::array::from_fn(|r| vbslq_u32(live[0], t35[r], (*x4)[10][r])));
	let t36 = ix_on(live, t13);
	let t37 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(88) as *const u8, t36, 176);
	(*x4)[11] = R(core::array::from_fn(|r| vbslq_u32(live[0], t37[r], (*x4)[11][r])));
	let t38 = ix_on(live, t13);
	let t39 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(96) as *const u8, t38, 176);
	(*x4)[12] = R(core::array::from_fn(|r| vbslq_u32(live[0], t39[r], (*x4)[12][r])));
	let t40 = ix_on(live, t13);
	let t41 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(104) as *const u8, t40, 176);
	(*x4)[13] = R(core::array::from_fn(|r| vbslq_u32(live[0], t41[r], (*x4)[13][r])));
	let t42 = ix_on(live, t13);
	let t43 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(112) as *const u8, t42, 176);
	(*x4)[14] = R(core::array::from_fn(|r| vbslq_u32(live[0], t43[r], (*x4)[14][r])));
	let t44 = ix_on(live, t13);
	let t45 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(120) as *const u8, t44, 176);
	(*x4)[15] = R(core::array::from_fn(|r| vbslq_u32(live[0], t45[r], (*x4)[15][r])));
	let t46 = ix_on(live, t13);
	let t47 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(128) as *const u8, t46, 176);
	(*x4)[16] = R(core::array::from_fn(|r| vbslq_u32(live[0], t47[r], (*x4)[16][r])));
	let t48 = ix_on(live, t13);
	let t49 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(136) as *const u8, t48, 176);
	(*x4)[17] = R(core::array::from_fn(|r| vbslq_u32(live[0], t49[r], (*x4)[17][r])));
	let t50 = ix_on(live, t13);
	let t51 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(144) as *const u8, t50, 176);
	(*x4)[18] = R(core::array::from_fn(|r| vbslq_u32(live[0], t51[r], (*x4)[18][r])));
	let t52 = ix_on(live, t13);
	let t53 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(152) as *const u8, t52, 176);
	(*x4)[19] = R(core::array::from_fn(|r| vbslq_u32(live[0], t53[r], (*x4)[19][r])));
	let t54 = ix_on(live, t13);
	let t55 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(160) as *const u8, t54, 176);
	(*x4)[20] = R(core::array::from_fn(|r| vbslq_u32(live[0], t55[r], (*x4)[20][r])));
	let t56 = ix_on(live, t13);
	let t57 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(168) as *const u8, t56, 176);
	(*x4)[21] = R(core::array::from_fn(|r| vbslq_u32(live[0], t57[r], (*x4)[21][r])));
	let t58 = iad27f547e8f12d89(l, lid0, live, x7, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
	(*x4)[22] = R(core::array::from_fn(|r| vbslq_u32(live[0], t58[r], (*x4)[22][r])));
	let t59 = splat64(((x6.wrapping_add(388usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[23] = R(core::array::from_fn(|r| vbslq_u32(live[0], t59[r], (*x4)[23][r])));
	let t60 = splat64(((x6.wrapping_add(392usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[24] = R(core::array::from_fn(|r| vbslq_u32(live[0], t60[r], (*x4)[24][r])));
	let t61 = splat64(((x6.wrapping_add(396usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[25] = R(core::array::from_fn(|r| vbslq_u32(live[0], t61[r], (*x4)[25][r])));
	let t62 = splat64(((x6.wrapping_add(412usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[26] = R(core::array::from_fn(|r| vbslq_u32(live[0], t62[r], (*x4)[26][r])));
	let t63 = splat64(((x6.wrapping_add(416usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[27] = R(core::array::from_fn(|r| vbslq_u32(live[0], t63[r], (*x4)[27][r])));
	let t64 = splat64(((x6.wrapping_add(400usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[28] = R(core::array::from_fn(|r| vbslq_u32(live[0], t64[r], (*x4)[28][r])));
	let t65 = splat64(((x6.wrapping_add(404usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[29] = R(core::array::from_fn(|r| vbslq_u32(live[0], t65[r], (*x4)[29][r])));
	let t66 = splat64(((x6.wrapping_add(408usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[30] = R(core::array::from_fn(|r| vbslq_u32(live[0], t66[r], (*x4)[30][r])));
	let t67 = splat64(x6 as usize as u64);
	(*x4)[31] = R(core::array::from_fn(|r| vbslq_u32(live[0], t67[r], (*x4)[31][r])));
	let t68 = splat(x9);
	(*((*x4)[32].as_mut_ptr().add(0 * 1) as *mut R<1>)) = R([vbslq_u32(live[0], t68[0], (*((*x4)[32].as_mut_ptr().add(0 * 1) as *mut R<1>)).0[0])]);
	(*((*x4)[32].as_mut_ptr().add(1 * 1) as *mut R<1>)) = R([vbslq_u32(live[0], x3[0], (*((*x4)[32].as_mut_ptr().add(1 * 1) as *mut R<1>)).0[0])]);
	(*((*x4)[33].as_mut_ptr().add(0 * 1) as *mut R<1>)) = R([vbslq_u32(live[0], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0].0[0], (*((*x4)[33].as_mut_ptr().add(0 * 1) as *mut R<1>)).0[0])]);
	let t69 = i25b9200fcee4489d(l, lid0, live, x9);
	let t70 = iec67ed22902865fc(l, lid0, live, x6, x9);
	let t71: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t72 = splat(1u32);
	let t73: R<1> = R([vaddq_u32(t71[0], t72[0])]);
	let t74: R<1> = R([vmulq_u32(t6[0], t73[0])]);
	let t75 = splat(t69.wrapping_add(36u32.wrapping_mul(t70)));
	let t76: R<1> = R([vaddq_u32(t75[0], t74[0])]);
	let t77 = ix_on(live, t76);
	res = ld_u32(x6 as *const u8, t77, 1);
	return res;
}

/// `wv_chain_at`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b008846a4031683(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(488u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(4u32);
	let t3: R<1> = R([vmulq_u32(t2[0], x1[0])]);
	let t4: R<1> = R([vaddq_u32(t1[0], t3[0])]);
	let t5: R<1> = R([t4[0]]);
	let t6 = x0 + cat_w(t5, Z1);
	res = lda_u32(t6, live);
	return res;
}

/// `k0_pass_keep_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b254ecccd4abdc5(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i00917cfcebd31fd7(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i00917cfcebd31fd7(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `layer_part_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b2711e692edbda9(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x0i);
	let t1 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t0, 80);
	let t2 = splat(4294967295u32);
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		let t7 = splat64(0i64 as u64);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t7[r], t4[r])));
	}
	if any(&t6) {
		let t8 = ix_on(t6, x0i);
		let t9 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t8, 80);
		let t10 = id81b0da1aaf04284(l, lid0, t6, x0b, x0i, x1, t9);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t10[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `own_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b3596c4c8a22e92(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3b: *const u8, x3i: u32, x4: R<1>) -> R<1> {
	let mut x7: u32 = 0;
	let mut x6 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ice2c97a2e3df69ac(l, lid0, live, x3b, x3i, x4);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x5 = id1e6d6f514178b21(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5: R<1> = R([vcneq_u32(x6[0], x2[0])]);
			t4 = R([vandq_u32(t4[0], t5[0])]);
			if !any(&t4) { break; }
			let t6 = i134db8613b1ab0de(l, lid0, t4, x0, x6);
			let t7 = ic04b0776209e4a54(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3b, x3i, x5, x4);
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

/// `chains_names_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b535e00c622cc29(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ib8ff27fd109c0e5d(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib8ff27fd109c0e5d(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `k0_shape`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b6fe433009aec0b(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 34], x1b: *const u8, x1i: u32, x2: R<1>, x3: &mut R<1>) -> R<1> {
	let [mut x4, mut x5, mut x6, mut x7, mut x9, mut x10, mut x13, mut x14, mut x15, mut x16, mut x17] = [Z1; 11];
	let [mut x8, mut x11, mut x12] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	x4 = t0;
	x5 = *((*x0)[32].as_mut_ptr().add(1 * 1) as *mut R<1>);
	let mut t1 = live;
	let mut t2 = Z1;
	loop {
		let t3 = Z1;
		let t4: R<1> = R([vcgtq_u32(x5[0], t3[0])]);
		t1 = R([vandq_u32(vbicq_u32(t1[0], t2[0]), t4[0])]);
		if !any(&t1) { break; }
		let mut t5 = Z1;
		let t6: R<1>;
		let t7 = bits(&t1);
		if t7.count_ones() <= 2 {
			let t8 = core::mem::transmute::<R<1>, [u32; 16]>(*((*x0)[32].as_mut_ptr().add(0 * 1) as *mut R<1>));
			let mut t9 = [0u32; 16];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i25b9200fcee4489d(l, lid0, splat(u32::MAX), t8[j]);
				t9[j] = t11;
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t9);
		} else {
			t6 = icb646d0194fb55bd(l, lid0, t1, *((*x0)[32].as_mut_ptr().add(0 * 1) as *mut R<1>));
		}
		let t12: R<1>;
		let t13 = bits(&t1);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 32]>((*x0)[31]);
			let t15 = core::mem::transmute::<R<1>, [u32; 16]>(*((*x0)[32].as_mut_ptr().add(0 * 1) as *mut R<1>));
			let mut t16 = [0u32; 16];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = iec67ed22902865fc(l, lid0, splat(u32::MAX), ((t14[16 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = t18;
			}
			t12 = core::mem::transmute::<[u32; 16], R<1>>(t16);
		} else {
			t12 = i26f7846fd6355819(l, lid0, t1, (*x0)[31], *((*x0)[32].as_mut_ptr().add(0 * 1) as *mut R<1>));
		}
		let t19 = splat(36u32);
		let t20: R<1> = R([vmulq_u32(t19[0], t12[0])]);
		let t21: R<1> = R([vaddq_u32(t6[0], t20[0])]);
		let t22 = splat(1u32);
		let t23: R<1> = R([vsubq_u32(x5[0], t22[0])]);
		let t24 = splat(2u32);
		let t25: R<1> = R([vmulq_u32(t24[0], t23[0])]);
		let t26: R<1> = R([vaddq_u32(t25[0], t3[0])]);
		let t27 = splat(4u32);
		let t28: R<1> = R([vmulq_u32(t27[0], t26[0])]);
		let t29: R<1> = R([vaddq_u32(t21[0], t28[0])]);
		let t30: R<1> = R([t29[0]]);
		let t31 = (*x0)[31] + cat_w(t30, Z1);
		let t32 = lda_u32(t31, t1);
		let t33: R<1> = R([vcneq_u32(t32[0], (*((*x0)[33].as_mut_ptr().add(0 * 1) as *mut R<1>)).0[0])]);
		let t34: R<1> = R([vandq_u32(t1[0], t33[0])]);
		if any(&t34) {
			t2 = R([vorrq_u32(t2[0], t34[0])]);
		}
		let t35: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t1[0], live[0]), t2[0]), t5[0])]);
		if any(&t35) {
			let t36: R<1>;
			let t37 = bits(&t35);
			if t37.count_ones() <= 2 {
				let t38 = core::mem::transmute::<R<1>, [u32; 16]>(*((*x0)[32].as_mut_ptr().add(0 * 1) as *mut R<1>));
				let mut t39 = [0u32; 16];
				let mut t40 = t37;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					let t41 = i25b9200fcee4489d(l, lid0, splat(u32::MAX), t38[j]);
					t39[j] = t41;
				}
				t36 = core::mem::transmute::<[u32; 16], R<1>>(t39);
			} else {
				t36 = icb646d0194fb55bd(l, lid0, t35, *((*x0)[32].as_mut_ptr().add(0 * 1) as *mut R<1>));
			}
			let t42: R<1>;
			let t43 = bits(&t35);
			if t43.count_ones() <= 2 {
				let t44 = core::mem::transmute::<R<2>, [u32; 32]>((*x0)[31]);
				let t45 = core::mem::transmute::<R<1>, [u32; 16]>(*((*x0)[32].as_mut_ptr().add(0 * 1) as *mut R<1>));
				let mut t46 = [0u32; 16];
				let mut t47 = t43;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = iec67ed22902865fc(l, lid0, splat(u32::MAX), ((t44[16 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j]);
					t46[j] = t48;
				}
				t42 = core::mem::transmute::<[u32; 16], R<1>>(t46);
			} else {
				t42 = i26f7846fd6355819(l, lid0, t35, (*x0)[31], *((*x0)[32].as_mut_ptr().add(0 * 1) as *mut R<1>));
			}
			let t49: R<1> = R([vmulq_u32(t19[0], t42[0])]);
			let t50: R<1> = R([vaddq_u32(t36[0], t49[0])]);
			let t51: R<1> = R([vsubq_u32(x5[0], t22[0])]);
			let t52: R<1> = R([vmulq_u32(t24[0], t51[0])]);
			let t53: R<1> = R([vaddq_u32(t52[0], t22[0])]);
			let t54: R<1> = R([vmulq_u32(t27[0], t53[0])]);
			let t55: R<1> = R([vaddq_u32(t50[0], t54[0])]);
			let t56: R<1> = R([t55[0]]);
			let t57 = (*x0)[31] + cat_w(t56, Z1);
			x6 = lda_u32(t57, t35);
			let t58 = i488c818c3789d918(l, lid0, t35, &mut (*x0), x6);
			let t59: R<1> = R([vandq_u32(t35[0], t58[0])]);
			if any(&t59) {
				t5 = R([vorrq_u32(t5[0], t59[0])]);
			}
			let t60: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t35[0], live[0]), t2[0]), t5[0])]);
			if any(&t60) {
				let t61 = i72457e42ab1f0e64(l, lid0, t60, &mut (*x0), x6);
				let t62 = splat(21u32);
				let t63: R<1> = R([vceqq_u32(t61[0], t62[0])]);
				let t64: R<1> = R([vandq_u32(t60[0], t63[0])]);
				{
					x4 = R([vbslq_u32(t64[0], x6[0], x4[0])]);
				}
				t2 = R([vorrq_u32(t2[0], t60[0])]);
			}
		}
		let t65: R<1> = R([vbicq_u32(vandq_u32(t1[0], live[0]), t2[0])]);
		let t66 = x5;
		x5 = R([vaddq_u32(x5[0], t65[0])]);
	}
	let t67: R<1> = R([vceqq_u32(x4[0], t0[0])]);
	let mut t68 = Z1;
	let t69: R<1> = R([vandq_u32(live[0], t67[0])]);
	let t70: R<1> = R([vbicq_u32(live[0], t67[0])]);
	{
		t68 = R([vbslq_u32(t69[0], t0[0], t68[0])]);
	}
	if any(&t70) {
		let t71 = i1b1ab29420ddb003(l, lid0, t70, &mut (*x0), x4, 26u32);
		t68 = R([vbslq_u32(t70[0], t71[0], t68[0])]);
	}
	x7 = t68;
	let t72: R<1> = R([vceqq_u32(x7[0], t0[0])]);
	let t73: R<1> = R([vandq_u32(live[0], t72[0])]);
	if any(&t73) {
		let mut t74 = t73;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t74[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
			let t75 = splat(14u32);
			res = R([vbslq_u32(t74[0], t75[0], res[0])]);
			live = R([vbicq_u32(live[0], t74[0])]);
			t74 = R([vandq_u32(t74[0], live[0])]);
			if any(&t74) {
				let t76 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t74 = R([vandq_u32(t74[0], t76[0])]);
			}
			if !any(&t74) { break; }
		}
	}
	if any(&live) {
		let mut t77 = live;
		loop {
			x9 = ie51235f65d083052(l, lid0, t77, &mut (*x0), x7, &mut x8, &mut (*x3));
			let t78: R<1> = R([vcneq_u32(x9[0], t0[0])]);
			let t79: R<1> = R([vandq_u32(t77[0], t78[0])]);
			{
				res = R([vbslq_u32(t79[0], x9[0], res[0])]);
				live = R([vbicq_u32(live[0], t79[0])]);
			}
			t77 = R([vandq_u32(t77[0], live[0])]);
			if any(&t77) {
				let t80 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t77 = R([vandq_u32(t77[0], t80[0])]);
			}
			if !any(&t77) { break; }
		}
		if any(&live) {
			let t81 = Z1;
			x10 = t81;
			let t82 = splat64(0i64 as u64);
			x11 = t82;
			x12 = t82;
			x13 = i93ca9809c8dd5d8c(l, lid0, live, &mut (*x0), x2);
			let mut t83 = live;
			loop {
				let t84: R<1> = R([vcneq_u32(x13[0], t0[0])]);
				t83 = R([vandq_u32(t83[0], t84[0])]);
				if !any(&t83) { break; }
				let mut t85 = Z1;
				let t86 = id0b60db9cfba9748(l, lid0, t83, &mut (*x0), x13);
				let t87: R<1> = R([vmvnq_u32(t86[0])]);
				let t88: R<1> = R([vbicq_u32(t83[0], t87[0])]);
				let mut t89: R<1> = t87;
				if any(&t88) {
					let t90 = ib8a2ebe8e18f327a(l, lid0, t88, &mut (*x0), x13);
					let t91 = splat(12u32);
					let t92: R<1> = R([vcneq_u32(t90[0], t91[0])]);
					t89 = R([vbslq_u32(t88[0], t92[0], t89[0])]);
				}
				let t93: R<1> = R([vandq_u32(t83[0], t89[0])]);
				if any(&t93) {
					t85 = R([vorrq_u32(t85[0], t93[0])]);
				}
				let t94: R<1> = R([vbicq_u32(vandq_u32(t83[0], live[0]), t85[0])]);
				if any(&t94) {
					let t95 = i72457e42ab1f0e64(l, lid0, t94, &mut (*x0), x13);
					let t96 = splat(41u32);
					let t97: R<1> = R([vcneq_u32(t95[0], t96[0])]);
					let t98: R<1> = R([vandq_u32(t94[0], t97[0])]);
					if any(&t98) {
						let mut t99 = t98;
						loop {
							(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t99[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
							let t100 = splat(15u32);
							res = R([vbslq_u32(t99[0], t100[0], res[0])]);
							live = R([vbicq_u32(live[0], t99[0])]);
							t99 = R([vandq_u32(t99[0], live[0])]);
							if any(&t99) {
								let t101 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								t99 = R([vandq_u32(t99[0], t101[0])]);
							}
							if !any(&t99) { break; }
						}
					}
					let t102: R<1> = R([vbicq_u32(vandq_u32(t94[0], live[0]), t85[0])]);
					if any(&t102) {
						let t103: R<1> = R([vceqq_u32(x10[0], t81[0])]);
						let t104: R<1> = R([vandq_u32(t102[0], t103[0])]);
						{
							let t105 = i6dfa3545a964a59b(l, lid0, t104, &mut (*x0), x13);
							x11 = R(core::array::from_fn(|r| vbslq_u32(t104[0], t105[r], x11[r])));
						}
						let t106 = splat(1u32);
						let t107: R<1> = R([vceqq_u32(x10[0], t106[0])]);
						let t108: R<1> = R([vandq_u32(t102[0], t107[0])]);
						{
							let t109 = i6dfa3545a964a59b(l, lid0, t108, &mut (*x0), x13);
							x12 = R(core::array::from_fn(|r| vbslq_u32(t108[0], t109[r], x12[r])));
						}
						let t110 = x10;
						x10 = R([vsubq_u32(x10[0], t102[0])]);
					}
				}
				let t111: R<1> = R([vandq_u32(t83[0], live[0])]);
				let t112 = i413198ad98a7ba55(l, lid0, t111, &mut (*x0), x2, x13);
				x13 = R([vbslq_u32(t111[0], t112[0], x13[0])]);
				t83 = R([vandq_u32(t83[0], live[0])]);
			}
			if any(&live) {
				let t113 = eq64(x12, (*x0)[29]);
				let t114 = ne64((*x0)[29], splat64(0i64 as u64));
				let t115: R<1> = R([vandq_u32(t113[0], t114[0])]);
				let t116 = splat(3u32);
				let t117: R<1> = R([vceqq_u32(x10[0], t116[0])]);
				x14 = R([vandq_u32(t115[0], t117[0])]);
				let t118 = eq64(x12, (*x0)[30]);
				let t119 = ne64((*x0)[30], splat64(0i64 as u64));
				x15 = R([vandq_u32(t118[0], t119[0])]);
				let t120: R<1> = R([vcltq_u32(x10[0], t116[0])]);
				let t121: R<1> = R([vorrq_u32(x14[0], x15[0])]);
				let t122: R<1> = R([vmvnq_u32(t121[0])]);
				let t123: R<1> = R([vorrq_u32(t120[0], t122[0])]);
				let t124: R<1> = R([vandq_u32(live[0], t123[0])]);
				if any(&t124) {
					let mut t125 = t124;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t125[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
						let t126 = splat(15u32);
						res = R([vbslq_u32(t125[0], t126[0], res[0])]);
						live = R([vbicq_u32(live[0], t125[0])]);
						t125 = R([vandq_u32(t125[0], live[0])]);
						if any(&t125) {
							let t127 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t125 = R([vandq_u32(t125[0], t127[0])]);
						}
						if !any(&t125) { break; }
					}
				}
				if any(&live) {
					x16 = R([vbslq_u32(live[0], t81[0], x16[0])]);
					let t128 = i93ca9809c8dd5d8c(l, lid0, live, &mut (*x0), x2);
					x17 = R([vbslq_u32(live[0], t128[0], x17[0])]);
					let mut t129 = live;
					loop {
						let t130: R<1> = R([vcneq_u32(x17[0], t0[0])]);
						t129 = R([vandq_u32(t129[0], t130[0])]);
						if !any(&t129) { break; }
						let mut t131 = Z1;
						let t132 = id0b60db9cfba9748(l, lid0, t129, &mut (*x0), x17);
						let t133: R<1> = R([vmvnq_u32(t132[0])]);
						let t134: R<1> = R([vbicq_u32(t129[0], t133[0])]);
						let mut t135: R<1> = t133;
						if any(&t134) {
							let t136 = ib8a2ebe8e18f327a(l, lid0, t134, &mut (*x0), x17);
							let t137 = splat(12u32);
							let t138: R<1> = R([vcneq_u32(t136[0], t137[0])]);
							t135 = R([vbslq_u32(t134[0], t138[0], t135[0])]);
						}
						let t139: R<1> = R([vandq_u32(t129[0], t135[0])]);
						if any(&t139) {
							t131 = R([vorrq_u32(t131[0], t139[0])]);
						}
						let t140: R<1> = R([vbicq_u32(vandq_u32(t129[0], live[0]), t131[0])]);
						if any(&t140) {
							let t141 = splat(2u32);
							let t142: R<1> = R([vcgeq_u32(x16[0], t141[0])]);
							let t143: R<1> = R([vandq_u32(t140[0], t142[0])]);
							if any(&t143) {
								let t144 = i6dfa3545a964a59b(l, lid0, t143, &mut (*x0), x17);
								let t145 = cat_w(lo(x2), Z1);
								i62d8f00039284d42(l, lid0, t143, x1b, x1i, 8u32, (*x0)[22], x8, x11, x12, t144, t145);
							}
							let t146 = x16;
							x16 = R([vsubq_u32(x16[0], t140[0])]);
						}
						let t147: R<1> = R([vandq_u32(t129[0], live[0])]);
						let t148 = i413198ad98a7ba55(l, lid0, t147, &mut (*x0), x2, x17);
						x17 = R([vbslq_u32(t147[0], t148[0], x17[0])]);
					}
					res = R([vbslq_u32(live[0], t0[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `refuse`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b95d107efad8ea8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let t0 = ic79e5f9823173c29(l, lid0, live, a0.wrapping_add(8usize), 0u32, x1);
}

/// `ch_loc_col`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8befe95a94bef25a(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	let t1 = splat(255u32);
	res = R([vandq_u32(t0[0], t1[0])]);
	return res;
}

/// `k0_nodes`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c2e34f872a36041(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(2u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t1 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t0);
	let t2: *const u8 = t1.wrapping_add((x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(6u32))) as u64) as usize) as *const u64).read_unaligned() as usize);
	res = i0d692dfd4793cfb8(l, lid0, splat(u32::MAX), t2, 24u64);
	return res;
}

/// `ic_bits`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c3f977d400ef2df(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: u64) -> u64 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut x6: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	x3 = x1.wrapping_shr(6u64 as u32) as u32;
	x4 = (x1 & 63u64) as u32;
	x5 = (x0.wrapping_add((8u32.wrapping_mul(x3) as u64) as usize) as *const u64).read_unaligned();
	x6 = (x0.wrapping_add((8u32.wrapping_mul(x3).wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
	res = (x5.wrapping_shr((x4 as u64) as u32) | x6.wrapping_shl(1u64 as u32).wrapping_shl((63u32.wrapping_sub(x4) as u64) as u32)) & x2;
	return res;
}

/// `layer_entry`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c672693af5a6bcf(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 80);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 80);
	let t5 = splat(112u32);
	let t6 = i9b1c3f4b861184ea(l, lid0, live, t4, t5, 8u32);
	let t7: R<1> = R([t6[0]]);
	let t8 = t2 + cat_w(t7, Z1);
	res = t8 + splat64(x1.wrapping_mul(120u32) as u64);
	return res;
}

/// `wv_head_col`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8ca464790b92ed8c(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: u32) -> R<2> {
    let a0: *const u8 = (x5.wrapping_add(24usize) as *const *const u8).read_unaligned();
	let mut x11: u32 = 0;
	let mut x10 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x6 as usize as u64);
	let t1 = Z1;
	let t2 = i5eb6b67aede8ef98(l, lid0, live, t0, x7, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x6 as *const u8, t3, 1);
	let t5 = ie87b9e27d1fb4d24(l, lid0, live, x1, t4);
	let t6: R<1> = R([vcneq_u32(t5[0], t1[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	if any(&t7) {
		let t8 = splat64(x4 as usize as u64);
		let t9 = ia5cf6af0419e359e(l, lid0, t7, arg0, x1, t8, x6, x7, x5);
		let t10: R<1>;
		let t11 = bits(&t7);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t12[j], x9);
				t13[j] = t15;
			}
			t10 = core::mem::transmute::<[u32; 16], R<1>>(t13);
		} else {
			let t16 = splat(x9);
			t10 = i76407ef7fb0397e1(l, lid0, t7, x8, t16);
		}
		let t17 = iff4eeb155adfb27f(l, lid0, t7, t9.as_ptr() as *const u8, 0u32, t10);
		res = R(core::array::from_fn(|r| vbslq_u32(t7[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], t7[0])]);
	}
	if any(&live) {
		let t18: R<1>;
		let t19 = bits(&live);
		if t19.count_ones() <= 2 {
			let t20 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
			let mut t21 = [0u32; 16];
			let mut t22 = t19;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x6, t20[j], 1u32);
				t21[j] = t23;
			}
			t18 = core::mem::transmute::<[u32; 16], R<1>>(t21);
		} else {
			let t24 = splat64(x6 as usize as u64);
			let t25 = splat(1u32);
			t18 = i5eb6b67aede8ef98(l, lid0, live, t24, x7, t25);
		}
		let t26 = ix_on(live, t18);
		x10 = ld_u32(x6 as *const u8, t26, 1);
		let t27 = ib8681efe2f9a178c(l, lid0, live, arg0, x2, x10, x3, a0);
		let t28: R<2>;
		let t29 = bits(&live);
		if t29.count_ones() <= 2 {
			let t30 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
			let mut t31 = [0u32; 32];
			let mut t32 = t29;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x2, t30[j]);
				let t34: u64 = t33 as u64;
				t31[j] = t34 as u32;
				t31[16 + j] = (t34 >> 32) as u32;
			}
			t28 = core::mem::transmute::<[u32; 32], R<2>>(t31);
		} else {
			t28 = iad27f547e8f12d89(l, lid0, live, x2, x10);
		}
		let t35: R<1>;
		let t36 = bits(&live);
		if t36.count_ones() <= 2 {
			let t37 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t38 = [0u32; 16];
			let mut t39 = t36;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t37[j], x9);
				t38[j] = t40;
			}
			t35 = core::mem::transmute::<[u32; 16], R<1>>(t38);
		} else {
			let t41 = splat(x9);
			t35 = i76407ef7fb0397e1(l, lid0, live, x8, t41);
		}
		let t42: R<2>;
		let t43 = bits(&live);
		if t43.count_ones() <= 2 {
			let t44 = core::mem::transmute::<R<2>, [u32; 32]>(t28);
			let t45 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
			let t46 = core::mem::transmute::<R<1>, [u32; 16]>(t35);
			let mut t47 = [0u32; 32];
			let mut t48 = t43;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				let t49: *const u8 = ((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
				let t50 = ibaafe476a4bf32eb(l, lid0, splat(u32::MAX), x1, t49, ((t44[16 + j] as u64) << 32 | t44[j] as u64) as i64, x6, t45[j], t46[j]);
				t47[j] = vgetq_lane_u32::<0>(t50[0]);
				t47[16 + j] = vgetq_lane_u32::<0>(t50[1]);
			}
			t42 = core::mem::transmute::<[u32; 32], R<2>>(t47);
		} else {
			let t51 = iota(0u32);
			let t52: R<1> = R([vmulq_u32(t51[0], vdupq_n_u32(176))]);
			let t53: R<1> = R([vmulhiq_u32(t51[0], vdupq_n_u32(176))]);
			let t54 = cat_w(lo(t52), lo(t53));
			let t55 = splat64((t27.as_ptr() as *const u8) as usize as u64) + t54;
			let t56 = cat_w(lo(t55), hi(t55));
			t42 = i8d1cf91cf35ce19f(l, lid0, live, x1, t56, t28, x6, x7, t35);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t42[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `house_hash_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8cb10c5fd6dfe133(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x15 = [[0u8; 32]; 16];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x17: u32 = 0;
	let mut x18: *const u8 = core::ptr::null();
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let [mut x13, mut x14, mut x16] = [Z1; 3];
	let mut x12 = Z2;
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
		x11 = id6cb6480bc2e3961(l, lid0, live, arg1, arg0, arg2);
		let t11 = idb16c44b2d552bb4(l, lid0, live, x11);
		let t12 = splat(t11);
		let t13: R<1> = R([vcgeq_u32(t0[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		{
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		if any(&live) {
			let t15 = splat64(x11 as usize as u64);
			let t16 = Z1;
			let t17 = ida10d64194e4ab8c(l, lid0, live, t15, t0, t16);
			let t18: R<1> = R([t17[0]]);
			let t19 = splat64(arg0 as usize as u64);
			x12 = i24e21c856eda1733(l, lid0, live, t19, t18);
			let t20 = addrs_w(x12, live);
			let t21 = splat64(x11 as usize as u64);
			let t22 = splat(1u32);
			let t23 = ida10d64194e4ab8c(l, lid0, live, t21, t0, t22);
			x13 = R([t23[0]]);
			let t24 = splat64(x11 as usize as u64);
			let t25 = splat(2u32);
			let t26 = ida10d64194e4ab8c(l, lid0, live, t24, t0, t25);
			x14 = R([t26[0]]);
			let t27 = core::mem::transmute::<R<1>, [u32; 16]>(live);
			for j in 0..16 { if t27[j] != 0 { core::ptr::write_bytes(((x15.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *mut u8, 0, 32); } }
			let t28 = splat(1779033703u32);
			let t29 = iota(0u32);
			let t30 = words1(t29);
			stj_u32(live, t28, |j| ((x15.as_mut_ptr() as *const u8) as *mut u8).add(t30[j] as usize * 32));
			let t31 = splat(3144134277u32);
			let t32 = words1(t29);
			stj_u32(live, t31, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t32[j] as usize * 32));
			let t33 = splat(1013904242u32);
			let t34 = words1(t29);
			stj_u32(live, t33, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t34[j] as usize * 32));
			let t35 = splat(2773480762u32);
			let t36 = words1(t29);
			stj_u32(live, t35, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t36[j] as usize * 32));
			let t37 = splat(1359893119u32);
			let t38 = words1(t29);
			stj_u32(live, t37, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t38[j] as usize * 32));
			let t39 = splat(2600822924u32);
			let t40 = words1(t29);
			stj_u32(live, t39, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u8).add(t40[j] as usize * 32));
			let t41 = splat(528734635u32);
			let t42 = words1(t29);
			stj_u32(live, t41, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t42[j] as usize * 32));
			let t43 = splat(1541459225u32);
			let t44 = words1(t29);
			stj_u32(live, t43, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u8).add(t44[j] as usize * 32));
			let t45 = splat(9u32);
			let t46: R<1> = R([vaddq_u32(x14[0], t45[0])]);
			let t47 = splat(63u32);
			let t48: R<1> = R([vaddq_u32(t46[0], t47[0])]);
			x16 = R([vshlq_u32(t48[0], vdupq_n_s32(-6))]);
			x17 = 0u32;
			let mut t49 = live;
			loop {
				let t50 = splat(x17);
				let t51: R<1> = R([vcltq_u32(t50[0], x16[0])]);
				t49 = R([vandq_u32(t49[0], t51[0])]);
				if !any(&t49) { break; }
				let t52 = bits(&t49);
				if t52.count_ones() <= 2 {
					let t53 = core::mem::transmute::<R<2>, [u32; 32]>(x12);
					let t54 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
					let t55 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
					let mut t56 = t52;
					while t56 != 0 {
						let j = t56.trailing_zeros() as usize;
						t56 &= t56 - 1;
						let t57: *const u8 = ((x15.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						if797aa93273647d8(l, lid0, t57, ((t53[16 + j] as u64) << 32 | t53[j] as u64) as usize as *const u8, t54[j], t55[j], x17);
					}
				} else {
					ieac529df256aa0ed(l, lid0, t49, x15.as_mut_ptr() as *const u8, 0u32, x12, x13, x14, x17);
				}
				let t58: R<1> = R([vandq_u32(t49[0], live[0])]);
				let t59 = x17;
				x17 = x17.wrapping_add(1u32);
			}
			x18 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x19 = 0u32;
			loop {
				if !(x19 < 8u32) { break; }
				x20 = 0u32;
				loop {
					if !(x20 < 4u32) { break; }
					let t60 = ix_on(live, t29);
					let t61 = ld_u32((x15.as_mut_ptr() as *const u8).wrapping_add((x19 as u64).wrapping_mul(4u64) as usize) as *const u8, t60, 32);
					let t62: R<1> = R([vshlq_u32(t61[0], vnegq_s32(vdupq_n_s32((24u32.wrapping_sub(8u32.wrapping_mul(x20)) & 31) as i32)))]);
					let t63: R<1> = R([vandq_u32(t62[0], vdupq_n_u32(255))]);
					let t64: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(4u32.wrapping_mul(x19)).wrapping_add(x20)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(40u32))]);
					let t65 = words1(t64);
					stj_u8(live, t63, |j| (x18 as *mut u8).add(t65[j] as usize * 1));
					let t66 = x20;
					x20 = x20.wrapping_add(1u32);
				}
				let t67 = x19;
				x19 = x19.wrapping_add(1u32);
			}
		}
	}
}


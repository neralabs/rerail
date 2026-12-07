//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_xprobe`.
pub(super) unsafe fn i49b36e43b46d1f24(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>) -> [[u8; 208]; 8] {
	let mut x11 = [[0u8; 208]; 8];
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x10] = [Z2; 4];
	let [mut x7, mut x8] = [Z4; 2];
	let mut live = k;
	let mut res: [[u8; 208]; 8] = [[0u8; 208]; 8];
	if !any(&live) { return res; }
	let t0 = Z2;
	x4 = t0;
	x5 = t0;
	x6 = t0;
	let t1 = splat64(0i64 as u64);
	x7 = t1;
	x8 = t1;
	x9 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = iota(x0i);
		let t4 = ix_on(t2, t3);
		let t5 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t4, 144);
		let t6: R<2>;
		let t7 = bits(&t2);
		if t7.count_ones() <= 2 {
			let t8 = words4(t5);
			let t9 = words2(x1);
			let mut t10 = [0u32; 8];
			let mut t11 = t7;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j]);
				t10[j] = t12;
			}
			t6 = regs2(t10);
		} else {
			t6 = icbe997ebadc373c4(l, lid0, t2, t5, x1);
		}
		let t13 = splat(x9);
		let t14 = clt_r(t13, t6);
		let t15 = splat(2u32);
		let t16 = clt_r(x4, t15);
		let t17 = t14 & t16;
		t2 = t2 & t17;
		if !any(&t2) { break; }
		let mut t18 = Z2;
		let t19 = ix_on(t2, t3);
		let t20 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t19, 144);
		let t21: R<2>;
		let t22 = bits(&t2);
		if t22.count_ones() <= 2 {
			let t23 = words4(t20);
			let t24 = words2(x2);
			let mut t25 = [0u32; 8];
			let mut t26 = t22;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = ia512dc333bf3c837(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j], x9);
				t25[j] = t27;
			}
			t21 = regs2(t25);
		} else {
			let t28 = splat(x9);
			t21 = i193d88961943e24a(l, lid0, t2, t20, x2, t28);
		}
		x10 = t21;
		let t29 = splat(4294967295u32);
		let t30 = ceq_r(x10, t29);
		let t31 = t2 & !t30;
		let mut t32: R<2> = t30;
		if any(&t31) {
			let t33: R<2>;
			let t34 = bits(&t31);
			if t34.count_ones() <= 2 {
				let t35 = words2(x1);
				let mut t36 = [0u32; 8];
				let mut t37 = t34;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38 = i7c395f9954614df1(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t35[j], x9);
					t36[j] = vgetq_lane_u32::<0>(t38[0]);
				}
				t33 = regs2(t36);
			} else {
				let t39 = splat(x9);
				t33 = i2a6e4b0d30a15954(l, lid0, t31, x0b, x0i, x1, t39);
			}
			let t40 = !t33;
			t32 = bsl_r(t31, t40, t32);
		}
		let t41 = t2 & t32;
		if any(&t41) {
			t18 = t18 | t41;
		}
		let t42: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t2[r], live[r]), t18[r])));
		if any(&t42) {
			let t43 = ceq_r(x4, t0);
			let t44 = t42 & t43;
			if any(&t44) {
				x5 = bsl_r(t44, x10, x5);
				let t45 = splat(x9);
				let t46 = ic90b92861c665381(l, lid0, t44, x0b, x0i, x1, t45);
				x7 = bsl_w(t44, t46, x7);
			}
			let t47 = t42 & !t43;
			if any(&t47) {
				x6 = bsl_r(t47, x10, x6);
				let t48 = splat(x9);
				let t49 = ic90b92861c665381(l, lid0, t47, x0b, x0i, x1, t48);
				x8 = bsl_w(t47, t49, x8);
			}
			let t50 = x4;
			x4 = x4 - t42;
		}
		let t51 = t2 & live;
		let t52 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t53 = iota(x0i);
	let t54 = ix_on(live, t53);
	let t55 = ld_u64(x0b as *const u8, t54, 144);
	let t56 = i4adc73ec7020fc0b(l, lid0, live, t55, x3);
	let t57 = words2(live);
	for j in 0..8 { if t57[j] != 0 { core::ptr::copy(((t56.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x11.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	let t58 = iota(0u32);
	let t59 = words2(t58);
	stj_u32(live, x4, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t59[j] as usize * 208));
	let t60: R<2> = lo(x6);
	let t61 = shl64(cat_w(t60, Z2), 4u64 as u32);
	let t62: R<2> = lo(x5);
	let t63 = cat_w(t62, Z2) | t61;
	let t64 = words2(t58);
	stj_u64(live, t63, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t64[j] as usize * 208));
	let t65 = words2(t58);
	stj_u64(live, x7, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t65[j] as usize * 208));
	let t66 = words2(t58);
	stj_u64(live, x8, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t66[j] as usize * 208));
	for j in 0..8 { { res[j] = (((x11.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *const [u8; 208]).read_unaligned(); } }
	return res;
}

/// `chains_finish_inner`.
pub(super) unsafe fn i49faf0ec886fcda0(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x37: bool = false;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x46: u32 = 0;
	let mut x47: u32 = 0;
	let mut x48: u32 = 0;
	let mut x49: bool = false;
	let mut x50: u32 = 0;
	let mut x51: u32 = 0;
	let mut x52: u32 = 0;
	let mut x53: u32 = 0;
	let mut x54: u32 = 0;
	let mut x55: u32 = 0;
	let mut x56: u32 = 0;
	let mut x57: u32 = 0;
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let mut x60: u32 = 0;
	let mut x61: u32 = 0;
	let mut x62: u32 = 0;
	let mut x63: u32 = 0;
	let mut x64: u32 = 0;
	let mut x65: u32 = 0;
	let mut x66: u32 = 0;
	let mut x67: u32 = 0;
	let mut x68: u32 = 0;
	let mut x69: u32 = 0;
	let mut x70: u32 = 0;
	let mut x71: u32 = 0;
	let mut x72: u32 = 0;
	let mut x73: u32 = 0;
	let mut x74: u32 = 0;
	let mut x75: u32 = 0;
	let mut x76: u32 = 0;
	let mut x79: bool = false;
	let mut x80: u32 = 0;
	let mut x81: u32 = 0;
	let mut x82: u32 = 0;
	let mut x83: u32 = 0;
	let mut x84: u32 = 0;
	let mut x85: u32 = 0;
	let mut x86: u32 = 0;
	let mut x87: u32 = 0;
	let mut x88: u32 = 0;
	let mut x11_8: u32 = 0;
	let [mut x18, mut x22, mut x77, mut x78] = [Z2; 4];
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
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		let t11 = i75f67c85c0cc976a(l, lid0, live, arg0, arg2);
		x11_8 = (t11.as_ptr().wrapping_add(8) as *const u32).read_unaligned();
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i96dd00cb5a01aa24(l, lid0, live, arg0, arg2);
		x14 = (x12.wrapping_add(520usize) as *const u32).read_unaligned();
		x15 = (x12.wrapping_add(536usize) as *const u32).read_unaligned();
		x16 = 0u32;
		x17 = 0u32;
		x18 = Z2;
		x19 = 0u32;
		x20 = 0u32;
		x21 = 0u32;
		x22 = splat(0i32 as u32);
		x23 = 0u32;
		x24 = 0u32;
		x25 = 0u32;
		x26 = 0u32;
		x27 = 0u32;
		x28 = 0u32;
		x29 = 0u32;
		x30 = 0u32;
		x31 = 0u32;
		x32 = 0u32;
		x33 = 0u32;
		loop {
			if !(x33 < x13) { break; }
			x34 = 2560u32.wrapping_add(24u32.wrapping_mul(x33));
			x35 = (x12.wrapping_add((x34 as u64) as usize) as *const u32).read_unaligned();
			x36 = (x12.wrapping_add((x34.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			x37 = 0i32 != 0;
			let mut t12: bool = (x12.wrapping_add((x34.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() == 0u32;
			if t12 {
				t12 = x36 > 0u32;
			}
			if t12 {
				x38 = (x12.wrapping_add((x14.wrapping_add(4u32.wrapping_mul(x35)) as u64) as usize) as *const u32).read_unaligned();
				let mut t13: bool = (x12.wrapping_add((x38.wrapping_add(20u32) as u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t13 {
					t13 = i188f16e2bc4f3c5b(l, lid0, live, x12, x38);
				}
				x37 = t13;
			}
			let t14: u32;
			if x37 {
				t14 = 1u32;
			} else {
				t14 = 0u32;
			}
			(x12.wrapping_add((x34.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t14);
			let t15 = x33;
			x33 = x33.wrapping_add(1u32);
		}
		x39 = 0u32;
		loop {
			if !(x39 < x13) { break; }
			x40 = 2560u32.wrapping_add(24u32.wrapping_mul(x39));
			let mut t16: bool = ((x12.wrapping_add((x40.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() & 1u32) != 0u32;
			if t16 {
				t16 = i4eb1e41acf9875fa(l, lid0, live, x12, x13, x14, x39);
			}
			if t16 {
				(x12.wrapping_add((x40.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned((x12.wrapping_add((x40.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() | 2u32);
			}
			let t17 = x39;
			x39 = x39.wrapping_add(1u32);
		}
		x41 = 0u32;
		loop {
			if !(x41 < x13) { break; }
			x42 = 2560u32.wrapping_add(24u32.wrapping_mul(x41));
			let t18 = i43c2095acf818910(l, lid0, live, x12, x41);
			let mut t19: bool = t18;
			if t19 {
				t19 = ic9a451e628fcad12(l, lid0, live, x12, x13, x14, x41);
			}
			if t19 {
				(x12.wrapping_add((x42.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned((x12.wrapping_add((x42.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() | 8u32);
			}
			let t20 = i43c2095acf818910(l, lid0, live, x12, x41);
			let mut t21 = splat(if t20 { u32::MAX } else { 0 });
			if (t20) {
				t21 = ia73e0e1b02ee0e38(l, lid0, live, x12, x13, x14, x41);
			}
			let t22 = t21 & live;
			if any(&t22) {
				(x12.wrapping_add((x42.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned((x12.wrapping_add((x42.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() | 16u32);
			}
			let t23 = x41;
			x41 = x41.wrapping_add(1u32);
		}
		x43 = 0u32;
		loop {
			if !(x43 < x13) { break; }
			x44 = 2560u32.wrapping_add(24u32.wrapping_mul(x43));
			if (((((x12.wrapping_add((((x44).wrapping_add(8u32)) as u64) as usize) as *const u32).read_unaligned()) & (8u32))) != (0u32)) {
				(x12.wrapping_add((x44.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(9u32);
			} else {
				if (((((x12.wrapping_add((((x44).wrapping_add(8u32)) as u64) as usize) as *const u32).read_unaligned()) & (16u32))) != (0u32)) {
					(x12.wrapping_add((x44.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(12u32);
				}
			}
			let t24 = x43;
			x43 = x43.wrapping_add(1u32);
		}
		x45 = 0u32;
		't25: loop {
			if !(x45 < x13) { break; }
			't26: {
				x46 = 2560u32.wrapping_add(24u32.wrapping_mul(x45));
				x47 = (x12.wrapping_add((x46 as u64) as usize) as *const u32).read_unaligned();
				x48 = (x12.wrapping_add((x46.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
				if (((x12.wrapping_add((((x46).wrapping_add(12u32)) as u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
					break 't26;
				}
				x49 = i66ef5801d7cb51ee(l, lid0, live, x12, x13, x14, x45);
				x50 = 0u32;
				't27: loop {
					if !(x50 < x48) { break; }
					't28: {
						x51 = (x12.wrapping_add((x14.wrapping_add(4u32.wrapping_mul(x47.wrapping_add(x50))) as u64) as usize) as *const u32).read_unaligned();
						x52 = i822e866d542a8541(l, lid0, live, x12, x51);
						let mut t29: bool = x49;
						if t29 {
							t29 = x52 == 3u32;
						}
						if t29 {
							break 't28;
						}
						if ((x52) == (0u32)) {
							let t30 = x23;
							x23 = x23.wrapping_add(1u32);
						} else {
							if ((x52) == (1u32)) {
								let t31 = x24;
								x24 = x24.wrapping_add(1u32);
							} else {
								if ((x52) == (2u32)) {
									let t32 = x25;
									x25 = x25.wrapping_add(1u32);
								} else {
									if ((x52) == (3u32)) {
										let t33 = x26;
										x26 = x26.wrapping_add(1u32);
									} else {
										if ((x52) == (4u32)) {
											let t34 = x27;
											x27 = x27.wrapping_add(1u32);
										} else {
											if ((x52) == (5u32)) {
												let t35 = x28;
												x28 = x28.wrapping_add(1u32);
											} else {
												if ((x52) == (6u32)) {
													let t36 = x29;
													x29 = x29.wrapping_add(1u32);
												} else {
													if ((x52) == (7u32)) {
														let t37 = x30;
														x30 = x30.wrapping_add(1u32);
													} else {
														let t38 = x31;
														x31 = x31.wrapping_add(1u32);
													}
												}
											}
										}
									}
								}
							}
						}
						let mut t39: bool = x52 == 2u32;
						if t39 {
							t39 = i0bba4ab3e82b0ac5(l, lid0, live, x12, x13, x14, x51);
						}
						if t39 {
							let t40 = x32;
							x32 = x32.wrapping_add(1u32);
						}
					}
					let t41 = x50;
					x50 = x50.wrapping_add(1u32);
				}
			}
			let t42 = x45;
			x45 = x45.wrapping_add(1u32);
		}
		x53 = x15;
		x54 = x53.wrapping_add(4u32.wrapping_mul(x23));
		x55 = x54.wrapping_add(4u32.wrapping_mul(x24));
		x56 = x55.wrapping_add(4u32.wrapping_mul(x25));
		x57 = x56.wrapping_add(4u32.wrapping_mul(x26));
		x58 = x57.wrapping_add(4u32.wrapping_mul(x27));
		x59 = x58.wrapping_add(4u32.wrapping_mul(x28));
		x60 = x59.wrapping_add(4u32.wrapping_mul(x29));
		x61 = x60.wrapping_add(4u32.wrapping_mul(x30));
		x62 = 0u32;
		x63 = 0u32;
		x64 = x32;
		x65 = 0u32;
		x66 = 0u32;
		x67 = 0u32;
		x68 = 0u32;
		x69 = 0u32;
		x70 = 0u32;
		x71 = 0u32;
		x72 = 0u32;
		't43: loop {
			if !(x72 < x13) { break; }
			't44: {
				x73 = 2560u32.wrapping_add(24u32.wrapping_mul(x72));
				x74 = (x12.wrapping_add((x73 as u64) as usize) as *const u32).read_unaligned();
				x75 = (x12.wrapping_add((x73.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
				x76 = (x12.wrapping_add((x73.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
				if ((x76) != (0u32)) {
					let t45 = x16;
					x16 = x16.wrapping_add(1u32);
					let t46 = idf479d7f8e343e6f(l, lid0, live, arg0, x11_8, x72, 0u32);
					x77 = lo(t46);
					let t47 = idf479d7f8e343e6f(l, lid0, live, arg0, x11_8, x72, 1u32);
					x78 = lo(t47);
					let t48: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x77[r]), vreinterpretq_s32_u32(x22[r]))));
					let t49: R<2> = R(core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if x17 == 0u32 { u32::MAX } else { 0 }), t48[r])));
					let t50 = ceq_r(x77, x22);
					let t51 = clt_r(x78, x18);
					let t52 = t50 & t51;
					let t53 = t49 | t52;
					let t54 = t53 & live;
					if any(&t54) {
						x22 = x77;
						x18 = x78;
						x17 = x76;
					}
					break 't44;
				}
				x79 = i66ef5801d7cb51ee(l, lid0, live, x12, x13, x14, x72);
				x80 = 0u32;
				't55: loop {
					if !(x80 < x75) { break; }
					't56: {
						x81 = (x12.wrapping_add((x14.wrapping_add(4u32.wrapping_mul(x74.wrapping_add(x80))) as u64) as usize) as *const u32).read_unaligned();
						x82 = (x12.wrapping_add((x81.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
						x83 = x81.wrapping_add(48u32);
						x84 = i822e866d542a8541(l, lid0, live, x12, x81);
						let mut t57: bool = x79;
						if t57 {
							t57 = x84 == 3u32;
						}
						if t57 {
							break 't56;
						}
						x85 = (x12.wrapping_add((x81.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
						x86 = 4294967295u32;
						x87 = 0u32;
						loop {
							let mut t58: bool = x87 < 8u32;
							if t58 {
								t58 = x86 == 4294967295u32;
							}
							if !t58 { break; }
							let mut t59: bool = x85 != 0u32;
							if t59 {
								t59 = (x12.wrapping_add((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(x87))) as u64) as usize) as *const u32).read_unaligned() == x85;
							}
							if t59 {
								x86 = x87;
							}
							let t60 = x87;
							x87 = x87.wrapping_add(1u32);
						}
						(x12.wrapping_add((x81.wrapping_add(44u32) as u64) as usize) as *mut u32).write_unaligned(x86);
						let mut t61: bool = x86 == 4294967295u32;
						if t61 {
							t61 = x84 == 0u32;
						}
						if t61 {
							let t62 = x20;
							x20 = x20.wrapping_add(1u32);
						}
						if (((x12.wrapping_add((((x81).wrapping_add(28u32)) as u64) as usize) as *const u32).read_unaligned()) > (x19)) {
							x19 = (x12.wrapping_add((x81.wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned();
						}
						let t63 = iecadff7adeef9ac8(l, lid0, live, x12, x81);
						x21 = x21.wrapping_add(t63);
						if ((x84) == (0u32)) {
							let t64 = x62;
							x62 = x62.wrapping_add(1u32);
							(x12.wrapping_add((x53.wrapping_add(4u32.wrapping_mul(t64)) as u64) as usize) as *mut u32).write_unaligned(x74.wrapping_add(x80));
						} else {
							if ((x84) == (1u32)) {
								let t65 = x63;
								x63 = x63.wrapping_add(1u32);
								(x12.wrapping_add((x54.wrapping_add(4u32.wrapping_mul(t65)) as u64) as usize) as *mut u32).write_unaligned(x74.wrapping_add(x80));
							} else {
								let mut t66: bool = x84 == 2u32;
								if t66 {
									t66 = i0bba4ab3e82b0ac5(l, lid0, live, x12, x13, x14, x81);
								}
								if t66 {
									let t67 = x71;
									x71 = x71.wrapping_add(1u32);
									(x12.wrapping_add((x55.wrapping_add(4u32.wrapping_mul(t67)) as u64) as usize) as *mut u32).write_unaligned(x74.wrapping_add(x80));
								} else {
									if ((x84) == (2u32)) {
										let t68 = x64;
										x64 = x64.wrapping_add(1u32);
										(x12.wrapping_add((x55.wrapping_add(4u32.wrapping_mul(t68)) as u64) as usize) as *mut u32).write_unaligned(x74.wrapping_add(x80));
									} else {
										if ((x84) == (3u32)) {
											let t69 = x65;
											x65 = x65.wrapping_add(1u32);
											(x12.wrapping_add((x56.wrapping_add(4u32.wrapping_mul(t69)) as u64) as usize) as *mut u32).write_unaligned(x74.wrapping_add(x80));
										} else {
											if ((x84) == (4u32)) {
												let t70 = x66;
												x66 = x66.wrapping_add(1u32);
												(x12.wrapping_add((x57.wrapping_add(4u32.wrapping_mul(t70)) as u64) as usize) as *mut u32).write_unaligned(x74.wrapping_add(x80));
											} else {
												if ((x84) == (5u32)) {
													let t71 = x67;
													x67 = x67.wrapping_add(1u32);
													(x12.wrapping_add((x58.wrapping_add(4u32.wrapping_mul(t71)) as u64) as usize) as *mut u32).write_unaligned(x74.wrapping_add(x80));
												} else {
													if ((x84) == (6u32)) {
														let t72 = x68;
														x68 = x68.wrapping_add(1u32);
														(x12.wrapping_add((x59.wrapping_add(4u32.wrapping_mul(t72)) as u64) as usize) as *mut u32).write_unaligned(x74.wrapping_add(x80));
													} else {
														if ((x84) == (7u32)) {
															let t73 = x69;
															x69 = x69.wrapping_add(1u32);
															(x12.wrapping_add((x60.wrapping_add(4u32.wrapping_mul(t73)) as u64) as usize) as *mut u32).write_unaligned(x74.wrapping_add(x80));
														} else {
															let t74 = x70;
															x70 = x70.wrapping_add(1u32);
															(x12.wrapping_add((x61.wrapping_add(4u32.wrapping_mul(t74)) as u64) as usize) as *mut u32).write_unaligned(x74.wrapping_add(x80));
														}
													}
												}
											}
										}
									}
								}
							}
						}
						x88 = 0u32;
						loop {
							if !(x88 < x82) { break; }
							x83 = x83.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x12.wrapping_add((x83.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
							let t75 = x88;
							x88 = x88.wrapping_add(1u32);
						}
						let mut t76: bool = x84 < 4u32;
						if t76 {
							t76 = x79;
						}
						let mut t77: bool = t76;
						if !t77 {
							let mut t78: bool = x84 >= 4u32;
							if t78 {
								t78 = ifcec8203f9b66e13(l, lid0, live, x12, x81);
							}
							t77 = t78;
						}
						if t77 {
							(x12.wrapping_add((x83.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned((x12.wrapping_add((x83.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() | 16777216u32);
						}
					}
					let t79 = x80;
					x80 = x80.wrapping_add(1u32);
				}
			}
			let t80 = x72;
			x72 = x72.wrapping_add(1u32);
		}
		let t81 = i76db0178215a612e(l, lid0, live, x12, x13);
		(x12.wrapping_add(508usize) as *mut u32).write_unaligned(t81);
		(x12.wrapping_add(492usize) as *mut u32).write_unaligned(x16);
		(x12.wrapping_add(528usize) as *mut u32).write_unaligned(x19);
		(x12.wrapping_add(532usize) as *mut u32).write_unaligned(x23);
		(x12.wrapping_add(536usize) as *mut u32).write_unaligned(x53);
		(x12.wrapping_add(544usize) as *mut u32).write_unaligned(x24);
		(x12.wrapping_add(548usize) as *mut u32).write_unaligned(x54);
		(x12.wrapping_add(552usize) as *mut u32).write_unaligned(x25);
		(x12.wrapping_add(556usize) as *mut u32).write_unaligned(x55);
		(x12.wrapping_add(560usize) as *mut u32).write_unaligned(x26);
		(x12.wrapping_add(564usize) as *mut u32).write_unaligned(x56);
		(x12.wrapping_add(540usize) as *mut u32).write_unaligned(x20);
		(x12.wrapping_add(568usize) as *mut u32).write_unaligned(x32);
		(x12.wrapping_add(572usize) as *mut u32).write_unaligned(x21);
		(x12.wrapping_add(576usize) as *mut u32).write_unaligned(x27.wrapping_add(x28));
		(x12.wrapping_add(580usize) as *mut u32).write_unaligned(x57);
		(x12.wrapping_add(592usize) as *mut u32).write_unaligned(x29.wrapping_add(x30));
		(x12.wrapping_add(596usize) as *mut u32).write_unaligned(x59);
		(x12.wrapping_add(600usize) as *mut u32).write_unaligned(x31);
		(x12.wrapping_add(604usize) as *mut u32).write_unaligned(x61);
		if ((x17) != (0u32)) {
			(x12.wrapping_add(496usize) as *mut u32).write_unaligned(x17);
			let t82 = bits(&live);
			if t82 != 0 {
			    let j = 31 - t82.leading_zeros() as usize;
			    (x12.wrapping_add(500usize) as *mut u32).write_unaligned(words2(x22)[j]);
			}
			let t83 = bits(&live);
			if t83 != 0 {
			    let j = 31 - t83.leading_zeros() as usize;
			    (x12.wrapping_add(504usize) as *mut u32).write_unaligned(words2(x18)[j]);
			}
		}
		(arg5.wrapping_add(103u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x12.wrapping_add(524usize) as *const u32).read_unaligned().wrapping_sub(320u32));
		if ((x16) != (0u32)) {
			(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | x17);
		}
	}
}

/// `ch_pv_binds`.
pub(super) unsafe fn i49fdfc9867b6cda0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2b: *const u8, x2i: u32, x3: R<2>, x4: R<4>) -> R<2> {
	let mut x5: u32 = 0;
	let mut x6 = Z2;
	let mut x7 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4294967294u32);
	let t1 = cne_r(x3, t0);
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4 = i354a9262a04b9cdc(l, lid0, t2, x0, x1, x2b, x2i, x3);
		let t5 = splat(4294967295u32);
		let t6 = ceq_r(t4, t5);
		t3 = bsl_r(t2, t6, t3);
	}
	let t7 = live & t3;
	if any(&t7) {
		let t8 = iota(x2i);
		let t9 = ix_on(t7, t8);
		let t10 = ld_u64(x2b as *const u8, t9, 56);
		let t11 = ix_on(t7, t8);
		let t12 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t11, 56);
		let t13 = i6f846ffac2ebf84d(l, lid0, t7, x0, x1, t10, t12, x3, x4);
		res = bsl_r(t7, t13, res);
		live = live & !t7;
	}
	if any(&live) {
		x5 = 0u32;
		x6 = i053c765ec208b1a6(l, lid0, live, x0, x1, x2b, x2i, x3);
		let mut t14 = live;
		loop {
			let t15 = splat(x5);
			let t16 = clt_r(t15, x6);
			t14 = t14 & t16;
			if !any(&t14) { break; }
			let t17 = splat(x5);
			let t18 = ia0d608ccc4a8c636(l, lid0, t14, x0, x1, x2b, x2i, x3, t17, &mut x7);
			let t19 = splat(1u32);
			let t20 = ceq_r(t18, t19);
			let t21 = eq64(x7, x4);
			let t22 = t20 & t21;
			let t23 = t14 & t22;
			{
				let t24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t23, t24, res);
				live = live & !t23;
			}
			let t25 = t14 & live;
			let t26 = x5;
			x5 = x5.wrapping_add(1u32);
			t14 = t14 & live;
		}
		if any(&live) {
			let t27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t27, res);
			live = live & !live;
		}
	}
	res
}

/// `sk_add`.
pub(super) unsafe fn i4a2554bc7fe884ec(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: u64) {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let [mut x4, mut x5, mut x7] = [Z2; 3];
	let mut x3 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	if ((x2) == (0u64)) {
		return;
	}
	x3 = ia759442367c80db3(l, lid0, live, x1);
	x4 = id3920262b53e903a(l, lid0, live, x3);
	x5 = i43d0fbee369d1fce(l, lid0, live, x3);
	let t0 = ix_on(live, x4);
	let t1 = ld_u8(x0.wrapping_add(80usize) as *const u8, t0, 1);
	let t2 = cgt_r(x5, t1);
	let t3 = live & t2;
	{
		let t4: R<2> = R(core::array::from_fn(|r| vandq_u32(x5[r], vdupq_n_u32(255))));
		let t5 = words2(x4);
		stj_u8(t3, t4, |j| (x0.wrapping_add(80usize) as *mut u8).add(t5[j] as usize * 1));
	}
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (3u64)) {
		let t6 = ib0878767ac240d2f(l, lid0, live, x4, x5);
		let t7 = ix_on(live, t6);
		let t8 = x0.wrapping_add(51536usize) as *const u32;
		let mut t9 = Z2;
		let t10 = words2(t7);
		t9 = ldj_u32(|j| t8.add(t10[j] as usize) as *const u8);
		let t11 = splat(x2 as u32);
		let t12 = t9 + t11;
		let t13 = words2(t6);
		stj_u32(live, t12, |j| (x0.wrapping_add(51536usize) as *mut u32).add(t13[j] as usize) as *mut u8);
	}
	i1893de426340f050(l, lid0, live, x0, x3, x2 as i64);
	(x0 as *mut u64).write_unaligned((x0 as *const u64).read_unaligned().wrapping_add(x2));
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (2u64)) {
		let t14 = i7d46a77c76a00f34(l, lid0, live, x0, x1, x2);
		let t15 = live & t14;
		{
			live = live & !t15;
		}
		if any(&live) {
			i7d8b1704d682291d(l, lid0, live, x0);
			x6 = 0u32;
			loop {
				if !((x6 as u64) < (x0.wrapping_add(48usize) as *const u64).read_unaligned()) { break; }
				let mut t16: bool = (x0.wrapping_add(18768usize).wrapping_add((x6 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
				if t16 {
					t16 = (x0.wrapping_add(18768usize).wrapping_add((x6 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() > 0i64;
				}
				if t16 {
					let t17: i64 = (x0.wrapping_add(18768usize).wrapping_add((x6 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t18: u64 = (x0.wrapping_add(18768usize).wrapping_add((x6 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					ibbc77d3b7a0c1334(l, lid0, live, x0, t17, t18);
				}
				let t19 = x6;
				x6 = x6.wrapping_add(1u32);
			}
			ia05117e733b86a7c(l, lid0, live, x0, x1, x2);
			i994006b7f41d1245(l, lid0, live, x0);
		}
	} else {
		if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (1u64)) {
			let t20 = i2aa2da3c20e2ba1b(l, lid0, live, x0, x1, x2);
			let t21 = live & t20;
			{
				live = live & !t21;
			}
			if any(&live) {
				let t22 = ica40f2af5d38ade3(l, lid0, live, x1);
				let t23 = splat(if (x0.wrapping_add(32usize) as *const u64).read_unaligned() < 1024u64 { u32::MAX } else { 0 });
				x7 = t22 & t23;
				let t24 = live & x7;
				{
					let t25 = bits(&t24);
					if t25.count_ones() <= 2 {
						let mut t26 = t25;
						while t26 != 0 {
							let j = t26.trailing_zeros() as usize;
							t26 &= t26 - 1;
							id84be3b65dfadb76(l, lid0, splat(u32::MAX), x0);
						}
					} else {
						id84be3b65dfadb76(l, lid0, t24, x0);
					}
				}
				let t27 = live & !x7;
				{
					let t28 = bits(&t27);
					if t28.count_ones() <= 2 {
						let mut t29 = t28;
						while t29 != 0 {
							let j = t29.trailing_zeros() as usize;
							t29 &= t29 - 1;
							i7d8b1704d682291d(l, lid0, splat(u32::MAX), x0);
						}
					} else {
						i7d8b1704d682291d(l, lid0, t27, x0);
					}
				}
				x8 = 0u32;
				't30: loop {
					if !(x8 < 4096u32) { break; }
					't31: {
						x9 = (x0.wrapping_add(2384usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64;
						if ((x9) == (0u64)) {
							break 't31;
						}
						let t32 = live & x7;
						{
							let t33 = bits(&t32);
							if t33.count_ones() <= 2 {
								let mut t34 = t33;
								while t34 != 0 {
									let j = t34.trailing_zeros() as usize;
									t34 &= t34 - 1;
									i86f4914f715e4109(l, lid0, splat(u32::MAX), x0, (x0.wrapping_add(24usize) as *const i64).read_unaligned().wrapping_add(x8 as i64), x9);
								}
							} else {
								i86f4914f715e4109(l, lid0, t32, x0, (x0.wrapping_add(24usize) as *const i64).read_unaligned().wrapping_add(x8 as i64), x9);
							}
						}
						let t35 = live & !x7;
						{
							let t36 = bits(&t35);
							if t36.count_ones() <= 2 {
								let mut t37 = t36;
								while t37 != 0 {
									let j = t37.trailing_zeros() as usize;
									t37 &= t37 - 1;
									ibbc77d3b7a0c1334(l, lid0, splat(u32::MAX), x0, (x0.wrapping_add(24usize) as *const i64).read_unaligned().wrapping_add(x8 as i64), x9);
								}
							} else {
								ibbc77d3b7a0c1334(l, lid0, t35, x0, (x0.wrapping_add(24usize) as *const i64).read_unaligned().wrapping_add(x8 as i64), x9);
							}
						}
					}
					let t38 = x8;
					x8 = x8.wrapping_add(1u32);
				}
				let t39 = live & x7;
				if any(&t39) {
					let t40: R<2>;
					let t41 = bits(&t39);
					if t41.count_ones() <= 2 {
						let t42 = words4(x1);
						let mut t43 = [0u32; 8];
						let mut t44 = t41;
						while t44 != 0 {
							let j = t44.trailing_zeros() as usize;
							t44 &= t44 - 1;
							let t45 = ifa49ba47416eaa35(l, lid0, splat(u32::MAX), x0, ((t42[8 + j] as u64) << 32 | t42[j] as u64) as i64, x2);
							t43[j] = if t45 { u32::MAX } else { 0 };
						}
						t40 = regs2(t43);
					} else {
						t40 = i7d46a77c76a00f34(l, lid0, t39, x0, x1, x2);
					}
				}
				let t46 = live & !x7;
				if any(&t46) {
					let t47 = bits(&t46);
					if t47.count_ones() <= 2 {
						let t48 = words4(x1);
						let mut t49 = t47;
						while t49 != 0 {
							let j = t49.trailing_zeros() as usize;
							t49 &= t49 - 1;
							ibbc77d3b7a0c1334(l, lid0, splat(u32::MAX), x0, ((t48[8 + j] as u64) << 32 | t48[j] as u64) as i64, x2);
						}
					} else {
						ia05117e733b86a7c(l, lid0, t46, x0, x1, x2);
					}
					let t50 = bits(&t46);
					if t50.count_ones() <= 2 {
						let mut t51 = t50;
						while t51 != 0 {
							let j = t51.trailing_zeros() as usize;
							t51 &= t51 - 1;
							i994006b7f41d1245(l, lid0, splat(u32::MAX), x0);
						}
					} else {
						i994006b7f41d1245(l, lid0, t46, x0);
					}
				}
			}
		} else {
			if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (0u64)) {
				let t52 = i13bfcce8758bdb49(l, lid0, live, x0, x1, x2 as i64);
				let t53 = !t52;
				let t54 = live & t53;
				if any(&t54) {
					let t55 = bits(&t54);
					if t55.count_ones() <= 2 {
						let t56 = words4(x1);
						let mut t57 = t55;
						while t57 != 0 {
							let j = t57.trailing_zeros() as usize;
							t57 &= t57 - 1;
							i63cfae6f33428ebd(l, lid0, splat(u32::MAX), x0, ((t56[8 + j] as u64) << 32 | t56[j] as u64) as i64, x2);
						}
					} else {
						i4cae126d0d30f3f4(l, lid0, t54, x0, x1, x2);
					}
				}
			}
		}
	}
}

/// `ukl_sg_min`.
#[inline]
pub(super) unsafe fn i4a382eaf33a9c0b3(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = i9587f3e8e66a8949(l, lid0, live, x0);
	return res;
}

/// `wv_xdoc`.
#[inline(never)]
pub(super) unsafe fn i4a54109f2b7d655f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 144);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(120u64 as usize) as *const u8, t3, 144);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t5, 144);
	let t7 = ix_on(live, t0);
	let t8 = ld_u64(x0b.wrapping_add(128u64 as usize) as *const u8, t7, 144);
	let t9 = ix_on(live, t0);
	let t10 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(24u64 as usize) as *const u8, t9, 144);
	let t11 = i2ef820e611c53292(l, lid0, live, t2, t4, t6, t8, t10);
	let t12 = ix_on(live, t0);
	let t13 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t12, 144);
	let t14 = ix_on(live, t0);
	let t15 = ld_u64(x0b.wrapping_add(120u64 as usize) as *const u8, t14, 144);
	let t16 = ix_on(live, t0);
	let t17 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t16, 144);
	let t18 = ic5c2c3e00dec9560(l, lid0, live, t15, t17);
	let t19 = ix_on(live, t0);
	let t20 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t19, 144);
	let t21 = ix_on(live, t0);
	let t22 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t21, 144);
	let t23 = iota(0u32);
	let t24: R<2> = R(core::array::from_fn(|r| vmulq_u32(t23[r], vdupq_n_u32(176))));
	let t25: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t23[r], vdupq_n_u32(176))));
	let t26 = cat_w(lo(t24), lo(t25));
	let t27 = splat64((t11.as_ptr() as *const u8) as usize as u64) + t26;
	let t28 = cat_w(lo(t27), hi(t27));
	res = i8ea92007e40094eb(l, lid0, live, t13, t28, t18, t20, t22, x1);
	return res;
}

/// `i128_lt`.
pub(super) unsafe fn i4a8d0c90f1d71eb9(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 16);
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t4, 16);
	let t6 = lt64s(t2, t5);
	let t7 = ix_on(live, t0);
	let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 16);
	let t9 = ix_on(live, t3);
	let t10 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t9, 16);
	let t11 = eq64(t8, t10);
	let t12 = ix_on(live, t0);
	let t13 = ld_u64(x0b as *const u8, t12, 16);
	let t14 = ix_on(live, t3);
	let t15 = ld_u64(x1b as *const u8, t14, 16);
	let t16 = lt64(t13, t15);
	let t17 = t11 & t16;
	res = t6 | t17;
	return res;
}

/// `drop_part`.
pub(super) unsafe fn i4ab90d71ea33b646(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: R<4>, x3: *const u8, x4: R<2>, x5: i32) -> R<2> {
	let mut x6: [R<2>; 65] = [Z2; 65];
	let mut x7: [R<2>; 65] = [Z2; 65];
	let mut x9: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x8, mut x11, mut x13, mut x10_0, mut x10_4] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x8 = Z2;
	x9 = 0u32;
	loop {
		if !(x9 < x1) { break; }
		let t0 = i8d6c53234519eecb(l, lid0, live, x0.wrapping_add((x9 as u64).wrapping_mul(80u64) as usize), x2);
		let t1 = iota(0u32);
		let t2 = ix_on(live, t1);
		x10_0 = ld_u32((t0.as_ptr() as *const u8) as *const u8, t2, 8);
		let t3 = ix_on(live, t1);
		x10_4 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(4) as *const u8, t3, 8);
		let t4 = (x9 as u64).wrapping_mul(4u64) as usize / 4;
		x6[t4] = bsl_r(live, x10_0, x6[t4]);
		let t5 = (x9 as u64).wrapping_mul(4u64) as usize / 4;
		x7[t5] = bsl_r(live, x10_4, x7[t5]);
		let t6 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let mut t7 = live;
	loop {
		let t8 = splat(if true { u32::MAX } else { 0 });
		t7 = t7 & t8;
		if !any(&t7) { break; }
		let mut t9 = Z2;
		let t10 = splat(4294967295u32);
		x11 = t10;
		x12 = 0u32;
		loop {
			if !(x12 < x1) { break; }
			let t11 = (x12 as u64).wrapping_mul(4u64) as usize / 4;
			let t12 = (x12 as u64).wrapping_mul(4u64) as usize / 4;
			let t13 = clt_r(x6[t11], x7[t12]);
			let t14 = t7 & t13;
			let mut t15: R<2> = t13;
			if any(&t14) {
				let t16 = ceq_r(x11, t10);
				let t17 = t14 & !t16;
				let mut t18: R<2> = t16;
				if any(&t17) {
					let t19 = (x12 as u64).wrapping_mul(4u64) as usize / 4;
					let t20: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r])));
					let t21: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r])));
					let t22 = cat_w(t20, t21);
					let t23: [u32; 8] = words2(t17);
					let t24: [u32; 8] = core::array::from_fn(|j| if t23[j] != 0 { let e = words2(lo(t22))[j] / 4; assert!(e < 65); e } else { 0 });
					let t25 = regs2(core::array::from_fn(|j| *(x6.as_ptr() as *const u32).add(t24[j] as usize * 8 + j)));
					let t26 = i6f412e9793d8b4e4(l, lid0, t17, x0.wrapping_add((x12 as u64).wrapping_mul(80u64) as usize), x6[t19], x0, x11, t25);
					t18 = bsl_r(t17, t26, t18);
				}
				t15 = bsl_r(t14, t18, t15);
			}
			let t27 = t7 & t15;
			{
				let t28 = splat(x12);
				x11 = bsl_r(t27, t28, x11);
			}
			let t29 = x12;
			x12 = x12.wrapping_add(1u32);
		}
		let t30 = ceq_r(x11, t10);
		let t31 = t7 & t30;
		{
			res = bsl_r(t31, x8, res);
			live = live & !t31;
		}
		let t32: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t7[r], live[r]), t9[r])));
		if any(&t32) {
			let t33: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r])));
			let t34: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r])));
			let t35 = cat_w(t33, t34);
			let t36: [u32; 8] = words2(t32);
			let t37: [u32; 8] = core::array::from_fn(|j| if t36[j] != 0 { let e = words2(lo(t35))[j] / 4; assert!(e < 65); e } else { 0 });
			let t38 = regs2(core::array::from_fn(|j| *(x6.as_ptr() as *const u32).add(t37[j] as usize * 8 + j)));
			let t39 = t38;
			let t40 = splat(1u32);
			let t41 = t38 + t40;
			let t42: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r])));
			let t43: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r])));
			let t44 = cat_w(t42, t43);
			let t45: [u32; 8] = words2(t32);
			let t46: [u32; 8] = core::array::from_fn(|j| if t45[j] != 0 { let e = words2(lo(t44))[j] / 4; assert!(e < 65); e } else { 0 });
			let t47: [u32; 8] = words2(t32);
			let t48 = words2(t41);
			for j in 0..8 { if t47[j] != 0 { for h in 0..1 { *(x6.as_mut_ptr() as *mut u32).add(t46[j] as usize * 8 + h * 8 + j) = t48[h * 8 + j]; } } }
			x13 = t39;
			let t49 = ix_on(t32, x11);
			let t50 = ld_u8(x0.wrapping_add(64u64 as usize) as *const u8, t49, 80);
			let t51 = tst_r(t50, t50);
			let t52 = t32 & t51;
			let mut t53: R<2> = t51;
			if any(&t52) {
				let t54 = ia7d1c2351fb6f194(l, lid0, t52, x0, x11, x13);
				let t55 = ne64(t54, x2);
				t53 = bsl_r(t52, t55, t53);
			}
			let t56 = t32 & t53;
			if any(&t56) {
				t9 = t9 | t56;
			}
			let t57: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t32[r], live[r]), t9[r])));
			if any(&t57) {
				let t58 = i66fc32f778e3a2d8(l, lid0, t57, x0, x11, x2, x13);
				let t59 = t57 & t58;
				if any(&t59) {
					t9 = t9 | t59;
				}
				let t60: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t57[r], live[r]), t9[r])));
				if any(&t60) {
					if ((x3) != (((0u64) as u64 as usize as *const u8))) {
						x14 = 0u32;
						let mut t61 = t60;
						loop {
							let t62 = ix_on(t61, x11);
							let t63 = ld_u32(x0.wrapping_add(56u64 as usize) as *const u8, t62, 80);
							let t64 = splat(x14);
							let t65 = clt_r(t64, t63);
							t61 = t61 & t65;
							if !any(&t61) { break; }
							let t66 = x4 + x8;
							let t67 = splat(x14);
							let t68 = i86d79f21cbc1c474(l, lid0, t61, x0, x11, x13, t67);
							let t69 = bits(&t61);
							if t69.count_ones() <= 2 {
								let t70 = words2(t66);
								let t71 = words4(t68);
								let mut t72 = t69;
								while t72 != 0 {
									let j = t72.trailing_zeros() as usize;
									t72 &= t72 - 1;
									ia8276a87e970ddf6(l, lid0, splat(u32::MAX), x3, t70[j], x14, ((t71[8 + j] as u64) << 32 | t71[j] as u64) as i64);
								}
							} else {
								let t73 = splat64(x3 as usize as u64);
								let t74 = splat(x14);
								i82f47eb9807485e2(l, lid0, t61, t73, t66, t74, t68);
							}
							let t75 = t61 & live;
							let t76 = x14;
							x14 = x14.wrapping_add(1u32);
						}
						let t77 = x4 + x8;
						let t78 = splat64(x3 as usize as u64);
						let t79 = splat(x5 as u32);
						i348306eb0544d8ea(l, lid0, t60, t78, t77, t79);
					}
					let t80 = x8;
					x8 = x8 - t60;
				}
			}
		}
		let t81 = t7 & live;
		t7 = t7 & live;
	}
	res
}

/// `atom_is`.
pub(super) unsafe fn i4abd0f1cd393db9f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2b: *const u8, x2i: u32) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = ib161abb0e61ee47a(l, lid0, live, x0, 88u32, 1u32);
	let t0 = Z2;
	let t1 = ceq_r(x1, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		t2 = bsl_r(t3, t0, t2);
	}
	if any(&t4) {
		let t5 = splat(1u32);
		let t6 = x1 - t5;
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = words2(t6);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i8789064763663711(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = regs2(t10);
		} else {
			t7 = i85189773dee835a0(l, lid0, t4, x0, t6);
		}
		t2 = bsl_r(t4, t7, t2);
	}
	x4 = t2;
	x5 = i85189773dee835a0(l, lid0, live, x0, x1);
	let t13 = iota(x2i);
	let t14 = ix_on(live, t13);
	x6 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t14, 56);
	let mut t15 = live;
	loop {
		let t16 = i34e4134dbb25b0cc(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
		x8 = bsl_r(t15, t16, x8);
		let t17 = cne_r(t16, t0);
		let t18 = splat(4294967295u32);
		let t19 = cne_r(x8, t18);
		let t20 = t17 & t19;
		t15 = t15 & t20;
		if !any(&t15) { break; }
		x9 = 0u32;
		let mut t21 = t15;
		loop {
			let t22 = splat(x9);
			let t23 = clt_r(t22, x8);
			t21 = t21 & t23;
			if !any(&t21) { break; }
			let t24 = cge_r(x4, x5);
			let t25 = splat(x3);
			let t26 = t25 + x4;
			let t27 = ix_on(t21, t26);
			let t28 = ld_u8(a0 as *const u8, t27, 1);
			let t29: R<2> = R(core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))));
			let t30 = splat(255u32);
			let t31 = t29 & t30;
			let t32 = cne_r(t28, t31);
			let t33 = t24 | t32;
			let t34 = t21 & t33;
			{
				let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t34, t35, res);
				live = live & !t34;
			}
			let t36 = t21 & live;
			let t37 = x9;
			x9 = x9.wrapping_add(1u32);
			let t38 = x4;
			x4 = x4 - t36;
			t21 = t21 & live;
		}
		t15 = t15 & live;
	}
	if any(&live) {
		let t39 = ceq_r(x8, t0);
		let t40 = ceq_r(x4, x5);
		let t41 = t39 & t40;
		res = bsl_r(live, t41, res);
		live = live & !live;
	}
	res
}

/// `own_live`.
pub(super) unsafe fn i4acdddce3db3d6e6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3b: *const u8, x3i: u32, x4: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i57721dfc3661c2af(l, lid0, live, x3b, x3i, x4);
	let t1 = !t0;
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x5 = i79c4d326e56a9027(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5 = cne_r(x6, x2);
			t4 = t4 & t5;
			if !any(&t4) { break; }
			let t6 = ief9a5e5d927dcf60(l, lid0, t4, x0, x6);
			let t7 = if84c40cbc82f0e8e(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3b, x3i, x5, x4);
			let t8 = t4 & t7;
			{
				let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t8, t9, res);
				live = live & !t8;
			}
			let t10 = t4 & live;
			if any(&t10) {
				let t11 = iota(0u32);
				let t12 = ix_on(t10, t11);
				x6 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t12, 80);
			}
			let t13 = t4 & live;
			t4 = t4 & live;
		}
		if any(&live) {
			let t14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t14, res);
			live = live & !live;
		}
	}
	res
}

/// `ch_analyse`.
#[inline(never)]
pub(super) unsafe fn i4ad4cbb3671370ac(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<4>, x5: R<4>, x6: R<2>) -> R<2> {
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
	let [mut x7, mut x8, mut x10, mut x11, mut x14, mut x16, mut x19, mut x22, mut x24, mut x27, mut x28, mut x30, mut x34, mut x36, mut x38, mut x40, mut x42, mut x44, mut x45, mut x46, mut x48, mut x52, mut x53, mut x55, mut x57, mut x60, mut x63, mut x65, mut x67, mut x69, mut x70, mut x71] = [Z2; 32];
	let [mut x12, mut x13, mut x17, mut x20, mut x21, mut x25, mut x29, mut x31, mut x32, mut x35, mut x43, mut x49, mut x51, mut x58, mut x61] = [Z4; 15];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = Z2;
		return res;
	}
	let t0 = splat(32u32);
	let t1 = cgt_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat(1u32);
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = Z2;
		x7 = t4;
		x8 = t4;
		let t5 = ic2501c0538e846b5(l, lid0, live, x0, x4, x5);
		let t6 = words2(live);
		for j in 0..8 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
		x10 = i57f635dfcafdb72d(l, lid0, live, x9.as_mut_ptr() as *const u8, 0u32);
		let mut t7 = live;
		loop {
			let t8 = splat(4294967295u32);
			let t9 = cne_r(x10, t8);
			t7 = t7 & t9;
			if !any(&t7) { break; }
			let t10 = x8;
			x8 = x8 - t7;
			let t11 = t7 & live;
			x10 = i57f635dfcafdb72d(l, lid0, t11, x9.as_mut_ptr() as *const u8, 0u32);
		}
		let t12 = splat(64u32);
		let t13 = cgt_r(x8, t12);
		let t14 = live & t13;
		{
			let t15 = splat(1u32);
			res = bsl_r(t14, t15, res);
			live = live & !t14;
		}
		if any(&live) {
			let t16 = splat64(0i64 as u64);
			x11 = i7dbdae0436ccd8e1(l, lid0, live, x0, x4, x5, 1i32 != 0, t16, t16);
			let mut t17 = live;
			loop {
				let t18 = splat(4294967295u32);
				let t19 = cne_r(x11, t18);
				t17 = t17 & t19;
				if !any(&t17) { break; }
				let mut t20 = Z2;
				x12 = i13051206617fb895(l, lid0, t17, x0, x11);
				x13 = i01879d3765351561(l, lid0, t17, x0, x11);
				let t21 = lt64s(x12, splat64(0i64 as u64));
				let t22 = ge64s(x12, splat64(64i64 as u64));
				let t23 = t21 | t22;
				let t24 = ge64s(x13, splat64(64i64 as u64));
				let t25 = t23 | t24;
				let t26 = t17 & t25;
				{
					let t27 = splat(1u32);
					res = bsl_r(t26, t27, res);
					live = live & !t26;
				}
				let t28: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t17[r], live[r]), t20[r])));
				if any(&t28) {
					let t29 = splat64(x1 as usize as u64);
					let t30 = i0384e824da11eec9(l, lid0, t28, x0, t29, x11);
					let t31 = !t30;
					let t32 = t28 & t31;
					if any(&t32) {
						t20 = t20 | t32;
					}
					let t33: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t28[r], live[r]), t20[r])));
					if any(&t33) {
						x14 = t18;
						x15 = 0u32;
						let mut t34 = t33;
						loop {
							let t35 = ceq_r(x14, t18);
							let t36: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x15 < 4u32 { u32::MAX } else { 0 }), t35[r])));
							t34 = t34 & t36;
							if !any(&t34) { break; }
							let t37: R<4>;
							let t38 = bits(&t34);
							if t38.count_ones() <= 2 {
								let mut t39 = [0u32; 16];
								let mut t40 = t38;
								while t40 != 0 {
									let j = t40.trailing_zeros() as usize;
									t40 &= t40 - 1;
									let t41 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 29u32.wrapping_add(x15));
									let t42: u64 = t41 as u64;
									t39[j] = t42 as u32;
									t39[8 + j] = (t42 >> 32) as u32;
								}
								t37 = regs4(t39);
							} else {
								let t43 = i2d811dd0d40d6ed8(l, lid0, t34, x1, 29u32.wrapping_add(x15));
								t37 = splat64(t43 as u64);
							}
							let t44 = ne64(t37, splat64(0i64 as u64));
							let t45 = t34 & t44;
							let mut t46: R<2> = t44;
							if any(&t45) {
								let t47: R<4>;
								let t48 = bits(&t45);
								if t48.count_ones() <= 2 {
									let mut t49 = [0u32; 16];
									let mut t50 = t48;
									while t50 != 0 {
										let j = t50.trailing_zeros() as usize;
										t50 &= t50 - 1;
										let t51 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 29u32.wrapping_add(x15));
										let t52: u64 = t51 as u64;
										t49[j] = t52 as u32;
										t49[8 + j] = (t52 >> 32) as u32;
									}
									t47 = regs4(t49);
								} else {
									let t53 = i2d811dd0d40d6ed8(l, lid0, t45, x1, 29u32.wrapping_add(x15));
									t47 = splat64(t53 as u64);
								}
								let t54 = splat64(a1 as usize as u64);
								let t55 = splat(a0);
								let t56 = splat(5u32);
								let t57 = ib22974c45b223b2c(l, lid0, t45, t54, t55, x11, t56);
								let t58 = eq64(t47, t57);
								t46 = bsl_r(t45, t58, t46);
							}
							let t59 = t34 & t46;
							{
								let t60 = splat(x15);
								x14 = bsl_r(t59, t60, x14);
							}
							let t61 = t34 & live;
							let t62 = x15;
							x15 = x15.wrapping_add(1u32);
						}
						let t63 = ceq_r(x14, t18);
						let t64 = t33 & t63;
						{
							let t65 = splat(13u32);
							res = bsl_r(t64, t65, res);
							live = live & !t64;
						}
						let t66: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t33[r], live[r]), t20[r])));
						if any(&t66) {
							let t67 = splat(184u32);
							let t68 = t67 * x7;
							x16 = x2 + t68;
							let t69: R<2> = lo(x12);
							let t70 = x16 + t4;
							let t71 = words2(t70);
							stj_u32(t66, t69, |j| (x1 as *mut u8).add(t71[j] as usize * 1));
							let t72 = splat(1u32);
							let t73 = x14 + t72;
							let t74 = splat(4u32);
							let t75 = x16 + t74;
							let t76 = words2(t75);
							stj_u32(t66, t73, |j| (x1 as *mut u8).add(t76[j] as usize * 1));
							let t77 = splat(8u32);
							let t78 = x16 + t77;
							let t79 = words2(t78);
							stj_u32(t66, x7, |j| (x1 as *mut u8).add(t79[j] as usize * 1));
							let t80 = splat(12u32);
							let t81 = x16 + t80;
							let t82 = words2(t81);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t82[j] as usize * 1));
							let t83 = splat(16u32);
							let t84 = x16 + t83;
							let t85 = words2(t84);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t85[j] as usize * 1));
							let t86 = splat(20u32);
							let t87 = x16 + t86;
							let t88 = words2(t87);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t88[j] as usize * 1));
							let t89 = x16 + t0;
							let t90 = words2(t89);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t90[j] as usize * 1));
							let t91 = splat(36u32);
							let t92 = x16 + t91;
							let t93 = words2(t92);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t93[j] as usize * 1));
							let t94 = splat(40u32);
							let t95 = x16 + t94;
							let t96 = words2(t95);
							stj_u32(t66, t83, |j| (x1 as *mut u8).add(t96[j] as usize * 1));
							let t97 = splat(44u32);
							let t98 = x16 + t97;
							let t99 = words2(t98);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t99[j] as usize * 1));
							let t100 = splat(48u32);
							let t101 = x16 + t100;
							let t102 = words2(t101);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t102[j] as usize * 1));
							let t103 = splat(24u32);
							let t104 = x16 + t103;
							let t105 = splat64(0u64);
							let t106 = words2(t104);
							stj_u64(t66, t105, |j| (x1 as *mut u8).add(t106[j] as usize * 1));
							let t107 = x7;
							x7 = x7 - t66;
						}
					}
				}
				let t108 = t17 & live;
				let t109 = i13051206617fb895(l, lid0, t108, x0, x11);
				let t110 = i01879d3765351561(l, lid0, t108, x0, x11);
				let t111 = i7dbdae0436ccd8e1(l, lid0, t108, x0, x4, x5, 0i32 != 0, t109, t110);
				x11 = bsl_r(t108, t111, x11);
				t17 = t17 & live;
			}
			if any(&live) {
				let t112 = splat64(0u64);
				x17 = bsl_w(live, t112, x17);
				let t113 = ic2501c0538e846b5(l, lid0, live, x0, x4, x5);
				let t114 = words2(live);
				for j in 0..8 { if t114[j] != 0 { core::ptr::copy(((t113.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x18.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
				let t115 = i57f635dfcafdb72d(l, lid0, live, x18.as_mut_ptr() as *const u8, 0u32);
				x19 = bsl_r(live, t115, x19);
				let mut t116 = live;
				loop {
					let t117 = splat(4294967295u32);
					let t118 = cne_r(x19, t117);
					t116 = t116 & t118;
					if !any(&t116) { break; }
					let mut t119 = Z2;
					x20 = i13051206617fb895(l, lid0, t116, x0, x19);
					x21 = i01879d3765351561(l, lid0, t116, x0, x19);
					let t120 = ge64s(x21, splat64(0i64 as u64));
					let t121 = t116 & !t120;
					let mut t122: R<2> = t120;
					if any(&t121) {
						let t123 = splat64(x1 as usize as u64);
						let t124 = i0384e824da11eec9(l, lid0, t121, x0, t123, x19);
						t122 = bsl_r(t121, t124, t122);
					}
					let t125 = t116 & t122;
					if any(&t125) {
						t119 = t119 | t125;
					}
					let t126: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t116[r], live[r]), t119[r])));
					if any(&t126) {
						x22 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x23 = 0u32;
						x24 = icfb3d2082cf714c9(l, lid0, t126, x0, x4, x5, x20, x21);
						let mut t127 = t126;
						loop {
							let t128 = splat(x23);
							let t129 = clt_r(t128, x24);
							let t130 = t129 & x22;
							t127 = t127 & t130;
							if !any(&t127) { break; }
							let t131 = splat64(x1 as usize as u64);
							let t132 = splat(x23);
							let t133 = ic98e7ffd3d19992c(l, lid0, t127, x0, t131, x4, x5, x19, t132, &mut x25);
							let t134 = splat(1u32);
							let t135 = ceq_r(t133, t134);
							let t136 = t127 & t135;
							let mut t137: R<2> = t135;
							if any(&t136) {
								let t138 = i07d4fc492c7088af(l, lid0, t136, x0, x1, x4, x5, x25);
								t137 = bsl_r(t136, t138, t137);
							}
							let t139 = t127 & t137;
							{
								let t140 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								x22 = bsl_r(t139, t140, x22);
							}
							let t141 = t127 & live;
							let t142 = x23;
							x23 = x23.wrapping_add(1u32);
						}
						let t143 = t126 & x22;
						{
							let t144: R<2> = lo(x20);
							let t145 = shlv64(splat64(1u64), t144);
							let t146 = x17 | t145;
							x17 = bsl_w(t143, t146, x17);
						}
					}
					let t147 = t116 & live;
					let t148 = i57f635dfcafdb72d(l, lid0, t147, x18.as_mut_ptr() as *const u8, 0u32);
					x19 = bsl_r(t147, t148, x19);
				}
				x26 = 0u32;
				let mut t149 = live;
				loop {
					let t150 = splat(x26);
					let t151 = clt_r(t150, x3);
					t149 = t149 & t151;
					if !any(&t149) { break; }
					let mut t152 = Z2;
					let t153 = splat(184u32.wrapping_mul(x26));
					x27 = x2 + t153;
					x28 = t4;
					let t154: R<4>;
					let t155 = bits(&t149);
					if t155.count_ones() <= 2 {
						let t156 = words2(x27);
						let mut t157 = [0u32; 16];
						let mut t158 = t155;
						while t158 != 0 {
							let j = t158.trailing_zeros() as usize;
							t158 &= t158 - 1;
							let t159 = if359ff6b56e8e44a(l, lid0, splat(u32::MAX), x1, t156[j]);
							let t160: u64 = t159 as u64;
							t157[j] = t160 as u32;
							t157[8 + j] = (t160 >> 32) as u32;
						}
						t154 = regs4(t157);
					} else {
						let t161 = splat64(x1 as usize as u64);
						t154 = i1e933406717761bf(l, lid0, t149, t161, x27);
					}
					x29 = t154;
					x30 = i7dbdae0436ccd8e1(l, lid0, t149, x0, x4, x5, 1i32 != 0, t16, t16);
					let mut t162 = t149;
					loop {
						let t163 = splat(4294967295u32);
						let t164 = cne_r(x30, t163);
						t162 = t162 & t164;
						if !any(&t162) { break; }
						let mut t165 = Z2;
						x31 = i13051206617fb895(l, lid0, t162, x0, x30);
						x32 = i01879d3765351561(l, lid0, t162, x0, x30);
						let t166 = ne64(x31, x29);
						let t167 = lt64s(x32, splat64(0i64 as u64));
						let t168 = t166 | t167;
						let t169 = t162 & t168;
						if any(&t169) {
							t165 = t165 | t169;
						}
						let t170: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t162[r], live[r]), t165[r])));
						if any(&t170) {
							x33 = 0u32;
							x34 = icfb3d2082cf714c9(l, lid0, t170, x0, x4, x5, x31, x32);
							let mut t171 = t170;
							loop {
								let t172 = splat(x33);
								let t173 = clt_r(t172, x34);
								t171 = t171 & t173;
								if !any(&t171) { break; }
								let mut t174 = Z2;
								let t175 = splat64(x1 as usize as u64);
								let t176 = splat(x33);
								let t177 = ic98e7ffd3d19992c(l, lid0, t171, x0, t175, x4, x5, x30, t176, &mut x35);
								let t178 = splat(1u32);
								let t179 = cne_r(t177, t178);
								let t180 = t171 & t179;
								if any(&t180) {
									t174 = t174 | t180;
								}
								let t181: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t171[r], live[r]), t174[r])));
								if any(&t181) {
									x36 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									x37 = 0u32;
									let mut t182 = t181;
									loop {
										let t183 = splat(x37);
										let t184 = clt_r(t183, x28);
										t182 = t182 & t184;
										if !any(&t182) { break; }
										let t185 = t182 & !x36;
										let mut t186: R<2> = x36;
										if any(&t185) {
											let t187: R<4>;
											let t188 = bits(&t185);
											if t188.count_ones() <= 2 {
												let t189 = words2(x27);
												let mut t190 = [0u32; 16];
												let mut t191 = t188;
												while t191 != 0 {
													let j = t191.trailing_zeros() as usize;
													t191 &= t191 - 1;
													let t192 = ib83ac7edda8bc448(l, lid0, splat(u32::MAX), x1, t189[j], x37);
													let t193: u64 = t192 as u64;
													t190[j] = t193 as u32;
													t190[8 + j] = (t193 >> 32) as u32;
												}
												t187 = regs4(t190);
											} else {
												let t194 = splat64(x1 as usize as u64);
												let t195 = splat(x37);
												t187 = i90b7003a1c06ba65(l, lid0, t185, t194, x27, t195);
											}
											let t196 = eq64(t187, x35);
											t186 = bsl_r(t185, t196, t186);
										}
										x36 = bsl_r(t182, t186, x36);
										let t197 = t182 & live;
										let t198 = x37;
										x37 = x37.wrapping_add(1u32);
									}
									let t199 = t181 & !x36;
									let mut t200: R<2> = x36;
									if any(&t199) {
										let t201 = i91666255e24c37ca(l, lid0, t199, x0, x4, x5, x29, x35);
										let t202 = !t201;
										t200 = bsl_r(t199, t202, t200);
									}
									let t203 = t181 & t200;
									if any(&t203) {
										t174 = t174 | t203;
									}
									let t204: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t181[r], live[r]), t174[r])));
									if any(&t204) {
										let t205 = x28 + t178;
										let t206 = splat(16u32);
										let t207 = cge_r(t205, t206);
										let t208 = t204 & t207;
										{
											let t209 = splat(2u32);
											res = bsl_r(t208, t209, res);
											live = live & !t208;
										}
										let t210: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t204[r], live[r]), t174[r])));
										if any(&t210) {
											let t211 = splat(56u32);
											let t212 = x27 + t211;
											let t213 = splat(8u32);
											let t214 = t213 * x28;
											let t215 = t212 + t214;
											let t216 = words2(t215);
											stj_u64(t210, x35, |j| (x1 as *mut u8).add(t216[j] as usize * 1));
											let t217 = x28;
											x28 = x28 - t210;
										}
									}
								}
								let t218 = t171 & live;
								let t219 = x33;
								x33 = x33.wrapping_add(1u32);
								t171 = t171 & live;
							}
						}
						let t220 = t162 & live;
						let t221 = i13051206617fb895(l, lid0, t220, x0, x30);
						let t222 = i01879d3765351561(l, lid0, t220, x0, x30);
						let t223 = i7dbdae0436ccd8e1(l, lid0, t220, x0, x4, x5, 0i32 != 0, t221, t222);
						x30 = bsl_r(t220, t223, x30);
						t162 = t162 & live;
					}
					let t224: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t149[r], live[r]), t152[r])));
					if any(&t224) {
						x38 = t4;
						x39 = 0u32;
						let mut t225 = t224;
						loop {
							let t226 = splat(x39);
							let t227 = clt_r(t226, x28);
							t225 = t225 & t227;
							if !any(&t225) { break; }
							x40 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							let t228 = ic2501c0538e846b5(l, lid0, t225, x0, x4, x5);
							let t229 = words2(t225);
							for j in 0..8 { if t229[j] != 0 { core::ptr::copy(((t228.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x41.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							x42 = i57f635dfcafdb72d(l, lid0, t225, x41.as_mut_ptr() as *const u8, 0u32);
							let mut t230 = t225;
							loop {
								let t231 = splat(4294967295u32);
								let t232 = cne_r(x42, t231);
								let t233 = !x40;
								let t234 = t232 & t233;
								t230 = t230 & t234;
								if !any(&t230) { break; }
								let t235 = i13051206617fb895(l, lid0, t230, x0, x42);
								let t236 = eq64(t235, x29);
								let t237 = t230 & t236;
								let mut t238: R<2> = t236;
								if any(&t237) {
									let t239 = i01879d3765351561(l, lid0, t237, x0, x42);
									let t240 = ge64s(t239, splat64(0i64 as u64));
									t238 = bsl_r(t237, t240, t238);
								}
								let t241 = t230 & t238;
								let mut t242: R<2> = t238;
								if any(&t241) {
									let t243: R<4>;
									let t244 = bits(&t241);
									if t244.count_ones() <= 2 {
										let t245 = words2(x27);
										let mut t246 = [0u32; 16];
										let mut t247 = t244;
										while t247 != 0 {
											let j = t247.trailing_zeros() as usize;
											t247 &= t247 - 1;
											let t248 = ib83ac7edda8bc448(l, lid0, splat(u32::MAX), x1, t245[j], x39);
											let t249: u64 = t248 as u64;
											t246[j] = t249 as u32;
											t246[8 + j] = (t249 >> 32) as u32;
										}
										t243 = regs4(t246);
									} else {
										let t250 = splat64(x1 as usize as u64);
										let t251 = splat(x39);
										t243 = i90b7003a1c06ba65(l, lid0, t241, t250, x27, t251);
									}
									let t252 = splat64(x1 as usize as u64);
									let t253 = i6f846ffac2ebf84d(l, lid0, t241, x0, t252, x4, x5, x42, t243);
									t242 = bsl_r(t241, t253, t242);
								}
								x40 = bsl_r(t230, t242, x40);
								let t254 = t230 & live;
								let t255 = i57f635dfcafdb72d(l, lid0, t254, x41.as_mut_ptr() as *const u8, 0u32);
								x42 = bsl_r(t254, t255, x42);
							}
							let t256 = !x40;
							let t257 = t225 & t256;
							{
								let t258 = splat(1u32.wrapping_shl(x39 as u32));
								let t259 = x38 | t258;
								x38 = bsl_r(t257, t259, x38);
							}
							let t260 = t225 & live;
							let t261 = x39;
							x39 = x39.wrapping_add(1u32);
						}
						x43 = t112;
						x44 = t4;
						x45 = t4;
						let mut t262 = Z2;
						let t263 = t224 & x6;
						let t264 = t224 & !x6;
						{
							let t265 = splat(1u32);
							t262 = bsl_r(t263, t265, t262);
						}
						{
							let t266 = cne_r(x38, t4);
							let mut t267 = Z2;
							let t268 = t264 & t266;
							let t269 = t264 & !t266;
							{
								let t270 = splat(1u32);
								t267 = bsl_r(t268, t270, t267);
							}
							{
								t267 = bsl_r(t269, t4, t267);
							}
							let t271 = splat(1u32);
							let t272 = t271 + t267;
							t262 = bsl_r(t264, t272, t262);
						}
						x46 = t262;
						let t273 = cne_r(x38, t4);
						let t274 = t224 & t273;
						if any(&t274) {
							let t275 = ic2501c0538e846b5(l, lid0, t274, x0, x4, x5);
							let t276 = words2(t274);
							for j in 0..8 { if t276[j] != 0 { core::ptr::copy(((t275.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x47.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							x48 = i57f635dfcafdb72d(l, lid0, t274, x47.as_mut_ptr() as *const u8, 0u32);
							let mut t277 = t274;
							loop {
								let t278 = splat(4294967295u32);
								let t279 = cne_r(x48, t278);
								t277 = t277 & t279;
								if !any(&t277) { break; }
								let mut t280 = Z2;
								x49 = i13051206617fb895(l, lid0, t277, x0, x48);
								let t281: R<2> = lo(x49);
								let t282 = shrv64(x17, t281);
								let t283 = splat(1u32);
								let t284 = lo(t282) & t283;
								let t285 = eq64(cat_w(t284, Z2), splat64(0u64));
								let t286 = t277 & t285;
								if any(&t286) {
									t280 = t280 | t286;
								}
								let t287: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t277[r], live[r]), t280[r])));
								if any(&t287) {
									x50 = 0u32;
									let mut t288 = t287;
									loop {
										let t289 = splat(x50);
										let t290 = clt_r(t289, x28);
										t288 = t288 & t290;
										if !any(&t288) { break; }
										let t291: R<2> = R(core::array::from_fn(|r| vshlq_u32(x38[r], vnegq_s32(vdupq_n_s32((x50 & 31) as i32)))));
										let t292 = t291 & t283;
										let t293 = cne_r(t292, t4);
										let t294 = t288 & t293;
										let mut t295: R<2> = t293;
										if any(&t294) {
											let t296: R<4>;
											let t297 = bits(&t294);
											if t297.count_ones() <= 2 {
												let t298 = words2(x27);
												let mut t299 = [0u32; 16];
												let mut t300 = t297;
												while t300 != 0 {
													let j = t300.trailing_zeros() as usize;
													t300 &= t300 - 1;
													let t301 = ib83ac7edda8bc448(l, lid0, splat(u32::MAX), x1, t298[j], x50);
													let t302: u64 = t301 as u64;
													t299[j] = t302 as u32;
													t299[8 + j] = (t302 >> 32) as u32;
												}
												t296 = regs4(t299);
											} else {
												let t303 = splat64(x1 as usize as u64);
												let t304 = splat(x50);
												t296 = i90b7003a1c06ba65(l, lid0, t294, t303, x27, t304);
											}
											let t305 = splat64(x1 as usize as u64);
											let t306 = i2e9e1a21b568a077(l, lid0, t294, x0, t305, x4, x5, x48, t296);
											t295 = bsl_r(t294, t306, t295);
										}
										let t307 = t288 & t295;
										{
											let t308: R<2> = lo(x49);
											let t309 = shlv64(splat64(1u64), t308);
											let t310 = x43 | t309;
											x43 = bsl_w(t307, t310, x43);
										}
										let t311 = t288 & live;
										let t312 = x50;
										x50 = x50.wrapping_add(1u32);
									}
								}
								let t313 = t277 & live;
								let t314 = i57f635dfcafdb72d(l, lid0, t313, x47.as_mut_ptr() as *const u8, 0u32);
								x48 = bsl_r(t313, t314, x48);
							}
							x51 = t112;
							let mut t315 = t274;
							loop {
								let t316 = !x51;
								let t317 = x43 & t316;
								let t318 = ne64(t317, splat64(0u64));
								t315 = t315 & t318;
								if !any(&t315) { break; }
								let mut t319 = Z2;
								let t320 = !x51;
								let t321 = x43 & t320;
								let t322: R<2>;
								let t323 = bits(&t315);
								if t323.count_ones() <= 2 {
									let t324 = words4(t321);
									let mut t325 = [0u32; 8];
									let mut t326 = t323;
									while t326 != 0 {
										let j = t326.trailing_zeros() as usize;
										t326 &= t326 - 1;
										let t327 = i45d40a537f1db57c(l, lid0, splat(u32::MAX), (t324[8 + j] as u64) << 32 | t324[j] as u64);
										t325[j] = t327;
									}
									t322 = regs2(t325);
								} else {
									t322 = i652df109aec80a27(l, lid0, t315, t321);
								}
								x52 = t322;
								let t328: R<2> = lo(x52);
								let t329 = shlv64(splat64(1u64), t328);
								let t330 = x51 | t329;
								x51 = bsl_w(t315, t330, x51);
								let t331 = splat(4294967295u32);
								x53 = t331;
								let t332 = ic2501c0538e846b5(l, lid0, t315, x0, x4, x5);
								let t333 = words2(t315);
								for j in 0..8 { if t333[j] != 0 { core::ptr::copy(((t332.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x54.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
								x55 = i57f635dfcafdb72d(l, lid0, t315, x54.as_mut_ptr() as *const u8, 0u32);
								let mut t334 = t315;
								loop {
									let t335 = cne_r(x55, t331);
									let t336 = ceq_r(x53, t331);
									let t337 = t335 & t336;
									t334 = t334 & t337;
									if !any(&t334) { break; }
									let t338 = i13051206617fb895(l, lid0, t334, x0, x55);
									let t339: R<2> = lo(x52);
									let t340 = eq64(t338, cat_w(t339, Z2));
									let t341 = t334 & t340;
									let mut t342: R<2> = t340;
									if any(&t341) {
										let t343 = i01879d3765351561(l, lid0, t341, x0, x55);
										let t344 = eq64(t343, splat64(((-1i32) as i64) as u64));
										t342 = bsl_r(t341, t344, t342);
									}
									let t345 = t334 & t342;
									{
										x53 = bsl_r(t345, x55, x53);
									}
									let t346 = t334 & live;
									let t347 = i57f635dfcafdb72d(l, lid0, t346, x54.as_mut_ptr() as *const u8, 0u32);
									x55 = bsl_r(t346, t347, x55);
								}
								let t348 = ceq_r(x53, t331);
								let t349 = t315 & t348;
								if any(&t349) {
									t319 = t319 | t349;
								}
								let t350: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t315[r], live[r]), t319[r])));
								if any(&t350) {
									x56 = 0u32;
									let t351 = cat_w(lo(x52), Z2);
									let t352 = splat64(((-1i32) as i64) as u64);
									x57 = icfb3d2082cf714c9(l, lid0, t350, x0, x4, x5, t351, t352);
									let mut t353 = t350;
									loop {
										let t354 = splat(x56);
										let t355 = clt_r(t354, x57);
										t353 = t353 & t355;
										if !any(&t353) { break; }
										let mut t356 = Z2;
										let t357 = splat64(x1 as usize as u64);
										let t358 = splat(x56);
										let t359 = ic98e7ffd3d19992c(l, lid0, t353, x0, t357, x4, x5, x53, t358, &mut x58);
										let t360 = splat(1u32);
										let t361 = cne_r(t359, t360);
										let t362 = t353 & t361;
										if any(&t362) {
											t356 = t356 | t362;
										}
										let t363: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t353[r], live[r]), t356[r])));
										if any(&t363) {
											let t364 = ic2501c0538e846b5(l, lid0, t363, x0, x4, x5);
											let t365 = words2(t363);
											for j in 0..8 { if t365[j] != 0 { core::ptr::copy(((t364.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x59.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
											x60 = i57f635dfcafdb72d(l, lid0, t363, x59.as_mut_ptr() as *const u8, 0u32);
											let mut t366 = t363;
											loop {
												let t367 = cne_r(x60, t331);
												t366 = t366 & t367;
												if !any(&t366) { break; }
												x61 = i13051206617fb895(l, lid0, t366, x0, x60);
												let t368: R<2> = lo(x61);
												let t369 = shrv64(x17, t368);
												let t370 = lo(t369) & t360;
												let t371 = ne64(cat_w(t370, Z2), splat64(0u64));
												let t372: R<2> = lo(x61);
												let t373 = shrv64(x43, t372);
												let t374 = lo(t373) & t360;
												let t375 = eq64(cat_w(t374, Z2), splat64(0u64));
												let t376 = t371 & t375;
												let t377 = t366 & t376;
												let mut t378: R<2> = t376;
												if any(&t377) {
													let t379 = splat64(x1 as usize as u64);
													let t380 = i2e9e1a21b568a077(l, lid0, t377, x0, t379, x4, x5, x60, x58);
													t378 = bsl_r(t377, t380, t378);
												}
												let t381 = t366 & t378;
												{
													let t382: R<2> = lo(x61);
													let t383 = shlv64(splat64(1u64), t382);
													let t384 = x43 | t383;
													x43 = bsl_w(t381, t384, x43);
												}
												let t385 = t366 & live;
												let t386 = i57f635dfcafdb72d(l, lid0, t385, x59.as_mut_ptr() as *const u8, 0u32);
												x60 = bsl_r(t385, t386, x60);
											}
										}
										let t387 = t353 & live;
										let t388 = x56;
										x56 = x56.wrapping_add(1u32);
									}
								}
							}
							x62 = 0u32;
							let mut t389 = t274;
							loop {
								let t390 = splat(x62);
								let t391 = clt_r(t390, x28);
								t389 = t389 & t391;
								if !any(&t389) { break; }
								x63 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								let t392 = ic2501c0538e846b5(l, lid0, t389, x0, x4, x5);
								let t393 = words2(t389);
								for j in 0..8 { if t393[j] != 0 { core::ptr::copy(((t392.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x64.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
								x65 = i57f635dfcafdb72d(l, lid0, t389, x64.as_mut_ptr() as *const u8, 0u32);
								let mut t394 = t389;
								loop {
									let t395 = splat(4294967295u32);
									let t396 = cne_r(x65, t395);
									let t397 = !x63;
									let t398 = t396 & t397;
									t394 = t394 & t398;
									if !any(&t394) { break; }
									let t399 = i01879d3765351561(l, lid0, t394, x0, x65);
									let t400 = lt64s(t399, splat64(0i64 as u64));
									let t401 = t394 & t400;
									let mut t402: R<2> = t400;
									if any(&t401) {
										let t403 = i13051206617fb895(l, lid0, t401, x0, x65);
										let t404: R<2> = lo(t403);
										let t405 = shrv64(x43, t404);
										let t406 = splat(1u32);
										let t407 = lo(t405) & t406;
										let t408 = ne64(cat_w(t407, Z2), splat64(0u64));
										t402 = bsl_r(t401, t408, t402);
									}
									let t409 = t394 & t402;
									let mut t410: R<2> = t402;
									if any(&t409) {
										let t411: R<4>;
										let t412 = bits(&t409);
										if t412.count_ones() <= 2 {
											let t413 = words2(x27);
											let mut t414 = [0u32; 16];
											let mut t415 = t412;
											while t415 != 0 {
												let j = t415.trailing_zeros() as usize;
												t415 &= t415 - 1;
												let t416 = ib83ac7edda8bc448(l, lid0, splat(u32::MAX), x1, t413[j], x62);
												let t417: u64 = t416 as u64;
												t414[j] = t417 as u32;
												t414[8 + j] = (t417 >> 32) as u32;
											}
											t411 = regs4(t414);
										} else {
											let t418 = splat64(x1 as usize as u64);
											let t419 = splat(x62);
											t411 = i90b7003a1c06ba65(l, lid0, t409, t418, x27, t419);
										}
										let t420 = splat64(x1 as usize as u64);
										let t421 = i6f846ffac2ebf84d(l, lid0, t409, x0, t420, x4, x5, x65, t411);
										t410 = bsl_r(t409, t421, t410);
									}
									x63 = bsl_r(t394, t410, x63);
									let t422 = t394 & live;
									let t423 = i57f635dfcafdb72d(l, lid0, t422, x64.as_mut_ptr() as *const u8, 0u32);
									x65 = bsl_r(t422, t423, x65);
								}
								let t424 = t389 & x63;
								{
									let t425 = splat(1u32.wrapping_shl(x62 as u32));
									let t426 = x44 | t425;
									x44 = bsl_r(t424, t426, x44);
								}
								let t427 = t389 & live;
								let t428 = x62;
								x62 = x62.wrapping_add(1u32);
							}
							let t429 = !x44;
							let t430 = x38 & t429;
							let t431 = cne_r(t430, t4);
							let t432 = t274 & t431;
							{
								let t433 = splat(14u32);
								res = bsl_r(t432, t433, res);
								live = live & !t432;
							}
							let t434: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t274[r], live[r]), t152[r])));
							if any(&t434) {
								let t435 = splat(1u32);
								x45 = bsl_r(t434, t435, x45);
								let t436 = !x6;
								let t437 = t434 & t436;
								if any(&t437) {
									let t438 = ic2501c0538e846b5(l, lid0, t437, x0, x4, x5);
									let t439 = words2(t437);
									for j in 0..8 { if t439[j] != 0 { core::ptr::copy(((t438.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x66.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
									x67 = i57f635dfcafdb72d(l, lid0, t437, x66.as_mut_ptr() as *const u8, 0u32);
									let mut t440 = t437;
									loop {
										let t441 = splat(4294967295u32);
										let t442 = cne_r(x67, t441);
										t440 = t440 & t442;
										if !any(&t440) { break; }
										let t443 = i01879d3765351561(l, lid0, t440, x0, x67);
										let t444 = lt64s(t443, splat64(0i64 as u64));
										let t445 = t440 & t444;
										let mut t446: R<2> = t444;
										if any(&t445) {
											let t447 = i13051206617fb895(l, lid0, t445, x0, x67);
											let t448: R<2> = lo(t447);
											let t449 = shrv64(x43, t448);
											let t450 = lo(t449) & t435;
											let t451 = ne64(cat_w(t450, Z2), splat64(0u64));
											t446 = bsl_r(t445, t451, t446);
										}
										let t452 = t440 & t446;
										let mut t453: R<2> = t446;
										if any(&t452) {
											let t454 = splat64(a1 as usize as u64);
											let t455 = splat(a0);
											let t456 = splat(4u32);
											let t457 = ib22974c45b223b2c(l, lid0, t452, t454, t455, x67, t456);
											let t458: R<2>;
											let t459 = bits(&t452);
											if t459.count_ones() <= 2 {
												let t460 = words4(t457);
												let mut t461 = [0u32; 8];
												let mut t462 = t459;
												while t462 != 0 {
													let j = t462.trailing_zeros() as usize;
													t462 &= t462 - 1;
													let t463 = icbed154f2bface7a(l, lid0, splat(u32::MAX), x1, ((t460[8 + j] as u64) << 32 | t460[j] as u64) as i64);
													t461[j] = if t463 { u32::MAX } else { 0 };
												}
												t458 = regs2(t461);
											} else {
												let t464 = splat64(x1 as usize as u64);
												t458 = i8b09ae887d7f6382(l, lid0, t452, t464, t457);
											}
											let t465 = !t458;
											t453 = bsl_r(t452, t465, t453);
										}
										let t466 = t440 & t453;
										{
											let t467 = x45;
											x45 = x45 - t466;
										}
										let t468 = t440 & live;
										let t469 = i57f635dfcafdb72d(l, lid0, t468, x66.as_mut_ptr() as *const u8, 0u32);
										x67 = bsl_r(t468, t469, x67);
									}
								}
							}
						}
						let t470: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t224[r], live[r]), t152[r])));
						if any(&t470) {
							let t471 = ic2501c0538e846b5(l, lid0, t470, x0, x4, x5);
							let t472 = words2(t470);
							for j in 0..8 { if t472[j] != 0 { core::ptr::copy(((t471.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x68.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							let t473 = !x6;
							let t474 = t470 & t473;
							if any(&t474) {
								x69 = i57f635dfcafdb72d(l, lid0, t474, x68.as_mut_ptr() as *const u8, 0u32);
								let mut t475 = t474;
								loop {
									let t476 = splat(4294967295u32);
									let t477 = cne_r(x69, t476);
									t475 = t475 & t477;
									if !any(&t475) { break; }
									let t478 = i13051206617fb895(l, lid0, t475, x0, x69);
									let t479 = eq64(t478, x29);
									let t480 = t475 & t479;
									let mut t481: R<2> = t479;
									if any(&t480) {
										let t482 = i01879d3765351561(l, lid0, t480, x0, x69);
										let t483 = ge64s(t482, splat64(0i64 as u64));
										t481 = bsl_r(t480, t483, t481);
									}
									let t484 = t475 & t481;
									let mut t485: R<2> = t481;
									if any(&t484) {
										let t486 = splat64(a1 as usize as u64);
										let t487 = splat(a0);
										let t488 = splat(4u32);
										let t489 = ib22974c45b223b2c(l, lid0, t484, t486, t487, x69, t488);
										let t490: R<2>;
										let t491 = bits(&t484);
										if t491.count_ones() <= 2 {
											let t492 = words4(t489);
											let mut t493 = [0u32; 8];
											let mut t494 = t491;
											while t494 != 0 {
												let j = t494.trailing_zeros() as usize;
												t494 &= t494 - 1;
												let t495 = icbed154f2bface7a(l, lid0, splat(u32::MAX), x1, ((t492[8 + j] as u64) << 32 | t492[j] as u64) as i64);
												t493[j] = if t495 { u32::MAX } else { 0 };
											}
											t490 = regs2(t493);
										} else {
											let t496 = splat64(x1 as usize as u64);
											t490 = i8b09ae887d7f6382(l, lid0, t484, t496, t489);
										}
										let t497 = !t490;
										t485 = bsl_r(t484, t497, t485);
									}
									let t498 = t475 & t485;
									{
										let t499 = x46;
										x46 = x46 - t498;
									}
									let t500 = t475 & live;
									let t501 = i57f635dfcafdb72d(l, lid0, t500, x68.as_mut_ptr() as *const u8, 0u32);
									x69 = bsl_r(t500, t501, x69);
								}
							}
							let t502: R<2>;
							let t503 = bits(&t470);
							if t503.count_ones() <= 2 {
								let t504 = words2(x27);
								let mut t505 = [0u32; 8];
								let mut t506 = t503;
								while t506 != 0 {
									let j = t506.trailing_zeros() as usize;
									t506 &= t506 - 1;
									let t507 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t504[j], 4u32);
									t505[j] = t507;
								}
								t502 = regs2(t505);
							} else {
								let t508 = splat64(x1 as usize as u64);
								t502 = i1d6107b802806e0e(l, lid0, t470, t508, x27, 4u32);
							}
							x70 = t502;
							let t509 = !x6;
							let t510 = splat(3u32);
							let t511 = ceq_r(x70, t510);
							let t512 = splat(4u32);
							let t513 = ceq_r(x70, t512);
							let t514 = t511 | t513;
							let t515 = t509 & t514;
							let t516 = t470 & t515;
							{
								let t517 = x46;
								x46 = x46 - t516;
							}
							x71 = if7031f212f3b4199(l, lid0, t470, x0, x1, x27, x4, x5, x28, x38, x44);
							let t518 = cne_r(x71, t4);
							let t519 = t470 & t518;
							{
								x46 = R(core::array::from_fn(|r| vaddq_u32(x46[r], vandq_u32(t519[r], vdupq_n_u32(2)))));
							}
							let t520 = splat(44u32);
							let t521 = x27 + t520;
							let t522 = words2(t521);
							stj_u32(t470, x71, |j| (x1 as *mut u8).add(t522[j] as usize * 1));
							let t523 = cne_r(x71, t4);
							let mut t524 = Z2;
							let t525 = t470 & t523;
							let t526 = t470 & !t523;
							{
								let t527 = splat(1u32);
								t524 = bsl_r(t525, t527, t524);
							}
							{
								t524 = bsl_r(t526, t4, t524);
							}
							let t528 = splat(48u32);
							let t529 = x27 + t528;
							let t530 = words2(t529);
							stj_u32(t470, t524, |j| (x1 as *mut u8).add(t530[j] as usize * 1));
							let t531 = splat(12u32);
							let t532 = x27 + t531;
							let t533 = words2(t532);
							stj_u32(t470, x28, |j| (x1 as *mut u8).add(t533[j] as usize * 1));
							let t534 = splat(16u32);
							let t535 = x27 + t534;
							let t536 = words2(t535);
							stj_u32(t470, x44, |j| (x1 as *mut u8).add(t536[j] as usize * 1));
							let t537 = splat(20u32);
							let t538 = x27 + t537;
							let t539 = words2(t538);
							stj_u32(t470, x38, |j| (x1 as *mut u8).add(t539[j] as usize * 1));
							let t540 = x27 + t0;
							let t541 = words2(t540);
							stj_u32(t470, x45, |j| (x1 as *mut u8).add(t541[j] as usize * 1));
							let t542 = splat(36u32);
							let t543 = x27 + t542;
							let t544 = words2(t543);
							stj_u32(t470, x46, |j| (x1 as *mut u8).add(t544[j] as usize * 1));
							let t545 = splat(24u32);
							let t546 = x27 + t545;
							let t547 = words2(t546);
							stj_u64(t470, x43, |j| (x1 as *mut u8).add(t547[j] as usize * 1));
						}
					}
					let t548 = t149 & live;
					let t549 = x26;
					x26 = x26.wrapping_add(1u32);
					t149 = t149 & live;
				}
				if any(&live) {
					res = bsl_r(live, t4, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `probe_none`.
pub(super) unsafe fn i4adc73ec7020fc0b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 208]; 8] {
	let mut x2 = [[0u8; 208]; 8];
	let mut live = k;
	let mut res: [[u8; 208]; 8] = [[0u8; 208]; 8];
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1 = words2(t0);
	stj_u64(live, x0, |j| ((x2.as_mut_ptr() as *const u8) as *mut u8).add(t1[j] as usize * 208));
	let t2 = words2(t0);
	stj_u32(live, x1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(140u64 as usize) as *mut u8).add(t2[j] as usize * 208));
	let t3 = splat(4294967295u32);
	let t4 = words2(t0);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(144u64 as usize) as *mut u8).add(t4[j] as usize * 208));
	let t5 = words2(t0);
	stj_u32(live, x1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(148u64 as usize) as *mut u8).add(t5[j] as usize * 208));
	let t6 = Z2;
	let t7 = words2(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t7[j] as usize * 208));
	let t8 = splat(2u32);
	let t9 = words2(t0);
	stj_u32(live, t8, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(152u64 as usize) as *mut u8).add(t9[j] as usize * 208));
	let t10 = words2(t0);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(156u64 as usize) as *mut u8).add(t10[j] as usize * 208));
	let t11 = words2(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(160u64 as usize) as *mut u8).add(t11[j] as usize * 208));
	let t12 = words2(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(164u64 as usize) as *mut u8).add(t12[j] as usize * 208));
	let t13 = words2(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(168u64 as usize) as *mut u8).add(t13[j] as usize * 208));
	let t14 = words2(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(172u64 as usize) as *mut u8).add(t14[j] as usize * 208));
	let t15 = splat64(0u64);
	let t16 = words2(t0);
	stj_u64(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(176u64 as usize) as *mut u8).add(t16[j] as usize * 208));
	let t17 = words2(t0);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *mut u8).add(t17[j] as usize * 208));
	let t18 = splat64(0i64 as u64);
	let t19 = words2(t0);
	stj_u64(live, t18, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(192u64 as usize) as *mut u8).add(t19[j] as usize * 208));
	let t20 = words2(t0);
	stj_u64(live, t18, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(200u64 as usize) as *mut u8).add(t20[j] as usize * 208));
	let t21 = words2(t0);
	stj_u64(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t21[j] as usize * 208));
	let t22 = words2(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(128u64 as usize) as *mut u8).add(t22[j] as usize * 208));
	let t23 = words2(t0);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(132u64 as usize) as *mut u8).add(t23[j] as usize * 208));
	let t24 = words2(t0);
	stj_u64(live, t18, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t24[j] as usize * 208));
	let t25 = words2(t0);
	stj_u64(live, t18, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t25[j] as usize * 208));
	let t26 = words2(t0);
	stj_u64(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t26[j] as usize * 208));
	let t27 = words2(t0);
	stj_u64(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(120u64 as usize) as *mut u8).add(t27[j] as usize * 208));
	for j in 0..8 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *const [u8; 208]).read_unaligned(); } }
	return res;
}

/// `cache_find`.
pub(super) unsafe fn i4aeee474343c4bce(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: u32, x3: *const u8) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = if6cfa2182ee8fe25(l, lid0, live, x0);
	if ((x4) == (0u32)) {
		res = splat(4294967295u32);
		return res;
	}
	x5 = ia472937c579aa773(l, lid0, live, x0);
	let t0 = id5f3bfe3600ac355(l, lid0, live, x1, x2, x3);
	let t1 = splat(x4.wrapping_sub(1u32));
	x6 = t0 & t1;
	let mut t2 = live;
	loop {
		let t3 = splat(if true { u32::MAX } else { 0 });
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4 = splat(4u32);
		let t5 = t4 * x6;
		let t6 = splat(x5);
		let t7 = t6 + t5;
		let t8 = ix_on(t2, t7);
		x7 = ld_u32(x0 as *const u8, t8, 1);
		let t9 = Z2;
		let t10 = ceq_r(x7, t9);
		let t11 = t2 & t10;
		{
			let t12 = splat(4294967295u32);
			res = bsl_r(t11, t12, res);
			live = live & !t11;
		}
		let t13 = t2 & live;
		if any(&t13) {
			let t14: R<2>;
			let t15 = bits(&t13);
			if t15.count_ones() <= 2 {
				let t16 = words2(x7);
				let t17 = words2(x1);
				let mut t18 = [0u32; 8];
				let mut t19 = t15;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = ib7152969f18dc84c(l, lid0, splat(u32::MAX), x0, t16[j], t17[j], x2, x3);
					t18[j] = if t20 { u32::MAX } else { 0 };
				}
				t14 = regs2(t18);
			} else {
				t14 = i3a66735e65fecdee(l, lid0, t13, x0, x7, x1, x2, x3);
			}
			let t21 = t13 & t14;
			{
				res = bsl_r(t21, x7, res);
				live = live & !t21;
			}
		}
		let t22 = t2 & live;
		let t23 = splat(1u32);
		let t24 = x6 + t23;
		let t25 = splat(x4.wrapping_sub(1u32));
		x6 = t24 & t25;
		t2 = t2 & live;
	}
	res
}

/// `kctx`.
pub(super) unsafe fn i4b04de308366e025(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> [[u8; 16]; 8] {
	let [mut x1_8, mut x1_12] = [Z2; 2];
	let mut x1_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1_0 = ld_u64(x0b as *const u8, t1, 64);
	let t2 = addrs_w(x1_0, live);
	let t3 = ix_on(live, t0);
	x1_8 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 64);
	let t4 = ix_on(live, t0);
	x1_12 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t4, 64);
	let mut t5 = [[0u8; 16]; 8];
	let t6 = words4(x1_0);
	let t7 = words2(x1_8);
	let t8 = words2(x1_12);
	for j in 0..8 { (t5[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t8[j]); }
	for j in 0..8 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `ukl_popcount64`.
#[inline]
pub(super) unsafe fn i4b09f1674e15d1ae(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = R(core::array::from_fn(|r| vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r + 2])))))));
	return res;
}

/// `wv_bound`.
pub(super) unsafe fn i4b225621cf991287(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: R<2>, x10: u32) -> R<2> {
    let a0: *const u8 = (x6.wrapping_add(24usize) as *const *const u8).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x11, mut x13, mut x15, mut x16] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	x11 = i57573a10148c7564(l, lid0, live, t0, x9);
	let t1 = i9bf1d2051ef4eca5(l, lid0, live, x11);
	let t2 = live & t1;
	if any(&t2) {
		let t3 = splat64(0u64);
		let t4 = Z2;
		let t5 = iebef691a33830eb9(l, lid0, t2, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t3, t4);
		res = bsl_r(t2, t5, res);
		live = live & !t2;
	}
	if any(&live) {
		let t6 = splat64(x2 as usize as u64);
		let t7 = splat64(x3 as usize as u64);
		let t8 = splat64(x4 as usize as u64);
		let t9 = iota(x8);
		let t10 = i6d88582d45980cf0(l, lid0, live, arg0, x1, t6, t7, t8, x6, x7, t9);
		let t11: R<2>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let t13 = words2(x9);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i33f561c5b039675b(l, lid0, x1, x7, x8.wrapping_add(j as u32), t13[j]);
				t14[j] = if t16 { u32::MAX } else { 0 };
			}
			t11 = regs2(t14);
		} else {
			t11 = i78cd5f7fb48ee51d(l, lid0, live, x1, x7, x8, x9);
		}
		let t17 = live & t11;
		if any(&t17) {
			let t18 = splat(3u32);
			let t19 = ceq_r(x11, t18);
			let t20 = splat(4u32);
			let t21 = ceq_r(x11, t20);
			let t22 = t19 | t21;
			let t23 = t17 & t22;
			{
				let t24 = splat(1u32);
				res = bsl_r(t23, t24, res);
				live = live & !t23;
			}
			let t25 = t17 & live;
			if any(&t25) {
				let t26 = splat(1u32);
				let t27 = cne_r(x11, t26);
				let t28 = splat(2u32);
				let t29 = cne_r(x11, t28);
				let t30 = t27 & t29;
				let t31 = t25 & t30;
				if any(&t31) {
					let t32 = splat64(0u64);
					let t33 = Z2;
					let t34 = iebef691a33830eb9(l, lid0, t31, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t32, t33);
					res = bsl_r(t31, t34, res);
					live = live & !t31;
				}
				let t35 = t25 & live;
				if any(&t35) {
					let t36: R<2>;
					let t37 = bits(&t35);
					if t37.count_ones() <= 2 {
						let mut t38 = [0u32; 8];
						let mut t39 = t37;
						while t39 != 0 {
							let j = t39.trailing_zeros() as usize;
							t39 &= t39 - 1;
							let t40 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 1u32);
							t38[j] = t40;
						}
						t36 = regs2(t38);
					} else {
						let t41 = splat64(x7 as usize as u64);
						t36 = i3440cf059c1b5924(l, lid0, t35, t41, t9, t26);
					}
					let t42 = ix_on(t35, t36);
					x13 = ld_u32(x7 as *const u8, t42, 1);
					let t43 = splat64(arg0 as usize as u64);
					let t44 = splat64(x2 as usize as u64);
					let t45 = splat64(x3 as usize as u64);
					let t46 = splat64(a0 as usize as u64);
					let t47 = i2ef820e611c53292(l, lid0, t35, t43, t44, x13, t45, t46);
					let t48: R<4>;
					let t49 = bits(&t35);
					if t49.count_ones() <= 2 {
						let t50 = words2(x13);
						let mut t51 = [0u32; 16];
						let mut t52 = t49;
						while t52 != 0 {
							let j = t52.trailing_zeros() as usize;
							t52 &= t52 - 1;
							let t53 = i3fb2d955a343f832(l, lid0, splat(u32::MAX), x2, t50[j]);
							let t54: u64 = t53 as u64;
							t51[j] = t54 as u32;
							t51[8 + j] = (t54 >> 32) as u32;
						}
						t48 = regs4(t51);
					} else {
						let t55 = splat64(x2 as usize as u64);
						t48 = ic5c2c3e00dec9560(l, lid0, t35, t55, x13);
					}
					let t56 = iota(0u32);
					let t57: R<2> = R(core::array::from_fn(|r| vmulq_u32(t56[r], vdupq_n_u32(176))));
					let t58: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t56[r], vdupq_n_u32(176))));
					let t59 = cat_w(lo(t57), lo(t58));
					let t60 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t59;
					let t61 = cat_w(lo(t60), hi(t60));
					let t62 = ib731323969991d5f(l, lid0, t35, t10.as_ptr() as *const u8, 0u32, t61, t48, x9);
					res = bsl_r(t35, t62, res);
					live = live & !t35;
				}
			}
		}
		if any(&live) {
			let t63 = splat(1u32);
			let t64 = ceq_r(x11, t63);
			let t65 = live & t64;
			if any(&t65) {
				let t66 = i0957df1fe0ad12f1(l, lid0, t65, t10.as_ptr() as *const u8, 0u32, x9);
				res = bsl_r(t65, t66, res);
				live = live & !t65;
			}
			if any(&live) {
				let t67 = splat(2u32);
				let t68 = ceq_r(x11, t67);
				let t69 = live & t68;
				if any(&t69) {
					let t70 = Z2;
					x15 = t70;
					x16 = t70;
					let t71 = t10.as_ptr() as *const u8;
					let t72 = i023dbd6836918acd(l, lid0, t69, t71, 0u32, x9, &mut x15, &mut x16);
					res = bsl_r(t69, x15, res);
					live = live & !t69;
				}
				if any(&live) {
					let t73 = splat(3u32);
					let t74 = ceq_r(x11, t73);
					let t75 = splat(4u32);
					let t76 = ceq_r(x11, t75);
					let t77 = t74 | t76;
					let t78 = splat(10u32);
					let t79 = ceq_r(x11, t78);
					let t80 = t77 | t79;
					let t81 = live & t80;
					{
						res = bsl_r(t81, t63, res);
						live = live & !t81;
					}
					if any(&live) {
						let t82 = splat64(0u64);
						let t83 = Z2;
						let t84 = iebef691a33830eb9(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t82, t83);
						res = bsl_r(live, t84, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `by_pos`.
#[inline]
pub(super) unsafe fn i4b30c8fc9936e08b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: u32) -> R<2> {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1 = t0 + x1;
	let t2 = iota(x2.wrapping_add(a0));
	res = i4826cab66bce2f14(l, lid0, live, x0, t1, t2);
	return res;
}

/// `atoms_find`.
pub(super) unsafe fn i4b62cc365a9eee01(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u64) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i0770a6795668aa05(l, lid0, live, x0, 0u32);
	let t0 = i0770a6795668aa05(l, lid0, live, x0, 32u32);
	x4 = x3.wrapping_add(t0);
	x5 = i0770a6795668aa05(l, lid0, live, x0, 48u32);
	x6 = ib161abb0e61ee47a(l, lid0, live, x0, 80u32, 8u32);
	x7 = x2.wrapping_shr(32u64 as u32) as u32;
	x8 = (x2 as u32) & x5;
	let mut t1 = live;
	loop {
		let t2 = splat(if true { u32::MAX } else { 0 });
		t1 = t1 & t2;
		if !any(&t1) { break; }
		x9 = (a0.wrapping_add((x6.wrapping_add(8u32.wrapping_mul(x8)) as u64) as usize) as *const u32).read_unaligned();
		if ((x9) == (0u32)) {
			let t3 = splat(4294967295u32);
			res = bsl_r(t1, t3, res);
			live = live & !t1;
		}
		let t4 = t1 & live;
		if any(&t4) {
			x10 = x9.wrapping_sub(1u32);
			let mut t5: bool = (a0.wrapping_add((x6.wrapping_add(8u32.wrapping_mul(x8)).wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() == x7;
			if t5 {
				t5 = x10 >= x3;
			}
			let mut t6: bool = t5;
			if t6 {
				t6 = x10 < x4;
			}
			let mut t7 = splat(if t6 { u32::MAX } else { 0 });
			if (t6) {
				let t8: R<2>;
				let t9 = bits(&t4);
				if t9.count_ones() <= 2 {
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i2bde88909a74ba64(l, lid0, splat(u32::MAX), x0, x10.wrapping_sub(x3), x1);
						t10[j] = vgetq_lane_u32::<0>(t12[0]);
					}
					t8 = regs2(t10);
				} else {
					t8 = i2bde88909a74ba64(l, lid0, t4, x0, x10.wrapping_sub(x3), x1);
				}
				t7 = t8;
			}
			let t13 = t4 & t7;
			{
				let t14 = splat(x10);
				res = bsl_r(t13, t14, res);
				live = live & !t13;
			}
		}
		let t15 = t1 & live;
		x8 = x8.wrapping_add(1u32) & x5;
		t1 = t1 & live;
	}
	res
}

/// `enc_end_field`.
pub(super) unsafe fn i4bc1bbeb77100948(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<6>(x0[r])));
	let t1: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<26>(x0[r])));
	let t2 = cat_w(t0, t1);
	let t3 = splat64((63u64 as usize as *const u8) as usize as u64) + t2;
	let (mut t4xl, mut t4xh, mut t4yl, mut t4yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
	vst1q_u32(t4xl.as_mut_ptr().add(0), t3[0]); vst1q_u32(t4xh.as_mut_ptr().add(0), t3[2]); vst1q_u32(t4yl.as_mut_ptr().add(0), x1[0]); vst1q_u32(t4yh.as_mut_ptr().add(0), Z);
	vst1q_u32(t4xl.as_mut_ptr().add(4), t3[1]); vst1q_u32(t4xh.as_mut_ptr().add(4), t3[3]); vst1q_u32(t4yl.as_mut_ptr().add(4), x1[1]); vst1q_u32(t4yh.as_mut_ptr().add(4), Z);
	for j in 0..8 { let q = (((t4xh[j] as u64) << 32 | t4xl[j] as u64) as u64).checked_div(((t4yh[j] as u64) << 32 | t4yl[j] as u64) as u64).unwrap_or(0) as u64; t4xl[j] = q as u32; t4xh[j] = (q >> 32) as u32; }
	let t5: R<2> = R([vld1q_u32(t4xl.as_ptr().add(0)), vld1q_u32(t4xl.as_ptr().add(4))]);
	let t6: R<2> = R([vld1q_u32(t4xh.as_ptr().add(0)), vld1q_u32(t4xh.as_ptr().add(4))]);
	let t7 = cat_w(t5, t6);
	x3 = t7 + splat64(1u64);
	let t8: R<2> = lo(x2);
	let t9 = lt64(x3, cat_w(t8, Z2));
	let mut t10 = Z2;
	let t11 = live & t9;
	let t12 = live & !t9;
	{
		let t13: R<2> = lo(x3);
		t10 = bsl_r(t11, t13, t10);
	}
	{
		t10 = bsl_r(t12, x2, t10);
	}
	res = t10;
	return res;
}

/// `rec_a`.
pub(super) unsafe fn i4bda9d76e9432d3a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t1, 192);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(88u64 as usize) as *const u8, t3, 192);
	let t5 = x1 * t4;
	let t6 = t5 + x2;
	let t7 = splat(6u32);
	let t8 = t6 * t7;
	let t9 = t8 + x3;
	let t10 = splat(64u32);
	let t11 = t9 * t10;
	res = t2 + t11;
	return res;
}

/// `ch_fn_f`.
#[inline]
pub(super) unsafe fn i4c1cc5e47916e4ac(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(x0 as usize as u64);
	let t1 = splat(1u32);
	let t2 = i964e6830cbee7fa4(l, lid0, live, t0, x1, t1);
	let t3 = splat(255u32);
	res = t2 & t3;
	return res;
}

/// `merge_open_items_n`.
#[inline]
pub(super) unsafe fn i4c4ae921d2e5a9dc(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `order_seal_inner`.
pub(super) unsafe fn i4c569f0060cac15a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let mut x11_116: u32 = 0;
	let mut x11_128: u32 = 0;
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
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		let t11 = i8ad9f81663debd9f(l, lid0, live, arg0, arg1, arg2);
		x11_116 = (t11.as_ptr().wrapping_add(116) as *const u32).read_unaligned();
		x11_128 = (t11.as_ptr().wrapping_add(128) as *const u32).read_unaligned();
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		(x12.wrapping_add(352usize) as *mut u64).write_unaligned(x11_128.wrapping_sub(384u32) as u64);
		ie883873d3317f3e4(l, lid0, live, x12, x11_116);
	}
}

/// `sk_end_few`.
pub(super) unsafe fn i4cae126d0d30f3f4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: u64) {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut x3 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	x3 = x1 & splat64((!4096i64.wrapping_sub(1i64)) as u64);
	x4 = (x0.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
	x5 = ica40f2af5d38ade3(l, lid0, live, x1);
	x6 = ica40f2af5d38ade3(l, lid0, live, x1);
	x7 = 0u32;
	loop {
		if !(x7 < x4) { break; }
		let t0 = ge64s(splat64((x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64), x3);
		let t1 = x5 & t0;
		let t2 = splat64((x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64) - x3;
		let t3 = lt64s(t2, splat64(4096i64 as u64));
		x5 = t1 & t3;
		let t4 = live & x6;
		let mut t5: R<2> = x6;
		if any(&t4) {
			let t6: R<2>;
			let t7 = bits(&t4);
			if t7.count_ones() <= 2 {
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10: i64 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t11 = i19fcaa672e9c3893(l, lid0, splat(u32::MAX), t10);
					t8[j] = if t11 { u32::MAX } else { 0 };
				}
				t6 = regs2(t8);
			} else {
				let t12: i64 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
				let t13 = i19fcaa672e9c3893(l, lid0, t4, t12);
				t6 = splat(if t13 { u32::MAX } else { 0 });
			}
			t5 = bsl_r(t4, t6, t5);
		}
		x6 = t5;
		let t14 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let t15 = live & x5;
	if any(&t15) {
		x8 = 0u32;
		loop {
			if !(x8 < 4096u32) { break; }
			if any(&t15) { (x0.wrapping_add(2384usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32); }
			let t16 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t17 = words4(x3);
		let t18 = bits(&t15);
		if t18 != 0 { let j = 31 - t18.leading_zeros() as usize; (x0.wrapping_add(24usize) as *mut i64).write_unaligned(((t17[8 + j] as u64) << 32 | t17[j] as u64) as i64); }
		if any(&t15) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned(0u64); }
		if any(&t15) { (x0.wrapping_add(40usize) as *mut u64).write_unaligned(0u64); }
		x9 = 0u32;
		loop {
			if !(x9 < x4) { break; }
			let t19: u32;
			if (((x0.wrapping_add(1360usize).wrapping_add((((x9) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) > (0i64)) {
				t19 = 1u32;
			} else {
				t19 = 0u32;
			}
			if any(&t15) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(t19 as u64)); }
			let t20 = splat64((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64) - x3;
			let t21: R<2> = lo(t20);
			let t22 = splat((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u32);
			let t23 = words2(t21);
			stj_u32(t15, t22, |j| (x0.wrapping_add(2384usize) as *mut u32).add(t23[j] as usize) as *mut u8);
			if any(&t15) { (x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64).wrapping_mul((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64))); }
			let t24 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t25: R<2>;
		let t26 = bits(&t15);
		if t26.count_ones() <= 2 {
			let t27 = words4(x1);
			let mut t28 = [0u32; 8];
			let mut t29 = t26;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = ib6c1b771b1ad202b(l, lid0, splat(u32::MAX), x0, ((t27[8 + j] as u64) << 32 | t27[j] as u64) as i64, x2);
				t28[j] = if t30 { u32::MAX } else { 0 };
			}
			t25 = regs2(t28);
		} else {
			t25 = i2aa2da3c20e2ba1b(l, lid0, t15, x0, x1, x2);
		}
		if any(&t15) { (x0.wrapping_add(8usize) as *mut u64).write_unaligned(1u64); }
		if any(&t15) { (x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64); }
	}
	let t31 = live & !x5;
	if any(&t31) {
		let t32 = t31 & x6;
		if any(&t32) {
			let t33 = bits(&t32);
			if t33.count_ones() <= 2 {
				let mut t34 = t33;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					id84be3b65dfadb76(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				id84be3b65dfadb76(l, lid0, t32, x0);
			}
			x10 = 0u32;
			loop {
				if !(x10 < x4) { break; }
				let t35 = bits(&t32);
				if t35.count_ones() <= 2 {
					let mut t36 = t35;
					while t36 != 0 {
						let j = t36.trailing_zeros() as usize;
						t36 &= t36 - 1;
						let t37: i64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
						let t38: u64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
						i86f4914f715e4109(l, lid0, splat(u32::MAX), x0, t37, t38);
					}
				} else {
					let t39: i64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t40: u64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					i86f4914f715e4109(l, lid0, t32, x0, t39, t40);
				}
				let t41 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t42: R<2>;
			let t43 = bits(&t32);
			if t43.count_ones() <= 2 {
				let t44 = words4(x1);
				let mut t45 = [0u32; 8];
				let mut t46 = t43;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = ifa49ba47416eaa35(l, lid0, splat(u32::MAX), x0, ((t44[8 + j] as u64) << 32 | t44[j] as u64) as i64, x2);
					t45[j] = if t47 { u32::MAX } else { 0 };
				}
				t42 = regs2(t45);
			} else {
				t42 = i7d46a77c76a00f34(l, lid0, t32, x0, x1, x2);
			}
		}
		let t48 = t31 & !x6;
		if any(&t48) {
			let t49 = bits(&t48);
			if t49.count_ones() <= 2 {
				let mut t50 = t49;
				while t50 != 0 {
					let j = t50.trailing_zeros() as usize;
					t50 &= t50 - 1;
					i7d8b1704d682291d(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				i7d8b1704d682291d(l, lid0, t48, x0);
			}
			x11 = 0u32;
			loop {
				if !(x11 < x4) { break; }
				let t51 = bits(&t48);
				if t51.count_ones() <= 2 {
					let mut t52 = t51;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53: i64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
						let t54: u64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
						ibbc77d3b7a0c1334(l, lid0, splat(u32::MAX), x0, t53, t54);
					}
				} else {
					let t55: i64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t56: u64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					ibbc77d3b7a0c1334(l, lid0, t48, x0, t55, t56);
				}
				let t57 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t58 = bits(&t48);
			if t58.count_ones() <= 2 {
				let t59 = words4(x1);
				let mut t60 = t58;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					ibbc77d3b7a0c1334(l, lid0, splat(u32::MAX), x0, ((t59[8 + j] as u64) << 32 | t59[j] as u64) as i64, x2);
				}
			} else {
				ia05117e733b86a7c(l, lid0, t48, x0, x1, x2);
			}
			let t61 = bits(&t48);
			if t61.count_ones() <= 2 {
				let mut t62 = t61;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					i994006b7f41d1245(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				i994006b7f41d1245(l, lid0, t48, x0);
			}
		}
	}
}

/// `wv_run_get`.
#[inline]
pub(super) unsafe fn i4cc41b728f0ef811(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>, x4: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = ib71c8d8ca96837e1(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = splat(268435455u32);
	let t2 = x3 & t1;
	res = i1c5ec8f209decd30(l, lid0, live, t0, t2, x4);
	return res;
}

/// `rr_sym_value`.
#[inline]
pub(super) unsafe fn i4cc6d9b977b01ede(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i615bbdcd81715c06(l, lid0, live, x0, x1);
	res = ((x0.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(t0.wrapping_add(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `col_val`.
pub(super) unsafe fn i4cd05dd80ba711de(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = lda_u32(t3, live);
	let t5 = splat(12u32);
	let t6 = x1 + t5;
	let t7: R<2> = lo(t6);
	let t8 = x0 + cat_w(t7, Z2);
	let t9 = lda_u32(t8, live);
	let t10: R<2> = lo(t9);
	let t11 = shl64(cat_w(t10, Z2), 32u64 as u32);
	let t12: R<2> = lo(t4);
	res = cat_w(t12, Z2) | t11;
	return res;
}

/// `cache_find`.
pub(super) unsafe fn i4cdfbbebd37ec974(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: *const u8) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = if6cfa2182ee8fe25(l, lid0, live, x0);
	if ((x4) == (0u32)) {
		res = 4294967295u32;
		return res;
	}
	x5 = ia472937c579aa773(l, lid0, live, x0);
	let t0 = i8b0e142c3b13ecea(l, lid0, live, x1, x2, x3);
	x6 = t0 & x4.wrapping_sub(1u32);
	't1: loop {
		if !true { break; }
		x7 = (x0.wrapping_add((x5.wrapping_add(4u32.wrapping_mul(x6)) as u64) as usize) as *const u32).read_unaligned();
		if ((x7) == (0u32)) {
			res = 4294967295u32;
			return res;
		}
		let t2 = ib7152969f18dc84c(l, lid0, live, x0, x7, x1, x2, x3);
		if t2 {
			res = x7;
			return res;
		}
		x6 = x6.wrapping_add(1u32) & x4.wrapping_sub(1u32);
	}
	res
}


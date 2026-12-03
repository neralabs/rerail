//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `chains_finish_inner`.
pub(super) unsafe fn i2ebc30100b67a487(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: bool = false;
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x46: bool = false;
	let mut x47: u32 = 0;
	let mut x48: u32 = 0;
	let mut x49: u32 = 0;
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
	let mut x66: bool = false;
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
	let mut x77: u32 = 0;
	let mut x78: u32 = 0;
	let mut x79: u32 = 0;
	let mut x80: u32 = 0;
	let mut x81: u32 = 0;
	let mut x82: u32 = 0;
	let mut x83: u32 = 0;
	let mut x11_8: u32 = 0;
	let [mut x21, mut x24, mut x64, mut x65] = [Z2; 4];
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
		let t11 = iad38485758c57298(l, lid0, live, arg0, arg2);
		x11_8 = (t11.as_ptr().wrapping_add(8) as *const u32).read_unaligned();
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i96dd00cb5a01aa24(l, lid0, live, arg0, arg2);
		x14 = (x12.wrapping_add(484usize) as *const u32).read_unaligned();
		x15 = (x12.wrapping_add(480usize) as *const u32).read_unaligned();
		x16 = (x12.wrapping_add(488usize) as *const u32).read_unaligned();
		x17 = (x12.wrapping_add(504usize) as *const u32).read_unaligned();
		x18 = 0u32;
		x19 = 0u32;
		x20 = 0u32;
		x21 = Z2;
		x22 = 0u32;
		x23 = 0u32;
		x24 = splat(0i32 as u32);
		x25 = 0u32;
		x26 = 0u32;
		x27 = 0u32;
		x28 = 0u32;
		x29 = 0u32;
		x30 = 0u32;
		loop {
			if !(x30 < x13) { break; }
			x31 = 1200u32.wrapping_add(16u32.wrapping_mul(x30));
			x32 = (x12.wrapping_add((x31 as u64) as usize) as *const u32).read_unaligned();
			x33 = (x12.wrapping_add((x31.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			x34 = 0i32 != 0;
			let mut t12: bool = (x12.wrapping_add((x31.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() == 0u32;
			if t12 {
				t12 = x33 > 0u32;
			}
			if t12 {
				x35 = (x12.wrapping_add((x16.wrapping_add(4u32.wrapping_mul(x32)) as u64) as usize) as *const u32).read_unaligned();
				let mut t13: bool = (x12.wrapping_add((x35.wrapping_add(20u32) as u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t13 {
					t13 = i6cdff5ca9bcd400c(l, lid0, live, x12, x35);
				}
				x34 = t13;
			}
			let t14: u32;
			if x34 {
				t14 = 1u32;
			} else {
				t14 = 0u32;
			}
			(x12.wrapping_add((x31.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t14);
			let t15 = x30;
			x30 = x30.wrapping_add(1u32);
		}
		x36 = 0u32;
		loop {
			if !(x36 < x13) { break; }
			x37 = 1200u32.wrapping_add(16u32.wrapping_mul(x36));
			let mut t16: bool = ((x12.wrapping_add((x37.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() & 1u32) != 0u32;
			if t16 {
				t16 = iadb4bb4e48cf2d97(l, lid0, live, x12, x13, x16, x36);
			}
			if t16 {
				(x12.wrapping_add((x37.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned((x12.wrapping_add((x37.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() | 2u32);
			}
			let t17 = x36;
			x36 = x36.wrapping_add(1u32);
		}
		x38 = 0u32;
		loop {
			if !(x38 < x13) { break; }
			x39 = 1200u32.wrapping_add(16u32.wrapping_mul(x38));
			let t18 = i3a357f98df726ba0(l, lid0, live, x12, x38);
			let mut t19: bool = t18;
			if t19 {
				t19 = i302f4ba8dc7e3b32(l, lid0, live, x12, x13, x16, x38);
			}
			if t19 {
				(x12.wrapping_add((x39.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned((x12.wrapping_add((x39.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() | 8u32);
			}
			let t20 = x38;
			x38 = x38.wrapping_add(1u32);
		}
		x40 = 0u32;
		loop {
			if !(x40 < x13) { break; }
			x41 = 1200u32.wrapping_add(16u32.wrapping_mul(x40));
			if (((((x12.wrapping_add((((x41).wrapping_add(8u32)) as u64) as usize) as *const u32).read_unaligned()) & (8u32))) != (0u32)) {
				(x12.wrapping_add((x41.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(9u32);
			}
			let t21 = x40;
			x40 = x40.wrapping_add(1u32);
		}
		x42 = 0u32;
		't22: loop {
			if !(x42 < x13) { break; }
			't23: {
				x43 = 1200u32.wrapping_add(16u32.wrapping_mul(x42));
				x44 = (x12.wrapping_add((x43 as u64) as usize) as *const u32).read_unaligned();
				x45 = (x12.wrapping_add((x43.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
				if (((x12.wrapping_add((((x43).wrapping_add(12u32)) as u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
					break 't23;
				}
				x46 = i798d0bea175c5416(l, lid0, live, x12, x13, x16, x42);
				x47 = 0u32;
				't24: loop {
					if !(x47 < x45) { break; }
					't25: {
						x48 = (x12.wrapping_add((x16.wrapping_add(4u32.wrapping_mul(x44.wrapping_add(x47))) as u64) as usize) as *const u32).read_unaligned();
						x49 = i991df96d0f74333b(l, lid0, live, x12, x48);
						let mut t26: bool = x46;
						if t26 {
							t26 = x49 == 3u32;
						}
						if t26 {
							break 't25;
						}
						if ((x49) == (0u32)) {
							let t27 = x25;
							x25 = x25.wrapping_add(1u32);
						} else {
							if ((x49) == (1u32)) {
								let t28 = x26;
								x26 = x26.wrapping_add(1u32);
							} else {
								if ((x49) == (2u32)) {
									let t29 = x27;
									x27 = x27.wrapping_add(1u32);
								} else {
									let t30 = x28;
									x28 = x28.wrapping_add(1u32);
								}
							}
						}
						let mut t31: bool = x49 == 2u32;
						if t31 {
							t31 = iecf19dd5ebd43626(l, lid0, live, x12, x13, x16, x48);
						}
						if t31 {
							let t32 = x29;
							x29 = x29.wrapping_add(1u32);
						}
					}
					let t33 = x47;
					x47 = x47.wrapping_add(1u32);
				}
			}
			let t34 = x42;
			x42 = x42.wrapping_add(1u32);
		}
		x50 = x17;
		x51 = x50.wrapping_add(4u32.wrapping_mul(x25));
		x52 = x51.wrapping_add(4u32.wrapping_mul(x26));
		x53 = x52.wrapping_add(4u32.wrapping_mul(x27));
		x54 = 0u32;
		x55 = 0u32;
		x56 = x29;
		x57 = 0u32;
		x58 = 0u32;
		x59 = 0u32;
		't35: loop {
			if !(x59 < x13) { break; }
			't36: {
				x60 = 1200u32.wrapping_add(16u32.wrapping_mul(x59));
				x61 = (x12.wrapping_add((x60 as u64) as usize) as *const u32).read_unaligned();
				x62 = (x12.wrapping_add((x60.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
				x63 = (x12.wrapping_add((x60.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
				if ((x63) != (0u32)) {
					let t37 = x18;
					x18 = x18.wrapping_add(1u32);
					let t38 = idf479d7f8e343e6f(l, lid0, live, arg0, x11_8, x59, 0u32);
					x64 = lo(t38);
					let t39 = idf479d7f8e343e6f(l, lid0, live, arg0, x11_8, x59, 1u32);
					x65 = lo(t39);
					let t40: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x64[r]), vreinterpretq_s32_u32(x24[r]))));
					let t41: R<2> = R(core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if x20 == 0u32 { u32::MAX } else { 0 }), t40[r])));
					let t42 = ceq_r(x64, x24);
					let t43 = clt_r(x65, x21);
					let t44 = t42 & t43;
					let t45 = t41 | t44;
					let t46 = t45 & live;
					if any(&t46) {
						x24 = x64;
						x21 = x65;
						x20 = x63;
					}
					break 't36;
				}
				x66 = i798d0bea175c5416(l, lid0, live, x12, x13, x16, x59);
				x67 = 0u32;
				't47: loop {
					if !(x67 < x62) { break; }
					't48: {
						x68 = (x12.wrapping_add((x16.wrapping_add(4u32.wrapping_mul(x61.wrapping_add(x67))) as u64) as usize) as *const u32).read_unaligned();
						x69 = (x12.wrapping_add((x68.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
						x70 = x68.wrapping_add(48u32);
						x71 = i991df96d0f74333b(l, lid0, live, x12, x68);
						let mut t49: bool = x66;
						if t49 {
							t49 = x71 == 3u32;
						}
						if t49 {
							break 't48;
						}
						x72 = (x12.wrapping_add((x68.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
						x73 = 4294967295u32;
						x74 = 0u32;
						loop {
							let mut t50: bool = x74 < 8u32;
							if t50 {
								t50 = x73 == 4294967295u32;
							}
							if !t50 { break; }
							let mut t51: bool = x72 != 0u32;
							if t51 {
								t51 = (x12.wrapping_add((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(x74))) as u64) as usize) as *const u32).read_unaligned() == x72;
							}
							if t51 {
								x73 = x74;
							}
							let t52 = x74;
							x74 = x74.wrapping_add(1u32);
						}
						(x12.wrapping_add((x68.wrapping_add(44u32) as u64) as usize) as *mut u32).write_unaligned(x73);
						let mut t53: bool = x73 == 4294967295u32;
						if t53 {
							t53 = x71 == 0u32;
						}
						if t53 {
							let t54 = x23;
							x23 = x23.wrapping_add(1u32);
						}
						if (((x12.wrapping_add((((x68).wrapping_add(28u32)) as u64) as usize) as *const u32).read_unaligned()) > (x22)) {
							x22 = (x12.wrapping_add((x68.wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned();
						}
						if ((x71) == (0u32)) {
							let t55 = x54;
							x54 = x54.wrapping_add(1u32);
							(x12.wrapping_add((x50.wrapping_add(4u32.wrapping_mul(t55)) as u64) as usize) as *mut u32).write_unaligned(x61.wrapping_add(x67));
						} else {
							if ((x71) == (1u32)) {
								let t56 = x55;
								x55 = x55.wrapping_add(1u32);
								(x12.wrapping_add((x51.wrapping_add(4u32.wrapping_mul(t56)) as u64) as usize) as *mut u32).write_unaligned(x61.wrapping_add(x67));
							} else {
								let mut t57: bool = x71 == 2u32;
								if t57 {
									t57 = iecf19dd5ebd43626(l, lid0, live, x12, x13, x16, x68);
								}
								if t57 {
									let t58 = x58;
									x58 = x58.wrapping_add(1u32);
									(x12.wrapping_add((x52.wrapping_add(4u32.wrapping_mul(t58)) as u64) as usize) as *mut u32).write_unaligned(x61.wrapping_add(x67));
								} else {
									if ((x71) == (2u32)) {
										let t59 = x56;
										x56 = x56.wrapping_add(1u32);
										(x12.wrapping_add((x52.wrapping_add(4u32.wrapping_mul(t59)) as u64) as usize) as *mut u32).write_unaligned(x61.wrapping_add(x67));
									} else {
										let t60 = x57;
										x57 = x57.wrapping_add(1u32);
										(x12.wrapping_add((x53.wrapping_add(4u32.wrapping_mul(t60)) as u64) as usize) as *mut u32).write_unaligned(x61.wrapping_add(x67));
									}
								}
							}
						}
						x75 = 0u32;
						loop {
							if !(x75 < x69) { break; }
							x76 = (x12.wrapping_add((x70 as u64) as usize) as *const u32).read_unaligned();
							x77 = (x12.wrapping_add((x70.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
							x78 = (x12.wrapping_add((x70.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
							x79 = (x12.wrapping_add((x70.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
							x80 = (x12.wrapping_add((x70.wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned();
							let mut t61: bool = x76 != 5u32;
							if t61 {
								t61 = x76 != 7u32;
							}
							let mut t62: bool = t61;
							if t62 {
								t62 = (x79 & 255u32) == 255u32;
							}
							let mut t63: bool = t62;
							if t63 {
								t63 = x80 != 0u32;
							}
							let mut t64: bool = t63;
							if t64 {
								t64 = ia5b9de273040220f(l, lid0, live, x12, x14, x15, x77, x78 | x80.wrapping_shl(16u32 as u32));
							}
							if t64 {
								let t65 = x19;
								x19 = x19.wrapping_add(1u32);
							}
							x81 = 0u32;
							x82 = 0u32;
							loop {
								if !(x82 < x78) { break; }
								x83 = (x12.wrapping_add((x70.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x82)))) as u64) as usize) as *const u32).read_unaligned();
								let mut t66: bool = x83 == 1u32;
								if !t66 {
									t66 = x83 == 4u32;
								}
								let mut t67: bool = t66;
								if !t67 {
									t67 = x83 == 5u32;
								}
								if t67 {
									x81 = x81 | 1u32.wrapping_shl(x82 as u32);
								}
								let t68 = x82;
								x82 = x82.wrapping_add(1u32);
							}
							let mut t69: bool = x76 == 1u32;
							if t69 {
								t69 = (x79.wrapping_shr(16u32 as u32) & 1u32) != 0u32;
							}
							let mut t70: bool = t69;
							if t70 {
								t70 = (x79 & 255u32) == 255u32;
							}
							let mut t71: bool = t70;
							if t71 {
								t71 = x81 != 0u32;
							}
							let mut t72: bool = t71;
							if t72 {
								t72 = ia5b9de273040220f(l, lid0, live, x12, x14, x15, x77, x78 | x81.wrapping_shl(16u32 as u32));
							}
							if t72 {
								let t73 = x19;
								x19 = x19.wrapping_add(1u32);
							}
							x70 = x70.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x78))));
							let t74 = x75;
							x75 = x75.wrapping_add(1u32);
						}
						if x66 {
							(x12.wrapping_add((x70.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned((x12.wrapping_add((x70.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() | 16777216u32);
						}
					}
					let t75 = x67;
					x67 = x67.wrapping_add(1u32);
				}
			}
			let t76 = x59;
			x59 = x59.wrapping_add(1u32);
		}
		(x12.wrapping_add(476usize) as *mut u32).write_unaligned(x19);
		(x12.wrapping_add(460usize) as *mut u32).write_unaligned(x18);
		(x12.wrapping_add(496usize) as *mut u32).write_unaligned(x22);
		(x12.wrapping_add(500usize) as *mut u32).write_unaligned(x25);
		(x12.wrapping_add(504usize) as *mut u32).write_unaligned(x50);
		(x12.wrapping_add(512usize) as *mut u32).write_unaligned(x26);
		(x12.wrapping_add(516usize) as *mut u32).write_unaligned(x51);
		(x12.wrapping_add(520usize) as *mut u32).write_unaligned(x27);
		(x12.wrapping_add(524usize) as *mut u32).write_unaligned(x52);
		(x12.wrapping_add(528usize) as *mut u32).write_unaligned(x28);
		(x12.wrapping_add(532usize) as *mut u32).write_unaligned(x53);
		(x12.wrapping_add(508usize) as *mut u32).write_unaligned(x23);
		(x12.wrapping_add(536usize) as *mut u32).write_unaligned(x29);
		if ((x20) != (0u32)) {
			(x12.wrapping_add(464usize) as *mut u32).write_unaligned(x20);
			let t77 = bits(&live);
			if t77 != 0 {
			    let j = 31 - t77.leading_zeros() as usize;
			    (x12.wrapping_add(468usize) as *mut u32).write_unaligned(words2(x24)[j]);
			}
			let t78 = bits(&live);
			if t78 != 0 {
			    let j = 31 - t78.leading_zeros() as usize;
			    (x12.wrapping_add(472usize) as *mut u32).write_unaligned(words2(x21)[j]);
			}
		}
		(arg5.wrapping_add(102u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x12.wrapping_add(492usize) as *const u32).read_unaligned().wrapping_sub(320u32));
		if ((x18) != (0u32)) {
			(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | x20);
		}
	}
}

/// `ch_item_reads`.
pub(super) unsafe fn i2edbf01039f4435c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x4 = (x0.wrapping_add((x1.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned())) as u64) as usize) as *const u32).read_unaligned();
	x5 = x4.wrapping_add(48u32);
	x6 = 0u32;
	x7 = (x0.wrapping_add((x4.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	't0: loop {
		if !(x6 < x7) { break; }
		let mut t1: bool = (x0.wrapping_add((x5.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() == x3;
		if t1 {
			t1 = ((x0.wrapping_add((x5.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() & 255u32) == 255u32;
		}
		if t1 {
			res = 1i32 != 0;
			return res;
		}
		x5 = x5.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((x5.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
		let t2 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = 0i32 != 0;
	return res;
}

/// `clif_f16_end_stated`.
#[inline]
pub(super) unsafe fn i2ef7c4dd2d25830d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i8761ef5d4acfda15(l, lid0, live, x0, x1, x2);
	let t1 = i3450803694a4acbb(l, lid0, live, x0, x1, x2);
	res = t0 + t1;
	return res;
}

/// `rr_sym_text`.
#[inline]
pub(super) unsafe fn i2f4392dda65280d4(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ie527b10443531526(l, lid0, live, &mut (*x0), x1);
	let t1 = (*x0)[2] + t0;
	res = lda_u32(t1, live);
	return res;
}

/// `delta_work`.
pub(super) unsafe fn i2f5f39f1efc582e8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<4> {
	let [mut x1, mut x2] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x1 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64(8u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	let t3 = x1 - splat64(1u64);
	let t4 = t3 * splat64(32u64);
	x2 = t1 + t4;
	let t5 = addrs_w(x2, live);
	let t6 = ne64(x1, splat64(0u64));
	let t7 = ldj_u32(|j| (t5[j] as *const u8) as *const u8);
	let t8 = splat(4294967295u32);
	let t9 = ceq_r(t7, t8);
	let t10 = t6 & t9;
	let mut t11 = Z4;
	let t12 = live & t10;
	let t13 = live & !t10;
	{
		let t14 = x2 + splat64(16u64);
		let t15: [usize; 8] = core::array::from_fn(|j| t5[j].wrapping_add(16u64 as u64 as usize));
		let t16 = ldj_u64(|j| (t15[j] as *const u8) as *const u8);
		let t17 = t16 + splat64(320u64);
		t11 = bsl_w(t12, t17, t11);
	}
	{
		let t18 = splat64(0u64);
		t11 = bsl_w(t13, t18, t11);
	}
	res = t11;
	return res;
}

/// `parts_len`.
#[inline]
pub(super) unsafe fn i2f8ba3661375c634(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (x0.wrapping_add(328usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `own_bloom_hash`.
pub(super) unsafe fn i2fafd149ba1b8105(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut x7: u32 = 0;
	let mut x4 = Z2;
	let [mut x5, mut x6] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	x4 = i2b3d2f33c87cdced(l, lid0, live, x1, x2);
	let t0 = i23cceac276089d8e(l, lid0, live, x1, x2, 0u32);
	x5 = iaace7c4c811772a6(l, lid0, live, x0b, x0i, x3, t0);
	let t1 = splat(1u32);
	let t2 = cgt_r(x4, t1);
	let t3 = live & t2;
	if any(&t3) {
		x6 = splat64(2611923443488327891u64);
		x7 = 0u32;
		let mut t4 = t3;
		loop {
			let t5 = splat(x7);
			let t6 = clt_r(t5, x4);
			t4 = t4 & t6;
			if !any(&t4) { break; }
			let t7: R<2>;
			let t8 = bits(&t4);
			if t8.count_ones() <= 2 {
				let t9 = words4(x1);
				let t10 = words2(x2);
				let mut t11 = [0u32; 8];
				let mut t12 = t8;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					let t13 = i439450e6d7138323(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], x7);
					t11[j] = t13;
				}
				t7 = regs2(t11);
			} else {
				t7 = i23cceac276089d8e(l, lid0, t4, x1, x2, x7);
			}
			let t14 = iaace7c4c811772a6(l, lid0, t4, x0b, x0i, x3, t7);
			let t15: R<4>;
			let t16 = bits(&t4);
			if t16.count_ones() <= 2 {
				let t17 = words4(x6);
				let t18 = words4(t14);
				let mut t19 = [0u32; 16];
				let mut t20 = t16;
				while t20 != 0 {
					let j = t20.trailing_zeros() as usize;
					t20 &= t20 - 1;
					let t21 = i643aab572f1ef094(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t17[8 + j] as u64) << 32 | t17[j] as u64, (t18[8 + j] as u64) << 32 | t18[j] as u64);
					let t22: u64 = t21;
					t19[j] = t22 as u32;
					t19[8 + j] = (t22 >> 32) as u32;
				}
				t15 = regs4(t19);
			} else {
				let t23 = splat64(0u64);
				t15 = icc0936314fd6ce59(l, lid0, t4, t23, 0u32, x6, t14);
			}
			x6 = bsl_w(t4, t15, x6);
			let t24 = t4 & live;
			let t25 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t26: R<4>;
		let t27 = bits(&t3);
		if t27.count_ones() <= 2 {
			let t28 = words4(x6);
			let mut t29 = [0u32; 16];
			let mut t30 = t27;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = i643aab572f1ef094(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t28[8 + j] as u64) << 32 | t28[j] as u64, 24301u64);
				let t32: u64 = t31;
				t29[j] = t32 as u32;
				t29[8 + j] = (t32 >> 32) as u32;
			}
			t26 = regs4(t29);
		} else {
			let t33 = splat64(0u64);
			let t34 = splat64(24301u64);
			t26 = icc0936314fd6ce59(l, lid0, t3, t33, 0u32, x6, t34);
		}
		x5 = bsl_w(t3, t26, x5);
	}
	res = i25de595641eb1ce0(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u32, x5);
	return res;
}

/// `sw_of`.
pub(super) unsafe fn i2fe4c665d2f99699(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> [u8; 104] {
    let a0: u32 = (x1.wrapping_add(36usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x1.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x3 = [0u8; 104];
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x4_0: u32 = 0;
	let mut x4_8: u32 = 0;
	let mut x4_12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 104] = [0u8; 104];
	if !any(&live) { return res; }
	((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x0);
	let t0 = i506ec0c0a150216d(l, lid0, live, x1);
	x4_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x4_8 = (t0.as_ptr().wrapping_add(8) as *const u32).read_unaligned();
	x4_12 = (t0.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
	x5 = a0;
	x6 = x4_0.wrapping_add(x4_8).wrapping_mul(x2);
	let t1 = id485d043f084d5f2(l, lid0, live, 320u32);
	x7 = t1.wrapping_add(4194304u32);
	x8 = x5.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut u32).write_unaligned(x7);
	x7 = id485d043f084d5f2(l, lid0, live, x7.wrapping_add(8u32.wrapping_mul(x5)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(12usize) as *mut u32).write_unaligned(x7);
	x7 = id485d043f084d5f2(l, lid0, live, x7.wrapping_add(8u32.wrapping_mul(x8.wrapping_add(1u32))));
	((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut u32).write_unaligned(x7);
	let t2 = i407b4bff98b9e255(l, lid0, live, x5);
	x7 = id485d043f084d5f2(l, lid0, live, x7.wrapping_add(16u32.wrapping_mul(t2)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(20usize) as *mut u32).write_unaligned(x7);
	x7 = id485d043f084d5f2(l, lid0, live, x7.wrapping_add(8u32.wrapping_mul(x6)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut u32).write_unaligned(x7);
	x7 = id485d043f084d5f2(l, lid0, live, x7.wrapping_add(4u32.wrapping_mul(x6)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(28usize) as *mut u32).write_unaligned(x7);
	x7 = id485d043f084d5f2(l, lid0, live, x7.wrapping_add(4u32.wrapping_mul(x6)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut u32).write_unaligned(x2);
	let t3 = i20fd5c7dce12d036(l, lid0, live, x1);
	((x3.as_mut_ptr() as *const u8).wrapping_add(68usize) as *mut u32).write_unaligned(t3);
	((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut u32).write_unaligned((a1.wrapping_add(12usize) as *const u32).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(76usize) as *mut u32).write_unaligned(x4_12);
	((x3.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned(x4_8);
	((x3.as_mut_ptr() as *const u8).wrapping_add(84usize) as *mut u32).write_unaligned(x4_0);
	((x3.as_mut_ptr() as *const u8).wrapping_add(88usize) as *mut u32).write_unaligned(x2.wrapping_add(128u32).wrapping_sub(1u32).checked_div(128u32).unwrap_or(0));
	((x3.as_mut_ptr() as *const u8).wrapping_add(92usize) as *mut u32).write_unaligned(x2.wrapping_add(128u32).checked_div(128u32).unwrap_or(0));
	let t4: u32;
	if ((((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u32).read_unaligned()) == (2u32)) {
		t4 = x2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
	} else {
		t4 = 1u32;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut u32).write_unaligned(t4);
	let t5: u32;
	if ((((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u32).read_unaligned()) == (0u32)) {
		t5 = 0u32;
	} else {
		t5 = ((x3.as_mut_ptr() as *const u8).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add(2u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned()));
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(100usize) as *mut u32).write_unaligned(t5);
	let t6: u32;
	if ((((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u32).read_unaligned()) == (2u32)) {
		t6 = 2u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(68usize) as *const u32).read_unaligned()).wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(96usize) as *const u32).read_unaligned());
	} else {
		t6 = 4u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(68usize) as *const u32).read_unaligned()).wrapping_add(6u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(76usize) as *const u32).read_unaligned()));
	}
	x9 = t6;
	((x3.as_mut_ptr() as *const u8).wrapping_add(36usize) as *mut u32).write_unaligned(x7);
	let t7: u32 = x7.wrapping_add(384u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(100usize) as *const u32).read_unaligned()).wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(88usize) as *const u32).read_unaligned()));
	x7 = id485d043f084d5f2(l, lid0, live, t7);
	((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(x7);
	let t8: u32 = x7.wrapping_add(768u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(100usize) as *const u32).read_unaligned()).wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(96usize) as *const u32).read_unaligned()));
	x7 = id485d043f084d5f2(l, lid0, live, t8);
	((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(x7);
	let t9: u32 = x7.wrapping_add(128u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(76usize) as *const u32).read_unaligned()).wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(92usize) as *const u32).read_unaligned()));
	x7 = id485d043f084d5f2(l, lid0, live, t9);
	((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(x7);
	let t10: u32 = x7.wrapping_add(256u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(76usize) as *const u32).read_unaligned()));
	x7 = id485d043f084d5f2(l, lid0, live, t10);
	((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(x7);
	let t11: u32 = x7.wrapping_add(4u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_mul(x2.wrapping_add(1u32)));
	x7 = id485d043f084d5f2(l, lid0, live, t11);
	((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned(x7);
	let t12: u32 = x7.wrapping_add(8u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_mul(x2));
	x7 = id485d043f084d5f2(l, lid0, live, t12);
	((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned(x7);
	x7 = id485d043f084d5f2(l, lid0, live, x7.wrapping_add(64u32).wrapping_add(32u32.wrapping_mul(x9)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut u32).write_unaligned(x7);
	res = ((x3.as_mut_ptr() as *const u8) as *const [u8; 104]).read_unaligned();
	return res;
}

/// `k0_pass_place_items_inner`.
pub(super) unsafe fn i3011e7344017f698(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					id0cf9d0055c9bfeb(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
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
							let t24 = i7d6847bffe6158c0(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i7d6847bffe6158c0(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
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

/// `k0_pass_count_items_n`.
pub(super) unsafe fn i302237a936e4d3b5(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = ib13af61765e5a2b3(l, lid0, live, arg0, x2);
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = i6416d751ff0676a5(l, lid0, live, x7);
	res = i1bb0b02f9dad0f9f(l, lid0, live, x6, x9);
	return res;
}

/// `merge_encruns_items_inner`.
pub(super) unsafe fn i302b9a24a7acb722(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					id0cf9d0055c9bfeb(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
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
							let t24 = i044f07b2fefd1ff4(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i044f07b2fefd1ff4(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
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

/// `ch_negates_own`.
pub(super) unsafe fn i302f4ba8dc7e3b32(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x4 = i11e4c49613bc6079(l, lid0, live, x0, x2, x3);
	x5 = (x0.wrapping_add((x2.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x3)) as u64) as usize) as *const u32).read_unaligned())) as u64) as usize) as *const u32).read_unaligned();
	x6 = x5.wrapping_add(48u32);
	x7 = 0u32;
	x8 = (x0.wrapping_add((x5.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	't0: loop {
		if !(x7 < x8) { break; }
		x9 = (x0.wrapping_add((x6.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
		x10 = (x0.wrapping_add((x6.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
		let mut t1: bool = (x10.wrapping_shr(16u32 as u32) & 1u32) != 0u32;
		if t1 {
			t1 = (x10 & 255u32) == 255u32;
		}
		let mut t2: bool = t1;
		if t2 {
			let mut t3: bool = x9 == x4;
			if !t3 {
				t3 = i165aac099f28d54b(l, lid0, live, x0, x1, x2, x9, x4);
			}
			t2 = t3;
		}
		if t2 {
			res = 1i32 != 0;
			return res;
		}
		x6 = x6.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((x6.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
		let t4 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	res = 0i32 != 0;
	return res;
}

/// `wave_source_scan_inner`.
pub(super) unsafe fn i306121bccd351636(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: *const u8 = core::ptr::null();
	let mut x24: *const u8 = core::ptr::null();
	let mut x25: *const u8 = core::ptr::null();
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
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
		x11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = ib088d4c63183690b(l, lid0, live, x12);
		x14 = 0u32;
		x15 = 0u32;
		x16 = 0u32;
		x17 = i6c8d9ff3a92adc0d(l, lid0, live, x11);
		x18 = (arg2 as *const u32).read_unaligned();
		x19 = 0u32;
		't11: loop {
			if !(x19 < x13) { break; }
			't12: {
				let t13 = i42df9b8a8d868343(l, lid0, live, x12, x19, 3u32);
				x20 = (x12.wrapping_add((t13 as u64) as usize) as *const u32).read_unaligned();
				if (((x20).wrapping_shr((28u32) as u32)) != (1u32)) {
					break 't12;
				}
				let t14 = i9568d7140582a59f(l, lid0, live, x11, x12, x19, x18);
				if t14 {
					x15 = x15.wrapping_add(x20 & 268435455u32);
				} else {
					x14 = x14.wrapping_add(x20 & 268435455u32);
					let t15 = x16;
					x16 = x16.wrapping_add(1u32);
				}
			}
			let t16 = x19;
			x19 = x19.wrapping_add(1u32);
		}
		let t17: u32;
		if (((arg2.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
			t17 = 0u32;
		} else {
			let t18 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t17 = ib088d4c63183690b(l, lid0, live, t18);
		}
		x21 = t17;
		let t19 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x22 = ib088d4c63183690b(l, lid0, live, t19);
		let t20: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x17).wrapping_mul(x21.wrapping_add(x14))) as u64;
		let t21 = i8e0c80718530827d(l, lid0, live, arg5, 4u32, t20);
		if !(t21) {
			return;
		}
		let t22: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x17).wrapping_mul(x22.wrapping_add(x15))) as u64;
		let t23 = i8e0c80718530827d(l, lid0, live, arg5, 7u32, t22);
		if !(t23) {
			return;
		}
		x23 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x24 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x25 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x26 = x21;
		x27 = x22;
		x28 = 0u32;
		't24: loop {
			if !(x28 < x13) { break; }
			't25: {
				let t26 = i42df9b8a8d868343(l, lid0, live, x12, x28, 3u32);
				x29 = (x12.wrapping_add((t26 as u64) as usize) as *const u32).read_unaligned();
				if (((x29).wrapping_shr((28u32) as u32)) != (1u32)) {
					break 't25;
				}
				let t27 = i9568d7140582a59f(l, lid0, live, x11, x12, x28, x18);
				if t27 {
					let t28 = i42df9b8a8d868343(l, lid0, live, x12, x28, 3u32);
					(x12.wrapping_add((t28 as u64) as usize) as *mut u32).write_unaligned(268435456u32 | x27);
					x27 = x27.wrapping_add(x29 & 268435455u32);
				} else {
					let t29 = i42df9b8a8d868343(l, lid0, live, x12, x28, 3u32);
					(x12.wrapping_add((t29 as u64) as usize) as *mut u32).write_unaligned(268435456u32 | x26);
					x26 = x26.wrapping_add(x29 & 268435455u32);
				}
			}
			let t30 = x28;
			x28 = x28.wrapping_add(1u32);
		}
		(x23.wrapping_add(320usize) as *mut u32).write_unaligned(x26);
		(x23.wrapping_add(324usize) as *mut u32).write_unaligned(x17);
		(x24.wrapping_add(320usize) as *mut u32).write_unaligned(x27);
		(x24.wrapping_add(324usize) as *mut u32).write_unaligned(x17);
		let mut t31: bool = 1u32 == 1u32;
		if !t31 {
			t31 = 1u32 == 2u32;
		}
		let mut t32: bool = t31;
		if !t32 {
			t32 = 1u32 == 3u32;
		}
		if t32 {
			(x25.wrapping_add(336usize) as *mut u64).write_unaligned((x25.wrapping_add(336usize) as *const u64).read_unaligned().wrapping_add(x16 as u64));
		}
	}
}

/// `member_kills`.
pub(super) unsafe fn i306aa01d6508df8e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = i3146a318632fbd1d(l, lid0, t5, x0b, x0i, x1b, x1i, x3);
		let t8 = splat(0i32 as u32);
		let t9: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t7[r]), vreinterpretq_s32_u32(t8[r]))));
		let t10: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t9[r])));
		t4 = bsl_r(t5, t10, t4);
	}
	if any(&t6) {
		let t11 = ia03d76c79544e6d7(l, lid0, t6, x0b, x0i, x2, x3);
		let t12: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t11[r])));
		t4 = bsl_r(t6, t12, t4);
	}
	res = tst_r(t4, t4);
	return res;
}

/// `k0_text`.
pub(super) unsafe fn i30b1449c4dfc3628(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = iota(x0i);
	let t1: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
	let t2: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	let t6 = i39548da37fca9810(l, lid0, live, t5, x1);
	res = cat_w(lo(t6), Z2);
	return res;
}

/// `wv_xoutputs`.
pub(super) unsafe fn i30b45ad94e7e0a37(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<2>, x3: R<4>, x4: R<2>) -> R<2> {
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 88);
	x5 = i57573a10148c7564(l, lid0, live, t2, x2);
	let t3 = splat(1u32);
	let t4 = ceq_r(x5, t3);
	let t5 = splat(2u32);
	let t6 = ceq_r(x5, t5);
	let t7 = t4 | t6;
	let t8 = live & t7;
	if any(&t8) {
		let t9 = idf8bb15231b241d4(l, lid0, t8, x0b, x0i, x2, 0i32 != 0, x3, x4);
		res = bsl_r(t8, t9, res);
		live = live & !t8;
	}
	if any(&live) {
		let t10 = splat(7u32);
		let t11 = ceq_r(x5, t10);
		let t12 = live & t11;
		if any(&t12) {
			let t13 = i4a376b9b39a4c2a5(l, lid0, t12, x0b, x0i, x1, x2);
			let mut t14 = Z2;
			let t15 = t12 & t13;
			let t16 = t12 & !t13;
			{
				t14 = bsl_r(t15, t3, t14);
			}
			{
				let t17 = Z2;
				t14 = bsl_r(t16, t17, t14);
			}
			x6 = bsl_r(t12, t14, x6);
		}
		let t18 = live & !t11;
		if any(&t18) {
			let t19 = splat(4u32);
			let t20 = ceq_r(x5, t19);
			let t21 = t18 & t20;
			let mut t22: R<2> = t20;
			if any(&t21) {
				let t23 = ix_on(t21, t0);
				let t24 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t23, 88);
				let t25: R<2>;
				let t26 = bits(&t21);
				if t26.count_ones() <= 2 {
					let t27 = words4(t24);
					let t28 = words2(x2);
					let mut t29 = [0u32; 8];
					let mut t30 = t26;
					while t30 != 0 {
						let j = t30.trailing_zeros() as usize;
						t30 &= t30 - 1;
						let t31 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t27[8 + j] as u64) << 32 | t27[j] as u64) as usize as *const u8, t28[j]);
						t29[j] = t31;
					}
					t25 = regs2(t29);
				} else {
					t25 = i781c451ddbdf025e(l, lid0, t21, t24, x2);
				}
				let t32 = ceq_r(t25, t19);
				t22 = bsl_r(t21, t32, t22);
			}
			let t33 = t18 & t22;
			if any(&t33) {
				let t34 = ice21b1d2e36d7d16(l, lid0, t33, x0b, x0i, x2, 0u32);
				let t35 = !t34;
				let t36 = t33 & t35;
				let mut t37: R<2> = t35;
				if any(&t36) {
					let t38 = ice21b1d2e36d7d16(l, lid0, t36, x0b, x0i, x2, 1u32);
					let t39 = !t38;
					t37 = bsl_r(t36, t39, t37);
				}
				let mut t40 = Z2;
				let t41 = t33 & t37;
				let t42 = t33 & !t37;
				{
					t40 = bsl_r(t41, t3, t40);
				}
				{
					let t43 = Z2;
					t40 = bsl_r(t42, t43, t40);
				}
				x6 = bsl_r(t33, t40, x6);
			}
			let t44 = t18 & !t22;
			if any(&t44) {
				let t45 = splat(3u32);
				let t46 = ceq_r(x5, t45);
				let t47 = ceq_r(x5, t19);
				let t48 = t46 | t47;
				let t49 = t44 & t48;
				if any(&t49) {
					let t50 = splat64(0u64);
					let t51 = Z2;
					let t52 = idf8bb15231b241d4(l, lid0, t49, x0b, x0i, x2, 1i32 != 0, t50, t51);
					let t53 = cgt_r(t52, t51);
					let t54 = ix_on(t49, t0);
					let t55 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t54, 88);
					let t56: R<2>;
					let t57 = bits(&t49);
					if t57.count_ones() <= 2 {
						let t58 = words4(t55);
						let t59 = words2(x2);
						let mut t60 = [0u32; 8];
						let mut t61 = t57;
						while t61 != 0 {
							let j = t61.trailing_zeros() as usize;
							t61 &= t61 - 1;
							let t62 = ia5d73a627542e81d(l, lid0, splat(u32::MAX), ((t58[8 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, t59[j]);
							t60[j] = if t62 { u32::MAX } else { 0 };
						}
						t56 = regs2(t60);
					} else {
						t56 = i263e13c2604cb973(l, lid0, t49, t55, x2);
					}
					let t63: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t53[r])));
					let t64: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t56[r])));
					let t65 = cne_r(t63, t64);
					let mut t66 = Z2;
					let t67 = t49 & t65;
					let t68 = t49 & !t65;
					{
						t66 = bsl_r(t67, t3, t66);
					}
					{
						t66 = bsl_r(t68, t51, t66);
					}
					x6 = bsl_r(t49, t66, x6);
				}
				let t69 = t44 & !t48;
				if any(&t69) {
					let t70 = ix_on(t69, t0);
					let t71 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t70, 88);
					let t72: R<2>;
					let t73 = bits(&t69);
					if t73.count_ones() <= 2 {
						let t74 = words4(t71);
						let t75 = words2(x2);
						let mut t76 = [0u32; 8];
						let mut t77 = t73;
						while t77 != 0 {
							let j = t77.trailing_zeros() as usize;
							t77 &= t77 - 1;
							let t78 = ifb066e14d7cc12e7(l, lid0, splat(u32::MAX), ((t74[8 + j] as u64) << 32 | t74[j] as u64) as usize as *const u8, t75[j]);
							t76[j] = t78;
						}
						t72 = regs2(t76);
					} else {
						t72 = i64766a7a4af7cd88(l, lid0, t69, t71, x2);
					}
					let t79: R<2>;
					let t80 = bits(&t69);
					if t80.count_ones() <= 2 {
						let t81 = words2(x2);
						let mut t82 = [0u32; 8];
						let mut t83 = t80;
						while t83 != 0 {
							let j = t83.trailing_zeros() as usize;
							t83 &= t83 - 1;
							let t84 = i810d499c41928af9(l, lid0, splat(u32::MAX), t81[j], 0u32);
							t82[j] = t84;
						}
						t79 = regs2(t82);
					} else {
						let t85 = Z2;
						t79 = ia1359a0fdae0f49b(l, lid0, t69, x2, t85);
					}
					let t86 = if7eca07f1d700fb7(l, lid0, t69, x0b, x0i, t79);
					let t87: R<2>;
					let t88 = bits(&t69);
					if t88.count_ones() <= 2 {
						let t89 = words2(x2);
						let mut t90 = [0u32; 8];
						let mut t91 = t88;
						while t91 != 0 {
							let j = t91.trailing_zeros() as usize;
							t91 &= t91 - 1;
							let t92 = i810d499c41928af9(l, lid0, splat(u32::MAX), t89[j], 1u32);
							t90[j] = t92;
						}
						t87 = regs2(t90);
					} else {
						t87 = ia1359a0fdae0f49b(l, lid0, t69, x2, t3);
					}
					let t93 = if7eca07f1d700fb7(l, lid0, t69, x0b, x0i, t87);
					let t94: R<2>;
					let t95 = bits(&t69);
					if t95.count_ones() <= 2 {
						let t96 = words2(t72);
						let t97 = words4(t86);
						let t98 = words4(t93);
						let mut t99 = [0u32; 8];
						let mut t100 = t95;
						while t100 != 0 {
							let j = t100.trailing_zeros() as usize;
							t100 &= t100 - 1;
							let t101 = i0cb4574049686a9f(l, lid0, splat(u32::MAX), t96[j], ((t97[8 + j] as u64) << 32 | t97[j] as u64) as i64, ((t98[8 + j] as u64) << 32 | t98[j] as u64) as i64);
							t99[j] = if t101 { u32::MAX } else { 0 };
						}
						t94 = regs2(t99);
					} else {
						t94 = i3c463b17d7d43b4e(l, lid0, t69, t72, t86, t93);
					}
					let mut t102 = Z2;
					let t103 = t69 & t94;
					let t104 = t69 & !t94;
					{
						t102 = bsl_r(t103, t3, t102);
					}
					{
						let t105 = Z2;
						t102 = bsl_r(t104, t105, t102);
					}
					x6 = bsl_r(t69, t102, x6);
				}
			}
		}
		let t106 = ceq_r(x6, t3);
		let t107 = ne64(x3, splat64(0u64));
		let t108 = t106 & t107;
		let t109 = live & t108;
		if any(&t109) {
			let t110 = ix_on(t109, t0);
			let t111 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t110, 88);
			let t112 = ix_on(t109, t0);
			let t113 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t112, 88);
			let t114 = bits(&t109);
			if t114.count_ones() <= 2 {
				let t115 = words4(t111);
				let t116 = words2(t113);
				let t117 = words4(x3);
				let t118 = words2(x4);
				let mut t119 = t114;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					i801f0b8e448c8dac(l, lid0, splat(u32::MAX), ((t115[8 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t116[j], ((t117[8 + j] as u64) << 32 | t117[j] as u64) as usize as *const u8, t118[j], 1i32, 4294967295u32, 0u32);
				}
			} else {
				let t120 = splat(1i32 as u32);
				let t121 = splat(4294967295u32);
				let t122 = Z2;
				i3256699002eb6545(l, lid0, t109, t111, t113, x3, x4, t120, t121, t122);
			}
		}
		res = bsl_r(live, x6, res);
		live = live & !live;
	}
	res
}

/// `xt_of`.
pub(super) unsafe fn i30c0c29a2cb8240f(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: R<2>, x5: *const u8) -> [u8; 88] {
	let mut x6 = [0u8; 88];
	let mut live = k;
	let mut res: [u8; 88] = [0u8; 88];
	if !any(&live) { return res; }
	((x6.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(arg0);
	((x6.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x1);
	((x6.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(x2);
	((x6.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(x3);
	let t0 = bits(&live);
	if t0 != 0 {
	    let j = 31 - t0.leading_zeros() as usize;
	    ((x6.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut u32).write_unaligned(words2(x4)[j]);
	}
	if any(&live) { core::ptr::copy(x5, (x6.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u8, 48); }
	res = ((x6.as_mut_ptr() as *const u8) as *const [u8; 88]).read_unaligned();
	return res;
}

/// `merge_count_items_inner`.
pub(super) unsafe fn i30ca47ab8ccaf103(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					id0cf9d0055c9bfeb(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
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
							let t24 = idefcb5e6a217a187(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = idefcb5e6a217a187(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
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

/// `ukl_atomic_min`.
#[inline]
pub(super) unsafe fn i30f3bc89144e4eaa(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = words4(x0);
	let t1 = words2(x1);
	let mut t2 = [0u32; 8];
	let t3 = words2(live);
	for j in 0..8 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_min(t1[j] as u32, Relaxed) as u32; } }
	return res;
}

/// `clif_rel_len`.
pub(super) unsafe fn i30fbe18febf78706(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x2 = 0u32;
	x2 = x1;
	x3 = x2.wrapping_add(40u32);
	x4 = i5cd2345e57cc6f38(l, lid0, live, x0, x3);
	res = x4;
	return res;
}

/// `enc_put`.
pub(super) unsafe fn i31152829ae00169e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: *const u8, x4: R<2>, x5: u32, x6: R<2>, x7: u32, arg5: *const u8) -> R<2> {
    let a0: u32 = (x3 as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(4usize) as *const u32).read_unaligned();
    let a2: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a3: u32 = (x3.wrapping_add(8usize) as *const u32).read_unaligned();
    let a4: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a5: i64 = (x3.wrapping_add(24usize) as *const i64).read_unaligned();
    let a6: i64 = (x3.wrapping_add(32usize) as *const i64).read_unaligned();
    let a7: i64 = (x3.wrapping_add(40usize) as *const i64).read_unaligned();
    let a8: u64 = (x3.wrapping_add(48usize) as *const u64).read_unaligned();
    let a9: u64 = (x3.wrapping_add(56usize) as *const u64).read_unaligned();
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	let t1 = x2 + t0;
	let t2 = splat(a0);
	let t3 = words2(t1);
	stj_u32(live, t2, |j| (x0 as *mut u8).add(t3[j] as usize * 1));
	let t4 = splat(4u32);
	let t5 = x2 + t4;
	let t6 = splat(a1);
	let t7 = words2(t5);
	stj_u32(live, t6, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
	let t8 = splat(8u32);
	let t9 = x2 + t8;
	let t10 = splat(a2);
	let t11 = words2(t9);
	stj_u32(live, t10, |j| (x0 as *mut u8).add(t11[j] as usize * 1));
	let t12 = splat(12u32);
	let t13 = x2 + t12;
	let t14 = splat(a3);
	let t15 = words2(t13);
	stj_u32(live, t14, |j| (x0 as *mut u8).add(t15[j] as usize * 1));
	let t16 = splat(16u32);
	let t17 = x2 + t16;
	let t18 = splat(a4);
	let t19 = words2(t17);
	stj_u32(live, t18, |j| (x0 as *mut u8).add(t19[j] as usize * 1));
	let t20 = x2 + t16;
	let t21 = t20 + t4;
	let t22 = words2(t21);
	stj_u32(live, t0, |j| (x0 as *mut u8).add(t22[j] as usize * 1));
	let t23 = splat(24u32);
	let t24 = x2 + t23;
	let t25 = splat64(a5 as u64);
	let t26 = words2(t24);
	stj_u64(live, t25, |j| (x0 as *mut u8).add(t26[j] as usize * 1));
	let t27 = splat(32u32);
	let t28 = x2 + t27;
	let t29 = splat64(a6 as u64);
	let t30 = words2(t28);
	stj_u64(live, t29, |j| (x0 as *mut u8).add(t30[j] as usize * 1));
	let t31 = splat(40u32);
	let t32 = x2 + t31;
	let t33 = splat64(a7 as u64);
	let t34 = words2(t32);
	stj_u64(live, t33, |j| (x0 as *mut u8).add(t34[j] as usize * 1));
	let t35 = splat(48u32);
	let t36 = x2 + t35;
	i56bee6919b727b41(l, lid0, live, x0, t36, t0, t0, 8u32);
	let t37 = splat(56u32);
	let t38 = x2 + t37;
	i56bee6919b727b41(l, lid0, live, x0, t38, t0, t0, 8u32);
	if ((a0) == (0u32)) {
		res = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	x9 = a8 as u32;
	x10 = a9 as u32;
	x11 = i8eac44cf4742a1ab(l, lid0, live, arg5, 1u32, 8u32.wrapping_mul(x9.wrapping_add(x10)), 8u32);
	let t39 = splat(4294967295u32);
	let t40 = ceq_r(x11, t39);
	let t41 = live & t40;
	{
		let t42 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t41, t42, res);
		live = live & !t41;
	}
	if any(&live) {
		let t43 = x2 + t35;
		let t44 = bits(&live);
		if t44.count_ones() <= 2 {
			let t45 = words2(t43);
			let t46 = words2(x11);
			let mut t47 = t44;
			while t47 != 0 {
				let j = t47.trailing_zeros() as usize;
				t47 &= t47 - 1;
				i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t45[j], t46[j], x9, 8u32);
			}
		} else {
			let t48 = splat(x9);
			i56bee6919b727b41(l, lid0, live, x0, t43, x11, t48, 8u32);
		}
		let t49 = bits(&live);
		if t49.count_ones() <= 2 {
			let t50 = words2(x2);
			let t51 = words2(x4);
			let t52 = words2(x6);
			let mut t53 = t49;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				i4e0b5e16c8068612(l, lid0, splat(u32::MAX), x1, t50[j], x9, 0u32, t51[j], x5, t52[j], x7);
			}
		} else {
			let t54 = splat(x9);
			i68732970d93581a7(l, lid0, live, x1, x2, t54, 0u32, x4, x5, x6, x7);
		}
		if ((x10) == (0u32)) {
			let t55 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t55, res);
			live = live & !live;
		}
		if any(&live) {
			let t56 = x2 + t37;
			let t57 = splat(8u32.wrapping_mul(x9));
			let t58 = x11 + t57;
			let t59 = bits(&live);
			if t59.count_ones() <= 2 {
				let t60 = words2(t56);
				let t61 = words2(t58);
				let mut t62 = t59;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t60[j], t61[j], x10, 8u32);
				}
			} else {
				let t63 = splat(x10);
				i56bee6919b727b41(l, lid0, live, x0, t56, t58, t63, 8u32);
			}
			let t64 = bits(&live);
			if t64.count_ones() <= 2 {
				let t65 = words2(x2);
				let t66 = words2(x4);
				let t67 = words2(x6);
				let mut t68 = t64;
				while t68 != 0 {
					let j = t68.trailing_zeros() as usize;
					t68 &= t68 - 1;
					i4e0b5e16c8068612(l, lid0, splat(u32::MAX), x1, t65[j], x10, 1u32, t66[j], x5, t67[j], x7);
				}
			} else {
				let t69 = splat(x10);
				i68732970d93581a7(l, lid0, live, x1, x2, t69, 1u32, x4, x5, x6, x7);
			}
			let t70 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t70, res);
			live = live & !live;
		}
	}
	res
}

/// `clif_f16_end`.
pub(super) unsafe fn i311ec5eee0046483(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = ia509dae4e5390207(l, lid0, live, x0, x1, x2);
	let t0 = i888d2cecb13af4b4(l, lid0, live, x0, x1, x2);
	let t1 = i5e81ecd502428075(l, lid0, live, t0, x3);
	let t2: u32 = (x1.wrapping_add((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	let t3 = splat(t2);
	res = if09668606600aa7b(l, lid0, live, t1, t3);
	return res;
}

/// `delta_net_of`.
pub(super) unsafe fn i3146a318632fbd1d(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9] = [Z2; 4];
	let [mut x3, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x1i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t2, 200);
		let t4 = splat(x4);
		let t5 = clt_r(t4, t3);
		t0 = t0 & t5;
		if !any(&t0) { break; }
		let t6 = splat(x4);
		let t7 = i12dd8b8c50acfd93(l, lid0, t0, x1b, x1i, x2, t6);
		let t8: R<4>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = words4(x3);
			let t11 = words4(t7);
			let mut t12 = [0u32; 16];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i643aab572f1ef094(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t10[8 + j] as u64) << 32 | t10[j] as u64, (t11[8 + j] as u64) << 32 | t11[j] as u64);
				let t15: u64 = t14;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t8 = regs4(t12);
		} else {
			let t16 = splat64(0u64);
			t8 = icc0936314fd6ce59(l, lid0, t0, t16, 0u32, x3, t7);
		}
		x3 = bsl_w(t0, t8, x3);
		let t17 = t0 & live;
		let t18 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t19 = splat64(0u64);
	let t20 = splat64(24301u64);
	x3 = icc0936314fd6ce59(l, lid0, live, t19, 0u32, x3, t20);
	let t21 = iota(x0i);
	let t22 = ix_on(live, t21);
	let t23 = ld_u64(x0b as *const u8, t22, 80);
	x5 = i225409e879c226f2(l, lid0, live, t23);
	let t24 = addrs_w(x5, live);
	let t25 = ix_on(live, t21);
	let t26 = ld_u64(x0b as *const u8, t25, 80);
	let t27 = t26 + splat64(632u64);
	x6 = lda_u32(t27, live);
	let t28: R<2> = lo(x3);
	x7 = t28 & x6;
	let mut t29 = live;
	loop {
		let t30 = splat(if true { u32::MAX } else { 0 });
		t29 = t29 & t30;
		if !any(&t29) { break; }
		let t31: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
		let t32: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
		let t33 = cat_w(t31, t32);
		let t34 = x5 + t33;
		let t35: R<2>;
		let t36 = bits(&t29);
		if t36.count_ones() <= 2 {
			let t37 = words4(t34);
			let mut t38 = [0u32; 8];
			let mut t39 = t36;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t37[8 + j] as u64) << 32 | t37[j] as u64) as u64 as usize as *const u8);
				t38[j] = t40;
			}
			t35 = regs2(t38);
		} else {
			t35 = ib6e985dd9d3ad122(l, lid0, t29, t34);
		}
		x8 = t35;
		let t41 = Z2;
		let t42 = ceq_r(x8, t41);
		let t43 = t29 & t42;
		{
			let t44 = splat(0i32 as u32);
			res = bsl_r(t43, t44, res);
			live = live & !t43;
		}
		let t45 = t29 & live;
		if any(&t45) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t46 = t45;
			loop {
				let t47 = iota(x1i);
				let t48 = ix_on(t46, t47);
				let t49 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t48, 200);
				let t50 = splat(x10);
				let t51 = clt_r(t50, t49);
				let t52 = t51 & x9;
				t46 = t46 & t52;
				if !any(&t46) { break; }
				let t53 = ix_on(t46, t21);
				let t54 = ld_u64(x0b as *const u8, t53, 80);
				let t55 = splat(1u32);
				let t56 = x8 - t55;
				let t57: R<4>;
				let t58 = bits(&t46);
				if t58.count_ones() <= 2 {
					let t59 = words4(t54);
					let t60 = words2(t56);
					let mut t61 = [0u32; 16];
					let mut t62 = t58;
					while t62 != 0 {
						let j = t62.trailing_zeros() as usize;
						t62 &= t62 - 1;
						let t63 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t60[j], x10);
						let t64: u64 = t63 as u64;
						t61[j] = t64 as u32;
						t61[8 + j] = (t64 >> 32) as u32;
					}
					t57 = regs4(t61);
				} else {
					let t65 = splat(x10);
					t57 = i1c5ec8f209decd30(l, lid0, t46, t54, t56, t65);
				}
				let t66 = splat(x10);
				let t67 = i12dd8b8c50acfd93(l, lid0, t46, x1b, x1i, x2, t66);
				let t68 = eq64(t57, t67);
				x9 = bsl_r(t46, t68, x9);
				let t69 = t46 & live;
				let t70 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t71 = t45 & x9;
			if any(&t71) {
				let t72 = ix_on(t71, t21);
				let t73 = ld_u64(x0b as *const u8, t72, 80);
				let t74: R<2>;
				let t75 = bits(&t71);
				if t75.count_ones() <= 2 {
					let t76 = words4(t73);
					let t77 = words2(x7);
					let mut t78 = [0u32; 8];
					let mut t79 = t75;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i324276ec227befc0(l, lid0, splat(u32::MAX), ((t76[8 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8, t77[j]);
						t78[j] = t80 as u32;
					}
					t74 = regs2(t78);
				} else {
					t74 = i52b2d9e8950f5c65(l, lid0, t71, t73, x7);
				}
				res = bsl_r(t71, t74, res);
				live = live & !t71;
			}
		}
		let t81 = t29 & live;
		let t82 = splat(1u32);
		let t83 = x7 + t82;
		x7 = t83 & x6;
		t29 = t29 & live;
	}
	res
}

/// `fx_of`.
pub(super) unsafe fn i3155d5f1660c1e67(l: &Launch, lid0: u32, k: R<2>, arg1: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> [u8; 48] {
	let mut x6_0: *const u8 = core::ptr::null();
	let mut x6_8: *const u8 = core::ptr::null();
	let mut x6_16: *const u8 = core::ptr::null();
	let mut x6_24: u32 = 0;
	let mut x6_28: u32 = 0;
	let mut x6_32: u32 = 0;
	let mut x6_36: u32 = 0;
	let mut x6_40: u32 = 0;
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: [u8; 48] = [0u8; 48];
	if !any(&live) { return res; }
	x6_0 = arg1;
	x6_8 = x1;
	x6_16 = x2;
	x6_24 = x3;
	x6_28 = x4;
	x6_32 = (x1.wrapping_add(352usize) as *const u32).read_unaligned();
	x6_36 = (x1.wrapping_add(364usize) as *const u32).read_unaligned();
	x6_40 = (x1.wrapping_add(368usize) as *const u32).read_unaligned();
	x6_44 = x5;
	let mut t0 = [0u8; 48];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x6_0);
	(t0.as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x6_8);
	(t0.as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x6_16);
	(t0.as_mut_ptr().add(24) as *mut u32).write_unaligned(x6_24);
	(t0.as_mut_ptr().add(28) as *mut u32).write_unaligned(x6_28);
	(t0.as_mut_ptr().add(32) as *mut u32).write_unaligned(x6_32);
	(t0.as_mut_ptr().add(36) as *mut u32).write_unaligned(x6_36);
	(t0.as_mut_ptr().add(40) as *mut u32).write_unaligned(x6_40);
	(t0.as_mut_ptr().add(44) as *mut u32).write_unaligned(x6_44);
	res = (t0.as_ptr() as *const [u8; 48]).read_unaligned();
	return res;
}

/// `atoms_find`.
pub(super) unsafe fn i321969ec677cac39(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<4>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i0770a6795668aa05(l, lid0, live, x0, 0u32);
	let t0 = i0770a6795668aa05(l, lid0, live, x0, 32u32);
	x4 = x3.wrapping_add(t0);
	x5 = i0770a6795668aa05(l, lid0, live, x0, 48u32);
	x6 = ib161abb0e61ee47a(l, lid0, live, x0, 80u32, 8u32);
	let t1 = shr64(x2, 32u64 as u32);
	x7 = lo(t1);
	let t2: R<2> = lo(x2);
	let t3 = splat(x5);
	x8 = t2 & t3;
	let mut t4 = live;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t4 = t4 & t5;
		if !any(&t4) { break; }
		let t6 = splat(8u32);
		let t7 = t6 * x8;
		let t8 = splat(x6);
		let t9 = t8 + t7;
		let t10 = ix_on(t4, t9);
		x9 = ld_u32(a0 as *const u8, t10, 1);
		let t11 = Z2;
		let t12 = ceq_r(x9, t11);
		let t13 = t4 & t12;
		{
			let t14 = splat(4294967295u32);
			res = bsl_r(t13, t14, res);
			live = live & !t13;
		}
		let t15 = t4 & live;
		if any(&t15) {
			let t16 = splat(1u32);
			x10 = x9 - t16;
			let t17 = t6 * x8;
			let t18 = splat(x6);
			let t19 = t18 + t17;
			let t20 = splat(4u32);
			let t21 = t19 + t20;
			let t22 = ix_on(t15, t21);
			let t23 = ld_u32(a0 as *const u8, t22, 1);
			let t24 = ceq_r(t23, x7);
			let t25 = splat(x3);
			let t26 = cge_r(x10, t25);
			let t27 = t24 & t26;
			let t28 = splat(x4);
			let t29 = clt_r(x10, t28);
			let t30 = t27 & t29;
			let t31 = t15 & t30;
			let mut t32: R<2> = t30;
			if any(&t31) {
				let t33 = splat(x3);
				let t34 = x10 - t33;
				let t35: R<2>;
				let t36 = bits(&t31);
				if t36.count_ones() <= 2 {
					let t37 = words2(t34);
					let mut t38 = [0u32; 8];
					let mut t39 = t36;
					while t39 != 0 {
						let j = t39.trailing_zeros() as usize;
						t39 &= t39 - 1;
						let t40 = i2bde88909a74ba64(l, lid0, splat(u32::MAX), x0, t37[j], x1);
						t38[j] = vgetq_lane_u32::<0>(t40[0]);
					}
					t35 = regs2(t38);
				} else {
					t35 = id2a5b9a33af8c319(l, lid0, t31, x0, t34, x1);
				}
				t32 = bsl_r(t31, t35, t32);
			}
			let t41 = t15 & t32;
			{
				res = bsl_r(t41, x10, res);
				live = live & !t41;
			}
		}
		let t42 = t4 & live;
		let t43 = splat(1u32);
		let t44 = x8 + t43;
		let t45 = splat(x5);
		x8 = t44 & t45;
		t4 = t4 & live;
	}
	res
}

/// `wv_chain_at`.
pub(super) unsafe fn i3235ebf0dfd9f4aa(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(488u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(4u32);
	let t3 = t2 * x1;
	let t4 = t1 + t3;
	let t5: R<2> = lo(t4);
	let t6 = x0 + cat_w(t5, Z2);
	res = lda_u32(t6, live);
	return res;
}

/// `member_kills_n`.
pub(super) unsafe fn i3236d08c000a06c2(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t7, 80);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t9, 80);
		let t11 = t8 - t10;
		t4 = bsl_r(t5, t11, t4);
	}
	if any(&t6) {
		let t12 = ix_on(t6, t0);
		let t13 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t12, 80);
		let t14: R<2>;
		let t15 = bits(&t6);
		if t15.count_ones() <= 2 {
			let t16 = words4(t13);
			let mut t17 = [0u32; 8];
			let mut t18 = t15;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i75e0822080ef6781(l, lid0, splat(u32::MAX), ((t16[8 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8);
				t17[j] = t19;
			}
			t14 = regs2(t17);
		} else {
			t14 = iab637e69ae2fad5d(l, lid0, t6, t13);
		}
		let t20 = ix_on(t6, t0);
		let t21 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 80);
		let t22: R<2>;
		let t23 = bits(&t6);
		if t23.count_ones() <= 2 {
			let t24 = words4(t21);
			let mut t25 = [0u32; 8];
			let mut t26 = t23;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8);
				t25[j] = t27;
			}
			t22 = regs2(t25);
		} else {
			t22 = ied1a1717c6a5b3c8(l, lid0, t6, t21);
		}
		let t28 = t14 - t22;
		t4 = bsl_r(t6, t28, t4);
	}
	res = t4;
	return res;
}

/// `runs_net_at`.
#[inline]
pub(super) unsafe fn i324276ec227befc0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	let t0 = ie4787f40faf932a0(l, lid0, live, x0);
	let t1 = icb00ca30815f117c(l, lid0, live, t0.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize));
	res = t1 as i32;
	return res;
}

/// `wv_put`.
pub(super) unsafe fn i3256699002eb6545(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<4>, x3: R<2>, x4: R<2>, x5: R<2>, x6: R<2>) {
	let mut x9: u32 = 0;
	let [mut x7, mut x8] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	x7 = i1b770397930c0f71(l, lid0, live, x0);
	let t0 = Z2;
	x8 = i3440cf059c1b5924(l, lid0, live, x2, x3, t0);
	x9 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x9);
		let t3 = clt_r(t2, x7);
		t1 = t1 & t3;
		if !any(&t1) { break; }
		let t4: R<2>;
		if ((x9) == (3u32)) {
			t4 = t0;
		} else {
			let t5: R<2>;
			let t6 = bits(&t1);
			if t6.count_ones() <= 2 {
				let t7 = words4(x0);
				let t8 = words2(x1);
				let mut t9 = [0u32; 8];
				let mut t10 = t6;
				while t10 != 0 {
					let j = t10.trailing_zeros() as usize;
					t10 &= t10 - 1;
					let t11 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, t8[j], x9);
					t9[j] = t11;
				}
				t5 = regs2(t9);
			} else {
				let t12 = splat(x9);
				t5 = i3440cf059c1b5924(l, lid0, t1, x0, x1, t12);
			}
			let t13: R<2> = lo(t5);
			let t14 = x0 + cat_w(t13, Z2);
			t4 = lda_u32(t14, t1);
		}
		let t15 = splat(4u32.wrapping_mul(x9));
		let t16 = x8 + t15;
		let t17: R<2> = lo(t16);
		let t18 = x2 + cat_w(t17, Z2);
		sta_u32(t18, t1, t4);
		let t19 = t1 & live;
		let t20 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t21 = splat(2u32);
	let t22 = i3440cf059c1b5924(l, lid0, live, x0, x1, t21);
	let t23: R<2> = lo(t22);
	let t24 = x0 + cat_w(t23, Z2);
	let t25 = lda_u32(t24, live);
	let t26 = t25 * x4;
	let t27 = splat(8u32);
	let t28 = x8 + t27;
	let t29: R<2> = lo(t28);
	let t30 = x2 + cat_w(t29, Z2);
	sta_u32(t30, live, t26);
	let t31 = splat(4294967295u32);
	let t32 = cne_r(x5, t31);
	let t33 = live & t32;
	{
		let t34 = splat(4u32);
		let t35 = t34 + x5;
		let t36 = t34 * t35;
		let t37 = x8 + t36;
		let t38: R<2> = lo(t37);
		let t39 = x2 + cat_w(t38, Z2);
		sta_u32(t39, t33, x6);
	}
}

/// `cache_open_open_items_inner`.
pub(super) unsafe fn i326407d39fb820a7(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					id0cf9d0055c9bfeb(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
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
							let t24 = i36c058eb18e83913(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i36c058eb18e83913(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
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

/// `wave_gate_gate_items_n`.
#[inline]
pub(super) unsafe fn i32aadc4e87456110(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_port`.
pub(super) unsafe fn i32d0bf47eaa29f4a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> R<2> {
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = i6a4693e6cc2f6804(l, lid0, live, x0, x1, x2, x3, x4, x5);
	let t0 = i42df9b8a8d868343(l, lid0, live, x2, x3, 2u32);
	let mut t1 = splat(if ((x2.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned() as i32) < 0i32 { u32::MAX } else { 0 });
	if ((((((x2.wrapping_add(((t0) as u64) as usize) as *const u32).read_unaligned()) as i32)) < (0i32))) {
		let t2 = i4f49256f8d20c8e1(l, lid0, live, x0, x1, x2, x3, x4);
		let t3 = splat(4294967295u32);
		t1 = ceq_r(t2, t3);
	}
	x7 = t1;
	let mut t4 = Z2;
	let t5 = live & x7;
	let t6 = live & !x7;
	{
		let t7 = splat(2147483648u32);
		t4 = bsl_r(t5, t7, t4);
	}
	{
		let t8 = Z2;
		t4 = bsl_r(t6, t8, t4);
	}
	res = x6 | t4;
	return res;
}

/// `wv_cout`.
#[inline]
pub(super) unsafe fn i32dd34eb1ed10d30(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i4f49256f8d20c8e1(l, lid0, live, x0, x1, x2, x3, x4);
	let t1 = splat64(x1 as usize as u64);
	let t2 = iac98e9ce7091c25a(l, lid0, live, t1, t0, 4u32);
	res = R(core::array::from_fn(|r| vandq_u32(t2[r], vdupq_n_u32(7u32))));
	return res;
}

/// `member_kills`.
pub(super) unsafe fn i33345a86d4d350b1(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = i979beed59b054d55(l, lid0, t5, x0b, x0i, x1b, x1i, x3);
		let t8 = splat(0i32 as u32);
		let t9: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t7[r]), vreinterpretq_s32_u32(t8[r]))));
		let t10: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t9[r])));
		t4 = bsl_r(t5, t10, t4);
	}
	if any(&t6) {
		let t11 = ia03d76c79544e6d7(l, lid0, t6, x0b, x0i, x2, x3);
		let t12: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t11[r])));
		t4 = bsl_r(t6, t12, t4);
	}
	res = tst_r(t4, t4);
	return res;
}

/// `wv_present`.
pub(super) unsafe fn i3336df76ea284bb0(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2b: *const u8, x2i: u32, x3: R<2>, x4: R<2>, x5: R<2>, x6: R<2>, x7: R<2>) -> R<2> {
	let mut x9: [R<4>; 16] = [Z4; 16];
	let mut x10: u32 = 0;
	let [mut x8, mut x11, mut x12] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iac98e9ce7091c25a(l, lid0, live, x1, x3, 1u32);
	let t1 = splat(1u32);
	x8 = t0 - t1;
	let t2 = iffc1a83b28f522b4(l, lid0, live, x2b, x2i);
	let t3 = live & t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5 = ie4f474161b59c2ce(l, lid0, t3, x0, x1, x3, x5, x6, x8);
		let t6 = iota(x2i);
		let t7 = ix_on(t3, t6);
		let t8 = ld_u32(x2b.wrapping_add(40u64 as usize) as *const u8, t7, 88);
		let t9: R<2> = lo(t8);
		let t10 = ge64s(t5, cat_w(t9, Z2));
		t4 = bsl_r(t3, t10, t4);
	}
	let t11 = live & t4;
	{
		let t12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t11, t12, res);
		live = live & !t11;
	}
	if any(&live) {
		x10 = 0u32;
		let mut t13 = live;
		loop {
			let t14 = splat(x10);
			let t15 = clt_r(t14, x8);
			t13 = t13 & t15;
			if !any(&t13) { break; }
			let t16 = splat(x10);
			let t17 = ie4f474161b59c2ce(l, lid0, t13, x0, x1, x3, x5, x6, t16);
			let t18 = (x10 as u64).wrapping_mul(8u64) as usize / 8;
			x9[t18] = bsl_w(t13, t17, x9[t18]);
			let t19 = t13 & live;
			let t20 = x10;
			x10 = x10.wrapping_add(1u32);
		}
		x11 = i9cd5d49aa11690c0(l, lid0, live, x0, x1, x2b, x2i, x4, &mut x9, x8);
		let t21 = Z2;
		let t22 = ceq_r(x11, t21);
		let t23 = splat(2147483648u32);
		let t24 = x11 & t23;
		let t25 = cne_r(t24, t21);
		let t26 = t22 | t25;
		let t27 = live & t26;
		{
			let t28 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t27, t28, res);
			live = live & !t27;
		}
		if any(&live) {
			let t29 = splat(268435455u32);
			let t30 = x11 & t29;
			x12 = t30 - t1;
			let t31 = live & x7;
			let mut t32: R<2> = x7;
			if any(&t31) {
				let t33: R<2>;
				let t34 = bits(&t31);
				if t34.count_ones() <= 2 {
					let t35 = words2(x4);
					let mut t36 = [0u32; 8];
					let mut t37 = t34;
					while t37 != 0 {
						let j = t37.trailing_zeros() as usize;
						t37 &= t37 - 1;
						let t38 = i96e579cacd6ed857(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t35[j]);
						t36[j] = t38;
					}
					t33 = regs2(t36);
				} else {
					t33 = id2bda353cec2ecde(l, lid0, t31, x2b, x2i, x4);
				}
				let t39 = cge_r(x12, t33);
				t32 = bsl_r(t31, t39, t32);
			}
			let t40 = live & t32;
			let mut t41: R<2> = t32;
			if any(&t40) {
				let t42: R<2>;
				let t43 = bits(&t40);
				if t43.count_ones() <= 2 {
					let t44 = words2(x4);
					let mut t45 = [0u32; 8];
					let mut t46 = t43;
					while t46 != 0 {
						let j = t46.trailing_zeros() as usize;
						t46 &= t46 - 1;
						let t47 = i88757a78aa575d89(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t44[j]);
						t45[j] = t47;
					}
					t42 = regs2(t45);
				} else {
					t42 = ie6a3b9b1f90e0f17(l, lid0, t40, x2b, x2i, x4);
				}
				let t48 = clt_r(x12, t42);
				t41 = bsl_r(t40, t48, t41);
			}
			let t49 = live & t41;
			let mut t50: R<2> = t41;
			if any(&t49) {
				let t51: R<4>;
				let t52 = bits(&t49);
				if t52.count_ones() <= 2 {
					let t53 = words4(x0);
					let t54 = words2(x4);
					let mut t55 = [0u32; 16];
					let mut t56 = t52;
					while t56 != 0 {
						let j = t56.trailing_zeros() as usize;
						t56 &= t56 - 1;
						let t57 = i1ad727a5708afe63(l, lid0, splat(u32::MAX), ((t53[8 + j] as u64) << 32 | t53[j] as u64) as usize as *const u8, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t54[j]);
						let t58: u64 = t57 as usize as u64;
						t55[j] = t58 as u32;
						t55[8 + j] = (t58 >> 32) as u32;
					}
					t51 = regs4(t55);
				} else {
					t51 = ie66122626463e28e(l, lid0, t49, x0, x2b, x2i, x4);
				}
				let t59: R<2>;
				let t60 = bits(&t49);
				if t60.count_ones() <= 2 {
					let t61 = words4(t51);
					let t62 = words2(x12);
					let mut t63 = [0u32; 8];
					let mut t64 = t60;
					while t64 != 0 {
						let j = t64.trailing_zeros() as usize;
						t64 &= t64 - 1;
						let t65 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t61[8 + j] as u64) << 32 | t61[j] as u64) as usize as *const u8, t62[j]);
						t63[j] = t65 as u32;
					}
					t59 = regs2(t63);
				} else {
					t59 = i3a9a1e2bf6fa96be(l, lid0, t49, t51, x12);
				}
				let t66 = splat(0i32 as u32);
				let t67: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t59[r]), vreinterpretq_s32_u32(t66[r]))));
				t50 = bsl_r(t49, t67, t50);
			}
			res = bsl_r(live, t50, res);
			live = live & !live;
		}
	}
	res
}

/// `ic_runs`.
#[inline]
pub(super) unsafe fn i33587c85458ef7c7(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = splat(56u32);
	let t1 = i1c43e472eaa43ec5(l, lid0, live, x0, t0, 8u32);
	let t2: R<2> = lo(t1);
	res = x0 + cat_w(t2, Z2);
	return res;
}

/// `ukl_tg_barrier_device`.
#[inline]
pub(super) unsafe fn i33c4e8cd5e2c45f5(l: &Launch, lid0: u32, k: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
}

/// `merge_enc_items_inner`.
pub(super) unsafe fn i33f7eff3d3656016(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					id0cf9d0055c9bfeb(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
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
							let t24 = i93201bea23c45f97(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i93201bea23c45f97(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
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

/// `probe_below`.
#[inline]
pub(super) unsafe fn i34024716c6c96717(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: i64) {
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add(184usize) as *mut u32).write_unaligned(x1);
	(x0.wrapping_add(192usize) as *mut i64).write_unaligned(x2);
}

/// `wave_retract_header_items_n`.
#[inline]
pub(super) unsafe fn i3420f9cf4ffcaaa4(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_writer`.
pub(super) unsafe fn i343a98448a0b0659(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> R<2> {
	let mut x6 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i42df9b8a8d868343(l, lid0, live, x2, x3, 3u32);
	if (((x2.wrapping_add(((t0) as u64) as usize) as *const u32).read_unaligned()) != (1610612737u32)) {
		res = splat(4294967295u32);
		return res;
	}
	x6 = i6a4693e6cc2f6804(l, lid0, live, x0, x1, x2, x3, x4, x5);
	let t1 = ieff45cb2eb5b3c2b(l, lid0, live, x6);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		t2 = bsl_r(t3, x6, t2);
	}
	{
		let t5 = splat(4294967295u32);
		t2 = bsl_r(t4, t5, t2);
	}
	res = t2;
	return res;
}

/// `ft_at`.
pub(super) unsafe fn i3440cf059c1b5924(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i1b770397930c0f71(l, lid0, live, x0);
	let t1 = t0 * x1;
	let t2 = t1 + x2;
	let t3 = splat(4u32);
	let t4 = t3 * t2;
	let t5 = splat(384u32);
	res = t5 + t4;
	return res;
}

/// `ukl_mask64`.
#[inline]
pub(super) unsafe fn i344bf3fe82f86c8c(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u64 {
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

/// `clif_f16_length`.
#[inline]
pub(super) unsafe fn i3450803694a4acbb(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ib08d0af99551e023(l, lid0, live, x0, x1, 2u32, x2);
	res = lo(t0);
	return res;
}

/// `runs_diff`.
pub(super) unsafe fn i348306eb0544d8ea(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(600u64);
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3 = t2 * x1;
	let t4: R<2> = lo(t3);
	let t5 = t1 + cat_w(t4, Z2);
	let t6 = x0 + t5;
	sta_u32(t6, live, x2);
	ia88977b638cc9115(l, lid0, live, x0, x1, x2);
}

/// `delta_sort_start`.
#[inline]
pub(super) unsafe fn i3493ef7f7b80f384(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add((x1 as u64) as usize) as *mut u32).write_unaligned(64u32);
	(x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
}

/// `order_open_items_n`.
pub(super) unsafe fn i34a60ddd1d2ce5d7(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_136: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i8ad9f81663debd9f(l, lid0, live, arg0, x1, x2);
	x6_136 = (t0.as_ptr().wrapping_add(136) as *const bool).read_unaligned();
	x7 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if x6_136 {
		t1 = 0u32;
	} else {
		t1 = 1u32;
	}
	res = t1;
	return res;
}

/// `merge_passes_items_inner`.
pub(super) unsafe fn i34b2475bca46859f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					id0cf9d0055c9bfeb(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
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
							let t24 = ib95c0bf23d04638e(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib95c0bf23d04638e(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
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

/// `clif_f16_width`.
#[inline]
pub(super) unsafe fn i34c2528f203ceb3f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), 16u32);
	let t1: R<2> = R(core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x2) & 31) as i32)))));
	let t2 = splat(15u32);
	res = t1 & t2;
	return res;
}

/// `text_next`.
pub(super) unsafe fn i34e4134dbb25b0cc(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>, x2: &mut R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 56);
	let t3 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t2);
	let t4 = live & t3;
	{
		let t5 = Z2;
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 56);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
		let t9 = splat(1u32);
		let t10 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t11: R<2> = lo(t8);
		let t12 = t7 + cat_w(t11, Z2);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 56);
		let t15: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t14[r])));
		let t16 = splat(92u32);
		let t17 = cne_r(x3, t16);
		let t18 = t15 | t17;
		let t19 = live & t18;
		if any(&t19) {
			let t20 = splat(128u32);
			let t21 = clt_r(x3, t20);
			let mut t22 = Z2;
			let t23 = t19 & t21;
			let t24 = t19 & !t21;
			{
				t22 = bsl_r(t23, t9, t22);
			}
			{
				let t25 = splat(224u32);
				let t26 = clt_r(x3, t25);
				let mut t27 = Z2;
				let t28 = t24 & t26;
				let t29 = t24 & !t26;
				{
					let t30 = splat(2u32);
					t27 = bsl_r(t28, t30, t27);
				}
				{
					let t31 = splat(240u32);
					let t32 = clt_r(x3, t31);
					let mut t33 = Z2;
					let t34 = t29 & t32;
					let t35 = t29 & !t32;
					{
						let t36 = splat(3u32);
						t33 = bsl_r(t34, t36, t33);
					}
					{
						let t37 = splat(4u32);
						t33 = bsl_r(t35, t37, t33);
					}
					t27 = bsl_r(t29, t33, t27);
				}
				t22 = bsl_r(t24, t27, t22);
			}
			x4 = t22;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t19, x3, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				let t39 = splat(x5);
				let t40 = clt_r(t39, x4);
				let t41 = ix_on(t38, t0);
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 56);
				let t43 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t42);
				let t44 = t40 & t43;
				t38 = t38 & t44;
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 56);
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t48 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t38, t48, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t49: R<2> = lo(t47);
				let t50 = t46 + cat_w(t49, Z2);
				let t51 = lda_u8(t50, t38);
				let t52: R<2> = R(core::array::from_fn(|r| vshlq_u32(t51[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))));
				let t53 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] | t52;
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t38, t53, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
				let t54 = t38 & live;
				let t55 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = bsl_r(t19, x4, res);
			live = live & !t19;
		}
		if any(&live) {
			let t56 = ix_on(live, t0);
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 56);
			let t58 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t57);
			let t59 = live & t58;
			if any(&t59) {
				let t60 = iccbc0c3bac0a0114(l, lid0, t59, t16, &mut (*x2));
				res = bsl_r(t59, t60, res);
				live = live & !t59;
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 56);
				let t63 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t64 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t64, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t65: R<2> = lo(t63);
				let t66 = t62 + cat_w(t65, Z2);
				x6 = lda_u8(t66, live);
				let t67 = R([vdupq_n_u32(6), vdupq_n_u32(6)]);
				let t68: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t67[r])));
				let t69: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t68[r])));
				let t70: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t69[r])));
				let t71: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t70[r])));
				let t72: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t71[r])));
				let t73: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t72[r])));
				let t74 = t73;
				't75: {
					let t76: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], Z))));
					if any(&t76) {
						let t77 = splat(34u32);
						let t78 = iccbc0c3bac0a0114(l, lid0, t76, t77, &mut (*x2));
						res = bsl_r(t76, t78, res);
						live = live & !t76;
					}
					let t79: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(1)))));
					if any(&t79) {
						let t80 = iccbc0c3bac0a0114(l, lid0, t79, t16, &mut (*x2));
						res = bsl_r(t79, t80, res);
						live = live & !t79;
					}
					let t81: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(2)))));
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = iccbc0c3bac0a0114(l, lid0, t81, t82, &mut (*x2));
						res = bsl_r(t81, t83, res);
						live = live & !t81;
					}
					let t84: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(3)))));
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = iccbc0c3bac0a0114(l, lid0, t84, t85, &mut (*x2));
						res = bsl_r(t84, t86, res);
						live = live & !t84;
					}
					let t87: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(4)))));
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = iccbc0c3bac0a0114(l, lid0, t87, t88, &mut (*x2));
						res = bsl_r(t87, t89, res);
						live = live & !t87;
					}
					let t90: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(5)))));
					if any(&t90) {
						let t91 = ic1a4fc52f02c81ab(l, lid0, t90, x0b, x0i, &mut (*x1));
						x7 = bsl_r(t90, t91, x7);
						let t92 = splat(4294967295u32);
						let t93 = ceq_r(x7, t92);
						let mut t94 = Z2;
						let t95 = t90 & t93;
						let t96 = t90 & !t93;
						{
							t94 = bsl_r(t95, t92, t94);
						}
						if any(&t96) {
							let t97 = iccbc0c3bac0a0114(l, lid0, t96, x7, &mut (*x2));
							t94 = bsl_r(t96, t97, t94);
						}
						res = bsl_r(t90, t94, res);
						live = live & !t90;
					}
					let t98: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(6)))));
					if any(&t98) {
						let t99 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
						let t100 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] - t9;
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t98, t100, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
						let t101 = iccbc0c3bac0a0114(l, lid0, t98, t16, &mut (*x2));
						res = bsl_r(t98, t101, res);
						live = live & !t98;
					}
				}
			}
		}
	}
	res
}


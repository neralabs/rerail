//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `merge_place_inner`.
pub(super) unsafe fn ic8b2baed136d655c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let mut live = splat(u32::MAX);
	x11 = ia633b00d1c38c00e(l, lid0, arg5, x3, x8);
	if ((x11) == (4294967295u32)) {
		return;
	}
	x12 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x11);
	arg1 = arg1.wrapping_add(((x11.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x11.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x11.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x11.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x13 = x8.wrapping_sub(x12);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z2;
		let t2 = ceq_r(t0, t1);
		let t3 = live & t2;
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<2>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = regs2(t7);
				t4 = t5;
			}
			let mut t10 = Z2;
			let t11 = t3 & t4;
			let t12 = t3 & !t4;
			{
				let t13 = splat(1u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				t10 = bsl_r(t12, t1, t10);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t10)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = i4c1727501ae4e403(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = ia6023b791ea6df9c(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i5ef414a18bbd459b(l, lid0, t15.as_ptr(), t17.as_ptr(), x17, x13, x9, x10, arg8);
}

/// `shape_ix_kind`.
#[inline]
pub(super) unsafe fn ic8b6703c8ebe9a0a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((64u32.wrapping_add(x1.wrapping_mul(16u32)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `merge_sketch_items_n`.
pub(super) unsafe fn ic8c71f37a69deb06(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i4c1727501ae4e403(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = ia6023b791ea6df9c(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = i20fd5c7dce12d036(l, lid0, live, t0.as_ptr());
	}
	res = t4;
	return res;
}

/// `clif_col_get`.
#[inline(never)]
pub(super) unsafe fn ic8eea3aa1b823a87(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<4> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x10: u32 = 0;
	let mut x11: u64 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14: u32 = 0;
	let mut x15: u64 = 0;
	let mut x16: u64 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut x24: u64 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u64 = 0;
	let mut x28: u64 = 0;
	let mut x29: u64 = 0;
	let mut x30: u64 = 0;
	let mut x31: u64 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u64 = 0;
	let mut x42: u8 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x48: u32 = 0;
	let mut x49: u8 = 0;
	let mut x50: u8 = 0;
	let mut x51: u64 = 0;
	let mut x52: u8 = 0;
	let mut x53: u64 = 0;
	let mut x54: u64 = 0;
	let mut x55: u32 = 0;
	let mut x56: u32 = 0;
	let mut x57: u32 = 0;
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let mut x60: u32 = 0;
	let mut x61: u8 = 0;
	let mut x62: u32 = 0;
	let mut x63: u32 = 0;
	let mut x64: u32 = 0;
	let mut x65: u32 = 0;
	let mut x66: u32 = 0;
	let mut x67: u32 = 0;
	let mut x68: u32 = 0;
	let mut x69: u8 = 0;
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
	let mut x80: u64 = 0;
	let mut x81: u64 = 0;
	let mut x82: u64 = 0;
	let mut x83: u64 = 0;
	let mut x84: u64 = 0;
	let mut x85: u64 = 0;
	let mut x86: u64 = 0;
	let mut x87: u64 = 0;
	let mut x88: u64 = 0;
	let [mut x9, mut x46, mut x47] = [Z4; 3];
	let mut live = splat(u32::MAX);
	let mut res = Z4;
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x7 = 0u32;
	x8 = 0u64;
	x9 = splat64(0u64);
	x10 = 0u32;
	x11 = 0u64;
	x12 = 0u32;
	x13 = 0u64;
	x14 = 0u32;
	x15 = 0u64;
	x16 = 0u64;
	x17 = 0u32;
	x18 = 0u32;
	x19 = 0u32;
	x20 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x21 = x5;
	x22 = x6 as u64;
	x23 = x22.wrapping_shr(((x21 & 63u32) as u64) as u32);
	x24 = x23.wrapping_add(1u64);
	x25 = i99da79998611ed9f(l, lid0, splat(u32::MAX), x24);
	x26 = 63u32.wrapping_sub(x25);
	x27 = 1u64;
	x28 = x27.wrapping_shl(((x26 & 63u32) as u64) as u32);
	x29 = x28.wrapping_add(18446744073709551615u64);
	x30 = x29.wrapping_shl(((x21 & 63u32) as u64) as u32);
	x31 = x22.wrapping_sub(x30);
	x32 = x21.wrapping_add(x26);
	x33 = x32.wrapping_add(18446744073709551614u64 as u32);
	x34 = x31.wrapping_shr(((x33 & 63u32) as u64) as u32) as u32;
	let t0: u32;
	if ((2u32) < (32u32)) {
		t0 = x26.wrapping_shl(2u32 as u32);
	} else {
		t0 = 0u32;
	}
	x35 = t0;
	x36 = x35.wrapping_add(x34);
	let t1: u32;
	if ((((x33) & (63u32))) < (32u32)) {
		t1 = (x27 as u32).wrapping_shl((x33 & 31u32) as u32);
	} else {
		t1 = 0u32;
	}
	x37 = t1;
	x38 = x37.wrapping_add(18446744073709551615u64 as u32);
	x7 = (x31 as u32) & x38;
	let t2: u32;
	if ((3u32) < (32u32)) {
		t2 = x36.wrapping_shl(3u32 as u32);
	} else {
		t2 = 0u32;
	}
	x39 = t2;
	x40 = x4.wrapping_add(x39);
	x8 = (x0.wrapping_add((x40.wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
	x41 = x8 & 1u64;
	x42 = (x41 != 0u64) as u8;
	if ((((x42) as i32)) != (0i32)) {
		x43 = (x8 as u32) & (18446744073709551614u64 as u32);
		x44 = x4.wrapping_add(x43);
		x45 = x7;
		let t3: R<4>;
		let t4 = bits(&live);
		let mut t5 = [0u32; 16];
		let mut t6 = t4;
		while t6 != 0 {
			let j = t6.trailing_zeros() as usize;
			t6 &= t6 - 1;
			let t7 = i3743a8111a6dfa94(l, lid0, x0, x44, x45);
			let t8: u64 = t7;
			t5[j] = t8 as u32;
			t5[8 + j] = (t8 >> 32) as u32;
		}
		t3 = regs4(t5);
		x46 = t3;
		x47 = x46;
		x9 = x47;
	} else {
		x48 = (x0.wrapping_add((x4 as u64) as usize) as *const u32).read_unaligned();
		x10 = ief37e0268e2e6fe0(l, lid0, splat(u32::MAX), x0, x4, x5, x6);
		x49 = (x48 == 4u32) as u8;
		if ((((x49) as i32)) != (0i32)) {
			x12 = (x0.wrapping_add((x10 as u64) as usize) as *const u32).read_unaligned();
			x13 = x12 as u64;
			x14 = (x0.wrapping_add((x4.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			x50 = (x14 == 0u32) as u8;
			if ((((x50) as i32)) != (0i32)) {
				x51 = x13;
				x15 = x51;
			} else {
				x52 = (x14 == (18446744071562067968u64 as u32)) as u8;
				if ((((x52) as i32)) != (0i32)) {
					x53 = ((x12 as i32) as i64) as u64;
					x54 = x53;
					x16 = x54;
				} else {
					x55 = (x14 as i32) as u32;
					let t9: u32;
					if ((3u32) < (32u32)) {
						t9 = x55.wrapping_shl(3u32 as u32);
					} else {
						t9 = 0u32;
					}
					x56 = t9;
					x17 = x4.wrapping_add(x56);
					x57 = (x0.wrapping_add((x17 as u64) as usize) as *const u32).read_unaligned();
					x58 = 0u32;
					x59 = x58;
					x60 = x57;
					x18 = x59;
					x19 = x60;
					't10: loop {
						if !(1i32 != 0) { break; }
						't11: {
							x61 = (x18 < x19) as u8;
							if ((((x61) as i32)) != (0i32)) {
								x62 = x19.wrapping_sub(x18);
								x63 = x62.wrapping_shr(1u32 as u32);
								x64 = x18.wrapping_add(x63);
								x65 = x64;
								let t12: u32;
								if ((3u32) < (32u32)) {
									t12 = x65.wrapping_shl(3u32 as u32);
								} else {
									t12 = 0u32;
								}
								x66 = t12;
								x67 = x17.wrapping_add(x66);
								x68 = (x0.wrapping_add((x67.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
								x69 = (x68 <= x6) as u8;
								x70 = x64.wrapping_add(1u32);
								let t13: u32;
								if ((((x69) as i32)) != (0i32)) {
									t13 = x70;
								} else {
									t13 = x18;
								}
								x71 = t13;
								let t14: u32;
								if ((((x69) as i32)) != (0i32)) {
									t14 = x19;
								} else {
									t14 = x64;
								}
								x72 = t14;
								x73 = x71;
								x74 = x72;
								x18 = x73;
								x19 = x74;
								break 't11;
							} else {
								x75 = x18;
								x20 = x75;
								break 't10;
							}
						}
					}
					x76 = x20;
					let t15: u32;
					if ((3u32) < (32u32)) {
						t15 = x76.wrapping_shl(3u32 as u32);
					} else {
						t15 = 0u32;
					}
					x77 = t15;
					x78 = x17.wrapping_add(x77);
					x79 = (x0.wrapping_add((x78.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
					x80 = x79 as u64;
					x81 = x80.wrapping_shl(32u64 as u32);
					x82 = x81 | x13;
					x83 = x82;
					x16 = x83;
				}
				x84 = x16;
				x15 = x84;
			}
			x85 = x15;
			x11 = x85;
		} else {
			x86 = (x0.wrapping_add((x10 as u64) as usize) as *const u64).read_unaligned();
			x87 = x86;
			x11 = x87;
		}
		x88 = x11;
		x9 = splat64(x88);
	}
	res = x9;
	return res;
}

/// `phase_ixoffs`.
pub(super) unsafe fn ic9103ccbb99aed28(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) {
    let a0: u32 = (x2.wrapping_add(196usize) as *const u32).read_unaligned();
    let a1: u32 = (x2.wrapping_add(188usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a3: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut live = splat(u32::MAX);
	x5 = x4.checked_div(a0.wrapping_add(1u32)).unwrap_or(0);
	x6 = x4.checked_rem(a0.wrapping_add(1u32)).unwrap_or(0);
	x7 = i3e218a46fd516bc2(l, lid0, splat(u32::MAX), x0, x2, x5);
	let t0 = id89867702cc00b69(l, lid0, splat(u32::MAX), x0, x2, x5);
	if t0 {
		return;
	}
	x8 = 0u32;
	x9 = a1;
	loop {
		if !(x8 < x9) { break; }
		x10 = x8.wrapping_add(x9).checked_div(2u32).unwrap_or(0);
		x11 = (a2.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x5.wrapping_mul(a1).wrapping_add(x10))) as u64) as usize) as *const u32).read_unaligned();
		if (((((((a2.wrapping_add((((a3).wrapping_add((8u32).wrapping_mul(x11))) as u64) as usize) as *const u64).read_unaligned()) as u32)) & ((a0).wrapping_sub(1u32)))) < (x6)) {
			x8 = x10.wrapping_add(1u32);
		} else {
			x9 = x10;
		}
	}
	let t1 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x0, x7.wrapping_add(32u32), 4u32);
	(x0.wrapping_add((t1.wrapping_add(4u32.wrapping_mul(x6)) as u64) as usize) as *mut u32).write_unaligned(x8);
}

/// `consolidate_ranges_inner`.
pub(super) unsafe fn ic9da4bd089e9862f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	x8 = ia633b00d1c38c00e(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
		let t11 = i4c1727501ae4e403(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ia6023b791ea6df9c(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = id9d23cc5afbd9b0a(l, lid0, live, t11.as_ptr());
		let t16 = i5530df9743aa1ba0(l, lid0, live, t13.as_ptr());
		let t17 = i53667d1c4fe1f209(l, lid0, live, t14, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned(), (t15.as_ptr() as *const u32).read_unaligned().wrapping_mul(t16));
		let t18 = i20fd5c7dce12d036(l, lid0, live, t11.as_ptr());
		let t19 = splat(t18.wrapping_add(8u32));
		let t20 = clt_r(t0, t19);
		let t21 = live & t20;
		if any(&t21) {
			let t22: R<2>;
			let t23 = bits(&t21);
			if t23.count_ones() <= 2 {
				let mut t24 = [0u32; 8];
				let mut t25 = t23;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = i20fd5c7dce12d036(l, lid0, splat(u32::MAX), t11.as_ptr());
					t24[j] = t26;
				}
				t22 = regs2(t24);
			} else {
				let t27 = i20fd5c7dce12d036(l, lid0, t21, t11.as_ptr());
				t22 = splat(t27);
			}
			let t28 = ibb261c6bbecbe314(l, lid0, t21, x13, t22);
			let t29 = bits(&t21);
			if t29.count_ones() <= 2 {
				let mut t30 = t29;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					i135d85f188c0fbce(l, lid0, x13, t17.as_ptr(), t28.as_ptr(), x10.wrapping_add(j as u32));
				}
			} else {
				i9b5ca53ad2a5c252(l, lid0, t21, x13, t17.as_ptr(), t28.as_ptr(), x10);
			}
		}
		let t31 = id9d23cc5afbd9b0a(l, lid0, live, t11.as_ptr());
		let t32 = i5530df9743aa1ba0(l, lid0, live, t13.as_ptr());
		let t33 = splat((t31.as_ptr() as *const u32).read_unaligned().wrapping_mul(t32));
		let t34 = clt_r(t0, t33);
		let t35 = live & t34;
		if any(&t35) {
			let t36 = i83e8c673a57686ba(l, lid0, t35, t11.as_ptr(), x13);
			let t37: R<2>;
			let t38 = bits(&t35);
			if t38.count_ones() <= 2 {
				let mut t39 = [0u32; 8];
				let mut t40 = t38;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					let t41 = ice860f928a9372d0(l, lid0, splat(u32::MAX), (t13.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t17.as_ptr().wrapping_add(24usize) as *const u32).read_unaligned(), (t17.as_ptr().wrapping_add(28usize) as *const u32).read_unaligned());
					t39[j] = t41;
				}
				t37 = regs2(t39);
			} else {
				let t42 = ice860f928a9372d0(l, lid0, t35, (t13.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t17.as_ptr().wrapping_add(24usize) as *const u32).read_unaligned(), (t17.as_ptr().wrapping_add(28usize) as *const u32).read_unaligned());
				t37 = splat(t42);
			}
			let t43 = bits(&t35);
			if t43.count_ones() <= 2 {
				let t44 = words2(t37);
				let mut t45 = t43;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					i274ffb763c5843dd(l, lid0, x13, t17.as_ptr(), t36.as_ptr(), t44[j], x10.wrapping_add(j as u32));
				}
			} else {
				i5440e5fab5b2e142(l, lid0, t35, x13, t17.as_ptr(), t36.as_ptr(), t37, x10);
			}
		}
	}
}

/// `clif_f16_parent_step`.
pub(super) unsafe fn ica222af4a3011d51(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<4> {
	let mut x3: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z4;
	if ((x2) == (0u32)) {
		res = splat64(4294967295u64);
		return res;
	}
	x3 = x2.wrapping_sub(1u32);
	x4 = i6ece1af9d7a50d59(l, lid0, live, x0, x1, x3);
	let t0 = splat(1u32);
	let t1 = lo(x4) & t0;
	let t2 = eq64(cat_w(t1, Z2), splat64(0u64));
	let t3 = live & t2;
	{
		let t4 = splat64(x3 as u64);
		res = bsl_w(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = shr64(x4, 2u64 as u32);
		x5 = lo(t5);
		let t6 = x5 - t0;
		let t7 = splat(x2);
		let t8 = cge_r(t6, t7);
		let t9 = live & t8;
		{
			let t10 = splat64(4294967295u64);
			res = bsl_w(t9, t10, res);
			live = live & !t9;
		}
		if any(&live) {
			let t11 = splat(x2);
			x6 = t11 - x5;
			let t12 = splat(2u32);
			let t13 = lo(x4) & t12;
			let t14 = ne64(cat_w(t13, Z2), splat64(0u64));
			let t15 = live & t14;
			{
				let t16 = cat_w(lo(x6), Z2);
				res = bsl_w(t15, t16, res);
				live = live & !t15;
			}
			if any(&live) {
				let t17 = Z2;
				let t18 = ceq_r(x6, t17);
				let t19 = live & t18;
				{
					let t20 = splat64(4294967295u64);
					res = bsl_w(t19, t20, res);
					live = live & !t19;
				}
				if any(&live) {
					let t21: u64 = 1u64.wrapping_shl(32u64 as u32);
					let t22 = splat(t21 as u32);
					let t23 = splat((t21 >> 32) as u32);
					let t24 = t22 | x6;
					let t25 = cat_w(t24, lo(t23));
					res = bsl_w(live, t25, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `state_owner`.
pub(super) unsafe fn ica74480c2ec1a52f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4_32: u32 = 0;
	let mut x4_36: u32 = 0;
	let mut x4_40: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = x1;
	't0: loop {
		if !(x3 != 4294967295u32) { break; }
		let t1 = if60d0cd9fb8d3eb0(l, lid0, live, x0, x3);
		x4_32 = (t1.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
		x4_36 = (t1.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
		x4_40 = (t1.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
		if ((x2) >= (x4_32)) {
			let t2: u32;
			if ((x2) < (x4_36)) {
				t2 = x3;
			} else {
				t2 = 4294967295u32;
			}
			res = t2;
			return res;
		}
		x3 = x4_40;
	}
	res = 4294967295u32;
	return res;
}

/// `consolidate_place_items_inner`.
pub(super) unsafe fn ica8746a17a442630(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t5: R<2>;
					let t6 = bits(&live);
					let mut t7 = [0u32; 8];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t7[j] = if t9 { u32::MAX } else { 0 };
					}
					t5 = regs2(t7);
					t4 = !t5;
				}
				x10 = t4;
				let t10 = x10 & live;
				if any(&t10) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t11 = Z2;
				let t12 = live & x10;
				let t13 = live & !x10;
				if any(&t12) {
					let t14: R<2>;
					let t15 = bits(&t12);
					if t15.count_ones() <= 2 {
						let mut t16 = [0u32; 8];
						let mut t17 = t15;
						while t17 != 0 {
							let j = t17.trailing_zeros() as usize;
							t17 &= t17 - 1;
							let t18: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t19: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t20: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22 = i777c62af0ed6c519(l, lid0, splat(u32::MAX), arg0, t18, t19, x3, t20, t21);
							t16[j] = t22;
						}
						t14 = regs2(t16);
					} else {
						let t23: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t24: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t25: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27 = i777c62af0ed6c519(l, lid0, t12, arg0, t23, t24, x3, t25, t26);
						t14 = splat(t27);
					}
					t11 = bsl_r(t12, t14, t11);
				}
				{
					t11 = bsl_r(t13, t1, t11);
				}
				let t28 = bits(&live);
				let t29 = words2(t11);
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t29[j]);
				}
				let t31 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t32 = bits(&live);
			let mut t33 = t32;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `phase_pstarts`.
pub(super) unsafe fn ica8d8189e2f77cdb(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2);
	let t1 = Z2;
	let t2 = ceq_r(t0, t1);
	let t3 = live & !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5 = ibb85f1e063a3317c(l, lid0, t3, x0, x1, t0);
		let t6 = iota(x2.wrapping_sub(1u32));
		let t7 = ibb85f1e063a3317c(l, lid0, t3, x0, x1, t6);
		let t8 = ne64(t5, t7);
		t4 = bsl_r(t3, t8, t4);
	}
	let mut t9 = Z2;
	let t10 = live & t4;
	let t11 = live & !t4;
	{
		let t12 = splat(1u32);
		t9 = bsl_r(t10, t12, t9);
	}
	{
		t9 = bsl_r(t11, t1, t9);
	}
	let t13: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(52usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
	let t14 = words2(t13);
	stj_u32(live, t9, |j| ((x1 as *const *const u8).read_unaligned() as *mut u8).add(t14[j] as usize * 1));
}

/// `cache_open_open_inner`.
pub(super) unsafe fn icaab9ee52e273c08(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: u64 = 0;
	let mut x13: bool = false;
	let mut live = splat(u32::MAX);
	x8 = ia633b00d1c38c00e(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
		x12 = (arg2 as *const u64).read_unaligned();
		let mut t11: bool = (x11.wrapping_add(336usize) as *const u64).read_unaligned() == 0u64;
		if t11 {
			t11 = (x11.wrapping_add(328usize) as *const u64).read_unaligned() == x12;
		}
		x13 = t11;
		(x11.wrapping_add(320usize) as *mut u64).write_unaligned(64u64);
		let t12: u32;
		if x13 {
			t12 = 1u32;
		} else {
			t12 = 0u32;
		}
		(x11.wrapping_add(344usize) as *mut u64).write_unaligned(t12 as u64);
		if !(x13) {
			(x11.wrapping_add(352usize) as *mut u64).write_unaligned(0u64);
			(x11.wrapping_add(360usize) as *mut u64).write_unaligned(0u64);
			(x11.wrapping_add(368usize) as *mut u64).write_unaligned(0u64);
			(x11.wrapping_add(376usize) as *mut u64).write_unaligned(0u64);
			(x11.wrapping_add(328usize) as *mut u64).write_unaligned(0u64);
		}
		(x11.wrapping_add(336usize) as *mut u64).write_unaligned(1u64);
	}
}

/// `clif_t_mask`.
pub(super) unsafe fn icaf6156530ff21ea(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = splat(8u32);
	let t1 = cge_r(x0, t0);
	let mut t2 = Z4;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = splat64(!0u64);
		t2 = bsl_w(t3, t5, t2);
	}
	{
		let t6 = x0 * t0;
		let t7: R<2> = lo(t6);
		let t8 = shlv64(splat64(1u64), t7);
		let t9 = t8 - splat64(1u64);
		t2 = bsl_w(t4, t9, t2);
	}
	res = t2;
	return res;
}

/// `layer_kills`.
pub(super) unsafe fn icb05588ffc2a4274(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i20d14bc56b1efc2d(l, lid0, live, x0b, x0i, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = iota(x0i);
		let t5 = ix_on(live, t4);
		let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 64);
		let t7: R<2>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let t9 = words4(t6);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8);
				t10[j] = t12;
			}
			t7 = regs2(t10);
		} else {
			t7 = ied1a1717c6a5b3c8(l, lid0, live, t6);
		}
		let t13 = ix_on(live, t4);
		let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 64);
		let t15: R<4>;
		let t16 = bits(&live);
		if t16.count_ones() <= 2 {
			let t17 = words4(t14);
			let t18 = words2(x3);
			let mut t19 = [0u32; 16];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j], 5u32);
				t19[j] = vgetq_lane_u32::<0>(t21[0]);
				t19[8 + j] = vgetq_lane_u32::<0>(t21[2]);
			}
			t15 = regs4(t19);
		} else {
			let t22 = splat(5u32);
			t15 = iafb2cfadabd7f763(l, lid0, live, t14, x3, t22);
		}
		let t23: R<2> = lo(t15);
		x4 = t7 + t23;
		let t24 = ix_on(live, t4);
		let t25 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t24, 64);
		let t26: R<4>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let t28 = words4(t25);
			let t29 = words2(x3);
			let mut t30 = [0u32; 16];
			let mut t31 = t27;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], 3u32);
				t30[j] = vgetq_lane_u32::<0>(t32[0]);
				t30[8 + j] = vgetq_lane_u32::<0>(t32[2]);
			}
			t26 = regs4(t30);
		} else {
			let t33 = splat(3u32);
			t26 = iafb2cfadabd7f763(l, lid0, live, t25, x3, t33);
		}
		x5 = lo(t26);
		x6 = x4;
		x7 = x4 + x5;
		let mut t34 = live;
		loop {
			let t35 = clt_r(x6, x7);
			t34 = t34 & t35;
			if !any(&t34) { break; }
			let t36 = x6 + x7;
			x8 = R(core::array::from_fn(|r| vshlq_u32(t36[r], vdupq_n_s32(-1))));
			let t37 = ix_on(t34, t4);
			let t38 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t37, 64);
			ieed7a9f8320a919b(l, lid0, t34, t38, 1u32);
			let t39 = ix_on(t34, t4);
			let t40 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t39, 64);
			let t41: R<4>;
			let t42 = bits(&t34);
			if t42.count_ones() <= 2 {
				let t43 = words4(t40);
				let t44 = words2(x8);
				let mut t45 = [0u32; 16];
				let mut t46 = t42;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, t44[j], 1u32);
					t45[j] = vgetq_lane_u32::<0>(t47[0]);
					t45[8 + j] = vgetq_lane_u32::<0>(t47[2]);
				}
				t41 = regs4(t45);
			} else {
				let t48 = splat(1u32);
				t41 = iafb2cfadabd7f763(l, lid0, t34, t40, x8, t48);
			}
			let t49: R<2> = lo(t41);
			let t50 = clt_r(t49, x2);
			let t51 = t34 & t50;
			{
				let t52 = splat(1u32);
				let t53 = x8 + t52;
				x6 = bsl_r(t51, t53, x6);
			}
			let t54 = t34 & !t50;
			{
				x7 = bsl_r(t54, x8, x7);
			}
		}
		let t55 = x4 + x5;
		let t56 = clt_r(x6, t55);
		let t57 = live & t56;
		let mut t58: R<2> = t56;
		if any(&t57) {
			let t59 = ix_on(t57, t4);
			let t60 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t59, 64);
			let t61: R<4>;
			let t62 = bits(&t57);
			if t62.count_ones() <= 2 {
				let t63 = words4(t60);
				let t64 = words2(x6);
				let mut t65 = [0u32; 16];
				let mut t66 = t62;
				while t66 != 0 {
					let j = t66.trailing_zeros() as usize;
					t66 &= t66 - 1;
					let t67 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t63[8 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], 1u32);
					t65[j] = vgetq_lane_u32::<0>(t67[0]);
					t65[8 + j] = vgetq_lane_u32::<0>(t67[2]);
				}
				t61 = regs4(t65);
			} else {
				let t68 = splat(1u32);
				t61 = iafb2cfadabd7f763(l, lid0, t57, t60, x6, t68);
			}
			let t69: R<2> = lo(t61);
			let t70 = ceq_r(t69, x2);
			t58 = bsl_r(t57, t70, t58);
		}
		res = bsl_r(live, t58, res);
		live = live & !live;
	}
	res
}

/// `ix_place`.
pub(super) unsafe fn icb378011b0873029(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: R<2>, x4: u32, x5: u32) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z2; 9];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = x4.wrapping_mul(16u32);
	let t0 = iota(x5);
	let t1 = splat(x6);
	let mut t2x = [0u32; 8];
	let mut t2y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t2x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t2y.as_mut_ptr().add(4 * r), t1[r]); }
	for j in 0..8 { t2x[j] = (t2x[j] as u32).checked_div(t2y[j] as u32).unwrap_or(0) as u32; }
	let t3: R<2> = R([vld1q_u32(t2x.as_ptr().add(0)), vld1q_u32(t2x.as_ptr().add(4))]);
	let t4 = splat(x6);
	x7 = t3 * t4;
	let t5 = splat(x4);
	let mut t6x = [0u32; 8];
	let mut t6y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t6x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t6y.as_mut_ptr().add(4 * r), t5[r]); }
	for j in 0..8 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	let t7: R<2> = R([vld1q_u32(t6x.as_ptr().add(0)), vld1q_u32(t6x.as_ptr().add(4))]);
	let t8 = splat(x4);
	x8 = t7 * t8;
	let t9: R<2>;
	if (4u32) == 4u32 && ((x5.wrapping_mul(4u32).wrapping_add(x2)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t10 = (x1 as *const u8).add((x5.wrapping_mul(4u32).wrapping_add(x2) as usize) * 1);
		t9 = R(core::array::from_fn(|r| vld1q_u32((t10 as *const u32).add(4 * r))));
	} else {
		let mut t11 = Z2;
		if ((x5.wrapping_mul(4u32).wrapping_add(x2)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t12 = (x1 as *const u8).add((x5.wrapping_mul(4u32).wrapping_add(x2) as usize) * 1);
			let t13 = (4u32 as usize) * 1;
			t11 = ldj_u32(|j| t12.add(j * t13) as *const u8);
		} else {
			let t14: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32).wrapping_add(x2)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t15 = ix_on(live, t14);
			t11 = ld_u32(x1 as *const u8, t15, 1);
		}
		t9 = t11;
	}
	x9 = t9;
	let t16 = t0 - x8;
	x10 = x7 + t16;
	let t17 = x3 - x7;
	let t18 = splat(x6);
	let t19 = clt_r(t17, t18);
	let mut t20 = Z2;
	let t21 = live & t19;
	let t22 = live & !t19;
	{
		t20 = bsl_r(t21, x3, t20);
	}
	{
		let t23 = splat(x6);
		let t24 = x7 + t23;
		t20 = bsl_r(t22, t24, t20);
	}
	x11 = t20;
	x12 = x7;
	let mut t25 = live;
	loop {
		let t26 = clt_r(x12, x11);
		t25 = t25 & t26;
		if !any(&t25) { break; }
		let mut t27 = Z2;
		let t28 = ceq_r(x12, x8);
		let t29 = t25 & t28;
		if any(&t29) {
			t27 = t27 | t29;
		}
		let t30: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t25[r], live[r]), t27[r])));
		if any(&t30) {
			x13 = x12;
			let t31 = x11 - x12;
			let t32 = splat(x4);
			let t33 = clt_r(t31, t32);
			let mut t34 = Z2;
			let t35 = t30 & t33;
			let t36 = t30 & !t33;
			{
				t34 = bsl_r(t35, x11, t34);
			}
			{
				let t37 = splat(x4);
				let t38 = x12 + t37;
				t34 = bsl_r(t36, t38, t34);
			}
			x14 = t34;
			let mut t39 = t30;
			loop {
				let t40 = clt_r(x13, x14);
				t39 = t39 & t40;
				if !any(&t39) { break; }
				let t41 = x13 + x14;
				x15 = R(core::array::from_fn(|r| vshlq_u32(t41[r], vdupq_n_s32(-1))));
				let t42 = splat(4u32);
				let t43 = t42 * x15;
				let t44 = splat(x2);
				let t45 = t44 + t43;
				let t46 = ix_on(t39, t45);
				let t47 = ld_u32(x1 as *const u8, t46, 1);
				let t48: R<2>;
				let t49 = bits(&t39);
				if t49.count_ones() <= 2 {
					let t50 = words2(t47);
					let t51 = words2(x9);
					let mut t52 = [0u32; 8];
					let mut t53 = t49;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = if6b0efdaa00da465(l, lid0, splat(u32::MAX), x0, t50[j], t51[j]);
						t52[j] = if t54 { u32::MAX } else { 0 };
					}
					t48 = regs2(t52);
				} else {
					t48 = i87952a2fbb15fc6b(l, lid0, t39, x0, t47, x9);
				}
				let t55 = t39 & t48;
				{
					let t56 = splat(1u32);
					let t57 = x15 + t56;
					x13 = bsl_r(t55, t57, x13);
				}
				let t58 = t39 & !t48;
				{
					x14 = bsl_r(t58, x15, x14);
				}
			}
			let t59 = x13 - x12;
			let t60 = x10 + t59;
			x10 = bsl_r(t30, t60, x10);
		}
		let t61 = t25 & live;
		let t62 = splat(x4);
		let t63 = x12 + t62;
		x12 = bsl_r(t61, t63, x12);
	}
	res = x10;
	return res;
}

/// `sk_few_remove`.
pub(super) unsafe fn icb45023667d25c88(l: &Launch, lid0: u32, x0: *const u8, x1: i64, x2: i64) -> i64 {
	let mut x3: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: i64 = 0;
	x3 = 0u32;
	't0: loop {
		if !((x3 as u64) < (x0.wrapping_add(16usize) as *const u64).read_unaligned()) { break; }
		't1: {
			if (((x0.wrapping_add(1360usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((0u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) != (x1)) {
				break 't1;
			}
			if (((x0.wrapping_add(1360usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) <= (0i64)) {
				res = (-1i32) as i64;
				return res;
			}
			let t2: i64;
			if ((((x0.wrapping_add(1360usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()).wrapping_sub(x2)) > (0i64)) {
				t2 = (x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_sub(x2);
			} else {
				t2 = 0i64;
			}
			(x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(t2);
			res = (x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
			return res;
		}
		let t3 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = (-1i32) as i64;
	return res;
}

/// `delta_touch`.
#[inline]
pub(super) unsafe fn icb5db07f631dced2(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1 = t0 & live;
	if any(&t1) {
		let t2 = splat(x1);
		let t3 = i53c6808f93654530(l, lid0, live, x0, t2);
	}
}

/// `merge_xpasses_inner`.
pub(super) unsafe fn icb635b6666cd8e01(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x15: u32 = 0;
	let mut live = splat(u32::MAX);
	x8 = ia633b00d1c38c00e(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
		let t11 = i4c1727501ae4e403(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ia6023b791ea6df9c(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = id9d23cc5afbd9b0a(l, lid0, live, t11.as_ptr());
		let t16 = i5530df9743aa1ba0(l, lid0, live, t13.as_ptr());
		let t17 = i53667d1c4fe1f209(l, lid0, live, t14, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned(), (t15.as_ptr() as *const u32).read_unaligned().wrapping_mul(t16));
		let t18 = i09079509f58307b1(l, lid0, live, t13.as_ptr());
		x15 = i87c56e5e4d20cdae(l, lid0, live, (t13.as_ptr() as *const *const u8).read_unaligned(), 24u32, t18);
		let t19 = splat(x15);
		let t20 = clt_r(t0, t19);
		let t21 = live & t20;
		if any(&t21) {
			let t22 = id589ca3b593926d4(l, lid0, t21, t13.as_ptr());
			let t23: R<2>;
			let t24 = bits(&t21);
			if t24.count_ones() <= 2 {
				let mut t25 = [0u32; 8];
				let mut t26 = t24;
				while t26 != 0 {
					let j = t26.trailing_zeros() as usize;
					t26 &= t26 - 1;
					let t27 = i09079509f58307b1(l, lid0, splat(u32::MAX), t13.as_ptr());
					t25[j] = t27;
				}
				t23 = regs2(t25);
			} else {
				let t28 = i09079509f58307b1(l, lid0, t21, t13.as_ptr());
				t23 = splat(t28);
			}
			let t29 = bits(&t21);
			if t29.count_ones() <= 2 {
				let t30 = words2(t23);
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					i61293251d7a0c423(l, lid0, t22.as_ptr(), (t13.as_ptr() as *const *const u8).read_unaligned(), 24u32, (t13.as_ptr() as *const *const u8).read_unaligned(), (t13.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned(), (t13.as_ptr().wrapping_add(20usize) as *const u32).read_unaligned(), t30[j], x10.wrapping_add(j as u32));
				}
			} else {
				i147b1cfd5e92e517(l, lid0, t21, t22.as_ptr(), (t13.as_ptr() as *const *const u8).read_unaligned(), 24u32, (t13.as_ptr() as *const *const u8).read_unaligned(), (t13.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned(), (t13.as_ptr().wrapping_add(20usize) as *const u32).read_unaligned(), t23, x10);
			}
		}
		let t32 = live & !t20;
		if any(&t32) {
			let t33 = i83e8c673a57686ba(l, lid0, t32, t11.as_ptr(), x13);
			let t34 = ia0d6f03f6fdd3f19(l, lid0, t32, t17.as_ptr(), t33.as_ptr());
			let t35 = id9d23cc5afbd9b0a(l, lid0, t32, t11.as_ptr());
			let t36: R<2>;
			let t37 = bits(&t32);
			if t37.count_ones() <= 2 {
				let mut t38 = [0u32; 8];
				let mut t39 = t37;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t13.as_ptr());
					t38[j] = t40;
				}
				t36 = regs2(t38);
			} else {
				let t41 = i5530df9743aa1ba0(l, lid0, t32, t13.as_ptr());
				t36 = splat(t41);
			}
			let t42 = splat((t35.as_ptr() as *const u32).read_unaligned());
			let t43 = t42 * t36;
			let t44 = bits(&t32);
			if t44.count_ones() <= 2 {
				let t45 = words2(t43);
				let mut t46 = t44;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					i0c8ec131a868d86a(l, lid0, t34.as_ptr(), (t13.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t17.as_ptr() as *const *const u8).read_unaligned(), (t17.as_ptr().wrapping_add(24usize) as *const u32).read_unaligned(), (t17.as_ptr().wrapping_add(28usize) as *const u32).read_unaligned(), t45[j], x10.wrapping_sub(x15).wrapping_add(j as u32));
				}
			} else {
				i0fdc0a6d0fda00f8(l, lid0, t32, t34.as_ptr(), (t13.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t17.as_ptr() as *const *const u8).read_unaligned(), (t17.as_ptr().wrapping_add(24usize) as *const u32).read_unaligned(), (t17.as_ptr().wrapping_add(28usize) as *const u32).read_unaligned(), t43, x10.wrapping_sub(x15));
			}
		}
	}
}

/// `clif_rel_key_mix`.
pub(super) unsafe fn icc0936314fd6ce59(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: R<4>, x3: R<4>) -> R<4> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10] = [Z4; 6];
	let mut live = k;
	let mut res = Z4;
	x4 = 0u32;
	let t0 = splat64(0u64);
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = x5 ^ x6;
	x8 = x7 * splat64(11400714819323198485u64);
	x9 = shr64(x8, 29u64 as u32);
	x10 = x8 ^ x9;
	res = x10;
	return res;
}

/// `text_utf8`.
pub(super) unsafe fn iccbc0c3bac0a0114(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: &mut R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1 = clt_r(x0, t0);
	let t2 = live & t1;
	if any(&t2) {
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t2, x0, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t3 = splat(1u32);
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = splat(2048u32);
		let t5 = clt_r(x0, t4);
		let t6 = live & t5;
		if any(&t6) {
			let t7: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
			let t8 = splat(192u32);
			let t9 = t8 | t7;
			let t10 = splat(63u32);
			let t11 = x0 & t10;
			let t12 = t0 | t11;
			let t13: R<2> = R(core::array::from_fn(|r| vshlq_u32(t12[r], vdupq_n_s32((8u32 & 31) as i32))));
			let t14 = t9 | t13;
			(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t6, t14, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
			let t15 = splat(2u32);
			res = bsl_r(t6, t15, res);
			live = live & !t6;
		}
		if any(&live) {
			let t16 = splat(65536u32);
			let t17 = clt_r(x0, t16);
			let t18 = live & t17;
			if any(&t18) {
				let t19: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
				let t20 = splat(224u32);
				let t21 = t20 | t19;
				let t22: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
				let t23 = splat(63u32);
				let t24 = t22 & t23;
				let t25 = t0 | t24;
				let t26: R<2> = R(core::array::from_fn(|r| vshlq_u32(t25[r], vdupq_n_s32((8u32 & 31) as i32))));
				let t27 = t21 | t26;
				let t28 = x0 & t23;
				let t29 = t0 | t28;
				let t30: R<2> = R(core::array::from_fn(|r| vshlq_u32(t29[r], vdupq_n_s32((16u32 & 31) as i32))));
				let t31 = t27 | t30;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t18, t31, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t32 = splat(3u32);
				res = bsl_r(t18, t32, res);
				live = live & !t18;
			}
			if any(&live) {
				let t33: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32)))));
				let t34 = splat(240u32);
				let t35 = t34 | t33;
				let t36: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
				let t37 = splat(63u32);
				let t38 = t36 & t37;
				let t39 = t0 | t38;
				let t40: R<2> = R(core::array::from_fn(|r| vshlq_u32(t39[r], vdupq_n_s32((8u32 & 31) as i32))));
				let t41 = t35 | t40;
				let t42: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
				let t43 = t42 & t37;
				let t44 = t0 | t43;
				let t45: R<2> = R(core::array::from_fn(|r| vshlq_u32(t44[r], vdupq_n_s32((16u32 & 31) as i32))));
				let t46 = t41 | t45;
				let t47 = x0 & t37;
				let t48 = t0 | t47;
				let t49: R<2> = R(core::array::from_fn(|r| vshlq_u32(t48[r], vdupq_n_s32((24u32 & 31) as i32))));
				let t50 = t46 | t49;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t50, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t51 = splat(4u32);
				res = bsl_r(live, t51, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `sk_vlen`.
pub(super) unsafe fn iccde66a80b979156(l: &Launch, lid0: u32, k: R<2>, mut x0: R<4>) -> R<2> {
	let mut x1 = Z2;
	let mut live = k;
	let mut res = Z2;
	x1 = splat(1u32);
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = words4(x0);
				let mut x0_j: u64 = (t3[8 + j] as u64) << 32 | t3[j] as u64;
				let t4 = words2(x1);
				let mut x1_j: u32 = t4[j];
				loop {
					if !(x0_j >= 128u64) { break; }
					let t5 = x1_j;
					x1_j = x1_j.wrapping_add(1u32);
					x0_j = x0_j.wrapping_shr(7u64 as u32);
				}
				let mut t6 = words4(x0);
				t6[j] = x0_j as u32;
				t6[8 + j] = (x0_j as u64 >> 32) as u32;
				x0 = regs4(t6);
				let mut t7 = words2(x1);
				t7[j] = x1_j as u32;
				x1 = regs2(t7);
			}
			break;
		}
		let t8 = ge64(x0, splat64(128u64));
		t0 = t0 & t8;
		if !any(&t0) { break; }
		let t9 = x1;
		x1 = x1 - t0;
		let t10 = t0 & live;
		x0 = shr64(x0, 7u64 as u32);
	}
	res = x1;
	return res;
}

/// `clif_f16_end_stated`.
#[inline]
pub(super) unsafe fn icd3c7d28c75e8845(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ia55bd3c1762dd6cb(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = i9763b15f1fdb6068(l, lid0, live, x0, &mut (*x1), x2);
	res = t0 + t1;
	return res;
}

/// `k0_args`.
pub(super) unsafe fn icddc86cda5e51b88(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>, x4: R<2>, x5: &mut R<2>) -> R<2> {
	let [mut x6, mut x7, mut x8] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = splat(0i32 as u32);
	x7 = i3dfff2813db6595d(l, lid0, live, &mut (*x0), x4);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x7, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let mut t3 = Z2;
		let t4 = i8e84bd9ea86c3364(l, lid0, t0, &mut (*x0), x7);
		let t5 = !t4;
		let t6 = t0 & t5;
		if any(&t6) {
			t3 = t3 | t6;
		}
		let t7: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t3[r])));
		if any(&t7) {
			let t8 = sx64(x3);
			let t9 = x6;
			x6 = x6 - t7;
			let t10 = sx64(t9);
			let t11 = bits(&t7);
			if t11.count_ones() <= 2 {
				let t12 = words4((*x0)[21]);
				let t13 = words2(x2);
				let t14 = words4(t8);
				let t15 = words4(t10);
				let t16 = words2(x7);
				let mut t17 = t11;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					i2184758160227e3e(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 2u32, ((t12[8 + j] as u64) << 32 | t12[j] as u64) as i64, ((t13[j] as usize).wrapping_mul(1) as u64) as i64, ((t14[8 + j] as u64) << 32 | t14[j] as u64) as i64, (-1i32) as i64, ((t15[8 + j] as u64) << 32 | t15[j] as u64) as i64, ((t16[j] as usize).wrapping_mul(1) as u64) as i64);
				}
			} else {
				let t18 = cat_w(lo(x2), Z2);
				let t19 = cat_w(lo(x7), Z2);
				ifba7792ff4535f2b(l, lid0, t7, x1b, x1i, 2u32, (*x0)[21], t18, t8, (-1i32) as i64, t10, t19);
			}
			let mut t20 = t7;
			loop {
				x8 = i0f28e195c21d3199(l, lid0, t20, &mut (*x0), x1b, x1i, x7, &mut (*x5));
				let t21 = cne_r(x8, t1);
				let t22 = t20 & t21;
				{
					res = bsl_r(t22, x8, res);
					live = live & !t22;
				}
				t20 = t20 & live;
				if any(&t20) {
					let t23 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t20 = t20 & t23;
				}
				if !any(&t20) { break; }
			}
		}
		let t24 = t0 & live;
		let t25 = i6626f76e0bd068db(l, lid0, t24, &mut (*x0), x4, x7);
		x7 = bsl_r(t24, t25, x7);
		t0 = t0 & live;
	}
	if any(&live) {
		let t26 = splat(4294967295u32);
		res = bsl_r(live, t26, res);
		live = live & !live;
	}
	res
}

/// `sk_reg`.
#[inline]
pub(super) unsafe fn ice03a72b28ec18cf(l: &Launch, lid0: u32, x0: u64) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = x0.wrapping_shr(56u64 as u32) as u32;
	return res;
}

/// `delta_sort_from`.
pub(super) unsafe fn ice860f928a9372d0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if (((x0.wrapping_add((((x1).wrapping_add(4u32)) as u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
		t0 = x3;
	} else {
		t0 = x2;
	}
	res = t0;
	return res;
}

/// `rel_put`.
#[inline]
pub(super) unsafe fn icebc6bd4484b74ed(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: u32, x4: R<4>) {
	let mut live = k;
	let t0 = splat(40u32);
	let t1 = x1 + t0;
	let t2 = i7f76bbd538fb5359(l, lid0, live, x0, t1, x2, x3, x4);
}

/// `chunks_hold`.
#[inline]
pub(super) unsafe fn icf1c6ce9c599e276(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u64 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x2 = x0.checked_div(4u32).unwrap_or(0);
	let t0 = iee58707c3c356a0e(l, lid0, live, x0, x1);
	res = 1u64.wrapping_shl((x2 as u64) as u32).wrapping_sub(1u64).wrapping_shl((x1 as u64) as u32).wrapping_add((x0.checked_rem(4u32).unwrap_or(0) as u64).wrapping_mul(t0));
	return res;
}

/// `ix_ordered`.
pub(super) unsafe fn icfb5d0ddf808b52e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i617caae0140c9b84(l, lid0, live, x0, x1, x2);
	let t1 = splat(4u32);
	let t2 = t0 + t1;
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x0 as *const u8, t3, 1);
	let t5 = Z2;
	res = cne_r(t4, t5);
	return res;
}

/// `clif_col_at`.
pub(super) unsafe fn id08793eb1f8b5ee0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x14: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x12, mut x13, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33] = [Z2; 22];
	let [mut x9, mut x10, mut x11, mut x15, mut x16, mut x17, mut x18] = [Z4; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	x4 = t0;
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = ix_on(live, x4);
	x7 = ld_u32(x0 as *const u8, t1, 1);
	x8 = x5;
	x9 = cat_w(lo(x6), Z2);
	let t2 = splat(63u32);
	let t3 = x8 & t2;
	let t4: R<2> = lo(t3);
	x10 = shrv64(x9, t4);
	x11 = x10 + splat64(1u64);
	x12 = i0cfeab65699c236e(l, lid0, live, x11);
	x13 = t2 - x12;
	x14 = 1u64;
	let t5 = x13 & t2;
	let t6: R<2> = lo(t5);
	x15 = shlv64(splat64(x14), t6);
	x16 = x15 + splat64(18446744073709551615u64);
	let t7 = x8 & t2;
	let t8: R<2> = lo(t7);
	x17 = shlv64(x16, t8);
	x18 = x9 - x17;
	x19 = x8 + x13;
	let t9 = splat(18446744073709551614u64 as u32);
	x20 = x19 + t9;
	let t10 = x20 & t2;
	let t11: R<2> = lo(t10);
	let t12 = shrv64(x18, t11);
	x21 = lo(t12);
	let t13: R<2>;
	if ((2u32) < (32u32)) {
		t13 = R(core::array::from_fn(|r| vshlq_u32(x13[r], vdupq_n_s32((2u32 & 31) as i32))));
	} else {
		t13 = t0;
	}
	x22 = t13;
	x23 = x22 + x21;
	let t14 = x20 & t2;
	let t15 = splat(32u32);
	let t16 = clt_r(t14, t15);
	let mut t17 = Z2;
	let t18 = live & t16;
	let t19 = live & !t16;
	{
		let t20 = splat(31u32);
		let t21 = x20 & t20;
		let t22 = splat(x14 as u32);
		let t23: R<2> = R(core::array::from_fn(|r| vshlq_u32(t22[r], vreinterpretq_s32_u32(vandq_u32(t21[r], vdupq_n_u32(31))))));
		t17 = bsl_r(t18, t23, t17);
	}
	{
		t17 = bsl_r(t19, t0, t17);
	}
	x24 = t17;
	let t24 = splat(18446744073709551615u64 as u32);
	x25 = x24 + t24;
	let t25: R<2> = lo(x18);
	x26 = t25 & x25;
	let t26: R<2>;
	if ((3u32) < (32u32)) {
		t26 = R(core::array::from_fn(|r| vshlq_u32(x23[r], vdupq_n_s32((3u32 & 31) as i32))));
	} else {
		t26 = t0;
	}
	x27 = t26;
	x28 = x4 + x27;
	let t27 = splat(8u32);
	let t28 = x28 + t27;
	let t29 = ix_on(live, t28);
	x29 = ld_u32(x0 as *const u8, t29, 1);
	x30 = x4 + x29;
	x31 = x7;
	x32 = x26 * x31;
	x33 = x30 + x32;
	res = x33;
	return res;
}

/// `cache_open_open_items_inner`.
pub(super) unsafe fn id090e8d68d2bb62b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t5: R<2>;
					let t6 = bits(&live);
					let mut t7 = [0u32; 8];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t7[j] = if t9 { u32::MAX } else { 0 };
					}
					t5 = regs2(t7);
					t4 = !t5;
				}
				x10 = t4;
				let t10 = x10 & live;
				if any(&t10) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t11 = Z2;
				let t12 = live & x10;
				let t13 = live & !x10;
				if any(&t12) {
					let t14: R<2>;
					let t15 = bits(&t12);
					if t15.count_ones() <= 2 {
						let mut t16 = [0u32; 8];
						let mut t17 = t15;
						while t17 != 0 {
							let j = t17.trailing_zeros() as usize;
							t17 &= t17 - 1;
							let t18: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t19: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t20: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22 = i36c058eb18e83913(l, lid0, splat(u32::MAX), arg0, t18, t19, x3, t20, t21);
							t16[j] = t22;
						}
						t14 = regs2(t16);
					} else {
						let t23: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t24: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t25: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27 = i36c058eb18e83913(l, lid0, t12, arg0, t23, t24, x3, t25, t26);
						t14 = splat(t27);
					}
					t11 = bsl_r(t12, t14, t11);
				}
				{
					t11 = bsl_r(t13, t1, t11);
				}
				let t28 = bits(&live);
				let t29 = words2(t11);
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t29[j]);
				}
				let t31 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t32 = bits(&live);
			let mut t33 = t32;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `rr_kind`.
#[inline]
pub(super) unsafe fn id0fda6ac88ec5cb5(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i0d21aa6378918d48(l, lid0, live, x0, x1);
	let t1 = splat(65535u32);
	res = t0 & t1;
	return res;
}

/// `rr_text`.
pub(super) unsafe fn id16265330270b2d0(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 24]; 8] {
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [Z2; 2];
	let mut x2_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	x2_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x2_0, live);
	let t1 = Z2;
	x2_8 = t1;
	x2_12 = t1;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	let t2 = addrs_w(x0, live);
	x2_0 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	let t3 = addrs_w(x2_0, live);
	let t4 = x0 + splat64(8u64);
	let t5: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t6 = ldj_u64(|j| (t5[j] as *const u8) as *const u8);
	let t7 = x0 + splat64(32u64);
	let t8: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	x2_8 = id421588afdbe737e(l, lid0, live, t6, t7, x1);
	let t9 = x0 + splat64(8u64);
	let t10: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	let t12 = x0 + splat64(32u64);
	let t13: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	x2_12 = ief8c10e3a5df0f8b(l, lid0, live, t11, t12, x1);
	x2_16 = 0i32 != 0;
	let mut t14 = [[0u8; 24]; 8];
	let t15 = words4(x2_0);
	let t16 = words2(x2_8);
	let t17 = words2(x2_12);
	for j in 0..8 { (t14[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8); (t14[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t16[j]); (t14[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t17[j]); (t14[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t14[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t14[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t14[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `ord_place`.
pub(super) unsafe fn id1f978db18bc1263(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z2; 9];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = x4.wrapping_mul(16u32);
	let t0 = iota(x5);
	let t1 = splat(x6);
	let mut t2x = [0u32; 8];
	let mut t2y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t2x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t2y.as_mut_ptr().add(4 * r), t1[r]); }
	for j in 0..8 { t2x[j] = (t2x[j] as u32).checked_div(t2y[j] as u32).unwrap_or(0) as u32; }
	let t3: R<2> = R([vld1q_u32(t2x.as_ptr().add(0)), vld1q_u32(t2x.as_ptr().add(4))]);
	let t4 = splat(x6);
	x7 = t3 * t4;
	let t5 = splat(x4);
	let mut t6x = [0u32; 8];
	let mut t6y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t6x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t6y.as_mut_ptr().add(4 * r), t5[r]); }
	for j in 0..8 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	let t7: R<2> = R([vld1q_u32(t6x.as_ptr().add(0)), vld1q_u32(t6x.as_ptr().add(4))]);
	let t8 = splat(x4);
	x8 = t7 * t8;
	let t9: R<2>;
	if (4u32) == 4u32 && ((x5.wrapping_mul(4u32).wrapping_add(x2)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t10 = (x1 as *const u8).add((x5.wrapping_mul(4u32).wrapping_add(x2) as usize) * 1);
		t9 = R(core::array::from_fn(|r| vld1q_u32((t10 as *const u32).add(4 * r))));
	} else {
		let mut t11 = Z2;
		if ((x5.wrapping_mul(4u32).wrapping_add(x2)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t12 = (x1 as *const u8).add((x5.wrapping_mul(4u32).wrapping_add(x2) as usize) * 1);
			let t13 = (4u32 as usize) * 1;
			t11 = ldj_u32(|j| t12.add(j * t13) as *const u8);
		} else {
			let t14: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32).wrapping_add(x2)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t15 = ix_on(live, t14);
			t11 = ld_u32(x1 as *const u8, t15, 1);
		}
		t9 = t11;
	}
	x9 = t9;
	let t16 = t0 - x8;
	x10 = x7 + t16;
	let t17 = splat(x3);
	let t18 = t17 - x7;
	let t19 = splat(x6);
	let t20 = clt_r(t18, t19);
	let mut t21 = Z2;
	let t22 = live & t20;
	let t23 = live & !t20;
	{
		let t24 = splat(x3);
		t21 = bsl_r(t22, t24, t21);
	}
	{
		let t25 = splat(x6);
		let t26 = x7 + t25;
		t21 = bsl_r(t23, t26, t21);
	}
	x11 = t21;
	x12 = x7;
	let mut t27 = live;
	loop {
		let t28 = clt_r(x12, x11);
		t27 = t27 & t28;
		if !any(&t27) { break; }
		let mut t29 = Z2;
		let t30 = ceq_r(x12, x8);
		let t31 = t27 & t30;
		if any(&t31) {
			t29 = t29 | t31;
		}
		let t32: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t27[r], live[r]), t29[r])));
		if any(&t32) {
			x13 = x12;
			let t33 = x11 - x12;
			let t34 = splat(x4);
			let t35 = clt_r(t33, t34);
			let mut t36 = Z2;
			let t37 = t32 & t35;
			let t38 = t32 & !t35;
			{
				t36 = bsl_r(t37, x11, t36);
			}
			{
				let t39 = splat(x4);
				let t40 = x12 + t39;
				t36 = bsl_r(t38, t40, t36);
			}
			x14 = t36;
			let mut t41 = t32;
			loop {
				let t42 = clt_r(x13, x14);
				t41 = t41 & t42;
				if !any(&t41) { break; }
				let t43 = x13 + x14;
				x15 = R(core::array::from_fn(|r| vshlq_u32(t43[r], vdupq_n_s32(-1))));
				let t44 = splat(4u32);
				let t45 = t44 * x15;
				let t46 = splat(x2);
				let t47 = t46 + t45;
				let t48 = ix_on(t41, t47);
				let t49 = ld_u32(x1 as *const u8, t48, 1);
				let t50 = ia89009a19ea0e5a1(l, lid0, t41, x0, t49, x9);
				let t51 = t41 & t50;
				{
					let t52 = splat(1u32);
					let t53 = x15 + t52;
					x13 = bsl_r(t51, t53, x13);
				}
				let t54 = t41 & !t50;
				{
					x14 = bsl_r(t54, x15, x14);
				}
			}
			let t55 = x13 - x12;
			let t56 = x10 + t55;
			x10 = bsl_r(t32, t56, x10);
		}
		let t57 = t27 & live;
		let t58 = splat(x4);
		let t59 = x12 + t58;
		x12 = bsl_r(t57, t59, x12);
	}
	res = x10;
	return res;
}

/// `merge_places_items_n`.
pub(super) unsafe fn id21287f66924857e(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i4c1727501ae4e403(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = ia6023b791ea6df9c(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i09079509f58307b1(l, lid0, live, t2.as_ptr());
		let t6 = id9d23cc5afbd9b0a(l, lid0, live, t0.as_ptr());
		let t7 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t8 = i77d0fa05e70b412e(l, lid0, live, t5, (t6.as_ptr() as *const u32).read_unaligned().wrapping_mul(t7));
		let t9 = id9d23cc5afbd9b0a(l, lid0, live, t0.as_ptr());
		let t10 = i83e8c673a57686ba(l, lid0, live, t0.as_ptr(), x8);
		let t11: u32 = (t9.as_ptr() as *const u32).read_unaligned().wrapping_mul((t10.as_ptr().wrapping_add(196usize) as *const u32).read_unaligned().wrapping_add(1u32));
		t4 = i77d0fa05e70b412e(l, lid0, live, t8, t11);
	}
	res = t4;
	return res;
}

/// `clif_f16_ld`.
#[inline]
pub(super) unsafe fn id24ad362ddeee67f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = ie75edc22f2c4ec81(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `consolidate_open_items_n`.
#[inline]
pub(super) unsafe fn id299990b2b7877f5(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `atom_is`.
pub(super) unsafe fn id2a5b9a33af8c319(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: *const u8) -> R<2> {
    let a0: u32 = (x2.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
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
	x6 = splat(a0);
	let mut t13 = live;
	loop {
		let t14 = idfd99ab8a85b85a5(l, lid0, t13, x2, &mut x6, &mut x7);
		x8 = bsl_r(t13, t14, x8);
		let t15 = cne_r(t14, t0);
		let t16 = splat(4294967295u32);
		let t17 = cne_r(x8, t16);
		let t18 = t15 & t17;
		t13 = t13 & t18;
		if !any(&t13) { break; }
		x9 = 0u32;
		let mut t19 = t13;
		loop {
			let t20 = splat(x9);
			let t21 = clt_r(t20, x8);
			t19 = t19 & t21;
			if !any(&t19) { break; }
			let t22 = cge_r(x4, x5);
			let t23 = splat(x3);
			let t24 = t23 + x4;
			let t25 = ix_on(t19, t24);
			let t26 = ld_u8(a1 as *const u8, t25, 1);
			let t27: R<2> = R(core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))));
			let t28 = splat(255u32);
			let t29 = t27 & t28;
			let t30 = cne_r(t26, t29);
			let t31 = t22 | t30;
			let t32 = t19 & t31;
			{
				let t33 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t32, t33, res);
				live = live & !t32;
			}
			let t34 = t19 & live;
			let t35 = x9;
			x9 = x9.wrapping_add(1u32);
			let t36 = x4;
			x4 = x4 - t34;
			t19 = t19 & live;
		}
		t13 = t13 & live;
	}
	if any(&live) {
		let t37 = ceq_r(x8, t0);
		let t38 = ceq_r(x4, x5);
		let t39 = t37 & t38;
		res = bsl_r(live, t39, res);
		live = live & !live;
	}
	res
}

/// `ukl_sg_shuffle`.
pub(super) unsafe fn id32fa7f0a36c2bff(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(7u32);
	let t1 = x1 & t0;
	let t2 = bits(&live);
	let t3 = words2(x0);
	let t4 = words2(t1);
	let mut t5 = [0u32; 8];
	for j in 0..8 { let v: u32 = match Some(t4[j] as usize & 7) { Some(s) if (t2 >> s) & 1 != 0 => t3[s], Some(_) if !false => 0, _ => 0 }; t5[j] = v; }
	res = regs2(t5);
	return res;
}

/// `probe_open`.
pub(super) unsafe fn id38e94802912b31f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) {
	let mut x2: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut x7 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 112);
	let t3 = i35b4a58f6f30de0d(l, lid0, live, t2, x1);
	let t4 = words2(live);
	for j in 0..8 { if t4[j] != 0 { core::ptr::copy(((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)), (x0b.wrapping_add(8u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *mut u8, 64); } }
	let t5 = words2(t0);
	stj_u32(live, x1, |j| (x0b.wrapping_add(84u64 as usize) as *mut u8).add(t5[j] as usize * 112));
	let t6 = iota(0u32);
	let t7 = ix_on(live, t6);
	let t8 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t7, 64);
	let t9 = words2(t0);
	stj_u32(live, t8, |j| (x0b.wrapping_add(88u64 as usize) as *mut u8).add(t9[j] as usize * 112));
	let t10 = ix_on(live, t6);
	let t11 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t10, 64);
	let t12 = words2(t0);
	stj_u32(live, t11, |j| (x0b.wrapping_add(104u64 as usize) as *mut u8).add(t12[j] as usize * 112));
	let t13 = ix_on(live, t6);
	let t14 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t13, 64);
	let t15 = words2(t0);
	stj_u32(live, t14, |j| (x0b.wrapping_add(108u64 as usize) as *mut u8).add(t15[j] as usize * 112));
	let t16 = splat(2u32);
	let t17 = words2(t0);
	stj_u32(live, t16, |j| (x0b.wrapping_add(96u64 as usize) as *mut u8).add(t17[j] as usize * 112));
	let t18 = ix_on(live, t6);
	let t19 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t18, 64);
	let t20 = ix_on(live, t6);
	let t21 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t20, 64);
	let t22 = ceq_r(t19, t21);
	let t23 = live & t22;
	{
		live = live & !t23;
	}
	if any(&live) {
		let t24 = ix_on(live, t6);
		let t25 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t24, 64);
		let t26 = t25 + splat64(0u64);
		let t27 = lda_u8(t26, live);
		let t28 = ix_on(live, t0);
		let t29 = ld_u32(x0b.wrapping_add(92u64 as usize) as *const u8, t28, 112);
		let t30 = ceq_r(t27, t29);
		let t31 = live & t30;
		if any(&t31) {
			let t32 = ix_on(t31, t6);
			x3 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t32, 64);
			let t33 = ix_on(t31, t6);
			x4 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t33, 64);
			let mut t34 = t31;
			loop {
				let t35 = clt_r(x3, x4);
				t34 = t34 & t35;
				if !any(&t34) { break; }
				let t36 = x3 + x4;
				x5 = R(core::array::from_fn(|r| vshlq_u32(t36[r], vdupq_n_s32(-1))));
				let t37 = ix_on(t34, t0);
				let t38 = ld_u32(x0b.wrapping_add(92u64 as usize) as *const u8, t37, 112);
				let t39 = i299938804ea98cac(l, lid0, t34, t3.as_ptr() as *const u8, 0u32, x5, t38);
				let t40 = ix_on(t34, t0);
				let t41 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t40, 112);
				let t42 = lt64s(t39, t41);
				let t43 = t34 & t42;
				{
					let t44 = splat(1u32);
					let t45 = x5 + t44;
					x3 = bsl_r(t43, t45, x3);
				}
				let t46 = t34 & !t42;
				{
					x4 = bsl_r(t46, x5, x4);
				}
			}
			let t47 = Z2;
			let t48 = words2(t0);
			stj_u32(t31, t47, |j| (x0b.wrapping_add(96u64 as usize) as *mut u8).add(t48[j] as usize * 112));
			let t49 = words2(t0);
			stj_u32(t31, x3, |j| (x0b.wrapping_add(104u64 as usize) as *mut u8).add(t49[j] as usize * 112));
			live = live & !t31;
		}
		if any(&live) {
			let t50 = ix_on(live, t0);
			let t51 = ld_u32(x0b.wrapping_add(92u64 as usize) as *const u8, t50, 112);
			x6 = i44bfea0578488668(l, lid0, live, t3.as_ptr() as *const u8, 0u32, t51);
			let t52 = splat(4294967295u32);
			let t53 = ceq_r(x6, t52);
			let t54 = live & t53;
			{
				live = live & !t54;
			}
			if any(&live) {
				let t55 = ix_on(live, t6);
				let t56 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t55, 64);
				let t57 = ix_on(live, t6);
				let t58 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t57, 64);
				let t59 = ix_on(live, t0);
				let t60 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t59, 112);
				let t61 = splat64(2611923443488327891u64);
				let t62 = icc0936314fd6ce59(l, lid0, live, t58, 0u32, t61, t60);
				x7 = i82925803626c495e(l, lid0, live, t56, 0u32, x6, t62);
				let t63 = splat(1u32);
				let t64 = words2(t0);
				stj_u32(live, t63, |j| (x0b.wrapping_add(96u64 as usize) as *mut u8).add(t64[j] as usize * 112));
				let t65 = words2(t0);
				stj_u32(live, x6, |j| (x0b.wrapping_add(100u64 as usize) as *mut u8).add(t65[j] as usize * 112));
				let t66 = shr64(x7, 32u64 as u32);
				let t67: R<2> = lo(t66);
				let t68 = words2(t0);
				stj_u32(live, t67, |j| (x0b.wrapping_add(104u64 as usize) as *mut u8).add(t68[j] as usize * 112));
				let t69 = ix_on(live, t0);
				let t70 = ld_u32(x0b.wrapping_add(104u64 as usize) as *const u8, t69, 112);
				let t71: R<2> = lo(x7);
				let t72 = t70 + t71;
				let t73 = words2(t0);
				stj_u32(live, t72, |j| (x0b.wrapping_add(108u64 as usize) as *mut u8).add(t73[j] as usize * 112));
			}
		}
	}
}

/// `phase_open`.
pub(super) unsafe fn id3cd01dc9b1dec59(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: u32, arg5: *const u8) {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x3.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut x10: [R<2>; 16] = [Z2; 16];
	let mut x12 = [0u8; 24];
	let mut x13 = [0u8; 8];
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x17_36: u32 = 0;
	let [mut x14, mut x15, mut x16] = [Z2; 3];
	let mut live = k;
	if !any(&live) { return; }
	x6 = i20fd5c7dce12d036(l, lid0, live, x0);
	x7 = i09079509f58307b1(l, lid0, live, x1);
	x8 = i5530df9743aa1ba0(l, lid0, live, x1);
	x9 = x7.wrapping_sub(x8);
	x11 = 0u32;
	loop {
		if !(x11 < x6) { break; }
		let t0: u32;
		if (((((a0.wrapping_add((((32u32).wrapping_add(x11)) as u64) as usize) as *const u8).read_unaligned()) as u32)) == (1u32)) {
			t0 = 8u32;
		} else {
			t0 = 65540u32;
		}
		let t1 = (x11 as u64).wrapping_mul(4u64) as usize / 4;
		let t2 = splat(t0);
		x10[t1] = bsl_r(live, t2, x10[t1]);
		let t3 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	if any(&live) { core::ptr::write_bytes((x12.as_mut_ptr() as *const u8) as *mut u8, 0, 24); }
	((x12.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(65540u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(8u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(4u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(4u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u32).write_unaligned(4u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u32).write_unaligned(4u32);
	if any(&live) { core::ptr::write_bytes((x13.as_mut_ptr() as *const u8) as *mut u8, 0, 8); }
	((x13.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(65540u32);
	((x13.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(4u32);
	let t4 = (a0.wrapping_add(48usize) as *const u8).read_unaligned() as u32;
	x14 = i6cafb7763d537961(l, lid0, live, x2, arg5, 1u32, &mut x10, x6, t4, x8);
	x15 = i06599eea37cc989c(l, lid0, live, x2, arg5, 1u32, x12.as_mut_ptr() as *const u8, 6u32, 0u32, x7);
	x16 = i06599eea37cc989c(l, lid0, live, x2, arg5, 1u32, x13.as_mut_ptr() as *const u8, 2u32, 0u32, x9);
	let t5 = splat(4294967295u32);
	let t6 = ceq_r(x14, t5);
	let t7 = ceq_r(x15, t5);
	let t8 = t6 | t7;
	let t9 = ceq_r(x16, t5);
	let t10 = t8 | t9;
	let t11 = live & t10;
	{
		live = live & !t11;
	}
	if any(&live) {
		if ((a1) != (4294967295u32)) {
			let t12 = if60d0cd9fb8d3eb0(l, lid0, live, a2, a1);
			x17_36 = (t12.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
			let t13 = if760e5411abc21d8(l, lid0, live, a2, a1);
			ieb6d1902bf2cca7e(l, lid0, live, x2, x14, a1, (t13.wrapping_add(336usize) as *const u64).read_unaligned() as u32, x17_36);
		}
		let t14 = id9d23cc5afbd9b0a(l, lid0, live, x0);
		let t15 = i404b15eb010baede(l, lid0, live, x2, arg5, 1u32, x14, (t14.as_ptr() as *const u32).read_unaligned(), 1i32 != 0);
		let t16 = !t15;
		let t17 = live & !t16;
		let mut t18: R<2> = t16;
		if any(&t17) {
			let t19 = i404b15eb010baede(l, lid0, t17, x2, arg5, 1u32, x15, 0u32, 0i32 != 0);
			let t20 = !t19;
			t18 = bsl_r(t17, t20, t18);
		}
		let t21 = live & !t18;
		let mut t22: R<2> = t18;
		if any(&t21) {
			let t23 = i404b15eb010baede(l, lid0, t21, x2, arg5, 1u32, x16, 0u32, 0i32 != 0);
			let t24 = !t23;
			t22 = bsl_r(t21, t24, t22);
		}
		let t25 = live & t22;
		{
			live = live & !t25;
		}
		if any(&live) {
			let t26 = splat(x8);
			let t27 = i283f3cc3e0b29572(l, lid0, live, x2, arg5, 1u32, x14, t26);
			let t28 = !t27;
			let t29 = live & !t28;
			let mut t30: R<2> = t28;
			if any(&t29) {
				let t31 = splat(x9);
				let t32 = i283f3cc3e0b29572(l, lid0, t29, x2, arg5, 1u32, x16, t31);
				let t33 = !t32;
				t30 = bsl_r(t29, t33, t30);
			}
			let t34 = live & t30;
			{
				live = live & !t34;
			}
			if any(&live) {
				(x2.wrapping_add(320usize) as *mut u64).write_unaligned(232u64);
				(x2.wrapping_add(328usize) as *mut u32).write_unaligned(811155788u32);
				(x2.wrapping_add(332usize) as *mut u32).write_unaligned(1u32);
				let t35 = words2(x14);
				let t36 = bits(&live);
				if t36 != 0 { let j = 31 - t36.leading_zeros() as usize; (x2.wrapping_add(336usize) as *mut u64).write_unaligned((t35[j] as usize).wrapping_mul(1) as u64); }
				let t37 = words2(x15);
				let t38 = bits(&live);
				if t38 != 0 { let j = 31 - t38.leading_zeros() as usize; (x2.wrapping_add(344usize) as *mut u64).write_unaligned((t37[j] as usize).wrapping_mul(1) as u64); }
				let t39 = words2(x16);
				let t40 = bits(&live);
				if t40 != 0 { let j = 31 - t40.leading_zeros() as usize; (x2.wrapping_add(352usize) as *mut u64).write_unaligned((t39[j] as usize).wrapping_mul(1) as u64); }
				x18 = 360u32;
				loop {
					if !(x18 < 424u32) { break; }
					(x2.wrapping_add((x18 as u64) as usize) as *mut u32).write_unaligned(0u32);
					x18 = x18.wrapping_add(4u32);
				}
				x19 = 0u32;
				loop {
					if !(x19 < 128u32) { break; }
					(x2.wrapping_add((424u32.wrapping_add(x19) as u64) as usize) as *mut u32).write_unaligned((a0.wrapping_add((x19 as u64) as usize) as *const u32).read_unaligned());
					x19 = x19.wrapping_add(4u32);
				}
				let t41 = i8e0c80718530827d(l, lid0, live, arg5, x4, a3 as u64);
			}
		}
	}
}

/// `clif_f16_start`.
pub(super) unsafe fn id421588afdbe737e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ia179677e1ebaf64a(l, lid0, live, x0, x1, x2);
	let t1 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t2 = lda_u32(t1, live);
	res = if09668606600aa7b(l, lid0, live, t0, t2);
	return res;
}

/// `order_passes_inner`.
pub(super) unsafe fn id4532130a5ba433d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	x8 = ia633b00d1c38c00e(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
		let t11 = i1e1976674f5819b7(l, lid0, live, arg0, arg1, arg2);
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = i3e9503474fa25b8f(l, lid0, live, t11.as_ptr());
		let t13 = i5675dbdf6fc23d58(l, lid0, live, t11.as_ptr());
		i0adb0169794192ed(l, lid0, live, t11.as_ptr(), x12, (t11.as_ptr().wrapping_add(112usize) as *const u32).read_unaligned(), x12, t12, t13, (t11.as_ptr().wrapping_add(92usize) as *const u32).read_unaligned(), x10);
	}
}

/// `r64`.
#[inline]
pub(super) unsafe fn id485d043f084d5f2(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_add(63u32) & (!63u32);
	return res;
}

/// `ukl_atomic_max`.
#[inline]
pub(super) unsafe fn id4dc394187a5c3ac(l: &Launch, lid0: u32, k: R<2>, arg5_x0: *const u8, x1: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: R<2> = R(core::array::from_fn(|r| vbslq_u32(live[r], x1[r], Z)));
	let t1 = vmaxvq_u32(vmaxq_u32(t0[0], t0[1]));
	if t1 != 0 { AtomicU32::from_ptr(arg5_x0 as *mut u32).fetch_max(t1, Relaxed); }
	return res;
}

/// `text_unicode`.
pub(super) unsafe fn id4ed996bcf8583a1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: &mut R<2>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
	let t0 = splat(a0);
	let t1 = clt_r(x2, t0);
	let t2 = ix_on(live, x2);
	let t3 = ld_u8(a1 as *const u8, t2, 1);
	let t4 = splat(123i32 as u32);
	let t5 = ceq_r(t3, t4);
	let t6 = t1 & t5;
	let t7 = live & t6;
	if any(&t7) {
		let t8 = splat(1u32);
		let t9 = x2 + t8;
		x3 = bsl_r(t7, t9, x3);
		x4 = bsl_r(t7, x3, x4);
		let mut t10 = t7;
		loop {
			let t11 = bits(&t10);
			if t11.count_ones() <= 2 {
				let mut t12 = t11;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					let t13 = words2(x4);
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
					let mut t16 = words2(x4);
					t16[j] = x4_j as u32;
					x4 = regs2(t16);
				}
				break;
			}
			let t17 = clt_r(x4, t0);
			let t18 = ix_on(t10, x4);
			let t19 = ld_u8(a1 as *const u8, t18, 1);
			let t20 = splat(125i32 as u32);
			let t21 = cne_r(t19, t20);
			let t22 = t17 & t21;
			t10 = t10 & t22;
			if !any(&t10) { break; }
			let t23 = t10 & live;
			let t24 = x4;
			x4 = x4 - t23;
		}
		let t25 = clt_r(x4, t0);
		let mut t26 = Z2;
		let t27 = t7 & t25;
		let t28 = t7 & !t25;
		{
			let t29 = x4 + t8;
			t26 = bsl_r(t27, t29, t26);
		}
		{
			t26 = bsl_r(t28, x4, t26);
		}
		x5 = bsl_r(t7, t26, x5);
	}
	let t30 = live & !t6;
	if any(&t30) {
		x3 = bsl_r(t30, x2, x3);
		let t31: R<2>;
		let t32 = bits(&t30);
		if t32.count_ones() <= 2 {
			let t33 = words2(x2);
			let mut t34 = [0u32; 8];
			let mut t35 = t32;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				let t36 = i4d6d972c4caa7c28(l, lid0, splat(u32::MAX), a1, t33[j], a0, 4u32);
				t34[j] = t36;
			}
			t31 = regs2(t34);
		} else {
			let t37 = splat64(a1 as usize as u64);
			t31 = ia06205cb649db67e(l, lid0, t30, t37, x2, t0, 4u32);
		}
		x5 = bsl_r(t30, t31, x5);
		x4 = bsl_r(t30, t31, x4);
		let t38 = splat(4294967295u32);
		let t39 = ceq_r(x4, t38);
		let t40 = t30 & t39;
		{
			res = bsl_r(t40, t38, res);
			live = live & !t40;
		}
	}
	if any(&live) {
		let t41: R<2>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = words2(x3);
			let t44 = words2(x4);
			let mut t45 = [0u32; 8];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = i9a2495a57453add1(l, lid0, splat(u32::MAX), a1, t43[j], t44[j]);
				t45[j] = t47;
			}
			t41 = regs2(t45);
		} else {
			let t48 = splat64(a1 as usize as u64);
			t41 = i3e28a35b8784092f(l, lid0, live, t48, x3, x4);
		}
		x6 = t41;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t49 = splat(4294967295u32);
		let t50 = ceq_r(x6, t49);
		let t51 = live & t50;
		{
			res = bsl_r(t51, t49, res);
			live = live & !t51;
		}
		if any(&live) {
			let t52 = splat(55296u32);
			let t53 = cge_r(x6, t52);
			let t54 = splat(56320u32);
			let t55 = clt_r(x6, t54);
			let t56 = t53 & t55;
			let t57 = splat(1u32);
			let t58 = x5 + t57;
			let t59 = clt_r(t58, t0);
			let t60 = t56 & t59;
			let t61 = ix_on(live, x5);
			let t62 = ld_u8(a1 as *const u8, t61, 1);
			let t63 = splat(92i32 as u32);
			let t64 = ceq_r(t62, t63);
			let t65 = t60 & t64;
			let t66 = x5 + t57;
			let t67 = ix_on(live, t66);
			let t68 = ld_u8(a1 as *const u8, t67, 1);
			let t69 = splat(117i32 as u32);
			let t70 = ceq_r(t68, t69);
			let t71 = t65 & t70;
			let t72 = live & t71;
			if any(&t72) {
				let t73 = splat(2u32);
				let t74 = x5 + t73;
				let t75: R<2>;
				let t76 = bits(&t72);
				if t76.count_ones() <= 2 {
					let t77 = words2(t74);
					let mut t78 = [0u32; 8];
					let mut t79 = t76;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i4d6d972c4caa7c28(l, lid0, splat(u32::MAX), a1, t77[j], a0, 4u32);
						t78[j] = t80;
					}
					t75 = regs2(t78);
				} else {
					let t81 = splat64(a1 as usize as u64);
					t75 = ia06205cb649db67e(l, lid0, t72, t81, t74, t0, 4u32);
				}
				x7 = t75;
				let t82 = ceq_r(x7, t49);
				let mut t83 = Z2;
				let t84 = t72 & t82;
				let t85 = t72 & !t82;
				{
					t83 = bsl_r(t84, t49, t83);
				}
				if any(&t85) {
					let t86 = x5 + t73;
					let t87: R<2>;
					let t88 = bits(&t85);
					if t88.count_ones() <= 2 {
						let t89 = words2(t86);
						let t90 = words2(x7);
						let mut t91 = [0u32; 8];
						let mut t92 = t88;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93 = i9a2495a57453add1(l, lid0, splat(u32::MAX), a1, t89[j], t90[j]);
							t91[j] = t93;
						}
						t87 = regs2(t91);
					} else {
						let t94 = splat64(a1 as usize as u64);
						t87 = i3e28a35b8784092f(l, lid0, t85, t94, t86, x7);
					}
					t83 = bsl_r(t85, t87, t83);
				}
				x8 = t83;
				let t95 = cge_r(x8, t54);
				let t96 = splat(57344u32);
				let t97 = clt_r(x8, t96);
				let t98 = t95 & t97;
				let t99 = t72 & t98;
				if any(&t99) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t99, x7, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
					let t100 = x6 - t52;
					let t101: R<2> = R(core::array::from_fn(|r| vshlq_u32(t100[r], vdupq_n_s32((10u32 & 31) as i32))));
					let t102 = splat(65536u32);
					let t103 = t102 + t101;
					let t104 = x8 - t54;
					let t105 = t103 + t104;
					res = bsl_r(t99, t105, res);
					live = live & !t99;
				}
			}
			if any(&live) {
				let t106: R<2>;
				let t107 = bits(&live);
				if t107.count_ones() <= 2 {
					let t108 = words2(x6);
					let mut t109 = [0u32; 8];
					let mut t110 = t107;
					while t110 != 0 {
						let j = t110.trailing_zeros() as usize;
						t110 &= t110 - 1;
						let t111 = i7a843731b7f7d17b(l, lid0, splat(u32::MAX), t108[j]);
						t109[j] = if t111 { u32::MAX } else { 0 };
					}
					t106 = regs2(t109);
				} else {
					t106 = i39de85c81bc55f60(l, lid0, live, x6);
				}
				let mut t112 = Z2;
				let t113 = live & t106;
				let t114 = live & !t106;
				{
					t112 = bsl_r(t113, x6, t112);
				}
				{
					t112 = bsl_r(t114, t49, t112);
				}
				res = bsl_r(live, t112, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `layer_get`.
pub(super) unsafe fn id4f1d0fb765d29fc(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: R<2>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x0i);
	let t1 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t0, 64);
	ieed7a9f8320a919b(l, lid0, live, t1, 1u32);
	let t2 = ix_on(live, x0i);
	let t3 = ld_u64(x0b as *const u8, t2, 64);
	res = iafb2cfadabd7f763(l, lid0, live, t3, x1, x2);
	return res;
}

/// `kctx`.
pub(super) unsafe fn id589ca3b593926d4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> [u8; 16] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(24usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
	let mut x1_0: *const u8 = core::ptr::null();
	let mut x1_8: u32 = 0;
	let mut x1_12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x1_0 = a0;
	x1_8 = a1;
	x1_12 = a2;
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x1_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `clif_f16_checkpoint`.
pub(super) unsafe fn id5a932b1465afc85(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<4> {
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	x3 = ibf12e0dfc47d0513(l, lid0, live, x0, x1, 3u32);
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))));
	x4 = i8c4b0bf47ab15e17(l, lid0, live, x0, x1, 4u32, t0);
	let t1 = splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32));
	let t2 = x2 & t1;
	let t3 = t2 * x3;
	let t4 = ic65a01c882b55ec6(l, lid0, live, x0, x1, x4, t3, 8u32);
	let t5 = icaf6156530ff21ea(l, lid0, live, x3);
	res = t4 & t5;
	return res;
}

/// `k0_text`.
#[inline]
pub(super) unsafe fn id5bdcfecad002ffa(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> i64 {
	let mut live = splat(u32::MAX);
	let mut res: i64 = 0;
	let t0 = ib40b25588eacba54(l, lid0, x0, x1);
	res = t0 as i64;
	return res;
}

/// `delta_work`.
pub(super) unsafe fn id5db5c6602de181a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> *const u8 {
	let mut x1: u64 = 0;
	let mut x2: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	x1 = (x0 as *const u64).read_unaligned();
	x2 = x0.wrapping_add(8usize).wrapping_add(x1.wrapping_sub(1u64).wrapping_mul(32u64) as usize);
	let mut t0: bool = x1 != 0u64;
	if t0 {
		t0 = (x2 as *const u32).read_unaligned() == 4294967295u32;
	}
	let t1: *const u8;
	if t0 {
		t1 = (x2.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(320usize);
	} else {
		t1 = 0u64 as u64 as usize as *const u8;
	}
	res = t1;
	return res;
}

/// `cache_hash`.
pub(super) unsafe fn id5f3bfe3600ac355(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32, x2: *const u8) -> R<2> {
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = 0u64;
	x4 = 0u32;
	loop {
		if !(x4 < x1) { break; }
		x3 = x3 | ((x2.wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl((16u32.wrapping_mul(x4) as u64) as u32);
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t1: u64 = (x1 as u64).wrapping_shl(40u64 as u32);
	let t2 = splat(t1 as u32);
	let t3 = splat((t1 >> 32) as u32);
	let t4 = x0 ^ t2;
	let t5 = cat_w(t4, lo(t3));
	x5 = t5 * splat64(11400714819323198485u64);
	x5 = x5 ^ splat64(x3.wrapping_mul(14029467366897019727u64));
	let t6 = shr64(x5, 29u64 as u32);
	x5 = x5 ^ t6;
	let t7 = shr64(x5, 32u64 as u32);
	res = lo(t7);
	return res;
}

/// `intern_hash_inner`.
pub(super) unsafe fn id6121622746667cc(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x16: *const u8 = core::ptr::null();
	let [mut x14, mut x15] = [Z2; 2];
	let mut x17 = Z4;
	let mut live = splat(u32::MAX);
	x8 = ia633b00d1c38c00e(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
		let t11 = id7ed4aa4dea2675c(l, lid0, live, arg0, arg1, arg2);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ifcad5b58eb78c146(l, lid0, live, t12);
		let t14 = i6ca17ee09338346e(l, lid0, live, t11.as_ptr(), t0);
		let t15 = Z2;
		x14 = t15;
		x15 = t15;
		let t16 = iota(0u32);
		let t17 = ix_on(live, t16);
		let t18 = ld_u8((t14.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t17, 56);
		let t19 = tst_r(t18, t18);
		let t20 = live & t19;
		if any(&t20) {
			let t21: R<4>;
			let t22 = bits(&t20);
			if t22.count_ones() <= 2 {
				let mut t23 = [0u32; 16];
				let mut t24 = t22;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25: *const u8 = ((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
					let t26 = i4dba60c571212b6a(l, lid0, splat(u32::MAX), t25);
					t23[j] = vgetq_lane_u32::<0>(t26[0]);
					t23[8 + j] = vgetq_lane_u32::<0>(t26[2]);
				}
				t21 = regs4(t23);
			} else {
				t21 = if13bdf5cd46a871b(l, lid0, t20, t14.as_ptr() as *const u8, 0u32);
			}
			let t27: R<2>;
			let t28 = bits(&t20);
			if t28.count_ones() <= 2 {
				let t29 = words4(t21);
				let mut t30 = [0u32; 8];
				let mut t31 = t28;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32: *const u8 = ((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
					let t33 = i4b62cc365a9eee01(l, lid0, splat(u32::MAX), t13.as_ptr(), t32, (t29[8 + j] as u64) << 32 | t29[j] as u64);
					t30[j] = vgetq_lane_u32::<0>(t33[0]);
				}
				t27 = regs2(t30);
			} else {
				t27 = i3c61aab5cc6e7272(l, lid0, t20, t13.as_ptr(), t14.as_ptr() as *const u8, 0u32, t21);
			}
			x14 = bsl_r(t20, t27, x14);
			let t34 = splat(4294967295u32);
			let t35 = ceq_r(x14, t34);
			let t36 = t20 & t35;
			if any(&t36) {
				let t37 = ix_on(t36, t16);
				let t38 = ld_u8((t14.as_ptr() as *const u8).wrapping_add(49u64 as usize) as *const u8, t37, 56);
				let t39 = tst_r(t38, t38);
				let mut t40 = Z2;
				let t41 = t36 & t39;
				let t42 = t36 & !t39;
				{
					t40 = bsl_r(t41, t34, t40);
				}
				{
					let t43 = splat(4294967294u32);
					t40 = bsl_r(t42, t43, t40);
				}
				x14 = bsl_r(t36, t40, x14);
			}
		}
		let t44 = ix_on(live, t16);
		let t45 = ld_u8((t14.as_ptr() as *const u8).wrapping_add(50u64 as usize) as *const u8, t44, 56);
		let t46 = tst_r(t45, t45);
		let t47 = live & t46;
		if any(&t47) {
			let t48: R<4>;
			let t49 = bits(&t47);
			if t49.count_ones() <= 2 {
				let mut t50 = [0u32; 16];
				let mut t51 = t49;
				while t51 != 0 {
					let j = t51.trailing_zeros() as usize;
					t51 &= t51 - 1;
					let t52: *const u8 = ((t14.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
					let t53 = i4dba60c571212b6a(l, lid0, splat(u32::MAX), t52);
					t50[j] = vgetq_lane_u32::<0>(t53[0]);
					t50[8 + j] = vgetq_lane_u32::<0>(t53[2]);
				}
				t48 = regs4(t50);
			} else {
				t48 = if13bdf5cd46a871b(l, lid0, t47, (t14.as_ptr() as *const u8).wrapping_add(24u64 as usize), 0u32);
			}
			let t54: R<2>;
			let t55 = bits(&t47);
			if t55.count_ones() <= 2 {
				let t56 = words4(t48);
				let mut t57 = [0u32; 8];
				let mut t58 = t55;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					let t59: *const u8 = ((t14.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
					let t60 = i4b62cc365a9eee01(l, lid0, splat(u32::MAX), t13.as_ptr(), t59, (t56[8 + j] as u64) << 32 | t56[j] as u64);
					t57[j] = vgetq_lane_u32::<0>(t60[0]);
				}
				t54 = regs2(t57);
			} else {
				t54 = i3c61aab5cc6e7272(l, lid0, t47, t13.as_ptr(), (t14.as_ptr() as *const u8).wrapping_add(24u64 as usize), 0u32, t48);
			}
			x15 = bsl_r(t47, t54, x15);
			let t61 = splat(4294967295u32);
			let t62 = ceq_r(x15, t61);
			let t63 = t47 & t62;
			{
				x15 = bsl_r(t63, t61, x15);
			}
		}
		x16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t64 = splat64(t11.as_ptr() as usize as u64);
		x17 = i353a211a8494d5a8(l, lid0, live, t64, t0);
		let t65 = cat_w(live, live);
		let t66 = x17 & t65;
		let t67 = splat64(x16 as usize as u64) + t66;
		sta_u32(t67, live, x14);
		let t68 = x17 + splat64(4u64);
		let t69 = cat_w(live, live);
		let t70 = t68 & t69;
		let t71 = splat64(x16 as usize as u64) + t70;
		sta_u32(t71, live, x15);
	}
}

/// `order_passes_again_inner`.
pub(super) unsafe fn id689ef54f7f28a11(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			x7 = 0u32;
			't4: loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				't5: {
					x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if !((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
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
						t6 = t7;
					}
					let t12 = t6 & live;
					if any(&t12) {
						let t13 = bits(&live);
						let mut t14 = t13;
						while t14 != 0 {
							let j = t14.trailing_zeros() as usize;
							t14 &= t14 - 1;
							if86a1b14a932516f(l, lid0, x8, x3, 0u32);
						}
						break 't5;
					}
					let t15: R<2>;
					let t16 = bits(&live);
					let mut t17 = [0u32; 8];
					let mut t18 = t16;
					while t18 != 0 {
						let j = t18.trailing_zeros() as usize;
						t18 &= t18 - 1;
						let t19: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t20: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t21: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t22: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23 = i787220e5234263b6(l, lid0, arg0, t19, t20, x3, t21, t22);
						t17[j] = if t23 { u32::MAX } else { 0 };
					}
					t15 = regs2(t17);
					x10 = t15;
					let mut t24 = Z2;
					let t25 = live & x10;
					let t26 = live & !x10;
					{
						let t27 = splat(1u32);
						t24 = bsl_r(t25, t27, t24);
					}
					{
						t24 = bsl_r(t26, t1, t24);
					}
					let t28 = bits(&live);
					if t28 != 0 {
					    let j = 31 - t28.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t24)[j]);
					}
					let t29 = x10 & live;
					if any(&t29) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t30 = Z2;
					let t31 = live & x10;
					let t32 = live & !x10;
					if any(&t31) {
						let t33: R<2>;
						let t34 = bits(&t31);
						if t34.count_ones() <= 2 {
							let mut t35 = [0u32; 8];
							let mut t36 = t34;
							while t36 != 0 {
								let j = t36.trailing_zeros() as usize;
								t36 &= t36 - 1;
								let t37: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t38: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t39: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t40: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41 = i2b72909f7dcdb52e(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = regs2(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = i2b72909f7dcdb52e(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
							t33 = splat(t46);
						}
						t30 = bsl_r(t31, t33, t30);
					}
					{
						t30 = bsl_r(t32, t1, t30);
					}
					let t47 = bits(&live);
					let t48 = words2(t30);
					let mut t49 = t47;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						if86a1b14a932516f(l, lid0, x8, x3, t48[j]);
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
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}


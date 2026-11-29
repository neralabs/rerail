//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `k0_pass_scan_inner`.
#[inline(never)]
pub(super) unsafe fn i73bbc1b719e07d6f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x24: [[uint32x4_t; 16]; 25] = [[Z; 16]; 25];
	let mut x28 = [[0u8; 136]; 32];
	let mut x29: [[uint32x4_t; 8]; 8] = [[Z; 8]; 8];
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x37: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let [mut x11, mut x13, mut x18, mut x19, mut x25, mut x26, mut x27, mut x34, mut x36, mut x38, mut x35_0, mut x35_4] = [[Z; 8]; 12];
	let [mut x15, mut x16, mut x17, mut x20, mut x23] = [[Z; 16]; 5];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	let t1 = splat64(((arg5) as usize as u64));
	let t2 = splat(x8);
	x12 = icf065a5c001492ad(l, lid0, t1, x3, t2, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x12).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x12).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t3 = splat(x8);
	x13 = sub_r(t3, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else if false {
		let t4 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t5 = cge_r(x13, t4);
		let t6 = mvn_r(t5);
		let mut t7: [uint32x4_t; 8] = t5;
		if any(&t6) {
			let t8 = splat64(((arg5) as usize as u64));
			let t9 = i1a84ecdfbff114bd(l, lid0, t6, t8);
			t7 = bsl_r(t6, t9, t7);
		}
		let mut t10 = [Z; 8];
		let t11 = mvn_r(t7);
		{
			let t12 = splat(1u32);
			t10 = bsl_r(t7, t12, t10);
		}
		{
			t10 = bsl_r(t11, t0, t10);
		}
		(arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t10[7]));
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t13 = iota(x9);
		let t14 = ceq_r(t13, t0);
		let t15 = and_r(live, t14);
		{
			let t16 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = cge_r(x13, t16);
			let t18 = bic_r(t15, t17);
			let mut t19: [uint32x4_t; 8] = t17;
			if any(&t18) {
				let t20 = splat64(((arg5) as usize as u64));
				let t21 = i1a84ecdfbff114bd(l, lid0, t18, t20);
				t19 = bsl_r(t18, t21, t19);
			}
			let mut t22 = [Z; 8];
			let t23 = and_r(t15, t19);
			let t24 = bic_r(t15, t19);
			{
				let t25 = splat(1u32);
				t22 = bsl_r(t23, t25, t22);
			}
			{
				t22 = bsl_r(t24, t0, t22);
			}
			let t26 = bits(&t15);
			if t26 != 0 {
			    let j = 31 - t26.leading_zeros() as usize;
			    (arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t22)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (((arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t27 = splat64(((arg0) as usize as u64));
	let t28 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x15 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t27, t28);
	let t29 = addrs_w(x15, splat(u32::MAX));
	let t30 = splat64(((arg2) as usize as u64));
	x16 = i0bb623d4d79eb659(l, lid0, splat(u32::MAX), arg0, t30);
	let t31 = addrs_w(x16, splat(u32::MAX));
	let t32 = splat64(((arg0) as usize as u64));
	let t33 = splat((arg1.wrapping_add((13u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t32, t33);
	let t34 = addrs_w(x17, splat(u32::MAX));
	x18 = ifa3c062e7d5a68c9(l, lid0, splat(u32::MAX), x16);
	x19 = i394eac75ede6698c(l, lid0, splat(u32::MAX), x15, x18);
	x20 = splat64(9223372036854775807u64);
	x21 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t35 = splat(x21);
		let t36 = clt_r(t35, x19);
		if !(any(&t36)) { break; }
		x22 = x9.wrapping_add(x21);
		let t37 = iota(x22);
		let t38 = clt_r(t37, x19);
		let mut t39: [uint32x4_t; 8] = t38;
		if any(&t38) {
			let t40 = i3ca098e3b64bf091(l, lid0, t38, x18);
			let t41: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x22.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32))));
			let t42 = add_r(t40, t41);
			let t43: [uint32x4_t; 8] = lo(t42);
			let t44 = add64(x15, cat_w(t43, [Z; 8]));
			let t45 = lda_u32(t44, t38);
			let t46 = splat(4294967295u32);
			let t47 = ceq_r(t45, t46);
			t39 = bsl_r(t38, t47, t39);
		}
		let mut t48 = [Z; 16];
		let t49 = mvn_r(t39);
		{
			let t50 = cat_w(lo(t37), [Z; 8]);
			t48 = bsl_w(t39, t50, t48);
		}
		{
			let t51 = splat64(9223372036854775807u64);
			t48 = bsl_w(t49, t51, t48);
		}
		x23 = t48;
		x23 = i22254226292b0afd(l, lid0, 1u32, x23, x9, x10, arg8);
		let t52 = lt64(x23, x20);
		let mut t53 = [Z; 16];
		let t54 = mvn_r(t52);
		{
			t53 = bsl_w(t52, x23, t53);
		}
		{
			t53 = bsl_w(t54, x20, t53);
		}
		x20 = t53;
		x21 = (x21).wrapping_add(x10);
	}
	let t55 = ne64(x20, splat64(9223372036854775807u64));
	if any(&t55) {
		let t56 = iota(x9);
		let t57 = cne_r(t56, t0);
		let t58 = and_r(t55, t57);
		{
			live = bic_r(live, t58);
		}
		let t59 = and_r(t55, live);
		if any(&t59) {
			x26 = splat(4294967295u32);
			let t60: [uint32x4_t; 8] = lo(x20);
			let t61 = splat64(((arg1) as usize as u64));
			let t62 = splat64(((arg2) as usize as u64));
			x27 = i6d40704abe345f83(l, lid0, t59, arg0, t61, t62, t60, &mut x24, &mut x25);
			let t63 = words8(t59);
			for j in 0..32 { if t63[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(136)) as *mut u8, 0, 136); } }
			let t64 = words8(t59);
			for j in 0..32 { if t64[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
			let t65 = iota(0u32);
			let t66 = words8(t65);
			stj_u32(t59, t0, |j| ((x28.as_mut_ptr() as *const u8) as *mut u8).add(t66[j] as usize * 136));
			let t67 = words8(t59);
			for j in 0..32 { if t67[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8).wrapping_add(32) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
			let t68 = words8(t65);
			stj_u32(t59, t0, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t68[j] as usize * 136));
			let t69 = words8(t59);
			for j in 0..32 { if t69[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8).wrapping_add(64) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(136)) as *mut u8, 0, 64); } }
			let t70 = splat64(0u64);
			let t71 = words8(t65);
			stj_u64(t59, t70, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u8).add(t71[j] as usize * 136));
			let t72 = splat(if ((0i32) != 0) { 1 } else { 0 });
			let t73 = words8(t65);
			stj_u8(t59, t72, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u8).add(t73[j] as usize * 136));
			let t74 = splat(((0i32) as u32));
			let t75 = words8(t65);
			stj_u32(t59, t74, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u8).add(t75[j] as usize * 136));
			let t76 = (x28.as_mut_ptr() as *const u8);
			let t77 = idc2e38a3c2c69854(l, lid0, t59, &mut x24, t76, 0u32, x27, &mut x26);
			let t78 = add64(x15, splat64(328u64));
			let t79: [usize; 32] = core::array::from_fn(|j| t29[j].wrapping_add((328u64) as u64 as usize));
			sta_u32(t78, t59, t77);
			let t80 = add64(x15, splat64(320u64));
			let t81: [usize; 32] = core::array::from_fn(|j| t29[j].wrapping_add((320u64) as u64 as usize));
			let t82 = cat_w(lo(x26), [Z; 8]);
			sta_u64(t80, t59, t82);
			let t83 = add64(x15, splat64(332u64));
			let t84: [usize; 32] = core::array::from_fn(|j| t29[j].wrapping_add((332u64) as u64 as usize));
			sta_u32(t83, t59, x25);
			let t85 = add64(x15, splat64(344u64));
			let t86: [usize; 32] = core::array::from_fn(|j| t29[j].wrapping_add((344u64) as u64 as usize));
			sta_u64(t85, t59, x24[21]);
			live = bic_r(live, t59);
		}
	}
	if any(&live) {
		x30 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x30) < (8u32))) { break; }
			let t87 = ((((x30) as u64)).wrapping_mul(4u64)) as usize / 4;
			x29[t87] = bsl_r(live, t0, x29[t87]);
			let t88 = x30;
			x30 = (x30).wrapping_add(1u32);
		}
		x31 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t89 = splat(x31);
			let t90 = clt_r(t89, x19);
			let t91 = and_r(t90, live);
			if !(any(&t91)) { break; }
			x32 = x9.wrapping_add(x31);
			x33 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x33) < (8u32))) { break; }
				let t92 = iota(x32);
				let t93 = clt_r(t92, x19);
				let mut t94 = [Z; 8];
				let t95 = and_r(live, t93);
				let t96 = bic_r(live, t93);
				if any(&t95) {
					let t97 = i3ca098e3b64bf091(l, lid0, t95, x18);
					let t98: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(x33).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32))));
					let t99 = add_r(t97, t98);
					let t100: [uint32x4_t; 8] = lo(t99);
					let t101 = add64(x15, cat_w(t100, [Z; 8]));
					let t102 = lda_u32(t101, t95);
					t94 = bsl_r(t95, t102, t94);
				}
				{
					t94 = bsl_r(t96, t0, t94);
				}
				x34 = t94;
				let t103 = i151243135d8fd7aa(l, lid0, live, x34, x9, x10, arg8);
				let t104 = iota(0u32);
				let t105 = ix_on(live, t104);
				x35_0 = ld_u32((t103.as_ptr() as *const u8) as *const u8, t105, 8);
				let t106 = ix_on(live, t104);
				x35_4 = ld_u32((t103.as_ptr() as *const u8).wrapping_add(4) as *const u8, t106, 8);
				let t107 = clt_r(t92, x19);
				let t108 = and_r(live, t107);
				{
					let t109 = ((((x33) as u64)).wrapping_mul(4u64)) as usize / 4;
					let t110 = add_r(x29[t109], x35_0);
					let t111 = i3ca098e3b64bf091(l, lid0, t108, x18);
					let t112: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(x33).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32))));
					let t113 = add_r(t111, t112);
					let t114: [uint32x4_t; 8] = lo(t113);
					let t115 = add64(x15, cat_w(t114, [Z; 8]));
					sta_u32(t115, t108, t110);
				}
				let t116 = ((((x33) as u64)).wrapping_mul(4u64)) as usize / 4;
				let t117 = add_r(x29[t116], x35_4);
				x29[t116] = bsl_r(live, t117, x29[t116]);
				let t118 = x33;
				x33 = (x33).wrapping_add(1u32);
			}
			x31 = (x31).wrapping_add(x10);
		}
		let t119 = iota(x9);
		let t120 = ceq_r(t119, t0);
		let t121 = and_r(live, t120);
		{
			x36 = t0;
			x37 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x37) < (8u32))) { break; }
				let t122 = ((((x37) as u64)).wrapping_mul(4u64)) as usize / 4;
				let t123 = ceq_r(x29[t122], t0);
				let mut t124 = [Z; 8];
				let t125 = and_r(t121, t123);
				let t126 = bic_r(t121, t123);
				{
					t124 = bsl_r(t125, t0, t124);
				}
				if any(&t126) {
					let t127: u32 = (arg1.wrapping_add(((((4u32).wrapping_add(x37)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
					let t128 = splat64(((arg0) as usize as u64));
					let t129 = splat(t127);
					let t130 = i335cdf2d5e145d93(l, lid0, t126, t128, t129);
					let t131 = ((((x37) as u64)).wrapping_mul(4u64)) as usize / 4;
					let t132 = i453bbed9668886f2(l, lid0, t126, t130, x29[t131]);
					t124 = bsl_r(t126, t132, t124);
				}
				x38 = bsl_r(t121, t124, x38);
				let t133 = bits(&t121);
				if t133 != 0 {
				    let j = 31 - t133.leading_zeros() as usize;
				    (arg8_x7.wrapping_add((((x37) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(x38)[j]);
				}
				let t134 = splat(4294967295u32);
				let t135 = ceq_r(x38, t134);
				let mut t136 = [Z; 8];
				let t137 = and_r(t121, t135);
				let t138 = bic_r(t121, t135);
				{
					t136 = bsl_r(t137, t134, t136);
				}
				{
					let t139 = ((((x37) as u64)).wrapping_mul(4u64)) as usize / 4;
					let t140 = add_r(x38, x29[t139]);
					t136 = bsl_r(t138, t140, t136);
				}
				let t141 = add64(x15, splat64((((352u32).wrapping_add((4u32).wrapping_mul(x37))) as u64)));
				let t142: [usize; 32] = core::array::from_fn(|j| t29[j].wrapping_add(((((352u32).wrapping_add((4u32).wrapping_mul(x37))) as u64)) as u64 as usize));
				sta_u32(t141, t121, t136);
				let t143 = ceq_r(x38, t134);
				let mut t144 = [Z; 8];
				let t145 = and_r(t121, t143);
				let t146 = bic_r(t121, t143);
				{
					t144 = bsl_r(t145, t0, t144);
				}
				{
					let t147 = ((((x37) as u64)).wrapping_mul(4u64)) as usize / 4;
					t144 = bsl_r(t146, x29[t147], t144);
				}
				x36 = add_r(x36, t144);
				let t148 = x37;
				x37 = (x37).wrapping_add(1u32);
			}
			let t149 = add64(x15, splat64(336u64));
			let t150: [usize; 32] = core::array::from_fn(|j| t29[j].wrapping_add((336u64) as u64 as usize));
			let t151 = cat_w(lo(x36), [Z; 8]);
			sta_u64(t149, t121, t151);
		}
		i5fd0095a33e0e8fd(l, lid0, live);
		x39 = x9;
		let mut t152 = live;
		loop {
			// Lanes part: each its own rounds.
			let t153 = iota(x39);
			let t154 = clt_r(t153, x19);
			t152 = and_r(t152, t154);
			if !(any(&t152)) { break; }
			x40 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x40) < (8u32))) { break; }
				let t155: [uint32x4_t; 8];
				if (((arg8_x7.wrapping_add((((x40) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
					t155 = splat(4294967295u32);
				} else {
					let t156 = i3ca098e3b64bf091(l, lid0, t152, x18);
					let t157: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x39.wrapping_mul(8u32).wrapping_add(x40).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32))));
					let t158 = add_r(t156, t157);
					let t159: [uint32x4_t; 8] = lo(t158);
					let t160 = add64(x15, cat_w(t159, [Z; 8]));
					let t161 = lda_u32(t160, t152);
					let t162 = splat((arg8_x7.wrapping_add((((x40) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t155 = add_r(t162, t161);
				}
				let t163 = i3ca098e3b64bf091(l, lid0, t152, x18);
				let t164: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x39.wrapping_mul(8u32).wrapping_add(x40).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32))));
				let t165 = add_r(t163, t164);
				let t166: [uint32x4_t; 8] = lo(t165);
				let t167 = add64(x15, cat_w(t166, [Z; 8]));
				sta_u32(t167, t152, t155);
				let t168 = x40;
				x40 = (x40).wrapping_add(1u32);
			}
			let t169 = and_r(t152, live);
			x39 = x39.wrapping_add(x10);
		}
	}
}

/// `consolidate_ranks_inner`.
#[inline(never)]
pub(super) unsafe fn i74339669a83ae8e8(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let t0 = splat64(((arg1) as usize as u64));
	let mut arg1_w: [uint32x4_t; 16] = t0;
	let t1 = splat64(((arg2) as usize as u64));
	let mut arg2_w: [uint32x4_t; 16] = t1;
	let t2 = splat64(((arg4) as usize as u64));
	let mut arg4_w: [uint32x4_t; 16] = t2;
	let t3 = splat64(((arg5) as usize as u64));
	let mut arg5_w: [uint32x4_t; 16] = t3;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x8, mut x9] = [[Z; 8]; 3];
	let mut x12 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t4 = iota(gid0);
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t4[r], vdupq_n_s32(-5)));
	x8 = ib21ad43f25f07742(l, lid0, arg5_w, x3, t5, &mut x7);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x8, t6);
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t8 = splat(a0);
		let t9 = mul_r(x8, t8);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t9[r]));
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t9[r]));
		let t12 = cat_w(t10, t11);
		arg1_w = add64(arg1_w, t12);
		let t13 = addrs_w(arg1_w, live);
		let t14 = splat(a1);
		let t15 = mul_r(x8, t14);
		let t16: [uint32x4_t; 8] = lo(t15);
		arg2_w = add64(arg2_w, cat_w(t16, [Z; 8]));
		let t17 = addrs_w(arg2_w, live);
		let t18 = splat((((107u32) & (!(15u32)))).wrapping_add(192u32));
		let t19 = mul_r(x8, t18);
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t19[r]));
		let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t19[r]));
		let t22 = cat_w(t20, t21);
		arg4_w = add64(arg4_w, t22);
		let t23 = addrs_w(arg4_w, live);
		let t24 = splat((((107u32) & (!(15u32)))).wrapping_add(192u32));
		let t25 = mul_r(x8, t24);
		let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t25[r]));
		let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t25[r]));
		let t28 = cat_w(t26, t27);
		arg5_w = add64(arg5_w, t28);
		let t29 = addrs_w(arg5_w, live);
		let t30 = splat(32u32);
		let t31 = mul_r(x7, t30);
		x9 = sub_r(t4, t31);
		let t32 = add64(arg4_w, splat64(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64)));
		let t33: [usize; 32] = core::array::from_fn(|j| t23[j].wrapping_add((((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64)) as u64 as usize));
		let t34 = ldj_u32(|j| (t33[j] as *const u8) as *const u8);
		let t35 = cge_r(x9, t34);
		let t36 = bic_r(live, t35);
		let mut t37: [uint32x4_t; 8] = t35;
		if any(&t36) {
			let t38 = i1a84ecdfbff114bd(l, lid0, t36, arg5_w);
			t37 = bsl_r(t36, t38, t37);
		}
		let t39 = and_r(live, t37);
		{
			live = bic_r(live, t39);
		}
		if any(&live) {
			let t40 = ie7cf7afd1c6d7b43(l, lid0, live, arg0, arg1_w, arg2_w, ((1i32) != 0));
			let t41 = add64(arg1_w, splat64((1u64).wrapping_mul(4u64)));
			let t42: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((1u64).wrapping_mul(4u64)) as u64 as usize));
			let t43 = ldj_u32(|j| (t42[j] as *const u8) as *const u8);
			let t44 = splat64(((arg0) as usize as u64));
			let t45 = if7427150a26a82ee(l, lid0, live, t44, t43);
			let t46 = iota(0u32);
			let t47 = ix_on(live, t46);
			let t48 = ld_u32(((t40.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t47, 40);
			let t49 = i07cae3d296f5f096(l, lid0, live, t45, t48);
			let t50 = add64(arg1_w, splat64((1u64).wrapping_mul(4u64)));
			let t51: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((1u64).wrapping_mul(4u64)) as u64 as usize));
			let t52 = ldj_u32(|j| (t51[j] as *const u8) as *const u8);
			let t53 = splat64(((arg0) as usize as u64));
			x12 = if7427150a26a82ee(l, lid0, live, t53, t52);
			let t54 = addrs_w(x12, live);
			let t55 = add64(arg1_w, splat64((3u64).wrapping_mul(4u64)));
			let t56: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((3u64).wrapping_mul(4u64)) as u64 as usize));
			let t57 = ldj_u32(|j| (t56[j] as *const u8) as *const u8);
			let t58 = splat64(((arg0) as usize as u64));
			let t59 = if7427150a26a82ee(l, lid0, live, t58, t57);
			let t60 = ix_on(live, t46);
			let t61 = ld_u32(((t40.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t60, 40);
			let t62 = i59cad0beffe4ce0c(l, lid0, live, (t40.as_ptr() as *const u8), 0u32);
			let t63 = ix_on(live, t46);
			let t64 = ld_u32((t62.as_ptr() as *const u8) as *const u8, t63, 184);
			let t65 = i700a268a2eaa4296(l, lid0, live, (t49.as_ptr() as *const u8), 0u32);
			let t66 = mul_r(t64, t65);
			let t67 = i543239df0bdaf391(l, lid0, live, t59, t61, t66);
			let t68 = ix_on(live, t46);
			let t69 = ld_u64((t49.as_ptr() as *const u8) as *const u8, t68, 64);
			let t70 = add64(t69, splat64(20u64));
			let t71 = lda_u32(t70, live);
			let t72 = clt_r(x9, t71);
			let t73 = and_r(live, t72);
			if any(&t73) {
				i0fd75a901486d880(l, lid0, t73, (t40.as_ptr() as *const u8), 0u32, (t49.as_ptr() as *const u8), 0u32, (t67.as_ptr() as *const u8), 0u32, x12, x9);
			}
			let t74 = i8f5c2dc3a8947b95(l, lid0, live, (t49.as_ptr() as *const u8), 0u32);
			let t75 = clt_r(x9, t74);
			let t76 = and_r(live, t75);
			if any(&t76) {
				let t77 = ix_on(t76, t46);
				let t78 = ld_u64((t49.as_ptr() as *const u8) as *const u8, t77, 64);
				let t79 = ix_on(t76, t46);
				let t80 = ld_u32(((t49.as_ptr() as *const u8)).wrapping_add((16u64) as usize) as *const u8, t79, 64);
				let t81 = ieea71350138890cb(l, lid0, t76, (t49.as_ptr() as *const u8), 0u32);
				let t82 = i8f5c2dc3a8947b95(l, lid0, t76, (t49.as_ptr() as *const u8), 0u32);
				let t83 = ic4bbcff312f5ae85(l, lid0, t76, (t81.as_ptr() as *const u8), 0u32, t82, x9);
				let t84 = splat(4u32);
				let t85 = mul_r(t84, t83);
				let t86 = add_r(t80, t85);
				let t87: [uint32x4_t; 8] = lo(t86);
				let t88 = add64(t78, cat_w(t87, [Z; 8]));
				sta_u32(t88, t76, x9);
			}
			let t89 = i59cad0beffe4ce0c(l, lid0, live, (t40.as_ptr() as *const u8), 0u32);
			let t90 = ix_on(live, t46);
			let t91 = ld_u32((t89.as_ptr() as *const u8) as *const u8, t90, 184);
			let t92 = i700a268a2eaa4296(l, lid0, live, (t49.as_ptr() as *const u8), 0u32);
			let t93 = mul_r(t91, t92);
			let t94 = clt_r(x9, t93);
			let t95 = and_r(live, t94);
			if any(&t95) {
				let t96 = ix_on(t95, t46);
				let t97 = ld_u64((t67.as_ptr() as *const u8) as *const u8, t96, 40);
				let t98 = ix_on(t95, t46);
				let t99 = ld_u32(((t67.as_ptr() as *const u8)).wrapping_add((24u64) as usize) as *const u8, t98, 40);
				let t100 = i1f937ad230ade49f(l, lid0, t95, (t40.as_ptr() as *const u8), 0u32, x12);
				let t101 = i0e149bdfb55197f2(l, lid0, t95, (t67.as_ptr() as *const u8), 0u32, (t100.as_ptr() as *const u8), 0u32);
				let t102 = i59cad0beffe4ce0c(l, lid0, t95, (t40.as_ptr() as *const u8), 0u32);
				let t103 = ix_on(t95, t46);
				let t104 = ld_u32((t102.as_ptr() as *const u8) as *const u8, t103, 184);
				let t105 = i700a268a2eaa4296(l, lid0, t95, (t49.as_ptr() as *const u8), 0u32);
				let t106 = mul_r(t104, t105);
				let t107 = i47f96667c9a515f7(l, lid0, t95, (t101.as_ptr() as *const u8), 0u32, t106, x9);
				let t108 = splat(4u32);
				let t109 = mul_r(t108, t107);
				let t110 = add_r(t99, t109);
				let t111: [uint32x4_t; 8] = lo(t110);
				let t112 = add64(t97, cat_w(t111, [Z; 8]));
				sta_u32(t112, t95, x9);
			}
		}
	}
}

/// `intern_hash_items_inner`.
#[inline(never)]
pub(super) unsafe fn i74859ca90cdafaa6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
	let mut live = splat(u32::MAX);
	if false {
		x7 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
			x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			let mut t0 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
			if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
				let t1 = splat64(((x9) as usize as u64));
				let t2 = i1a84ecdfbff114bd(l, lid0, splat(u32::MAX), t1);
				t0 = mvn_r(t2);
			}
			x10 = t0;
			if any(&x10) {
				(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
			}
			let mut t3 = [Z; 8];
			let t4 = mvn_r(x10);
			if any(&x10) {
				let t5: [uint32x4_t; 8];
				let t6 = bits(&x10);
				if t6.count_ones() <= 2 {
					let mut t7 = [0u32; 32];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t10: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t11: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t12: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t13 = i04a633ee02081c79(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = vgetq_lane_u32::<0>(t13[0]);
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t5 = i04a633ee02081c79(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
				}
				t3 = bsl_r(x10, t5, t3);
			}
			{
				let t18 = [Z; 8];
				t3 = bsl_r(t4, t18, t3);
			}
			ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t3);
			let t19 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		icbae370a857e0639(l, lid0, splat(u32::MAX), arg5, x3);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t20 = iota(gid0);
		let t21 = [Z; 8];
		let t22 = cne_r(t20, t21);
		let t23 = and_r(live, t22);
		{
			live = bic_r(live, t23);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t24 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t25 = splat64(((x9) as usize as u64));
					let t26 = i1a84ecdfbff114bd(l, lid0, live, t25);
					t24 = mvn_r(t26);
				}
				x10 = t24;
				let t27 = and_r(x10, live);
				if any(&t27) {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let mut t28 = [Z; 8];
				let t29 = and_r(live, x10);
				let t30 = bic_r(live, x10);
				if any(&t29) {
					let t31: [uint32x4_t; 8];
					let t32 = bits(&t29);
					if t32.count_ones() <= 2 {
						let mut t33 = [0u32; 32];
						let mut t34 = t32;
						while t34 != 0 {
							let j = t34.trailing_zeros() as usize;
							t34 &= t34 - 1;
							let t35: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t36: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t37: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t38: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t39 = i04a633ee02081c79(l, lid0, splat(u32::MAX), arg0, t35, t36, x3, t37, t38);
							t33[j] = vgetq_lane_u32::<0>(t39[0]);
						}
						t31 = regs8(t33);
					} else {
						let t40: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t41: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t42: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t43: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t31 = i04a633ee02081c79(l, lid0, t29, arg0, t40, t41, x3, t42, t43);
					}
					t28 = bsl_r(t29, t31, t28);
				}
				{
					t28 = bsl_r(t30, t21, t28);
				}
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t28);
				let t44 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			icbae370a857e0639(l, lid0, live, arg5, x3);
		}
	}
}

/// `sk_remove`.
#[inline(never)]
pub(super) unsafe fn i7554c79c63aa5c56(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], mut x2: u64) {
	let t0 = splat64(x2);
	let mut x2_w: [uint32x4_t; 16] = t0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x10: u32 = 0;
	let mut x12: u32 = 0;
	let [mut x4, mut x9, mut x11] = [[Z; 8]; 3];
	let [mut x3, mut x8] = [[Z; 16]; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t1 = addrs_w(x0, live);
	let t2 = ldj_u64(|j| (t1[j] as *const u8) as *const u8);
	let t3 = lt64(x2_w, t2);
	let mut t4 = [Z; 16];
	let t5 = and_r(live, t3);
	let t6 = bic_r(live, t3);
	{
		t4 = bsl_w(t5, x2_w, t4);
	}
	{
		let t7 = ldj_u64(|j| (t1[j] as *const u8) as *const u8);
		t4 = bsl_w(t6, t7, t4);
	}
	x2_w = t4;
	let t8 = eq64(x2_w, splat64(0u64));
	let t9 = and_r(t8, live);
	if any(&t9) {
		return;
	}
	x3 = i819cc91ca6ba0719(l, lid0, live, x1);
	x4 = icf173f8932790d5f(l, lid0, live, x3);
	x5 = if87e9d37db1b46a0(l, lid0, live, x3);
	let t10 = sub64(splat64(0u64), x2_w);
	i48fbc30fa6886ba1(l, lid0, live, x0, x3, t10);
	let t11 = ldj_u64(|j| (t1[j] as *const u8) as *const u8);
	let t12 = sub64(t11, x2_w);
	sta_u64(x0, live, t12);
	let t13 = add64(x0, splat64(8u64));
	let t14: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add((8u64) as u64 as usize));
	let t15 = ldj_u64(|j| (t14[j] as *const u8) as *const u8);
	let t16 = eq64(t15, splat64(2u64));
	let t17 = and_r(t16, live);
	if any(&t17) {
		i4fff1d71304dc704(l, lid0, live, x0, x1, x2_w);
	} else {
		let t18 = add64(x0, splat64(8u64));
		let t19: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add((8u64) as u64 as usize));
		let t20 = ldj_u64(|j| (t19[j] as *const u8) as *const u8);
		let t21 = eq64(t20, splat64(1u64));
		let t22 = and_r(t21, live);
		if any(&t22) {
			i1f9d178f2a174124(l, lid0, live, x0, x1, x2_w);
		} else {
			let t23 = add64(x0, splat64(8u64));
			let t24: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add((8u64) as u64 as usize));
			let t25 = ldj_u64(|j| (t24[j] as *const u8) as *const u8);
			let t26 = eq64(t25, splat64(0u64));
			let t27 = and_r(t26, live);
			if any(&t27) {
				let t28 = idd81169435607958(l, lid0, live, x0, x1, x2_w);
				let t29 = ne64(t28, splat64(((0i64) as u64)));
				let t30 = and_r(t29, live);
				if any(&t30) {
					return;
				}
				x6 = 0u32;
				loop {
					// Rounds of one condition: every lane goes on.
					if !(((x6) < (256u32))) { break; }
					let t31 = add64(x0, splat64(80u64));
					let t32: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add((80u64) as u64 as usize));
					let t33 = add64(t31, splat64(((x6) as u64)));
					let t34: [usize; 32] = core::array::from_fn(|j| t32[j].wrapping_add((((x6) as u64)) as u64 as usize));
					let t35 = splat(((0u8) as u32));
					sta_u8(t33, live, t35);
					let t36 = x6;
					x6 = (x6).wrapping_add(1u32);
				}
				x7 = 0u32;
				let mut t37 = live;
				loop {
					// Lanes part: each its own rounds.
					let t38 = add64(x0, splat64(16u64));
					let t39: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add((16u64) as u64 as usize));
					let t40 = ldj_u64(|j| (t39[j] as *const u8) as *const u8);
					let t41 = lt64(splat64(((x7) as u64)), t40);
					t37 = and_r(t37, t41);
					if !(any(&t37)) { break; }
					let mut t42 = [Z; 8];
					let t43 = add64(x0, splat64(1360u64));
					let t44: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add((1360u64) as u64 as usize));
					let t45 = add64(t43, splat64((((x7) as u64)).wrapping_mul(16u64)));
					let t46: [usize; 32] = core::array::from_fn(|j| t44[j].wrapping_add(((((x7) as u64)).wrapping_mul(16u64)) as u64 as usize));
					let t47 = add64(t45, splat64((1u64).wrapping_mul(8u64)));
					let t48: [usize; 32] = core::array::from_fn(|j| t46[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
					let t49 = ldj_u64(|j| (t48[j] as *const u8) as *const u8);
					let t50 = ge64s(splat64(((0i64) as u64)), t49);
					let t51 = and_r(t50, t37);
					if any(&t51) {
						t42 = orr_r(t42, t37);
					}
					let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t37[r], live[r]), t42[r]));
					if any(&t52) {
						let t53 = add64(x0, splat64(1360u64));
						let t54: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add((1360u64) as u64 as usize));
						let t55 = add64(t53, splat64((((x7) as u64)).wrapping_mul(16u64)));
						let t56: [usize; 32] = core::array::from_fn(|j| t54[j].wrapping_add(((((x7) as u64)).wrapping_mul(16u64)) as u64 as usize));
						let t57 = add64(t55, splat64((0u64).wrapping_mul(8u64)));
						let t58: [usize; 32] = core::array::from_fn(|j| t56[j].wrapping_add(((0u64).wrapping_mul(8u64)) as u64 as usize));
						let t59 = ldj_u64(|j| (t58[j] as *const u8) as *const u8);
						x8 = i819cc91ca6ba0719(l, lid0, t37, t59);
						x9 = icf173f8932790d5f(l, lid0, t37, x8);
						x10 = if87e9d37db1b46a0(l, lid0, t37, x8);
						let t60 = add64(x0, splat64(80u64));
						let t61: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add((80u64) as u64 as usize));
						let t62: [uint32x4_t; 8] = lo(x9);
						let t63 = add64(t60, cat_w(t62, [Z; 8]));
						let t64 = lda_u8(t63, t37);
						let t65 = splat(x10);
						let t66 = cgt_r(t65, t64);
						let t67 = and_r(t66, t37);
						if any(&t67) {
							let t68 = add64(x0, splat64(80u64));
							let t69: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add((80u64) as u64 as usize));
							let t70: [uint32x4_t; 8] = lo(x9);
							let t71 = add64(t68, cat_w(t70, [Z; 8]));
							let t72 = splat(((((x10) as u8)) as u32));
							sta_u8(t71, t37, t72);
						}
					}
					let t73 = and_r(t37, live);
					let t74 = x7;
					x7 = (x7).wrapping_add(1u32);
				}
			} else {
				x11 = i2de9ff3b0177a601(l, lid0, live, x4, x5);
				let t75 = add64(x0, splat64(51536u64));
				let t76: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add((51536u64) as u64 as usize));
				let t77: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r]));
				let t78: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r]));
				let t79 = cat_w(t77, t78);
				let t80 = add64(t75, t79);
				let t81 = lda_u32(t80, live);
				let t82: [uint32x4_t; 8] = lo(x2_w);
				let t83 = cgt_r(t81, t82);
				let mut t84 = [Z; 8];
				let t85 = and_r(live, t83);
				let t86 = bic_r(live, t83);
				{
					let t87 = add64(x0, splat64(51536u64));
					let t88: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add((51536u64) as u64 as usize));
					let t89: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r]));
					let t90: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r]));
					let t91 = cat_w(t89, t90);
					let t92 = add64(t87, t91);
					let t93 = lda_u32(t92, t85);
					let t94: [uint32x4_t; 8] = lo(x2_w);
					let t95 = sub_r(t93, t94);
					t84 = bsl_r(t85, t95, t84);
				}
				{
					let t96 = [Z; 8];
					t84 = bsl_r(t86, t96, t84);
				}
				let t97 = add64(x0, splat64(51536u64));
				let t98: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add((51536u64) as u64 as usize));
				let t99: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r]));
				let t100: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r]));
				let t101 = cat_w(t99, t100);
				let t102 = add64(t97, t101);
				sta_u32(t102, live, t84);
				let t103: u32;
				if ((x5) < (32u32)) {
					t103 = x5;
				} else {
					t103 = 32u32;
				}
				x12 = t103;
				let t104 = add64(x0, splat64(51536u64));
				let t105: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add((51536u64) as u64 as usize));
				let t106: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r]));
				let t107: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r]));
				let t108 = cat_w(t106, t107);
				let t109 = add64(t104, t108);
				let t110 = lda_u32(t109, live);
				let t111 = [Z; 8];
				let t112 = ceq_r(t110, t111);
				let t113 = add64(x0, splat64(80u64));
				let t114: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add((80u64) as u64 as usize));
				let t115: [uint32x4_t; 8] = lo(x4);
				let t116 = add64(t113, cat_w(t115, [Z; 8]));
				let t117 = lda_u8(t116, live);
				let t118 = splat(x12);
				let t119 = cge_r(t118, t117);
				let t120 = and_r(t112, t119);
				let t121 = and_r(t120, live);
				if any(&t121) {
					let t122 = id5cafa0bdca3ec4a(l, lid0, live, x0, x4);
					let t123 = add64(x0, splat64(80u64));
					let t124: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add((80u64) as u64 as usize));
					let t125: [uint32x4_t; 8] = lo(x4);
					let t126 = add64(t123, cat_w(t125, [Z; 8]));
					sta_u8(t126, live, t122);
				}
			}
		}
	}
}

/// `delta_sort_to`.
#[inline(never)]
pub(super) unsafe fn i7576c41317915b29(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = add_r(x1, t0);
	let t2: [uint32x4_t; 8] = lo(t1);
	let t3 = add64(x0, cat_w(t2, [Z; 8]));
	let t4 = lda_u32(t3, live);
	let t5 = [Z; 8];
	let t6 = cne_r(t4, t5);
	let mut t7 = [Z; 8];
	let t8 = and_r(live, t6);
	let t9 = bic_r(live, t6);
	{
		t7 = bsl_r(t8, x2, t7);
	}
	{
		t7 = bsl_r(t9, x3, t7);
	}
	res = t7;
	return res;
}

/// `clif_f16_parent`.
#[inline(never)]
pub(super) unsafe fn i75957736ece9f6bf(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	x3 = i36353e2330ddaa7d(l, lid0, live, x0, x1, x2);
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = and_r(x3, splat64((1u64).wrapping_shl((32u64) as u32)));
		let t2 = ne64(t1, splat64(0u64));
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3: [uint32x4_t; 8] = lo(x3);
		let t4 = i36353e2330ddaa7d(l, lid0, t0, x0, x1, t3);
		x3 = bsl_w(t0, t4, x3);
	}
	res = lo(x3);
	return res;
}

/// `runs_claim`.
#[inline(never)]
pub(super) unsafe fn i76a21a2a9df590a9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(332u64));
	x2 = lda_u32(t0, live);
	let t1 = add64(x0, splat64(336u64));
	x3 = i80271ceade114d9a(l, lid0, live, t1, x1);
	let t2 = add_r(x3, x1);
	let t3 = cgt_r(t2, x2);
	let t4 = and_r(live, t3);
	if any(&t4) {
		let t5 = add64(x0, splat64(340u64));
		let t6 = add_r(x3, x1);
		let t7 = cgt_r(x3, x2);
		let mut t8 = [Z; 8];
		let t9 = and_r(t4, t7);
		let t10 = bic_r(t4, t7);
		{
			t8 = bsl_r(t9, x3, t8);
		}
		{
			t8 = bsl_r(t10, x2, t8);
		}
		let t11 = sub_r(t6, t8);
		let t12 = i80271ceade114d9a(l, lid0, t4, t5, t11);
		let t13 = splat(4294967295u32);
		res = bsl_r(t4, t13, res);
		live = bic_r(live, t4);
	}
	if any(&live) {
		res = bsl_r(live, x3, res);
		live = bic_r(live, live);
	}
	res
}

/// `clif_t_hop`.
#[inline(never)]
pub(super) unsafe fn i76a9ceec66b9474e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add_r(x2, x3);
	let t1 = splat(1u32);
	let t2 = add_r(x2, t1);
	let t3 = iea075fc73dd7856a(l, lid0, live, t0, t2);
	let t4 = (((((4u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64)) as usize;
	let t5 = ic66877c3eb8a5d9c(l, lid0, live, t3, (*((*x1)[t4 / 8].as_mut_ptr().add((t4 % 8 / 4) * 8) as *mut [uint32x4_t; 8])));
	let t6 = add_r(x2, t1);
	res = iea075fc73dd7856a(l, lid0, live, t5, t6);
	return res;
}

/// `rr_child`.
#[inline(never)]
pub(super) unsafe fn i76c547392e2e63f0(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	x3 = i5475825ebef91c59(l, lid0, live, x0, x1);
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3 = if965f251d04f4e67(l, lid0, t0, x0, x3);
		let t4 = splat(x2);
		let t5 = ceq_r(t3, t4);
		let t6 = and_r(t0, t5);
		{
			res = bsl_r(t6, x3, res);
			live = bic_r(live, t6);
		}
		let t7 = and_r(t0, live);
		x3 = i3d52022d1a64dcbf(l, lid0, t7, x0, x1, x3);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t8 = splat(4294967295u32);
		res = bsl_r(live, t8, res);
		live = bic_r(live, live);
	}
	res
}

/// `cache_hash`.
#[inline(never)]
pub(super) unsafe fn i76cba35325795282(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8], x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = words8(x1);
				let mut x1_j: u32 = t3[j];
				let t4 = words16(x2);
				let mut x2_j: *const u8 = (((t4[32 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8);
				let t5 = words16(x3);
				let mut x3_j: u64 = ((t5[32 + j] as u64) << 32 | t5[j] as u64);
				let mut x4_j: u32 = x4;
				loop {
					if !(((x4_j) < (x1_j))) { break; }
					x3_j = ((x3_j) | (((((x2_j.wrapping_add((((x4_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64)).wrapping_shl(((((16u32).wrapping_mul(x4_j)) as u64)) as u32)));
					let t6 = x4_j;
					x4_j = (x4_j).wrapping_add(1u32);
				}
				let mut t7 = words16(x3);
				t7[j] = x3_j as u32;
				t7[32 + j] = (x3_j as u64 >> 32) as u32;
				x3 = regs16(t7);
			}
			break;
		}
		// Lanes part: each its own rounds.
		let t8 = splat(x4);
		let t9 = clt_r(t8, x1);
		t0 = and_r(t0, t9);
		if !(any(&t0)) { break; }
		let t10 = add64(x2, splat64((((x4) as u64)).wrapping_mul(4u64)));
		let t11 = lda_u32(t10, t0);
		let t12: [uint32x4_t; 8] = lo(t11);
		let t13 = shl64(cat_w(t12, [Z; 8]), (((((16u32).wrapping_mul(x4)) as u64)) as u32));
		let t14 = orr_r(x3, t13);
		x3 = bsl_w(t0, t14, x3);
		let t15 = and_r(t0, live);
		let t16 = x4;
		x4 = (x4).wrapping_add(1u32);
	}
	let t17: [uint32x4_t; 8] = lo(x1);
	let t18 = shl64(cat_w(t17, [Z; 8]), ((40u64) as u32));
	let t19: [uint32x4_t; 8] = lo(x0);
	let t20 = eor_r(cat_w(t19, [Z; 8]), t18);
	x5 = mul64(t20, splat64(11400714819323198485u64));
	let t21 = mul64(x3, splat64(14029467366897019727u64));
	x5 = eor_r(x5, t21);
	let t22 = shr64(x5, ((29u64) as u32));
	x5 = eor_r(x5, t22);
	let t23 = shr64(x5, ((32u64) as u32));
	res = lo(t23);
	return res;
}

/// `ukl_sg_inclusive_sum_total`.
#[inline(never)]
pub(super) unsafe fn i774826ea536c5459(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8], x2: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i95a17e88e8279b5e(l, lid0, live, x0, x1);
	let t0 = splat(31u32);
	let t1 = i8f398e0b44c7a106(l, lid0, live, x3, t0);
	(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t1, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0]);
	res = x3;
	return res;
}

/// `ord_place_pass`.
#[inline(never)]
pub(super) unsafe fn i774dbd4e1a9496fd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8], x5: [uint32x4_t; 8], x6: [uint32x4_t; 8], x7: [uint32x4_t; 8]) {
	let [mut x8, mut x9] = [[Z; 8]; 2];
	let mut live = k;
	if !any(&live) { return; }
	x8 = i2f55bcabb67d7702(l, lid0, live, x1, x2, x4, x5);
	x9 = i7576c41317915b29(l, lid0, live, x1, x2, x4, x5);
	let t0 = splat(4u32);
	let t1 = mul_r(t0, x7);
	let t2 = add_r(x8, t1);
	let t3: [uint32x4_t; 8] = lo(t2);
	let t4 = add64(x3, cat_w(t3, [Z; 8]));
	let t5 = lda_u32(t4, live);
	let t6: [uint32x4_t; 8] = lo(x2);
	let t7 = add64(x1, cat_w(t6, [Z; 8]));
	let t8 = lda_u32(t7, live);
	let t9 = iefc8c8667cb0cdd2(l, lid0, live, x0b, x0i, x3, x8, x6, t8, x7);
	let t10 = mul_r(t0, t9);
	let t11 = add_r(x9, t10);
	let t12: [uint32x4_t; 8] = lo(t11);
	let t13 = add64(x3, cat_w(t12, [Z; 8]));
	sta_u32(t13, live, t5);
}

/// `row_blob`.
#[inline(never)]
pub(super) unsafe fn i77ef04e4d6a3e75f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32, x2: [uint32x4_t; 16], x3: [uint32x4_t; 8], x4: u32, x5b: *const u8, x5i: u32) -> [uint32x4_t; 8] {
	let mut x6: [[uint32x4_t; 16]; 4] = [[Z; 16]; 4];
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x7 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x7) < (4u32))) { break; }
		let t0 = splat((x4).wrapping_add(x7));
		let t1 = i660936b70cfa89db(l, lid0, live, x2, x3, t0);
		let t2 = ((((x7) as u64)).wrapping_mul(8u64)) as usize / 8;
		x6[t2] = bsl_w(live, t1, x6[t2]);
		let t3 = x7;
		x7 = (x7).wrapping_add(1u32);
	}
	res = iec8053fc89ab3383(l, lid0, live, arg0, x1, &mut x6, x5b, x5i);
	return res;
}

/// `clif_t_mask`.
#[inline(never)]
pub(super) unsafe fn i782cd39214e5e9d5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = splat(8u32);
	let t1 = cge_r(x0, t0);
	let mut t2 = [Z; 16];
	let t3 = and_r(live, t1);
	let t4 = bic_r(live, t1);
	{
		let t5 = splat64(!(0u64));
		t2 = bsl_w(t3, t5, t2);
	}
	{
		let t6 = mul_r(x0, t0);
		let t7: [uint32x4_t; 8] = lo(t6);
		let t8 = shlv64(splat64(1u64), t7);
		let t9 = sub64(t8, splat64(1u64));
		t2 = bsl_w(t4, t9, t2);
	}
	res = t2;
	return res;
}

/// `consolidate_stats_items_inner`.
#[inline(never)]
pub(super) unsafe fn i783f0a618a71349e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
	let mut live = splat(u32::MAX);
	if false {
		x7 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
			x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			let mut t0 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
			if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
				let t1 = splat64(((x9) as usize as u64));
				let t2 = i1a84ecdfbff114bd(l, lid0, splat(u32::MAX), t1);
				t0 = mvn_r(t2);
			}
			x10 = t0;
			if any(&x10) {
				(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
			}
			let mut t3 = [Z; 8];
			let t4 = mvn_r(x10);
			if any(&x10) {
				let t5: [uint32x4_t; 8];
				let t6 = bits(&x10);
				if t6.count_ones() <= 2 {
					let mut t7 = [0u32; 32];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t10: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t11: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t12: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t13 = i7c6729b3c9c19119(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = vgetq_lane_u32::<0>(t13[0]);
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t5 = i7c6729b3c9c19119(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
				}
				t3 = bsl_r(x10, t5, t3);
			}
			{
				let t18 = [Z; 8];
				t3 = bsl_r(t4, t18, t3);
			}
			ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t3);
			let t19 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		icbae370a857e0639(l, lid0, splat(u32::MAX), arg5, x3);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t20 = iota(gid0);
		let t21 = [Z; 8];
		let t22 = cne_r(t20, t21);
		let t23 = and_r(live, t22);
		{
			live = bic_r(live, t23);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t24 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t25 = splat64(((x9) as usize as u64));
					let t26 = i1a84ecdfbff114bd(l, lid0, live, t25);
					t24 = mvn_r(t26);
				}
				x10 = t24;
				let t27 = and_r(x10, live);
				if any(&t27) {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let mut t28 = [Z; 8];
				let t29 = and_r(live, x10);
				let t30 = bic_r(live, x10);
				if any(&t29) {
					let t31: [uint32x4_t; 8];
					let t32 = bits(&t29);
					if t32.count_ones() <= 2 {
						let mut t33 = [0u32; 32];
						let mut t34 = t32;
						while t34 != 0 {
							let j = t34.trailing_zeros() as usize;
							t34 &= t34 - 1;
							let t35: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t36: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t37: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t38: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t39 = i7c6729b3c9c19119(l, lid0, splat(u32::MAX), arg0, t35, t36, x3, t37, t38);
							t33[j] = vgetq_lane_u32::<0>(t39[0]);
						}
						t31 = regs8(t33);
					} else {
						let t40: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t41: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t42: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t43: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t31 = i7c6729b3c9c19119(l, lid0, t29, arg0, t40, t41, x3, t42, t43);
					}
					t28 = bsl_r(t29, t31, t28);
				}
				{
					t28 = bsl_r(t30, t21, t28);
				}
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t28);
				let t44 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			icbae370a857e0639(l, lid0, live, arg5, x3);
		}
	}
}

/// `runs_set`.
#[inline(never)]
pub(super) unsafe fn i7849c5cca2f2af3c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: u32, x3: [uint32x4_t; 16]) {
	let mut x4 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = add64(x0, splat64((((472u32).wrapping_add((8u32).wrapping_mul(x2))) as u64)));
	x4 = lda_u64(t0, live);
	let t1 = add64(x0, splat64((((376u32).wrapping_add(x2)) as u64)));
	let t2 = lda_u8(t1, live);
	let t3 = [Z; 8];
	let t4 = cne_r(t2, t3);
	let t5 = and_r(t4, live);
	if any(&t5) {
		let t6 = splat(8u32);
		let t7 = mul_r(t6, x1);
		let t8: [uint32x4_t; 8] = lo(t7);
		let t9 = add64(x4, cat_w(t8, [Z; 8]));
		let t10 = add64(x0, t9);
		sta_u64(t10, live, x3);
	} else {
		let t11: [uint32x4_t; 8] = lo(x3);
		let t12 = splat(4u32);
		let t13 = mul_r(t12, x1);
		let t14: [uint32x4_t; 8] = lo(t13);
		let t15 = add64(x4, cat_w(t14, [Z; 8]));
		let t16 = add64(x0, t15);
		sta_u32(t16, live, t11);
	}
}

/// `consolidate_passes_items_inner`.
#[inline(never)]
pub(super) unsafe fn i79f79c5e4f2d9e44(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
	let mut live = splat(u32::MAX);
	if false {
		x7 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
			x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			let mut t0 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
			if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
				let t1 = splat64(((x9) as usize as u64));
				let t2 = i1a84ecdfbff114bd(l, lid0, splat(u32::MAX), t1);
				t0 = mvn_r(t2);
			}
			x10 = t0;
			if any(&x10) {
				(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
			}
			let mut t3 = [Z; 8];
			let t4 = mvn_r(x10);
			if any(&x10) {
				let t5: [uint32x4_t; 8];
				let t6 = bits(&x10);
				if t6.count_ones() <= 2 {
					let mut t7 = [0u32; 32];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t10: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t11: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t12: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t13 = id8e02b845ca1925f(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = vgetq_lane_u32::<0>(t13[0]);
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t5 = id8e02b845ca1925f(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
				}
				t3 = bsl_r(x10, t5, t3);
			}
			{
				let t18 = [Z; 8];
				t3 = bsl_r(t4, t18, t3);
			}
			ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t3);
			let t19 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		icbae370a857e0639(l, lid0, splat(u32::MAX), arg5, x3);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t20 = iota(gid0);
		let t21 = [Z; 8];
		let t22 = cne_r(t20, t21);
		let t23 = and_r(live, t22);
		{
			live = bic_r(live, t23);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t24 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t25 = splat64(((x9) as usize as u64));
					let t26 = i1a84ecdfbff114bd(l, lid0, live, t25);
					t24 = mvn_r(t26);
				}
				x10 = t24;
				let t27 = and_r(x10, live);
				if any(&t27) {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let mut t28 = [Z; 8];
				let t29 = and_r(live, x10);
				let t30 = bic_r(live, x10);
				if any(&t29) {
					let t31: [uint32x4_t; 8];
					let t32 = bits(&t29);
					if t32.count_ones() <= 2 {
						let mut t33 = [0u32; 32];
						let mut t34 = t32;
						while t34 != 0 {
							let j = t34.trailing_zeros() as usize;
							t34 &= t34 - 1;
							let t35: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t36: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t37: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t38: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t39 = id8e02b845ca1925f(l, lid0, splat(u32::MAX), arg0, t35, t36, x3, t37, t38);
							t33[j] = vgetq_lane_u32::<0>(t39[0]);
						}
						t31 = regs8(t33);
					} else {
						let t40: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t41: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t42: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t43: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t31 = id8e02b845ca1925f(l, lid0, t29, arg0, t40, t41, x3, t42, t43);
					}
					t28 = bsl_r(t29, t31, t28);
				}
				{
					t28 = bsl_r(t30, t21, t28);
				}
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t28);
				let t44 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			icbae370a857e0639(l, lid0, live, arg5, x3);
		}
	}
}

/// `ukl_sg_inclusive_sum_ref`.
#[inline(never)]
pub(super) unsafe fn i7a473c1352933413(l: &Launch, lid0: u32, k: [uint32x4_t; 8], mut x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x2: u32 = 0;
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	x2 = 1u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x2) < (32u32))) { break; }
		x3 = ie1c7fb03cd3b9ffd(l, lid0, live, x0, x2);
		let t0 = splat(x2);
		let t1 = cge_r(x1, t0);
		let t2 = and_r(live, t1);
		{
			let t3 = add_r(x0, x3);
			x0 = bsl_r(t2, t3, x0);
		}
		x2 = (x2).wrapping_shl((1u32) as u32);
	}
	res = x0;
	return res;
}

/// `merge_xpasses_items_inner`.
#[inline(never)]
pub(super) unsafe fn i7a8925f7716afe41(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
	let mut live = splat(u32::MAX);
	if false {
		x7 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
			x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			let mut t0 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
			if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
				let t1 = splat64(((x9) as usize as u64));
				let t2 = i1a84ecdfbff114bd(l, lid0, splat(u32::MAX), t1);
				t0 = mvn_r(t2);
			}
			x10 = t0;
			if any(&x10) {
				(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
			}
			let mut t3 = [Z; 8];
			let t4 = mvn_r(x10);
			if any(&x10) {
				let t5: [uint32x4_t; 8];
				let t6 = bits(&x10);
				if t6.count_ones() <= 2 {
					let mut t7 = [0u32; 32];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t10: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t11: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t12: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t13 = i20861abbe526db76(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = vgetq_lane_u32::<0>(t13[0]);
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t5 = i20861abbe526db76(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
				}
				t3 = bsl_r(x10, t5, t3);
			}
			{
				let t18 = [Z; 8];
				t3 = bsl_r(t4, t18, t3);
			}
			ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t3);
			let t19 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		icbae370a857e0639(l, lid0, splat(u32::MAX), arg5, x3);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t20 = iota(gid0);
		let t21 = [Z; 8];
		let t22 = cne_r(t20, t21);
		let t23 = and_r(live, t22);
		{
			live = bic_r(live, t23);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t24 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t25 = splat64(((x9) as usize as u64));
					let t26 = i1a84ecdfbff114bd(l, lid0, live, t25);
					t24 = mvn_r(t26);
				}
				x10 = t24;
				let t27 = and_r(x10, live);
				if any(&t27) {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let mut t28 = [Z; 8];
				let t29 = and_r(live, x10);
				let t30 = bic_r(live, x10);
				if any(&t29) {
					let t31: [uint32x4_t; 8];
					let t32 = bits(&t29);
					if t32.count_ones() <= 2 {
						let mut t33 = [0u32; 32];
						let mut t34 = t32;
						while t34 != 0 {
							let j = t34.trailing_zeros() as usize;
							t34 &= t34 - 1;
							let t35: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t36: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t37: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t38: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t39 = i20861abbe526db76(l, lid0, splat(u32::MAX), arg0, t35, t36, x3, t37, t38);
							t33[j] = vgetq_lane_u32::<0>(t39[0]);
						}
						t31 = regs8(t33);
					} else {
						let t40: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t41: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t42: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t43: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t31 = i20861abbe526db76(l, lid0, t29, arg0, t40, t41, x3, t42, t43);
					}
					t28 = bsl_r(t29, t31, t28);
				}
				{
					t28 = bsl_r(t30, t21, t28);
				}
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t28);
				let t44 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			icbae370a857e0639(l, lid0, live, arg5, x3);
		}
	}
}

/// `ukl_stc_u32`.
#[inline(never)]
pub(super) unsafe fn i7aa9f0eb2019a485(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = add64(x0, x1);
	let t1 = splat(7u32);
	let t2 = and_r(lo(t0), t1);
	let t3 = splat(3u32);
	let t4 = and_r(t2, t3);
	let t5 = [Z; 8];
	let t6 = ceq_r(t4, t5);
	let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((1i32) != 0) { u32::MAX } else { 0 }), t6[r]));
	let t8 = and_r(live, t7);
	{
		let t9: [uint32x4_t; 8] = lo(x2);
		let t10 = add64(x0, x1);
		sta_u32(t10, t8, t9);
	}
	let t11 = bic_r(live, t7);
	{
		i7ef8f07abe801c6f(l, lid0, t11, x0, x1, x2, 32u32);
	}
}

/// `ukl_reduce64`.
#[inline(never)]
pub(super) unsafe fn i7b7c85acc02c2f8d(l: &Launch, lid0: u32, x0: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	if ((x0) == (0u32)) {
		res = add64(x1, x2);
		return res;
	}
	x3 = lt64s(x1, x2);
	let t0: u64;
	if ((x0) == (1u32)) {
		let mut t1 = [Z; 16];
		let t2 = mvn_r(x3);
		{
			t1 = bsl_w(x3, x1, t1);
		}
		{
			t1 = bsl_w(t2, x2, t1);
		}
		let t3 = words16(t1);
		t0 = { let j = 0usize; ((t3[32 + j] as u64) << 32 | t3[j] as u64) };
	} else {
		let mut t4 = [Z; 16];
		let t5 = mvn_r(x3);
		{
			t4 = bsl_w(x3, x2, t4);
		}
		{
			t4 = bsl_w(t5, x1, t4);
		}
		let t6 = words16(t4);
		t0 = { let j = 0usize; ((t6[32 + j] as u64) << 32 | t6[j] as u64) };
	}
	res = splat64(t0);
	return res;
}

/// `consolidate_stats_items_n`.
#[inline(never)]
pub(super) unsafe fn i7c6729b3c9c19119(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((x1) as usize as u64));
	let t1 = splat64(((x2) as usize as u64));
	let t2 = ib8fc55fb9ed5af71(l, lid0, live, arg0, t0, t1, ((1i32) != 0));
	let t3 = splat64(((arg0) as usize as u64));
	let t4 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i335cdf2d5e145d93(l, lid0, live, t3, t4);
	let t6 = iota(0u32);
	let t7 = ix_on(live, t6);
	let t8 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t7, 40);
	let t9 = i07cae3d296f5f096(l, lid0, live, t5, t8);
	let t10 = splat64(((arg0) as usize as u64));
	let t11 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t10, t11);
	let t12 = addrs_w(x8, live);
	let t13 = i1a6450ccb336631b(l, lid0, live, (t9.as_ptr() as *const u8), 0u32);
	let mut t14 = [Z; 8];
	let t15 = and_r(live, t13);
	let t16 = bic_r(live, t13);
	{
		let t17 = [Z; 8];
		t14 = bsl_r(t15, t17, t14);
	}
	if any(&t16) {
		let t18 = i9225d9aea2f3d601(l, lid0, t16, (t2.as_ptr() as *const u8), 0u32);
		let t19 = i5b6da504ba9f24fe(l, lid0, t16, x8, t18);
		let t20: [uint32x4_t; 8];
		let t21 = bits(&t16);
		if t21.count_ones() <= 2 {
			let mut t22 = [0u32; 32];
			let mut t23 = t21;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24: *const u8 = ((t19.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(36));
				let t25 = iaa1c5ac16ab33bdf(l, lid0, splat(u32::MAX), t24);
				t22[j] = t25;
			}
			t20 = regs8(t22);
		} else {
			t20 = i6e6b453e20e54496(l, lid0, t16, (t19.as_ptr() as *const u8), 0u32);
		}
		t14 = bsl_r(t16, t20, t14);
	}
	res = t14;
	return res;
}

/// `atom_hash`.
#[inline(never)]
pub(super) unsafe fn i7cb00418a8788a6d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 16] {
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [[Z; 8]; 4];
	let [mut x1, mut x2] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x3 = ld_u32((x0b).wrapping_add((8u64) as usize) as *const u8, t2, 56);
	let t3 = [Z; 8];
	x6 = t3;
	let mut t4 = live;
	loop {
		// Lanes part: each its own rounds.
		let t5 = i03e3f4a7294fd5e6(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
		x5 = t5;
		let t6 = cne_r(t5, t3);
		let t7 = splat(4294967295u32);
		let t8 = cne_r(x5, t7);
		let t9 = and_r(t6, t8);
		t4 = and_r(t4, t9);
		if !(any(&t4)) { break; }
		x7 = 0u32;
		let mut t10 = t4;
		loop {
			// Lanes part: each its own rounds.
			let t11 = splat(x7);
			let t12 = clt_r(t11, x5);
			t10 = and_r(t10, t12);
			if !(any(&t10)) { break; }
			let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((((8u32).wrapping_mul(x7)) & 31) as i32))));
			let t14 = splat(255u32);
			let t15 = and_r(t13, t14);
			let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32)));
			let t17 = splat(8u32);
			let t18 = mul_r(t17, t16);
			let t19: [uint32x4_t; 8] = lo(t15);
			let t20: [uint32x4_t; 8] = lo(t18);
			let t21 = shlv64(cat_w(t19, [Z; 8]), t20);
			let t22 = orr_r(x2, t21);
			x2 = bsl_w(t10, t22, x2);
			let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32)));
			let t24 = splat(7u32);
			let t25 = ceq_r(t23, t24);
			let t26 = and_r(t10, t25);
			{
				let t27 = ia858903c87028707(l, lid0, t26, x1, x2);
				x1 = bsl_w(t26, t27, x1);
				x2 = bsl_w(t26, t0, x2);
			}
			let t28 = and_r(t10, live);
			let t29 = x7;
			x7 = (x7).wrapping_add(1u32);
			let t30 = x6;
			x6 = sub_r(x6, t28);
		}
	}
	let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32)));
	let t32 = cne_r(t31, t3);
	let t33 = and_r(live, t32);
	{
		let t34 = ia858903c87028707(l, lid0, t33, x1, x2);
		x1 = bsl_w(t33, t34, x1);
	}
	let t35 = cat_w(lo(x6), [Z; 8]);
	res = ia858903c87028707(l, lid0, live, x1, t35);
	return res;
}

/// `merge_place_items_n`.
#[inline(never)]
pub(super) unsafe fn i7d823085e02df92a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x6_36 = [Z; 8];
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((x1) as usize as u64));
	let t1 = splat64(((x2) as usize as u64));
	let t2 = ib8fc55fb9ed5af71(l, lid0, live, arg0, t0, t1, ((0i32) != 0));
	let t3 = iota(0u32);
	let t4 = ix_on(live, t3);
	x6_36 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(36) as *const u8, t4, 40);
	let t5 = splat64(((arg0) as usize as u64));
	let t6 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t7 = i335cdf2d5e145d93(l, lid0, live, t5, t6);
	let t8 = i07cae3d296f5f096(l, lid0, live, t7, x6_36);
	let t9 = splat64(((arg0) as usize as u64));
	let t10 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t9, t10);
	let t11 = addrs_w(x8, live);
	let t12 = i1a6450ccb336631b(l, lid0, live, (t8.as_ptr() as *const u8), 0u32);
	let mut t13 = [Z; 8];
	let t14 = and_r(live, t12);
	let t15 = bic_r(live, t12);
	{
		let t16 = [Z; 8];
		t13 = bsl_r(t14, t16, t13);
	}
	if any(&t15) {
		let t17 = ix_on(t15, t3);
		let t18 = ld_u32(((t8.as_ptr() as *const u8)).wrapping_add((12u64) as usize) as *const u8, t17, 64);
		t13 = bsl_r(t15, t18, t13);
	}
	res = t13;
	return res;
}

/// `rr_text`.
#[inline(never)]
pub(super) unsafe fn i7de19a53f870d677(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [[u8; 24]; 32] {
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [[Z; 8]; 2];
	let mut x2_0 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	if !any(&live) { return res; }
	x2_0 = splat64((((0usize as *const u8)) as usize as u64));
	let t0 = addrs_w(x2_0, live);
	let t1 = [Z; 8];
	x2_8 = t1;
	x2_12 = t1;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	x2_0 = (*x0)[0];
	let t2 = addrs_w(x2_0, live);
	let t3 = (*x0)[1];
	x2_8 = ia4bc271e0c6c3979(l, lid0, live, t3, &mut (*((*x0)[4..].as_mut_ptr() as *mut [[uint32x4_t; 16]; 21])), x1);
	let t4 = (*x0)[1];
	x2_12 = if6b523615fde3407(l, lid0, live, t4, &mut (*((*x0)[4..].as_mut_ptr() as *mut [[uint32x4_t; 16]; 21])), x1);
	x2_16 = ((0i32) != 0);
	let mut t5 = [[0u8; 24]; 32];
	let t6 = words16(x2_0);
	let t7 = words8(x2_8);
	let t8 = words8(x2_12);
	for j in 0..32 { (t5[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned((((t6[32 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8)); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t8[j]); (t5[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t5[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t5[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t5[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..32 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `clif_f16_end_stated`.
#[inline(always)]
pub(super) unsafe fn i7e279af59b2055ab(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = ie7d4cedbfdaccd81(l, lid0, live, x0, x1, x2);
	let t1 = i9f2e45cf719ae955(l, lid0, live, x0, x1, x2);
	res = add_r(t0, t1);
	return res;
}

/// `phase_dscan`.
#[inline(never)]
pub(super) unsafe fn i7e6feff1af442c86(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32, x3: u32, arg8_x4: *const u8) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x5 = [Z; 8];
	let [mut x6, mut x9, mut x10_0, mut x10_8] = [[Z; 16]; 4];
	let mut live = splat(u32::MAX);
	let t0 = i8f5c2dc3a8947b95(l, lid0, splat(u32::MAX), x0b, x0i);
	let t1 = splat(64u32);
	let t2 = add_r(t0, t1);
	let t3 = splat(1u32);
	let t4 = sub_r(t2, t3);
	x5 = core::array::from_fn(|r| vshlq_u32(t4[r], vdupq_n_s32(-6)));
	let t5 = splat64(0u64);
	x6 = t5;
	x7 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t6 = splat(x7);
		let t7 = clt_r(t6, x5);
		if !(any(&t7)) { break; }
		x8 = x2.wrapping_add(x7);
		let t8 = iota(x8);
		let t9 = clt_r(t8, x5);
		let mut t10 = [Z; 16];
		let t11 = mvn_r(t9);
		if any(&t9) {
			let t12 = iota(x1i);
			let t13 = ix_on(t9, t12);
			let t14 = ld_u64(x1b as *const u8, t13, 40);
			let t15 = ix_on(t9, t12);
			let t16 = ld_u32((x1b).wrapping_add((12u64) as usize) as *const u8, t15, 40);
			let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32)));
			let t18 = add_r(t16, t17);
			let t19: [uint32x4_t; 8] = lo(t18);
			let t20 = add64(t14, cat_w(t19, [Z; 8]));
			let t21 = lda_u64(t20, t9);
			t10 = bsl_w(t9, t21, t10);
		}
		{
			t10 = bsl_w(t11, t5, t10);
		}
		x9 = t10;
		let t22 = i9fb54c49e63e76b8(l, lid0, x9, x2, x3, arg8_x4);
		let t23 = iota(0u32);
		x10_0 = ld_u64((t22.as_ptr() as *const u8) as *const u8, t23, 16);
		x10_8 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(8) as *const u8, t23, 16);
		let t24 = clt_r(t8, x5);
		if any(&t24) {
			let t25 = add64(x6, x10_0);
			let t26 = iota(x1i);
			let t27 = ix_on(t24, t26);
			let t28 = ld_u64(x1b as *const u8, t27, 40);
			let t29 = ix_on(t24, t26);
			let t30 = ld_u32((x1b).wrapping_add((12u64) as usize) as *const u8, t29, 40);
			let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32)));
			let t32 = add_r(t30, t31);
			let t33: [uint32x4_t; 8] = lo(t32);
			let t34 = add64(t28, cat_w(t33, [Z; 8]));
			sta_u64(t34, t24, t25);
		}
		x6 = add64(x6, x10_8);
		x7 = (x7).wrapping_add(x3);
	}
	if false {
		let t35 = iota(x1i);
		let t36 = ld_u64(x1b as *const u8, t35, 40);
		let t37 = ld_u32((x1b).wrapping_add((12u64) as usize) as *const u8, t35, 40);
		let t38 = splat(8u32);
		let t39 = mul_r(t38, x5);
		let t40 = add_r(t37, t39);
		let t41: [uint32x4_t; 8] = lo(t40);
		let t42 = add64(t36, cat_w(t41, [Z; 8]));
		staf_u64(t42, x6);
		let t43 = iota(x0i);
		let t44 = ld_u64(x0b as *const u8, t43, 64);
		let t45 = add64(t44, splat64(40u64));
		staf_u64(t45, x6);
	} else if (((x2) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t46 = iota(x2);
		let t47 = [Z; 8];
		let t48 = cne_r(t46, t47);
		let t49 = and_r(live, t48);
		{
			live = bic_r(live, t49);
		}
		if any(&live) {
			let t50 = iota(x1i);
			let t51 = ix_on(live, t50);
			let t52 = ld_u64(x1b as *const u8, t51, 40);
			let t53 = ix_on(live, t50);
			let t54 = ld_u32((x1b).wrapping_add((12u64) as usize) as *const u8, t53, 40);
			let t55 = splat(8u32);
			let t56 = mul_r(t55, x5);
			let t57 = add_r(t54, t56);
			let t58: [uint32x4_t; 8] = lo(t57);
			let t59 = add64(t52, cat_w(t58, [Z; 8]));
			sta_u64(t59, live, x6);
			let t60 = iota(x0i);
			let t61 = ix_on(live, t60);
			let t62 = ld_u64(x0b as *const u8, t61, 64);
			let t63 = add64(t62, splat64(40u64));
			sta_u64(t63, live, x6);
		}
	}
}

/// `sk_label_put`.
#[inline(never)]
pub(super) unsafe fn i7eaaba2fde60dbe7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) {
	let mut x3 = [Z; 8];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = eq64(x2, splat64(0u64));
	let t1 = and_r(t0, live);
	if any(&t1) {
		return;
	}
	i9483e46a87f9a6ed(l, lid0, live, x0);
	x3 = i968bbc1ecc30423a(l, lid0, live, x0, x1);
	let t2 = add64(x0, splat64(18768u64));
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t5 = cat_w(t3, t4);
	let t6 = add64(t2, t5);
	let t7 = add64(t6, splat64((0u64).wrapping_mul(8u64)));
	let t8 = lda_u64(t7, live);
	let t9 = eq64(t8, splat64(((-1i64) as u64)));
	let t10 = and_r(t9, live);
	if any(&t10) {
		let t11 = add64(x0, splat64(56u64));
		let t12 = lda_u64(t11, live);
		let t13 = t12;
		let t14 = add64(t12, splat64(1u64));
		sta_u64(t11, live, t14);
	}
	let t15 = add64(x0, splat64(18768u64));
	let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t18 = cat_w(t16, t17);
	let t19 = add64(t15, t18);
	let t20 = add64(t19, splat64((0u64).wrapping_mul(8u64)));
	sta_u64(t20, live, x1);
	let t21 = add64(x0, splat64(18768u64));
	let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t24 = cat_w(t22, t23);
	let t25 = add64(t21, t24);
	let t26 = add64(t25, splat64((1u64).wrapping_mul(8u64)));
	sta_u64(t26, live, x2);
	let t27 = add64(x0, splat64(64u64));
	let t28 = lda_u64(t27, live);
	let t29 = mul64(x2, x2);
	let t30 = add64(t28, t29);
	sta_u64(t27, live, t30);
}

/// `ukl_stc_window`.
#[inline(never)]
pub(super) unsafe fn i7ef8f07abe801c6f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], mut x2: [uint32x4_t; 16], x3: u32) {
	let mut x6: u64 = 0;
	let [mut x5, mut x7] = [[Z; 8]; 2];
	let mut x4 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = add64(x0, x1);
	let t1 = add64(x0, x1);
	let t2 = splat(7u32);
	let t3 = and_r(lo(t1), t2);
	let t4: [uint32x4_t; 8] = lo(t3);
	x4 = sub64(t0, cat_w(t4, [Z; 8]));
	let t5 = addrs_w(x4, live);
	let t6 = add64(x0, x1);
	let t7 = and_r(lo(t6), t2);
	let t8 = splat(8u32);
	x5 = mul_r(t7, t8);
	x6 = ia309bdc976f74080(l, lid0, live, x3);
	x2 = and_r(x2, splat64(x6));
	let t9 = ldj_u64(|j| (t5[j] as *const u8) as *const u8);
	let t10: [uint32x4_t; 8] = lo(x5);
	let t11 = shlv64(splat64(x6), t10);
	let t12 = mvn_r(t11);
	let t13 = and_r(t9, t12);
	let t14: [uint32x4_t; 8] = lo(x5);
	let t15 = shlv64(x2, t14);
	let t16 = orr_r(t13, t15);
	sta_u64(x4, live, t16);
	let t17 = [Z; 8];
	let t18 = cne_r(x5, t17);
	let t19 = splat(x3);
	let t20 = add_r(x5, t19);
	let t21 = splat(64u32);
	let t22 = cgt_r(t20, t21);
	let t23 = and_r(t18, t22);
	let t24 = and_r(live, t23);
	{
		x7 = sub_r(t21, x5);
		let t25 = add64(x4, splat64((1u64).wrapping_mul(8u64)));
		let t26: [usize; 32] = core::array::from_fn(|j| t5[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
		let t27 = ldj_u64(|j| (t26[j] as *const u8) as *const u8);
		let t28: [uint32x4_t; 8] = lo(x7);
		let t29 = shrv64(splat64(x6), t28);
		let t30 = mvn_r(t29);
		let t31 = and_r(t27, t30);
		let t32: [uint32x4_t; 8] = lo(x7);
		let t33 = shrv64(x2, t32);
		let t34 = orr_r(t31, t33);
		let t35 = add64(x4, splat64((1u64).wrapping_mul(8u64)));
		let t36: [usize; 32] = core::array::from_fn(|j| t5[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
		sta_u64(t35, t24, t34);
	}
}

/// `k0_walk`.
#[inline(never)]
pub(super) unsafe fn i7f23467379c44067(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x10 = [[0u8; 24]; 32];
	let mut x21 = [[0u8; 48]; 32];
	let mut x24 = [[0u8; 48]; 32];
	let mut x22: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x23, mut x25] = [[Z; 8]; 15];
	let [mut x4, mut x8, mut x14] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = add64(splat64(((x0b) as usize as u64)), t3);
	x4 = cat_w(lo(t4), hi(t4));
	let t5 = addrs_w(x4, live);
	let t6 = i93348e91ec15e7a7(l, lid0, live, x4, x2);
	let t7 = splat(21u32);
	let t8 = cne_r(t6, t7);
	let t9 = and_r(live, t8);
	if any(&t9) {
		let mut t10 = t9;
		loop {
			(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t10, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
			let t11 = splat(4u32);
			res = bsl_r(t10, t11, res);
			live = bic_r(live, t10);
			t10 = and_r(t10, live);
			if any(&t10) {
				let t12 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				t10 = and_r(t10, t12);
			}
			if !(any(&t10)) { break; }
		}
	}
	if any(&live) {
		let t13 = splat(4294967295u32);
		x5 = t13;
		let t14 = [Z; 8];
		x6 = t14;
		x7 = i5475825ebef91c59(l, lid0, live, x4, x2);
		let mut t15 = live;
		loop {
			// Lanes part: each its own rounds.
			let t16 = cne_r(x7, t13);
			t15 = and_r(t15, t16);
			if !(any(&t15)) { break; }
			let t17 = if965f251d04f4e67(l, lid0, t15, x4, x7);
			let t18 = splat(26u32);
			let t19 = ceq_r(t17, t18);
			let t20 = and_r(t15, t19);
			{
				let t21 = ceq_r(x6, t14);
				let mut t22 = [Z; 8];
				let t23 = and_r(t20, t21);
				let t24 = bic_r(t20, t21);
				{
					t22 = bsl_r(t23, x7, t22);
				}
				{
					t22 = bsl_r(t24, x5, t22);
				}
				x5 = bsl_r(t20, t22, x5);
				let t25 = x6;
				x6 = sub_r(x6, t20);
			}
			let t26 = and_r(t15, live);
			x7 = i3d52022d1a64dcbf(l, lid0, t26, x4, x2, x7);
		}
		let t27 = splat(1u32);
		let t28 = cne_r(x6, t27);
		let t29 = and_r(live, t28);
		if any(&t29) {
			let mut t30 = t29;
			loop {
				(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t30, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t31 = splat(5u32);
				res = bsl_r(t30, t31, res);
				live = bic_r(live, t30);
				t30 = and_r(t30, live);
				if any(&t30) {
					let t32 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
					t30 = and_r(t30, t32);
				}
				if !(any(&t30)) { break; }
			}
		}
		if any(&live) {
			let t33 = i76c547392e2e63f0(l, lid0, live, x4, x5, 29u32);
			let t34 = cne_r(t33, t13);
			let t35 = and_r(live, t34);
			if any(&t35) {
				let mut t36 = t35;
				loop {
					(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t36, x5, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
					let t37 = splat(6u32);
					res = bsl_r(t36, t37, res);
					live = bic_r(live, t36);
					t36 = and_r(t36, live);
					if any(&t36) {
						let t38 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
						t36 = and_r(t36, t38);
					}
					if !(any(&t36)) { break; }
				}
			}
			if any(&live) {
				let t39 = i76c547392e2e63f0(l, lid0, live, x4, x2, 28u32);
				let t40 = cne_r(t39, t13);
				let t41 = and_r(live, t40);
				if any(&t41) {
					let mut t42 = t41;
					loop {
						(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t42, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t43 = splat(7u32);
						res = bsl_r(t42, t43, res);
						live = bic_r(live, t42);
						t42 = and_r(t42, live);
						if any(&t42) {
							let t44 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
							t42 = and_r(t42, t44);
						}
						if !(any(&t42)) { break; }
					}
				}
				if any(&live) {
					let mut t45 = live;
					loop {
						x9 = i5c84745ac56dd044(l, lid0, t45, x0b, x0i, x5, &mut x8, &mut (*x3));
						let t46 = cne_r(x9, t13);
						let t47 = and_r(t45, t46);
						{
							res = bsl_r(t47, x9, res);
							live = bic_r(live, t47);
						}
						t45 = and_r(t45, live);
						if any(&t45) {
							let t48 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
							t45 = and_r(t45, t48);
						}
						if !(any(&t45)) { break; }
					}
					if any(&live) {
						loop {
							let t49 = words8(live);
							for j in 0..32 { if t49[j] != 0 { core::ptr::write_bytes(((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
							let t50 = ix_on(live, t0);
							let t51 = ld_u64((x0b).wrapping_add((168u64) as usize) as *const u8, t50, 200);
							let t52 = iota(0u32);
							let t53 = words8(t52);
							stj_u64(live, t51, |j| ((x10.as_mut_ptr() as *const u8) as *mut u8).add(t53[j] as usize * 24));
							let t54 = cat_w(lo(x2), [Z; 8]);
							let t55 = words8(t52);
							stj_u64(live, t54, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t55[j] as usize * 24));
							let t56 = words8(t52);
							stj_u64(live, x8, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t56[j] as usize * 24));
							let t57: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t52[r], vdupq_n_u32(24)));
							let t58: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t52[r], vdupq_n_u32(24)));
							let t59 = cat_w(lo(t57), lo(t58));
							let t60 = add64(splat64((((x10.as_mut_ptr() as *const u8)) as usize as u64)), t59);
							let t61 = cat_w(lo(t60), hi(t60));
							ib4accc27c4548351(l, lid0, live, x1b, x1i, 0u32, t61);
							if !(((0i32) != 0)) { break; }
						}
						x11 = i76c547392e2e63f0(l, lid0, live, x4, x5, 30u32);
						let t62 = cne_r(x11, t13);
						let t63 = and_r(live, t62);
						if any(&t63) {
							let mut t64 = t63;
							loop {
								let t65 = splat64(((((-1i32) as i64)) as u64));
								x12 = ia723c6160b82215d(l, lid0, t64, x0b, x0i, x1b, x1i, x2, t65, x11, &mut (*x3));
								let t66 = cne_r(x12, t13);
								let t67 = and_r(t64, t66);
								{
									res = bsl_r(t67, x12, res);
									live = bic_r(live, t67);
								}
								t64 = and_r(t64, live);
								if any(&t64) {
									let t68 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
									t64 = and_r(t64, t68);
								}
								if !(any(&t64)) { break; }
							}
						}
						if any(&live) {
							x13 = i76c547392e2e63f0(l, lid0, live, x4, x2, 27u32);
							let t69 = ceq_r(x13, t13);
							let t70 = and_r(live, t69);
							{
								res = bsl_r(t70, t13, res);
								live = bic_r(live, t70);
							}
							if any(&live) {
								let t71 = i93348e91ec15e7a7(l, lid0, live, x4, x13);
								let t72 = splat(23u32);
								let t73 = cne_r(t71, t72);
								let t74 = and_r(live, t73);
								if any(&t74) {
									let mut t75 = t74;
									loop {
										(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t75, x13, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
										let t76 = splat(8u32);
										res = bsl_r(t75, t76, res);
										live = bic_r(live, t75);
										t75 = and_r(t75, live);
										if any(&t75) {
											let t77 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
											t75 = and_r(t75, t77);
										}
										if !(any(&t75)) { break; }
									}
								}
								if any(&live) {
									x14 = splat64(((0i64) as u64));
									x15 = i5475825ebef91c59(l, lid0, live, x4, x13);
									let mut t78 = live;
									loop {
										// Lanes part: each its own rounds.
										let t79 = cne_r(x15, t13);
										t78 = and_r(t78, t79);
										if !(any(&t78)) { break; }
										let mut t80 = [Z; 8];
										let t81 = i49649507f09e4211(l, lid0, t78, x4, x15);
										let t82 = mvn_r(t81);
										let t83 = and_r(t78, t82);
										if any(&t83) {
											t80 = orr_r(t80, t83);
										}
										let t84: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t78[r], live[r]), t80[r]));
										if any(&t84) {
											x16 = i93348e91ec15e7a7(l, lid0, t84, x4, x15);
											let t85 = splat(25u32);
											let t86 = ceq_r(x16, t85);
											let t87 = and_r(t84, t86);
											if any(&t87) {
												let mut t88 = t87;
												loop {
													let t89 = ix_on(t88, t0);
													let t90 = ld_u64((x0b).wrapping_add((176u64) as usize) as *const u8, t89, 200);
													x17 = iea4f9ea94bcd560a(l, lid0, t88, x0b, x0i, x1b, x1i, x2, x14, t90, x15, &mut (*x3));
													let t91 = cne_r(x17, t13);
													let t92 = and_r(t88, t91);
													{
														res = bsl_r(t92, x17, res);
														live = bic_r(live, t92);
													}
													t88 = and_r(t88, live);
													if any(&t88) {
														let t93 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
														t88 = and_r(t88, t93);
													}
													if !(any(&t88)) { break; }
												}
											}
											let t94 = bic_r(t84, t86);
											if any(&t94) {
												let t95 = splat(26u32);
												let t96 = ceq_r(x16, t95);
												let t97 = and_r(t94, t96);
												if any(&t97) {
													x18 = i76c547392e2e63f0(l, lid0, t97, x4, x15, 33u32);
													let t98 = ceq_r(x18, t13);
													let t99 = and_r(t97, t98);
													if any(&t99) {
														let mut t100 = t99;
														loop {
															(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t100, x15, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
															let t101 = splat(9u32);
															res = bsl_r(t100, t101, res);
															live = bic_r(live, t100);
															t100 = and_r(t100, live);
															if any(&t100) {
																let t102 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																t100 = and_r(t100, t102);
															}
															if !(any(&t100)) { break; }
														}
													}
													let t103: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t97[r], live[r]), t80[r]));
													if any(&t103) {
														let t104 = i93348e91ec15e7a7(l, lid0, t103, x4, x18);
														let t105 = cne_r(t104, t85);
														let t106 = and_r(t103, t105);
														if any(&t106) {
															let mut t107 = t106;
															loop {
																(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t107, x18, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
																let t108 = splat(10u32);
																res = bsl_r(t107, t108, res);
																live = bic_r(live, t107);
																t107 = and_r(t107, live);
																if any(&t107) {
																	let t109 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																	t107 = and_r(t107, t109);
																}
																if !(any(&t107)) { break; }
															}
														}
														let t110: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t103[r], live[r]), t80[r]));
														if any(&t110) {
															let mut t111 = t110;
															loop {
																let t112 = ix_on(t111, t0);
																let t113 = ld_u64((x0b).wrapping_add((184u64) as usize) as *const u8, t112, 200);
																x19 = iea4f9ea94bcd560a(l, lid0, t111, x0b, x0i, x1b, x1i, x2, x14, t113, x18, &mut (*x3));
																let t114 = cne_r(x19, t13);
																let t115 = and_r(t111, t114);
																{
																	res = bsl_r(t115, x19, res);
																	live = bic_r(live, t115);
																}
																t111 = and_r(t111, live);
																if any(&t111) {
																	let t116 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																	t111 = and_r(t111, t116);
																}
																if !(any(&t111)) { break; }
															}
														}
													}
												}
												let t117 = bic_r(t94, t96);
												if any(&t117) {
													let t118 = splat(27u32);
													let t119 = ceq_r(x16, t118);
													let t120 = and_r(t117, t119);
													if any(&t120) {
														x20 = i76c547392e2e63f0(l, lid0, t120, x4, x15, 35u32);
														let t121 = ceq_r(x20, t13);
														let t122 = and_r(t120, t121);
														if any(&t122) {
															let mut t123 = t122;
															loop {
																(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t123, x15, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
																let t124 = splat(11u32);
																res = bsl_r(t123, t124, res);
																live = bic_r(live, t123);
																t123 = and_r(t123, live);
																if any(&t123) {
																	let t125 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																	t123 = and_r(t123, t125);
																}
																if !(any(&t123)) { break; }
															}
														}
														let t126: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t120[r], live[r]), t80[r]));
														if any(&t126) {
															loop {
																let t127 = words8(t126);
																for j in 0..32 { if t127[j] != 0 { core::ptr::write_bytes(((x21.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
																let t128 = ix_on(t126, t0);
																let t129 = ld_u64((x0b).wrapping_add((168u64) as usize) as *const u8, t128, 200);
																let t130 = iota(0u32);
																let t131 = words8(t130);
																stj_u64(t126, t129, |j| ((x21.as_mut_ptr() as *const u8) as *mut u8).add(t131[j] as usize * 48));
																let t132 = cat_w(lo(x2), [Z; 8]);
																let t133 = words8(t130);
																stj_u64(t126, t132, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t133[j] as usize * 48));
																let t134 = words8(t130);
																stj_u64(t126, x14, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t134[j] as usize * 48));
																let t135 = splat64(((((-1i32) as i64)) as u64));
																let t136 = words8(t130);
																stj_u64(t126, t135, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t136[j] as usize * 48));
																let t137 = ix_on(t126, t0);
																let t138 = ld_u64((x0b).wrapping_add((192u64) as usize) as *const u8, t137, 200);
																let t139 = words8(t130);
																stj_u64(t126, t138, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t139[j] as usize * 48));
																let t140 = i039c6aea1a4f3fb1(l, lid0, t126, x0b, x0i, x20);
																let t141 = words8(t130);
																stj_u64(t126, t140, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t141[j] as usize * 48));
																let t142: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t130[r], vdupq_n_u32(48)));
																let t143: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t130[r], vdupq_n_u32(48)));
																let t144 = cat_w(lo(t142), lo(t143));
																let t145 = add64(splat64((((x21.as_mut_ptr() as *const u8)) as usize as u64)), t144);
																let t146 = cat_w(lo(t145), hi(t145));
																ib4accc27c4548351(l, lid0, t126, x1b, x1i, 1u32, t146);
																if !(((0i32) != 0)) { break; }
															}
															x22 = 0u32;
															let mut t147 = t126;
															loop {
																// Lanes part: each its own rounds.
																let t148 = splat(if ((x22) < (2u32)) { u32::MAX } else { 0 });
																t147 = and_r(t147, t148);
																if !(any(&t147)) { break; }
																let t149: u32;
																if ((x22) == (0u32)) {
																	t149 = 34u32;
																} else {
																	t149 = 36u32;
																}
																x23 = i76c547392e2e63f0(l, lid0, t147, x4, x15, t149);
																let t150 = ceq_r(x23, t13);
																let t151 = and_r(t147, t150);
																if any(&t151) {
																	let mut t152 = t151;
																	loop {
																		(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t152, x15, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
																		let t153 = splat(12u32);
																		res = bsl_r(t152, t153, res);
																		live = bic_r(live, t152);
																		t152 = and_r(t152, live);
																		if any(&t152) {
																			let t154 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																			t152 = and_r(t152, t154);
																		}
																		if !(any(&t152)) { break; }
																	}
																}
																let t155 = and_r(t147, live);
																if any(&t155) {
																	loop {
																		let t156 = words8(t155);
																		for j in 0..32 { if t156[j] != 0 { core::ptr::write_bytes(((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
																		let t157 = ix_on(t155, t0);
																		let t158 = ld_u64((x0b).wrapping_add((168u64) as usize) as *const u8, t157, 200);
																		let t159 = iota(0u32);
																		let t160 = words8(t159);
																		stj_u64(t155, t158, |j| ((x24.as_mut_ptr() as *const u8) as *mut u8).add(t160[j] as usize * 48));
																		let t161 = cat_w(lo(x2), [Z; 8]);
																		let t162 = words8(t159);
																		stj_u64(t155, t161, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t162[j] as usize * 48));
																		let t163 = words8(t159);
																		stj_u64(t155, x14, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t163[j] as usize * 48));
																		let t164 = splat64(((((-1i32) as i64)) as u64));
																		let t165 = words8(t159);
																		stj_u64(t155, t164, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t165[j] as usize * 48));
																		let t166 = splat64(((((x22) as i64)) as u64));
																		let t167 = words8(t159);
																		stj_u64(t155, t166, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t167[j] as usize * 48));
																		let t168 = cat_w(lo(x23), [Z; 8]);
																		let t169 = words8(t159);
																		stj_u64(t155, t168, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t169[j] as usize * 48));
																		let t170: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t159[r], vdupq_n_u32(48)));
																		let t171: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t159[r], vdupq_n_u32(48)));
																		let t172 = cat_w(lo(t170), lo(t171));
																		let t173 = add64(splat64((((x24.as_mut_ptr() as *const u8)) as usize as u64)), t172);
																		let t174 = cat_w(lo(t173), hi(t173));
																		ib4accc27c4548351(l, lid0, t155, x1b, x1i, 2u32, t174);
																		if !(((0i32) != 0)) { break; }
																	}
																	let mut t175 = t155;
																	loop {
																		x25 = i447ca9777f6865c8(l, lid0, t175, x0b, x0i, x1b, x1i, x23, &mut (*x3));
																		let t176 = cne_r(x25, t13);
																		let t177 = and_r(t175, t176);
																		{
																			res = bsl_r(t177, x25, res);
																			live = bic_r(live, t177);
																		}
																		t175 = and_r(t175, live);
																		if any(&t175) {
																			let t178 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																			t175 = and_r(t175, t178);
																		}
																		if !(any(&t175)) { break; }
																	}
																}
																let t179 = and_r(t147, live);
																let t180 = x22;
																x22 = (x22).wrapping_add(1u32);
																t147 = and_r(t147, live);
															}
														}
													}
													let t181 = bic_r(t117, t119);
													if any(&t181) {
														let mut t182 = t181;
														loop {
															(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t182, x15, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
															let t183 = splat(13u32);
															res = bsl_r(t182, t183, res);
															live = bic_r(live, t182);
															t182 = and_r(t182, live);
															if any(&t182) {
																let t184 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																t182 = and_r(t182, t184);
															}
															if !(any(&t182)) { break; }
														}
													}
												}
											}
											let t185: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t84[r], live[r]), t80[r]));
											if any(&t185) {
												let t186 = add64(x14, splat64(((1i64) as u64)));
												let t187 = x14;
												x14 = bsl_w(t185, t186, x14);
											}
										}
										let t188 = and_r(t78, live);
										let t189 = i3d52022d1a64dcbf(l, lid0, t188, x4, x13, x15);
										x15 = bsl_r(t188, t189, x15);
										t78 = and_r(t78, live);
									}
									if any(&live) {
										res = bsl_r(live, t13, res);
										live = bic_r(live, live);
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

/// `ukl_sg_sum`.
#[inline(always)]
pub(super) unsafe fn i7f3e4ad474d4cc81(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = ifc735fa258c087d0(l, lid0, live, x0);
	return res;
}

/// `sk_labelled`.
#[inline(always)]
pub(super) unsafe fn i7f54ce1435ba8d27(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = ge64s(x0, splat64(((0i64) as u64)));
	let t1 = lt64(x0, splat64(4294967296u64));
	res = and_r(t0, t1);
	return res;
}

/// `ukl_atomic_add`.
#[inline(never)]
pub(super) unsafe fn i80271ceade114d9a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = words16(x0);
	let t1 = words8(x1);
	let mut t2 = [0u32; 32];
	let t3 = words8(live);
	for j in 0..32 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr(((((t0[32 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32)).fetch_add((t1[j] as u32), Relaxed) as u32; } }
	res = [vld1q_u32(t2.as_ptr().add(0)), vld1q_u32(t2.as_ptr().add(4)), vld1q_u32(t2.as_ptr().add(8)), vld1q_u32(t2.as_ptr().add(12)), vld1q_u32(t2.as_ptr().add(16)), vld1q_u32(t2.as_ptr().add(20)), vld1q_u32(t2.as_ptr().add(24)), vld1q_u32(t2.as_ptr().add(28))];
	return res;
}

/// `cache_col`.
#[inline(never)]
pub(super) unsafe fn i8150f7a37d234bd7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 8] = lo(x1);
	let t1 = add64(x0, cat_w(t0, [Z; 8]));
	let t2 = add64(t1, splat64(8u64));
	let t3 = add64(t2, splat64((((2u32).wrapping_mul(x2)) as u64)));
	res = lda_u16(t3, live);
	return res;
}

/// `sk_hash`.
#[inline(always)]
pub(super) unsafe fn i819cc91ca6ba0719(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = i49512e7e16c42d4f(l, lid0, live, ((0u64) as u64 as usize as *const u8), 0u64, x0);
	return res;
}

/// `one_chunk`.
#[inline(never)]
pub(super) unsafe fn i826d5347f511e7c5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t0 = splat(1u32);
		let t1 = cgt_r(x0, t0);
		let mut t2 = [Z; 8];
		let t3 = and_r(live, t1);
		let t4 = bic_r(live, t1);
		{
			t2 = bsl_r(t3, x0, t2);
		}
		{
			t2 = bsl_r(t4, t0, t2);
		}
		let t5 = splat((1u32).wrapping_shl((x1) as u32));
		let t6 = clt_r(t5, t2);
		let t7 = and_r(t6, live);
		if !(any(&t7)) { break; }
		let t8 = x1;
		x1 = (x1).wrapping_add(1u32);
	}
	let t9: u32;
	if (((x1).wrapping_add(2u32)) > (4u32)) {
		t9 = (x1).wrapping_add(2u32);
	} else {
		t9 = 4u32;
	}
	res = t9;
	return res;
}

/// `runs_diff`.
#[inline(never)]
pub(super) unsafe fn i8354c0011105e940(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = add64(x0, splat64(600u64));
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3 = mul_r(t2, x1);
	let t4: [uint32x4_t; 8] = lo(t3);
	let t5 = add64(t1, cat_w(t4, [Z; 8]));
	let t6 = add64(x0, t5);
	sta_u32(t6, live, x2);
}

/// `ukl_popcount64`.
#[inline(always)]
pub(super) unsafe fn i83e4c1146d101f9d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	res = core::array::from_fn(|r| vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[(r + 8)]))))));
	return res;
}


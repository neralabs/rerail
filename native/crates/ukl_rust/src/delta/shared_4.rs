//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `k0_pass_keep_inner`.
pub(super) unsafe fn i3797d1be3655f4cb(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x13: u32 = 0;
	let mut x15: u32 = 0;
	let mut x20: u32 = 0;
	let mut x23: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let [mut x7, mut x9, mut x14, mut x17, mut x18, mut x19, mut x21, mut x22, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29] = [Z2; 14];
	let [mut x10, mut x11, mut x12, mut x16] = [Z4; 4];
	let mut live = splat_n(u32::MAX);
	let t0 = Z2;
	x7 = t0;
	let t1 = gid0 >> 5;
	x8 = i1b2fe8e3d5842aa6(l, lid0, arg5, x3, t1, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t2 = splat_n(32u32);
	let t3 = x7 * t2;
	let t4 = iota_n(gid0);
	x9 = t4 - t3;
	let t5 = splat_n((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t6 = cge_r(x9, t5);
	let t7 = !t6;
	let mut t8: R<2> = t6;
	if any_n(&t7) {
		let t9 = i5fa2641f06b4ba65(l, lid0, t7, arg5);
		let t10 = splat_n(if t9 { u32::MAX } else { 0 });
		t8 = bsl_r(t7, t10, t8);
	}
	{
		live = live & !t8;
	}
	if any_n(&live) {
		let t11 = splat64_n(arg0 as usize as u64);
		let t12 = splat_n((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x10 = ifa34a76351e5b729(l, lid0, live, t11, t12);
		let t13 = addrs_w_n(x10, live);
		let t14 = x10 + splat64_n(320u64);
		let t15: [usize; 8] = core::array::from_fn(|j| t13[j].wrapping_add(320u64 as u64 as usize));
		let t16 = ldj_u64_n(|j| (t15[j] as *const u8) as *const u8);
		let t17 = ne64_n(t16, splat64_n(18446744073709551615u64));
		let t18 = live & t17;
		{
			live = live & !t18;
		}
		if any_n(&live) {
			let t19 = splat64_n(arg0 as usize as u64);
			let t20 = splat_n((arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x11 = ifa34a76351e5b729(l, lid0, live, t19, t20);
			let t21 = addrs_w_n(x11, live);
			let t22 = splat64_n(arg0 as usize as u64);
			let t23 = splat_n((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x12 = ifa34a76351e5b729(l, lid0, live, t22, t23);
			let t24 = addrs_w_n(x12, live);
			x13 = 0u32;
			let mut t25 = live;
			loop {
				let t26 = i58a9b749c6cb6af4(l, lid0, t25, x12);
				let t27 = splat_n(x13);
				let t28 = clt_r(t27, t26);
				t25 = t25 & t28;
				if !any_n(&t25) { break; }
				let mut t29 = Z2;
				let t30 = splat_n(x13);
				let t31 = i3d52d7b9f6db0196(l, lid0, t25, x12, t30);
				let t32: R<2> = lo_n(t31);
				x14 = iedd869edb8aa8edb(l, lid0, t25, x11, t32);
				let t33 = splat_n(4294967295u32);
				let t34 = ceq_r(x14, t33);
				let t35 = t25 & t34;
				if any_n(&t35) {
					t29 = t29 | t35;
				}
				let t36: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t25[r], live[r]), t29[r])));
				if any_n(&t36) {
					let t37: R<2> = lo_n(x14);
					let t38 = x11 + cat_w_n(t37, Z2);
					sta_u32_n(t38, t36, t33);
					let t39 = x11 + splat64_n(376u64);
					let t40: [usize; 8] = core::array::from_fn(|j| t21[j].wrapping_add(376u64 as u64 as usize));
					let t41 = ldj_u64_n(|j| (t40[j] as *const u8) as *const u8);
					let t42: R<2> = lo_n(t41);
					let t43 = splat_n(8u32);
					let t44 = x14 + t43;
					let t45: R<2> = lo_n(t44);
					let t46 = x11 + cat_w_n(t45, Z2);
					sta_u32_n(t46, t36, t42);
					let t47 = x11 + splat64_n(376u64);
					let t48: [usize; 8] = core::array::from_fn(|j| t21[j].wrapping_add(376u64 as u64 as usize));
					let t49 = cat_w_n(lo_n(x14), Z2);
					sta_u64_n(t47, t36, t49);
				}
				let t50 = t25 & live;
				let t51 = x13;
				x13 = x13.wrapping_add(1u32);
			}
			x15 = 0u32;
			let mut t52 = live;
			loop {
				let t53 = splat_n(if x15 < 8u32 { u32::MAX } else { 0 });
				t52 = t52 & t53;
				if !any_n(&t52) { break; }
				let t54 = x10 + splat64_n(352u32.wrapping_add(4u32.wrapping_mul(x15)) as u64);
				let t55: [usize; 8] = core::array::from_fn(|j| t13[j].wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x15)) as u64) as u64 as usize));
				let t56 = ldj_u32_n(|j| (t55[j] as *const u8) as *const u8);
				let t57 = splat_n(4294967295u32);
				let t58 = ceq_r(t56, t57);
				let t59 = t52 & t58;
				{
					live = live & !t59;
				}
				let t60 = t52 & live;
				let t61 = x15;
				x15 = x15.wrapping_add(1u32);
				t52 = t52 & live;
			}
			if any_n(&live) {
				x16 = ia9b7177a178b9517(l, lid0, live, arg0, arg2);
				let t62 = addrs_w_n(x16, live);
				x17 = ie2bfa20544aba04b(l, lid0, live, x16);
				x18 = ibda8ed340e892aac(l, lid0, live, x10, x17);
				x19 = t0;
				x20 = 0u32;
				let mut t63 = live;
				loop {
					let t64 = splat_n(x20);
					let t65 = clt_r(t64, x17);
					t63 = t63 & t65;
					if !any_n(&t63) { break; }
					let t66 = x10 + splat64_n(400u32.wrapping_add(4u32.wrapping_mul(x20)) as u64);
					let t67: [usize; 8] = core::array::from_fn(|j| t13[j].wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x20)) as u64) as u64 as usize));
					x21 = ldj_u32_n(|j| (t67[j] as *const u8) as *const u8);
					let t68 = splat_n(x20);
					let t69 = id27f7cc91fe2d4b8(l, lid0, t63, x16, t68);
					x22 = lo_n(t69);
					x23 = 64u32;
					x24 = iedd869edb8aa8edb(l, lid0, t63, x11, x22);
					let t70 = x11 + splat64_n(376u64);
					let t71: [usize; 8] = core::array::from_fn(|j| t21[j].wrapping_add(376u64 as u64 as usize));
					let t72 = ldj_u64_n(|j| (t71[j] as *const u8) as *const u8);
					x25 = lo_n(t72);
					let t73 = splat_n(4294967295u32);
					let t74 = cne_r(x24, t73);
					let t75 = splat_n(24u32);
					let t76 = x24 + t75;
					let t77: R<2> = lo_n(t76);
					let t78 = x11 + cat_w_n(t77, Z2);
					let t79 = addrs_w_n(t78, t63);
					let t80 = ldj_u32_n(|j| (t79[j] as *const u8) as *const u8);
					let t81 = splat_n(8u32);
					let t82 = cne_r(t80, t81);
					let t83 = t74 & t82;
					let t84 = t63 & t83;
					{
						x24 = bsl_r(t84, t73, x24);
					}
					let t85 = ceq_r(x24, t73);
					let t86 = cne_r(x25, t0);
					let t87 = t85 & t86;
					let t88 = x25 + t75;
					let t89: R<2> = lo_n(t88);
					let t90 = x11 + cat_w_n(t89, Z2);
					let t91 = addrs_w_n(t90, t63);
					let t92 = ldj_u32_n(|j| (t91[j] as *const u8) as *const u8);
					let t93 = ceq_r(t92, t81);
					let t94 = t87 & t93;
					let mut t95 = Z2;
					let t96 = t63 & t94;
					let t97 = t63 & !t94;
					{
						t95 = bsl_r(t96, x25, t95);
					}
					{
						t95 = bsl_r(t97, t73, t95);
					}
					x26 = t95;
					let t98 = cne_r(x24, t73);
					let mut t99 = Z2;
					let t100 = t63 & t98;
					let t101 = t63 & !t98;
					{
						t99 = bsl_r(t100, t0, t99);
					}
					if any_n(&t101) {
						let t102 = i9e268f55539027ac(l, lid0, t101, x11);
						let t103 = cne_r(x26, t73);
						let mut t104 = Z2;
						let t105 = t101 & t103;
						let t106 = t101 & !t103;
						{
							t104 = bsl_r(t105, t0, t104);
						}
						{
							let t107 = splat_n(x23);
							t104 = bsl_r(t106, t107, t104);
						}
						let t108 = t102 + t104;
						t99 = bsl_r(t101, t108, t99);
					}
					x27 = t99;
					let t109 = cgt_r(x27, t0);
					let t110 = t63 & t109;
					let mut t111: R<2> = t109;
					if any_n(&t110) {
						let t112 = x11 + splat64_n(352u64);
						let t113: [usize; 8] = core::array::from_fn(|j| t21[j].wrapping_add(352u64 as u64 as usize));
						let t114 = ldj_u64_n(|j| (t113[j] as *const u8) as *const u8);
						let t115: R<2> = lo_n(t114);
						let t116 = splat_n(384u32);
						let t117 = t116 + t115;
						let t118 = t117 + x27;
						let t119 = cat_w_n(lo_n(t118), Z2);
						let t120 = i94690c4697a53d62(l, lid0, t110, arg5, 12u32, t119);
						let t121 = !t120;
						t111 = bsl_r(t110, t121, t111);
					}
					let t122 = t63 & t111;
					{
						live = live & !t122;
					}
					let t123 = t63 & live;
					if any_n(&t123) {
						let t124 = ceq_r(x24, t73);
						let t125 = t123 & t124;
						{
							ic90e6685b1c9da39(l, lid0, t125, x11);
						}
						let t126 = cne_r(x26, t73);
						let t127 = t123 & t126;
						{
							let t128 = x26 + t81;
							let t129: R<2> = lo_n(t128);
							let t130 = x11 + cat_w_n(t129, Z2);
							let t131 = addrs_w_n(t130, t127);
							let t132 = ldj_u32_n(|j| (t131[j] as *const u8) as *const u8);
							let t133 = x11 + splat64_n(376u64);
							let t134: [usize; 8] = core::array::from_fn(|j| t21[j].wrapping_add(376u64 as u64 as usize));
							let t135 = cat_w_n(lo_n(t132), Z2);
							sta_u64_n(t133, t127, t135);
						}
						let t136 = ceq_r(x24, t73);
						let t137 = ceq_r(x26, t73);
						x28 = t136 & t137;
						let t138 = cne_r(x24, t73);
						let mut t139 = Z2;
						let t140 = t123 & t138;
						let t141 = t123 & !t138;
						{
							t139 = bsl_r(t140, x24, t139);
						}
						{
							let t142 = cne_r(x26, t73);
							let mut t143 = Z2;
							let t144 = t141 & t142;
							let t145 = t141 & !t142;
							{
								t143 = bsl_r(t144, x26, t143);
							}
							{
								let t146 = x11 + splat64_n(352u64);
								let t147: [usize; 8] = core::array::from_fn(|j| t21[j].wrapping_add(352u64 as u64 as usize));
								let t148 = ldj_u64_n(|j| (t147[j] as *const u8) as *const u8);
								let t149: R<2> = lo_n(t148);
								let t150 = splat_n(384u32);
								let t151 = t150 + t149;
								t143 = bsl_r(t145, t151, t143);
							}
							t139 = bsl_r(t141, t143, t139);
						}
						x29 = t139;
						let t152 = splat_n(4u32);
						let t153 = x29 + t152;
						let t154: R<2> = lo_n(t153);
						let t155 = x11 + cat_w_n(t154, Z2);
						sta_u32_n(t155, t123, t0);
						x30 = 0u32;
						loop {
							if !(x30 < 4u32) { break; }
							let t156: R<2> = lo_n(x29);
							let t157 = x11 + cat_w_n(t156, Z2);
							let t158 = t157 + splat64_n(8u64);
							let t159 = t158 + splat64_n(2u32.wrapping_mul(x30) as u64);
							let t160 = splat_n(0u16 as u32);
							sta_u16_n(t159, t123, t160);
							let t161 = x30;
							x30 = x30.wrapping_add(1u32);
						}
						let t162 = x29 + t75;
						let t163: R<2> = lo_n(t162);
						let t164 = x11 + cat_w_n(t163, Z2);
						sta_u32_n(t164, t123, t81);
						let t165 = splat_n(28u32);
						let t166 = x29 + t165;
						let t167: R<2> = lo_n(t166);
						let t168 = x11 + cat_w_n(t167, Z2);
						sta_u32_n(t168, t123, t0);
						x31 = 0u32;
						loop {
							if !(x31 < 8u32) { break; }
							let t169 = x19 + x21;
							let t170 = i8b69b5c4edb21ca1(l, lid0, t123, x10, x17, x18, t169, x31);
							let t171 = i8b69b5c4edb21ca1(l, lid0, t123, x10, x17, x18, x19, x31);
							let t172 = t170 - t171;
							let t173 = x29 + t2;
							let t174 = splat_n(4u32.wrapping_mul(x31));
							let t175 = t173 + t174;
							let t176: R<2> = lo_n(t175);
							let t177 = x11 + cat_w_n(t176, Z2);
							sta_u32_n(t177, t123, t172);
							let t178 = x31;
							x31 = x31.wrapping_add(1u32);
						}
						let t179: R<2> = lo_n(x29);
						let t180 = x11 + cat_w_n(t179, Z2);
						sta_u32_n(t180, t123, x22);
						let t181 = t123 & x28;
						{
							let t182 = splat_n(x23);
							let t183 = x29 + t182;
							let t184 = splat_n(384u32);
							let t185 = t183 - t184;
							let t186 = x11 + splat64_n(352u64);
							let t187: [usize; 8] = core::array::from_fn(|j| t21[j].wrapping_add(352u64 as u64 as usize));
							let t188 = cat_w_n(lo_n(t185), Z2);
							sta_u64_n(t186, t181, t188);
						}
						let t189 = ceq_r(x24, t73);
						let t190 = t123 & t189;
						{
							i80d8b1bcbe3525f0(l, lid0, t190, x11, x29);
						}
						x19 = x19 + x21;
					}
					let t191 = t63 & live;
					let t192 = x20;
					x20 = x20.wrapping_add(1u32);
					t63 = t63 & live;
				}
			}
		}
	}
}

/// `parts_seal`.
pub(super) unsafe fn i37bd73fb32ab1aa1(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<8> {
	let mut x2: u32 = 0;
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x5 = Z8;
	let mut x3 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x2 = 1u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x2);
		let t2 = clt_r(t1, x1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = x0 + splat64(336u32.wrapping_add(8u32.wrapping_mul(x2)) as u64);
		x3 = lda_u64(t3, t0);
		x4 = x2;
		loop {
			let mut t4 = splat(if x4 > 0u32 { u32::MAX } else { 0 });
			if (((x4) > (0u32))) {
				let t5 = x0 + splat64(336u32.wrapping_add(8u32.wrapping_mul(x4.wrapping_sub(1u32))) as u64);
				let t6 = lda_u64(t5, t0);
				t4 = lt64s(x3, t6);
			}
			let t7 = t4 & t0;
			if !any(&t7) { break; }
			let t8 = x0 + splat64(336u32.wrapping_add(8u32.wrapping_mul(x4.wrapping_sub(1u32))) as u64);
			let t9 = lda_u64(t8, t0);
			let t10 = x0 + splat64(336u32.wrapping_add(8u32.wrapping_mul(x4)) as u64);
			sta_u64(t10, t0, t9);
			let t11 = x4;
			x4 = x4.wrapping_sub(1u32);
		}
		let t12 = x0 + splat64(336u32.wrapping_add(8u32.wrapping_mul(x4)) as u64);
		sta_u64(t12, t0, x3);
		let t13 = t0 & live;
		let t14 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	let t15 = Z8;
	x5 = t15;
	x6 = 0u32;
	let mut t16 = live;
	loop {
		let t17 = splat(x6);
		let t18 = clt_r(t17, x1);
		t16 = t16 & t18;
		if !any(&t16) { break; }
		let t19 = ceq_r(x5, t15);
		let t20 = x0 + splat64(336u32.wrapping_add(8u32.wrapping_mul(x6)) as u64);
		let t21 = lda_u64(t20, t16);
		let t22 = splat(1u32);
		let t23 = x5 - t22;
		let t24 = splat(8u32);
		let t25 = t24 * t23;
		let t26 = splat(336u32);
		let t27 = t26 + t25;
		let t28: R<8> = lo(t27);
		let t29 = x0 + cat_w(t28, Z8);
		let t30 = lda_u64(t29, t16);
		let t31 = ne64(t21, t30);
		let t32 = t19 | t31;
		let t33 = t32 & t16;
		if any(&t33) {
			let t34 = x0 + splat64(336u32.wrapping_add(8u32.wrapping_mul(x6)) as u64);
			let t35 = lda_u64(t34, t16);
			let t36 = x5;
			x5 = x5 - t16;
			let t37 = t24 * t36;
			let t38 = t26 + t37;
			let t39: R<8> = lo(t38);
			let t40 = x0 + cat_w(t39, Z8);
			sta_u64(t40, t16, t35);
		}
		let t41 = t16 & live;
		let t42 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t43 = splat(8u32);
	let t44 = t43 * x5;
	let t45 = splat(16u32);
	let t46 = t45 + t44;
	let t47 = x0 + splat64(320u64);
	let t48 = cat_w(lo(t46), Z8);
	sta_u64(t47, live, t48);
	let t49 = x0 + splat64(328u64);
	let t50 = cat_w(lo(x5), Z8);
	sta_u64(t49, live, t50);
	res = x5;
	return res;
}

/// `phase_place`.
pub(super) unsafe fn i38662cfbacf5580e(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<16>, x3: R<8>, x4: u32, x5: u32, arg8: *const u8) {
	let mut x9: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x7, mut x8, mut x10, mut x11, mut x14, mut x15, mut x16, mut x18, mut x12_0, mut x13_0, mut x12_4, mut x13_4] = [Z8; 12];
	let mut live = splat(u32::MAX);
	let t0 = iota(x1i);
	let t1 = ld_u64(x1b as *const u8, t0, 64);
	let t2 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t0, 64);
	let t3 = splat(4u32);
	let t4 = t3 * x3;
	let t5 = t2 + t4;
	let t6: R<8> = lo(t5);
	let t7 = t1 + cat_w(t6, Z8);
	x7 = lda_u32(t7, splat(u32::MAX));
	let t8 = ld_u64(x1b as *const u8, t0, 64);
	let t9 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t0, 64);
	let t10 = t3 * x3;
	let t11 = t9 + t10;
	let t12: R<8> = lo(t11);
	let t13 = t8 + cat_w(t12, Z8);
	x8 = lda_u32(t13, splat(u32::MAX));
	x9 = 0u32;
	loop {
		if !(x9 < 64u32) { break; }
		let t14 = splat(64u32);
		let t15 = x3 * t14;
		let t16 = splat(x9);
		let t17 = t15 + t16;
		let t18 = iota(x4);
		x10 = t17 + t18;
		let t19 = iota(x0i);
		let t20 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t19, 40);
		let t21 = clt_r(x10, t20);
		let t22 = iota(x4.wrapping_add(x9));
		let t23 = clt_r(t22, t14);
		let t24 = t23 & t21;
		let mut t25 = Z8;
		let t26 = !t24;
		if any(&t24) {
			let t27 = ix_on(t24, t0);
			let t28 = ld_u64(x1b as *const u8, t27, 64);
			let t29 = ix_on(t24, t0);
			let t30 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t29, 64);
			let t31 = t3 * x10;
			let t32 = t30 + t31;
			let t33: R<8> = lo(t32);
			let t34 = t28 + cat_w(t33, Z8);
			let t35 = lda_u32(t34, t24);
			t25 = bsl_r(t24, t35, t25);
		}
		{
			let t36 = splat(0i32 as u32);
			t25 = bsl_r(t26, t36, t25);
		}
		x11 = t25;
		let t37 = splat(0i32 as u32);
		let t38 = cne_r(x11, t37);
		let mut t39 = Z8;
		let t40 = !t38;
		{
			let t41 = splat(1u32);
			t39 = bsl_r(t38, t41, t39);
		}
		{
			let t42 = Z8;
			t39 = bsl_r(t40, t42, t39);
		}
		let t43 = i3ebf1609fc7aaec5(l, lid0, splat(u32::MAX), t39, x4, x5, arg8);
		let t44 = iota(0u32);
		x12_0 = ld_u32((t43.as_ptr() as *const u8) as *const u8, t44, 8);
		x12_4 = ld_u32((t43.as_ptr() as *const u8).wrapping_add(4) as *const u8, t44, 8);
		let t45: R<8> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x11[r]), vreinterpretq_s32_u32(t37[r]))));
		let mut t46 = Z8;
		let t47 = !t45;
		{
			let t48 = splat(1u32);
			t46 = bsl_r(t45, t48, t46);
		}
		{
			let t49 = Z8;
			t46 = bsl_r(t47, t49, t46);
		}
		let t50 = i3ebf1609fc7aaec5(l, lid0, splat(u32::MAX), t46, x4, x5, arg8);
		x13_0 = ld_u32((t50.as_ptr() as *const u8) as *const u8, t44, 8);
		x13_4 = ld_u32((t50.as_ptr() as *const u8).wrapping_add(4) as *const u8, t44, 8);
		let t51 = cne_r(x11, t37);
		if any(&t51) {
			x14 = x7 + x12_0;
			x15 = x8 + x13_0;
			let t52 = ix_on(t51, t0);
			let t53 = ld_u64(x1b as *const u8, t52, 64);
			let t54 = ix_on(t51, t0);
			let t55 = ld_u64(x1b as *const u8, t54, 64);
			let t56 = ix_on(t51, t0);
			let t57 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t56, 64);
			let t58 = ix_on(t51, t0);
			let t59 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t58, 64);
			let t60 = splat(12u32);
			let t61 = ifcdb611415f47ad9(l, lid0, t51, t55, t60, t57, t59);
			let t62 = t3 * x10;
			let t63 = t61 + t62;
			let t64: R<8> = lo(t63);
			let t65 = t53 + cat_w(t64, Z8);
			x16 = lda_u32(t65, t51);
			let t66 = ix_on(t51, t0);
			let t67 = ld_u64(x1b as *const u8, t66, 64);
			let t68 = ix_on(t51, t0);
			let t69 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t68, 64);
			let t70 = t3 * x14;
			let t71 = t69 + t70;
			let t72: R<8> = lo(t71);
			let t73 = t67 + cat_w(t72, Z8);
			sta_u32(t73, t51, x16);
			let t74: R<8> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x11[r]), vreinterpretq_s32_u32(t37[r]))));
			let mut t75 = Z8;
			let t76 = t51 & t74;
			let t77 = t51 & !t74;
			{
				let t78 = splat(1u32);
				t75 = bsl_r(t76, t78, t75);
			}
			{
				let t79 = splat(4294967295u32);
				t75 = bsl_r(t77, t79, t75);
			}
			let t80 = ix_on(t51, t0);
			let t81 = ld_u64(x1b as *const u8, t80, 64);
			let t82 = ix_on(t51, t0);
			let t83 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t82, 64);
			let t84 = t3 * x14;
			let t85 = t83 + t84;
			let t86: R<8> = lo(t85);
			let t87 = t81 + cat_w(t86, Z8);
			sta_u32(t87, t51, t75);
			let t88 = ix_on(t51, t0);
			let t89 = ld_u64(x1b as *const u8, t88, 64);
			let t90 = ix_on(t51, t0);
			let t91 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t90, 64);
			let t92 = t3 * x14;
			let t93 = t91 + t92;
			let t94: R<8> = lo(t93);
			let t95 = t89 + cat_w(t94, Z8);
			sta_u32(t95, t51, x15);
			let t96: R<8> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x11[r]), vreinterpretq_s32_u32(t37[r]))));
			let t97 = t51 & t96;
			if any(&t97) {
				x17 = 0u32;
				x18 = id3e580d9edf3d164(l, lid0, t97, x0b, x0i);
				let mut t98 = t97;
				loop {
					let t99 = splat(x17);
					let t100 = clt_r(t99, x18);
					t98 = t98 & t100;
					if !any(&t98) { break; }
					let t101 = i634b67ef59769b9f(l, lid0, t98, x2);
					let t102 = splat(x17);
					let t103 = i1dfec45e4bd6daf8(l, lid0, t98, x0b, x0i, x16, t102);
					let t104 = n32(t98, 0);
					if any_n(&t104) { i622b6e86802ea966(l, lid0, t104, n64(x2, 0), n32(t101, 0), n32(x15, 0), x17, n64(t103, 0)); }
					let t105 = n32(t98, 1);
					if any_n(&t105) { i622b6e86802ea966(l, lid0.wrapping_add(8u32), t105, n64(x2, 1), n32(t101, 1), n32(x15, 1), x17, n64(t103, 1)); }
					let t106 = n32(t98, 2);
					if any_n(&t106) { i622b6e86802ea966(l, lid0.wrapping_add(16u32), t106, n64(x2, 2), n32(t101, 2), n32(x15, 2), x17, n64(t103, 2)); }
					let t107 = n32(t98, 3);
					if any_n(&t107) { i622b6e86802ea966(l, lid0.wrapping_add(24u32), t107, n64(x2, 3), n32(t101, 3), n32(x15, 3), x17, n64(t103, 3)); }
					let t108 = t98 & live;
					let t109 = x17;
					x17 = x17.wrapping_add(1u32);
				}
			}
		}
		x7 = x7 + x12_4;
		x8 = x8 + x13_4;
		x9 = x9.wrapping_add(x5);
	}
}

/// `rr_text`.
pub(super) unsafe fn i386889471733000c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 24]; 8] {
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [Z2; 2];
	let mut x2_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any_n(&live) { return res; }
	x2_0 = splat64_n((0usize as *const u8) as usize as u64);
	let t0 = addrs_w_n(x2_0, live);
	let t1 = Z2;
	x2_8 = t1;
	x2_12 = t1;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	let t2 = addrs_w_n(x0, live);
	x2_0 = ldj_u64_n(|j| (t2[j] as *const u8) as *const u8);
	let t3 = addrs_w_n(x2_0, live);
	let t4 = x0 + splat64_n(8u64);
	let t5: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t6 = ldj_u64_n(|j| (t5[j] as *const u8) as *const u8);
	let t7 = x0 + splat64_n(32u64);
	let t8: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	x2_8 = i3b9fa9138b276598(l, lid0, live, t6, t7, x1);
	let t9 = x0 + splat64_n(8u64);
	let t10: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t11 = ldj_u64_n(|j| (t10[j] as *const u8) as *const u8);
	let t12 = x0 + splat64_n(32u64);
	let t13: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	x2_12 = i4bec2c9cc44957da(l, lid0, live, t11, t12, x1);
	x2_16 = 0i32 != 0;
	let mut t14 = [[0u8; 24]; 8];
	let t15 = words4(x2_0);
	let t16 = words2(x2_8);
	let t17 = words2(x2_12);
	for j in 0..8 { (t14[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8); (t14[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t16[j]); (t14[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t17[j]); (t14[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t14[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t14[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t14[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `consolidate_places_items_n`.
pub(super) unsafe fn i3869badf4e4e934a(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i44672e7a7c238691(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i14dcb7a8e787edf1(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = icbb0833934d4103a(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = i3a9ca5f6474f16e3(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = Z8;
	let t13 = live & t11;
	let t14 = live & !t11;
	{
		let t15 = Z8;
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16 = i52a33c8f4bf24118(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t17 = i4beaff460365082e(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t18 = ix_on(t14, t4);
		let t19 = ld_u32((t17.as_ptr() as *const u8) as *const u8, t18, 184);
		let t20 = if641a39680684fdd(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t21 = t19 * t20;
		let t22 = iec923a33b47f9a1a(l, lid0, t14, t16, t21);
		let t23 = i4beaff460365082e(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t24 = ix_on(t14, t4);
		let t25 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t24, 184);
		let t26 = i1defd55ba1c63eef(l, lid0, t14, t0.as_ptr() as *const u8, 0u32, x8);
		let t27 = ix_on(t14, t4);
		let t28 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t27, 200);
		let t29 = splat(1u32);
		let t30 = t28 + t29;
		let t31 = t25 * t30;
		let t32: R<8>;
		let t33 = bits(&t14);
		if t33.count_ones() <= 2 {
			let t34 = words8(t22);
			let t35 = words8(t31);
			let mut t36 = [0u32; 32];
			let mut t37 = t33;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = splat(t34[j]);
				let t39 = splat(t35[j]);
				let t40 = iec923a33b47f9a1a(l, lid0, splat(u32::MAX), t38, t39);
				t36[j] = vgetq_lane_u32::<0>(t40[0]);
			}
			t32 = regs8(t36);
		} else {
			t32 = iec923a33b47f9a1a(l, lid0, t14, t22, t31);
		}
		t12 = bsl_r(t14, t32, t12);
	}
	res = t12;
	return res;
}

/// `text_next`.
pub(super) unsafe fn i388042f0d523f79c(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>, x2: &mut R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u32_n(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 56);
	let t3 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t2);
	let t4 = live & t3;
	{
		let t5 = Z2;
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any_n(&live) {
		let t6 = ix_on_n(live, t0);
		let t7 = ld_u64_n(x0b as *const u8, t6, 56);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
		let t9 = splat_n(1u32);
		let t10 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t11: R<2> = lo_n(t8);
		let t12 = t7 + cat_w_n(t11, Z2);
		let t13 = addrs_w_n(t12, live);
		x3 = ldj_u8_n(|j| (t13[j] as *const u8) as *const u8);
		let t14 = ix_on_n(live, t0);
		let t15 = ld_u8_n(x0b.wrapping_add(16u64 as usize) as *const u8, t14, 56);
		let t16: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t15[r])));
		let t17 = splat_n(92u32);
		let t18 = cne_r(x3, t17);
		let t19 = t16 | t18;
		let t20 = live & t19;
		if any_n(&t20) {
			let t21 = splat_n(128u32);
			let t22 = clt_r(x3, t21);
			let mut t23 = Z2;
			let t24 = t20 & t22;
			let t25 = t20 & !t22;
			{
				t23 = bsl_r(t24, t9, t23);
			}
			{
				let t26 = splat_n(224u32);
				let t27 = clt_r(x3, t26);
				let mut t28 = Z2;
				let t29 = t25 & t27;
				let t30 = t25 & !t27;
				{
					let t31 = splat_n(2u32);
					t28 = bsl_r(t29, t31, t28);
				}
				{
					let t32 = splat_n(240u32);
					let t33 = clt_r(x3, t32);
					let mut t34 = Z2;
					let t35 = t30 & t33;
					let t36 = t30 & !t33;
					{
						let t37 = splat_n(3u32);
						t34 = bsl_r(t35, t37, t34);
					}
					{
						let t38 = splat_n(4u32);
						t34 = bsl_r(t36, t38, t34);
					}
					t28 = bsl_r(t30, t34, t28);
				}
				t23 = bsl_r(t25, t28, t23);
			}
			x4 = t23;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t20, x3, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			x5 = 1u32;
			let mut t39 = t20;
			loop {
				let t40 = splat_n(x5);
				let t41 = clt_r(t40, x4);
				let t42 = ix_on_n(t39, t0);
				let t43 = ld_u32_n(x0b.wrapping_add(12u64 as usize) as *const u8, t42, 56);
				let t44 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t43);
				let t45 = t41 & t44;
				t39 = t39 & t45;
				if !any_n(&t39) { break; }
				let t46 = ix_on_n(t39, t0);
				let t47 = ld_u64_n(x0b as *const u8, t46, 56);
				let t48 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t49 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t39, t49, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t50: R<2> = lo_n(t48);
				let t51 = t47 + cat_w_n(t50, Z2);
				let t52 = addrs_w_n(t51, t39);
				let t53 = ldj_u8_n(|j| (t52[j] as *const u8) as *const u8);
				let t54: R<2> = R(core::array::from_fn(|r| vshlq_u32(t53[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))));
				let t55 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] | t54;
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t39, t55, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
				let t56 = t39 & live;
				let t57 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = bsl_r(t20, x4, res);
			live = live & !t20;
		}
		if any_n(&live) {
			let t58 = ix_on_n(live, t0);
			let t59 = ld_u32_n(x0b.wrapping_add(12u64 as usize) as *const u8, t58, 56);
			let t60 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t59);
			let t61 = live & t60;
			if any_n(&t61) {
				let t62 = i53a5147b2a5802b8(l, lid0, t61, t17, &mut (*x2));
				res = bsl_r(t61, t62, res);
				live = live & !t61;
			}
			if any_n(&live) {
				let t63 = ix_on_n(live, t0);
				let t64 = ld_u64_n(x0b as *const u8, t63, 56);
				let t65 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t66 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t66, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t67: R<2> = lo_n(t65);
				let t68 = t64 + cat_w_n(t67, Z2);
				let t69 = addrs_w_n(t68, live);
				x6 = ldj_u8_n(|j| (t69[j] as *const u8) as *const u8);
				let t70 = R([vdupq_n_u32(6), vdupq_n_u32(6)]);
				let t71: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t70[r])));
				let t72: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t71[r])));
				let t73: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t72[r])));
				let t74: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t73[r])));
				let t75: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t74[r])));
				let t76: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t75[r])));
				let t77 = t76;
				't78: {
					let t79: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t77[r], Z))));
					if any_n(&t79) {
						let t80 = splat_n(34u32);
						let t81 = i53a5147b2a5802b8(l, lid0, t79, t80, &mut (*x2));
						res = bsl_r(t79, t81, res);
						live = live & !t79;
					}
					let t82: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t77[r], vdupq_n_u32(1)))));
					if any_n(&t82) {
						let t83 = i53a5147b2a5802b8(l, lid0, t82, t17, &mut (*x2));
						res = bsl_r(t82, t83, res);
						live = live & !t82;
					}
					let t84: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t77[r], vdupq_n_u32(2)))));
					if any_n(&t84) {
						let t85 = splat_n(10u32);
						let t86 = i53a5147b2a5802b8(l, lid0, t84, t85, &mut (*x2));
						res = bsl_r(t84, t86, res);
						live = live & !t84;
					}
					let t87: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t77[r], vdupq_n_u32(3)))));
					if any_n(&t87) {
						let t88 = splat_n(9u32);
						let t89 = i53a5147b2a5802b8(l, lid0, t87, t88, &mut (*x2));
						res = bsl_r(t87, t89, res);
						live = live & !t87;
					}
					let t90: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t77[r], vdupq_n_u32(4)))));
					if any_n(&t90) {
						let t91 = splat_n(13u32);
						let t92 = i53a5147b2a5802b8(l, lid0, t90, t91, &mut (*x2));
						res = bsl_r(t90, t92, res);
						live = live & !t90;
					}
					let t93: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t77[r], vdupq_n_u32(5)))));
					if any_n(&t93) {
						let t94 = id20dda5e3227bbb3(l, lid0, t93, x0b, x0i, &mut (*x1));
						x7 = bsl_r(t93, t94, x7);
						let t95 = splat_n(4294967295u32);
						let t96 = ceq_r(x7, t95);
						let mut t97 = Z2;
						let t98 = t93 & t96;
						let t99 = t93 & !t96;
						{
							t97 = bsl_r(t98, t95, t97);
						}
						if any_n(&t99) {
							let t100 = i53a5147b2a5802b8(l, lid0, t99, x7, &mut (*x2));
							t97 = bsl_r(t99, t100, t97);
						}
						res = bsl_r(t93, t97, res);
						live = live & !t93;
					}
					let t101: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t77[r], vdupq_n_u32(6)))));
					if any_n(&t101) {
						let t102 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
						let t103 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] - t9;
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t101, t103, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
						let t104 = i53a5147b2a5802b8(l, lid0, t101, t17, &mut (*x2));
						res = bsl_r(t101, t104, res);
						live = live & !t101;
					}
				}
			}
		}
	}
	res
}

/// `k0_pass_scan_inner`.
pub(super) unsafe fn i38b3415cfae8ef9c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x24: [R<16>; 25] = [Z16; 25];
	let mut x28 = [[0u8; 136]; 32];
	let mut x29: [R<8>; 8] = [Z8; 8];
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
	let [mut x11, mut x13, mut x18, mut x19, mut x25, mut x26, mut x27, mut x34, mut x36, mut x38, mut x35_0, mut x35_4] = [Z8; 12];
	let [mut x15, mut x16, mut x17, mut x20, mut x23] = [Z16; 5];
	let mut live = splat(u32::MAX);
	let t0 = Z8;
	x11 = t0;
	x12 = i8bb35fefc50dc938(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<8> = t6;
			if any(&t7) {
				let t9 = iac1e5aade7120a4a(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = Z8;
			let t12 = t4 & t8;
			let t13 = t4 & !t8;
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t0, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = splat64(arg0 as usize as u64);
	let t17 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x15 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x15, splat(u32::MAX));
	x16 = i6faf95624718c2a6(l, lid0, splat(u32::MAX), arg0, arg2);
	let t19 = addrs_w(x16, splat(u32::MAX));
	let t20 = splat64(arg0 as usize as u64);
	let t21 = splat((arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t20, t21);
	let t22 = addrs_w(x17, splat(u32::MAX));
	x18 = i5666b9a2c516bdc8(l, lid0, splat(u32::MAX), x16);
	x19 = i59e26fd0a64bf471(l, lid0, splat(u32::MAX), x15, x18);
	x20 = splat64(9223372036854775807u64);
	x21 = 0u32;
	loop {
		let t23 = splat(x21);
		let t24 = clt_r(t23, x19);
		if !any(&t24) { break; }
		x22 = x9.wrapping_add(x21);
		let t25 = iota(x22);
		let t26 = clt_r(t25, x19);
		let mut t27: R<8> = t26;
		if any(&t26) {
			let t28 = i2e6e3deea1f06701(l, lid0, t26, x18);
			let t29: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x22.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
			let t30 = t28 + t29;
			let t31: R<8> = lo(t30);
			let t32 = x15 + cat_w(t31, Z8);
			let t33 = lda_u32(t32, t26);
			let t34 = splat(4294967295u32);
			let t35 = ceq_r(t33, t34);
			t27 = bsl_r(t26, t35, t27);
		}
		let mut t36 = Z16;
		let t37 = !t27;
		{
			let t38 = cat_w(lo(t25), Z8);
			t36 = bsl_w(t27, t38, t36);
		}
		{
			let t39 = splat64(9223372036854775807u64);
			t36 = bsl_w(t37, t39, t36);
		}
		x23 = t36;
		x23 = i047d636c8588242a(l, lid0, 1u32, x23, x9, x10, arg8);
		let t40 = lt64(x23, x20);
		let mut t41 = Z16;
		let t42 = !t40;
		{
			t41 = bsl_w(t40, x23, t41);
		}
		{
			t41 = bsl_w(t42, x20, t41);
		}
		x20 = t41;
		x21 = x21.wrapping_add(x10);
	}
	let t43 = ne64(x20, splat64(9223372036854775807u64));
	if any(&t43) {
		let t44 = iota(x9);
		let t45 = cne_r(t44, t0);
		let t46 = t43 & t45;
		{
			live = live & !t46;
		}
		let t47 = t43 & live;
		if any(&t47) {
			x26 = splat(4294967295u32);
			let t48: R<8> = lo(x20);
			x27 = i3c557f997ce35a28(l, lid0, t47, arg0, arg1, arg2, t48, &mut x24, &mut x25);
			let t49 = words8(t47);
			for j in 0..32 { if t49[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 136); } }
			let t50 = words8(t47);
			for j in 0..32 { if t50[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
			let t51 = iota(0u32);
			let t52 = words8(t51);
			stj_u32(t47, t0, |j| ((x28.as_mut_ptr() as *const u8) as *mut u8).add(t52[j] as usize * 136));
			let t53 = words8(t47);
			for j in 0..32 { if t53[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8).wrapping_add(32) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
			let t54 = words8(t51);
			stj_u32(t47, t0, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t54[j] as usize * 136));
			let t55 = words8(t47);
			for j in 0..32 { if t55[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8).wrapping_add(64) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 64); } }
			let t56 = splat64(0u64);
			let t57 = words8(t51);
			stj_u64(t47, t56, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u8).add(t57[j] as usize * 136));
			let t58 = splat(if 0i32 != 0 { 1 } else { 0 });
			let t59 = words8(t51);
			stj_u8(t47, t58, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u8).add(t59[j] as usize * 136));
			let t60 = splat(0i32 as u32);
			let t61 = words8(t51);
			stj_u32(t47, t60, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u8).add(t61[j] as usize * 136));
			let t62 = x28.as_mut_ptr() as *const u8;
			let t63 = i5b19ad47b6ca8bb8(l, lid0, t47, &mut x24, t62, 0u32, x27, &mut x26);
			let t64 = x15 + splat64(328u64);
			let t65: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add(328u64 as u64 as usize));
			sta_u32(t64, t47, t63);
			let t66 = x15 + splat64(320u64);
			let t67: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add(320u64 as u64 as usize));
			let t68 = cat_w(lo(x26), Z8);
			sta_u64(t66, t47, t68);
			let t69 = x15 + splat64(332u64);
			let t70: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add(332u64 as u64 as usize));
			sta_u32(t69, t47, x25);
			let t71 = x15 + splat64(344u64);
			let t72: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add(344u64 as u64 as usize));
			sta_u64(t71, t47, x24[21]);
			live = live & !t47;
		}
	}
	if any(&live) {
		x30 = 0u32;
		loop {
			if !(x30 < 8u32) { break; }
			let t73 = (x30 as u64).wrapping_mul(4u64) as usize / 4;
			x29[t73] = bsl_r(live, t0, x29[t73]);
			let t74 = x30;
			x30 = x30.wrapping_add(1u32);
		}
		x31 = 0u32;
		loop {
			let t75 = splat(x31);
			let t76 = clt_r(t75, x19);
			let t77 = t76 & live;
			if !any(&t77) { break; }
			x32 = x9.wrapping_add(x31);
			x33 = 0u32;
			loop {
				if !(x33 < 8u32) { break; }
				let t78 = iota(x32);
				let t79 = clt_r(t78, x19);
				let mut t80 = Z8;
				let t81 = live & t79;
				let t82 = live & !t79;
				if any(&t81) {
					let t83 = i2e6e3deea1f06701(l, lid0, t81, x18);
					let t84: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(x33).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t85 = t83 + t84;
					let t86: R<8> = lo(t85);
					let t87 = x15 + cat_w(t86, Z8);
					let t88 = lda_u32(t87, t81);
					t80 = bsl_r(t81, t88, t80);
				}
				{
					t80 = bsl_r(t82, t0, t80);
				}
				x34 = t80;
				let t89 = i3ebf1609fc7aaec5(l, lid0, live, x34, x9, x10, arg8);
				let t90 = iota(0u32);
				let t91 = ix_on(live, t90);
				x35_0 = ld_u32((t89.as_ptr() as *const u8) as *const u8, t91, 8);
				let t92 = ix_on(live, t90);
				x35_4 = ld_u32((t89.as_ptr() as *const u8).wrapping_add(4) as *const u8, t92, 8);
				let t93 = clt_r(t78, x19);
				let t94 = live & t93;
				{
					let t95 = (x33 as u64).wrapping_mul(4u64) as usize / 4;
					let t96 = x29[t95] + x35_0;
					let t97 = i2e6e3deea1f06701(l, lid0, t94, x18);
					let t98: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(x33).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t99 = t97 + t98;
					let t100: R<8> = lo(t99);
					let t101 = x15 + cat_w(t100, Z8);
					sta_u32(t101, t94, t96);
				}
				let t102 = (x33 as u64).wrapping_mul(4u64) as usize / 4;
				let t103 = x29[t102] + x35_4;
				x29[t102] = bsl_r(live, t103, x29[t102]);
				let t104 = x33;
				x33 = x33.wrapping_add(1u32);
			}
			x31 = x31.wrapping_add(x10);
		}
		let t105 = iota(x9);
		let t106 = ceq_r(t105, t0);
		let t107 = live & t106;
		{
			x36 = t0;
			x37 = 0u32;
			loop {
				if !(x37 < 8u32) { break; }
				let t108 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
				let t109 = ceq_r(x29[t108], t0);
				let mut t110 = Z8;
				let t111 = t107 & t109;
				let t112 = t107 & !t109;
				{
					t110 = bsl_r(t111, t0, t110);
				}
				if any(&t112) {
					let t113: u32 = (arg1.wrapping_add((4u32.wrapping_add(x37) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
					let t114 = splat64(arg0 as usize as u64);
					let t115 = splat(t113);
					let t116 = i14dcb7a8e787edf1(l, lid0, t112, t114, t115);
					let t117 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
					let t118 = ic48c7e3fafdc96e4(l, lid0, t112, t116, x29[t117]);
					t110 = bsl_r(t112, t118, t110);
				}
				x38 = t110;
				let t119 = bits(&t107);
				if t119 != 0 {
				    let j = 31 - t119.leading_zeros() as usize;
				    (arg8_x7.wrapping_add((x37 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(x38)[j]);
				}
				let t120 = splat(4294967295u32);
				let t121 = ceq_r(x38, t120);
				let mut t122 = Z8;
				let t123 = t107 & t121;
				let t124 = t107 & !t121;
				{
					t122 = bsl_r(t123, t120, t122);
				}
				{
					let t125 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
					let t126 = x38 + x29[t125];
					t122 = bsl_r(t124, t126, t122);
				}
				let t127 = x15 + splat64(352u32.wrapping_add(4u32.wrapping_mul(x37)) as u64);
				let t128: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x37)) as u64) as u64 as usize));
				sta_u32(t127, t107, t122);
				let t129 = ceq_r(x38, t120);
				let mut t130 = Z8;
				let t131 = t107 & t129;
				let t132 = t107 & !t129;
				{
					t130 = bsl_r(t131, t0, t130);
				}
				{
					let t133 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
					t130 = bsl_r(t132, x29[t133], t130);
				}
				x36 = x36 + t130;
				let t134 = x37;
				x37 = x37.wrapping_add(1u32);
			}
			let t135 = x15 + splat64(336u64);
			let t136: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add(336u64 as u64 as usize));
			let t137 = cat_w(lo(x36), Z8);
			sta_u64(t135, t107, t137);
		}
		i69f5de72baf24582(l, lid0, live);
		x39 = x9;
		let mut t138 = live;
		loop {
			let t139 = iota(x39);
			let t140 = clt_r(t139, x19);
			t138 = t138 & t140;
			if !any(&t138) { break; }
			x40 = 0u32;
			loop {
				if !(x40 < 8u32) { break; }
				let t141: R<8>;
				if (((arg8_x7.wrapping_add((((x40) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
					t141 = splat(4294967295u32);
				} else {
					let t142 = i2e6e3deea1f06701(l, lid0, t138, x18);
					let t143: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x39.wrapping_mul(8u32).wrapping_add(x40).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t144 = t142 + t143;
					let t145: R<8> = lo(t144);
					let t146 = x15 + cat_w(t145, Z8);
					let t147 = lda_u32(t146, t138);
					let t148 = splat((arg8_x7.wrapping_add((x40 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t141 = t148 + t147;
				}
				let t149 = i2e6e3deea1f06701(l, lid0, t138, x18);
				let t150: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x39.wrapping_mul(8u32).wrapping_add(x40).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
				let t151 = t149 + t150;
				let t152: R<8> = lo(t151);
				let t153 = x15 + cat_w(t152, Z8);
				sta_u32(t153, t138, t141);
				let t154 = x40;
				x40 = x40.wrapping_add(1u32);
			}
			let t155 = t138 & live;
			x39 = x39.wrapping_add(x10);
		}
	}
}

/// `merge_count_items_inner`.
pub(super) unsafe fn i38ef12e840dce19c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z8;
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
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = ida79c5b0ee1d25d2(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `phase_parts`.
pub(super) unsafe fn i3967a42e58150568(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<4>, x4: R<2>) {
	let mut x6 = [[0u8; 48]; 8];
	let mut x7: u32 = 0;
	let [mut x5_0, mut x5_4, mut x5_8, mut x5_12, mut x5_16, mut x5_20] = [Z2; 6];
	let mut live = k;
	if !any_n(&live) { return; }
	let t0 = i849609501dece698(l, lid0, live, x1b, x1i, x4);
	let t1 = iota_n(0u32);
	let t2 = ix_on_n(live, t1);
	x5_0 = ld_u32_n((t0.as_ptr() as *const u8) as *const u8, t2, 24);
	let t3 = ix_on_n(live, t1);
	x5_4 = ld_u32_n((t0.as_ptr() as *const u8).wrapping_add(4) as *const u8, t3, 24);
	let t4 = ix_on_n(live, t1);
	x5_8 = ld_u32_n((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 24);
	let t5 = ix_on_n(live, t1);
	x5_12 = ld_u32_n((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 24);
	let t6 = ix_on_n(live, t1);
	x5_16 = ld_u32_n((t0.as_ptr() as *const u8).wrapping_add(16) as *const u8, t6, 24);
	let t7 = ix_on_n(live, t1);
	x5_20 = ld_u32_n((t0.as_ptr() as *const u8).wrapping_add(20) as *const u8, t7, 24);
	let t8 = words2(live);
	for j in 0..8 { if t8[j] != 0 { core::ptr::write_bytes(((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
	let t9 = i71967ff861334fdc(l, lid0, live, x0b, x0i, x1b, x1i, x5_0);
	let t10 = words2(t1);
	stj_u64_n(live, t9, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t10[j] as usize * 48));
	let t11 = i5128a0d0ee38d1e5(l, lid0, live, x1b, x1i, x2b, x2i, x5_4);
	let t12 = i5128a0d0ee38d1e5(l, lid0, live, x1b, x1i, x2b, x2i, x5_0);
	let t13 = t11 - t12;
	let t14 = words2(t1);
	stj_u64_n(live, t13, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t14[j] as usize * 48));
	let t15 = cat_w_n(lo_n(x5_12), Z2);
	let t16 = words2(t1);
	stj_u64_n(live, t15, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t16[j] as usize * 48));
	let t17 = cat_w_n(lo_n(x5_16), Z2);
	let t18 = words2(t1);
	stj_u64_n(live, t17, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t18[j] as usize * 48));
	let t19 = cat_w_n(lo_n(x5_8), Z2);
	let t20 = words2(t1);
	stj_u64_n(live, t19, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t20[j] as usize * 48));
	let t21 = cat_w_n(lo_n(x5_20), Z2);
	let t22 = words2(t1);
	stj_u64_n(live, t21, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t22[j] as usize * 48));
	x7 = 0u32;
	loop {
		if !(x7 < 6u32) { break; }
		let t23 = i68e51a3a3fe798a6(l, lid0, live, x3);
		let t24 = ix_on_n(live, t1);
		let t25 = ld_u64_n((x6.as_mut_ptr() as *const u8).wrapping_add((x7 as u64).wrapping_mul(8u64) as usize) as *const u8, t24, 48);
		i622b6e86802ea966(l, lid0, live, x3, t23, x4, x7, t25);
		let t26 = x7;
		x7 = x7.wrapping_add(1u32);
	}
}

/// `delta_sort_to`.
pub(super) unsafe fn i397e4d1c91686893(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = splat_n(4u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo_n(t1);
	let t3 = x0 + cat_w_n(t2, Z2);
	let t4 = addrs_w_n(t3, live);
	let t5 = ldj_u32_n(|j| (t4[j] as *const u8) as *const u8);
	let t6 = Z2;
	let t7 = cne_r(t5, t6);
	let mut t8 = Z2;
	let t9 = live & t7;
	let t10 = live & !t7;
	{
		t8 = bsl_r(t9, x2, t8);
	}
	{
		t8 = bsl_r(t10, x3, t8);
	}
	res = t8;
	return res;
}

/// `layer_kills_n`.
pub(super) unsafe fn i39bd1bf0a8ae12a4(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u64_n(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 64);
	let t3 = i4a26c4572c0c3451(l, lid0, live, t2);
	let t4 = ix_on_n(live, t0);
	let t5 = ld_u64_n(x0b.wrapping_add(16u64 as usize) as *const u8, t4, 64);
	let t6 = if7e9a9d8c599d6f9(l, lid0, live, t5);
	res = t3 - t6;
	return res;
}

/// `clif_f16_length`.
#[inline]
pub(super) unsafe fn i3a4260c62a87aafa(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ic4a71c728c8a0bee(l, lid0, live, x0, x1, 2u32, x2);
	res = lo_n(t0);
	return res;
}

/// `drop_parts_drop_inner`.
pub(super) unsafe fn i3a7c77c09c9bdf1a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x18 = [[0u8; 4160]; 32];
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x19: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: i64 = 0;
	let [mut x11, mut x13, mut x20, mut x21, mut x24, mut x27, mut x28_0, mut x28_4] = [Z8; 8];
	let [mut x16, mut x17] = [Z16; 2];
	let mut live = splat(u32::MAX);
	let t0 = Z8;
	x11 = t0;
	x12 = i8bb35fefc50dc938(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<8> = t6;
			if any(&t7) {
				let t9 = iac1e5aade7120a4a(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = Z8;
			let t12 = t4 & t8;
			let t13 = t4 & !t8;
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t0, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const i64).read_unaligned();
	let t16 = splat64(arg0 as usize as u64);
	let t17 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x16, splat(u32::MAX));
	let t19 = splat64(arg0 as usize as u64);
	let t20 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t19, t20);
	let t21 = addrs_w(x17, splat(u32::MAX));
	x19 = ie35f9f25b562ff7b(l, lid0, arg0, x15_0 as u32, x18.as_mut_ptr() as *const u8, 0u32);
	x20 = ied47ec8e8577e8b9(l, lid0, splat(u32::MAX), x16);
	x21 = t0;
	x22 = x9;
	let mut t22 = live;
	loop {
		let t23 = iota(x22);
		let t24 = clt_r(t23, x20);
		t22 = t22 & t24;
		if !any(&t22) { break; }
		let t25 = ia0d700dcf43897d7(l, lid0, t22, x16, t23);
		let t26 = x18.as_mut_ptr() as *const u8;
		let t27 = splat64(0u64);
		let t28 = n32(t22, 0);
		let t29 = if any_n(&t28) { i8e4f21f86a49ec35(l, lid0, t28, t26, 0u32, x19, n64(t25, 0), n64(t27, 0), n32(t0, 0), 0i32) } else { Z2 };
		let t30 = n32(t22, 1);
		let t31 = if any_n(&t30) { i8e4f21f86a49ec35(l, lid0.wrapping_add(8u32), t30, t26, 0u32.wrapping_add(8u32), x19, n64(t25, 1), n64(t27, 1), n32(t0, 1), 0i32) } else { Z2 };
		let t32 = n32(t22, 2);
		let t33 = if any_n(&t32) { i8e4f21f86a49ec35(l, lid0.wrapping_add(16u32), t32, t26, 0u32.wrapping_add(16u32), x19, n64(t25, 2), n64(t27, 2), n32(t0, 2), 0i32) } else { Z2 };
		let t34 = n32(t22, 3);
		let t35 = if any_n(&t34) { i8e4f21f86a49ec35(l, lid0.wrapping_add(24u32), t34, t26, 0u32.wrapping_add(24u32), x19, n64(t25, 3), n64(t27, 3), n32(t0, 3), 0i32) } else { Z2 };
		let t36 = j32([t29, t31, t33, t35]);
		let t37 = x21 + t36;
		x21 = bsl_r(t22, t37, x21);
		let t38 = t22 & live;
		x22 = x22.wrapping_add(x10);
	}
	let t39 = i72356638ef934b81(l, lid0, splat(u32::MAX), x21, x9, x10, arg8);
	x21 = splat(t39);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t40 = iota(x9);
		let t41 = ceq_r(t40, t0);
		let t42 = live & t41;
		{
			let t43 = ibc600064cae05356(l, lid0, t42, x17, x21);
			let t44 = bits(&t42);
			if t44 != 0 {
			    let j = 31 - t44.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t43)[j]);
			}
		}
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x23 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x24 = t0;
	if ((x23) == (4294967295u32)) {
		return;
	}
	x25 = 0u32;
	loop {
		let t45 = splat(x25);
		let t46 = clt_r(t45, x20);
		if !any(&t46) { break; }
		x26 = x9.wrapping_add(x25);
		let t47 = iota(x26);
		let t48 = clt_r(t47, x20);
		let mut t49 = Z8;
		let t50 = !t48;
		if any(&t48) {
			let t51 = ia0d700dcf43897d7(l, lid0, t48, x16, t47);
			let t52 = x18.as_mut_ptr() as *const u8;
			let t53 = splat64(0u64);
			let t54 = n32(t48, 0);
			let t55 = if any_n(&t54) { i8e4f21f86a49ec35(l, lid0, t54, t52, 0u32, x19, n64(t51, 0), n64(t53, 0), n32(t0, 0), 0i32) } else { Z2 };
			let t56 = n32(t48, 1);
			let t57 = if any_n(&t56) { i8e4f21f86a49ec35(l, lid0.wrapping_add(8u32), t56, t52, 0u32.wrapping_add(8u32), x19, n64(t51, 1), n64(t53, 1), n32(t0, 1), 0i32) } else { Z2 };
			let t58 = n32(t48, 2);
			let t59 = if any_n(&t58) { i8e4f21f86a49ec35(l, lid0.wrapping_add(16u32), t58, t52, 0u32.wrapping_add(16u32), x19, n64(t51, 2), n64(t53, 2), n32(t0, 2), 0i32) } else { Z2 };
			let t60 = n32(t48, 3);
			let t61 = if any_n(&t60) { i8e4f21f86a49ec35(l, lid0.wrapping_add(24u32), t60, t52, 0u32.wrapping_add(24u32), x19, n64(t51, 3), n64(t53, 3), n32(t0, 3), 0i32) } else { Z2 };
			let t62 = j32([t55, t57, t59, t61]);
			t49 = bsl_r(t48, t62, t49);
		}
		{
			t49 = bsl_r(t50, t0, t49);
		}
		x27 = t49;
		let t63 = i3ebf1609fc7aaec5(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		let t64 = iota(0u32);
		x28_0 = ld_u32((t63.as_ptr() as *const u8) as *const u8, t64, 8);
		x28_4 = ld_u32((t63.as_ptr() as *const u8).wrapping_add(4) as *const u8, t64, 8);
		let t65 = cne_r(x27, t0);
		if any(&t65) {
			let t66 = ia0d700dcf43897d7(l, lid0, t65, x16, t47);
			let t67 = splat(x23);
			let t68 = t67 + x24;
			let t69 = t68 + x28_0;
			let t70 = x18.as_mut_ptr() as *const u8;
			let t71 = x15_8 as i32;
			let t72 = n32(t65, 0);
			let t73 = if any_n(&t72) { i8e4f21f86a49ec35(l, lid0, t72, t70, 0u32, x19, n64(t66, 0), n64(x17, 0), n32(t69, 0), t71) } else { Z2 };
			let t74 = n32(t65, 1);
			let t75 = if any_n(&t74) { i8e4f21f86a49ec35(l, lid0.wrapping_add(8u32), t74, t70, 0u32.wrapping_add(8u32), x19, n64(t66, 1), n64(x17, 1), n32(t69, 1), t71) } else { Z2 };
			let t76 = n32(t65, 2);
			let t77 = if any_n(&t76) { i8e4f21f86a49ec35(l, lid0.wrapping_add(16u32), t76, t70, 0u32.wrapping_add(16u32), x19, n64(t66, 2), n64(x17, 2), n32(t69, 2), t71) } else { Z2 };
			let t78 = n32(t65, 3);
			let t79 = if any_n(&t78) { i8e4f21f86a49ec35(l, lid0.wrapping_add(24u32), t78, t70, 0u32.wrapping_add(24u32), x19, n64(t66, 3), n64(x17, 3), n32(t69, 3), t71) } else { Z2 };
			let t80 = j32([t73, t75, t77, t79]);
		}
		x24 = x24 + x28_4;
		x25 = x25.wrapping_add(x10);
	}
}

/// `refused`.
pub(super) unsafe fn i3a9ca5f6474f16e3(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(8u64);
	let t4 = lda_u32(t3, live);
	let t5 = Z8;
	res = cne_r(t4, t5);
	return res;
}

/// `ord_rank`.
pub(super) unsafe fn i3ab52beb972f8ac7(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat_n(!63u32);
	x3 = x2 & t0;
	let t1 = splat_n(64u32);
	let t2 = x3 + t1;
	let t3 = clt_r(t2, x1);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = x3 + t1;
		t4 = bsl_r(t5, t7, t4);
	}
	{
		t4 = bsl_r(t6, x1, t4);
	}
	x4 = t4;
	x5 = x3;
	x6 = x3;
	let mut t8 = live;
	loop {
		let t9 = clt_r(x6, x4);
		t8 = t8 & t9;
		if !any_n(&t8) { break; }
		let t10 = cne_r(x6, x2);
		let t11 = t8 & t10;
		let mut t12: R<2> = t10;
		if any_n(&t11) {
			let t13 = i87376362935a1048(l, lid0, t11, x0b, x0i, x6, x2);
			t12 = bsl_r(t11, t13, t12);
		}
		let mut t14 = Z2;
		let t15 = t8 & t12;
		let t16 = t8 & !t12;
		{
			let t17 = splat_n(1u32);
			t14 = bsl_r(t15, t17, t14);
		}
		{
			let t18 = Z2;
			t14 = bsl_r(t16, t18, t14);
		}
		let t19 = x5 + t14;
		x5 = bsl_r(t8, t19, x5);
		let t20 = t8 & live;
		let t21 = splat_n(1u32);
		let t22 = x6 + t21;
		let t23 = x6;
		x6 = t22;
	}
	res = x5;
	return res;
}

/// `phase_ixhash`.
pub(super) unsafe fn i3aca6b5c7d672de9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<2>) {
	let mut x4 = Z2;
	let mut live = k;
	if !any_n(&live) { return; }
	let t0 = iota_n(x2i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u32_n(x2b.wrapping_add(188u64 as usize) as *const u8, t1, 200);
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x3[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4))]);
	let t4 = id524327782914069(l, lid0, live, x0, x2b, x2i, x4);
	let mut t5 = Z4;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		let t8 = splat64_n(0u64);
		t5 = bsl_w_n(t6, t8, t5);
	}
	if any_n(&t7) {
		let t9 = ix_on_n(t7, t0);
		let t10 = ld_u32_n(x2b.wrapping_add(184u64 as usize) as *const u8, t9, 200);
		let t11 = ix_on_n(t7, t0);
		let t12 = ld_u32_n(x2b.wrapping_add(188u64 as usize) as *const u8, t11, 200);
		let mut t13x = [0u32; 8];
		let mut t13y = [0u32; 8];
		for r in 0..2 { vst1q_u32(t13x.as_mut_ptr().add(4 * r), x3[r]); vst1q_u32(t13y.as_mut_ptr().add(4 * r), t12[r]); }
		for j in 0..8 { t13x[j] = (t13x[j] as u32).checked_rem(t13y[j] as u32).unwrap_or(0) as u32; }
		let t14: R<2> = R([vld1q_u32(t13x.as_ptr().add(0)), vld1q_u32(t13x.as_ptr().add(4))]);
		let t15: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
		let t16: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
		let t17 = cat_w_n(lo_n(t15), lo_n(t16));
		let t18 = splat64_n(x2b.wrapping_add(24u64 as usize) as usize as u64) + t17;
		let t19 = cat_w_n(lo_n(t18), hi_n(t18));
		let t20: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x4[r])));
		let t21: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x4[r])));
		let t22 = cat_w_n(t20, t21);
		let t23 = t19 + t22;
		let t24: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
		let t25: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
		let t26 = cat_w_n(lo_n(t24), lo_n(t25));
		let t27 = splat64_n(x2b.wrapping_add(4u64 as usize) as usize as u64) + t26;
		let t28 = cat_w_n(lo_n(t27), hi_n(t27));
		let t29: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
		let t30: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
		let t31 = cat_w_n(t29, t30);
		let t32 = t28 + t31;
		let t33 = addrs_w_n(t32, t7);
		let t34 = ldj_u32_n(|j| (t33[j] as *const u8) as *const u8);
		let t35: R<4>;
		let t36 = bits_n(&t7);
		if t36.count_ones() <= 2 {
			let t37 = words4(x0);
			let t38 = words2(t10);
			let t39 = words2(t14);
			let t40 = words4(t23);
			let t41 = words2(t34);
			let mut t42 = [0u32; 16];
			let mut t43 = t36;
			while t43 != 0 {
				let j = t43.trailing_zeros() as usize;
				t43 &= t43 - 1;
				let t44 = splat64_n((((t37[8 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8) as usize as u64);
				let t45 = splat_n(t38[j]);
				let t46 = splat_n(t39[j]);
				let t47 = splat64_n((t40[8 + j] as u64) << 32 | t40[j] as u64);
				let t48 = splat_n(t41[j]);
				let t49 = i3b5ea51dbe24a1f6(l, lid0, splat_n(u32::MAX), t44, t45, t46, t47, t48);
				t42[j] = vgetq_lane_u32::<0>(t49[0]);
				t42[8 + j] = vgetq_lane_u32::<0>(t49[2]);
			}
			t35 = regs4(t42);
		} else {
			t35 = i3b5ea51dbe24a1f6(l, lid0, t7, x0, t10, t14, t23, t34);
		}
		t5 = bsl_w_n(t7, t35, t5);
	}
	let t50 = iota_n(x1i);
	let t51 = ix_on_n(live, t50);
	let t52 = ld_u64_n(x1b as *const u8, t51, 40);
	let t53 = ix_on_n(live, t50);
	let t54 = ld_u32_n(x1b.wrapping_add(20u64 as usize) as *const u8, t53, 40);
	let t55 = splat_n(8u32);
	let t56 = t55 * x3;
	let t57 = t54 + t56;
	let t58: R<2> = lo_n(t57);
	let t59 = t52 + cat_w_n(t58, Z2);
	sta_u64_n(t59, live, t5);
}

/// `k0_pass_keep_items_n`.
#[inline]
pub(super) unsafe fn i3acc2bfc51a32756(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `sk_few_add`.
pub(super) unsafe fn i3aec422fb0d8957c(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: i64) -> R<8> {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = x0 + splat64(16u64);
		let t2 = lda_u64(t1, t0);
		let t3 = lt64(splat64(x3 as u64), t2);
		t0 = t0 & t3;
		if !any(&t0) { break; }
		let t4 = x0 + splat64(1360u64);
		let t5 = t4 + splat64((x3 as u64).wrapping_mul(16u64));
		let t6 = t5 + splat64(0u64.wrapping_mul(8u64));
		let t7 = lda_u64(t6, t0);
		let t8 = eq64(t7, x1);
		let t9 = t8 & t0;
		if any(&t9) {
			let t10 = x0 + splat64(1360u64);
			let t11 = t10 + splat64((x3 as u64).wrapping_mul(16u64));
			let t12 = t11 + splat64(1u64.wrapping_mul(8u64));
			let t13 = lda_u64(t12, t0);
			let t14 = t13 + splat64(x2 as u64);
			sta_u64(t12, t0, t14);
			let t15 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t0, t15, res);
			live = live & !t0;
		}
		let t16 = t0 & live;
		let t17 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t18 = x0 + splat64(16u64);
		let t19 = lda_u64(t18, live);
		let t20 = eq64(t19, splat64(64u64));
		let t21 = t20 & live;
		if any(&t21) {
			let t22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t22, res);
			return res;
		}
		let t23 = x0 + splat64(1360u64);
		let t24 = x0 + splat64(16u64);
		let t25 = lda_u64(t24, live);
		let t26 = t25 * splat64(16u64);
		let t27 = t23 + t26;
		let t28 = t27 + splat64(0u64.wrapping_mul(8u64));
		sta_u64(t28, live, x1);
		let t29 = x0 + splat64(1360u64);
		let t30 = x0 + splat64(16u64);
		let t31 = lda_u64(t30, live);
		let t32 = t31 * splat64(16u64);
		let t33 = t29 + t32;
		let t34 = t33 + splat64(1u64.wrapping_mul(8u64));
		let t35 = splat64(x2 as u64);
		sta_u64(t34, live, t35);
		let t36 = x0 + splat64(16u64);
		let t37 = lda_u64(t36, live);
		let t38 = t37;
		let t39 = t37 + splat64(1u64);
		sta_u64(t36, live, t39);
		let t40 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t40, res);
		return res;
	}
	res
}

/// `replace_rows_replace_items_inner`.
pub(super) unsafe fn i3b0557a53f58444a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z8;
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
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = n32(live, 0);
					let t12 = if any_n(&t11) { Some(i0f7d46afe00846ee(l, lid0, t11, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t13 = n32(live, 1);
					let t14 = if any_n(&t13) { Some(i0f7d46afe00846ee(l, lid0.wrapping_add(8u32), t13, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t15 = n32(live, 2);
					let t16 = if any_n(&t15) { Some(i0f7d46afe00846ee(l, lid0.wrapping_add(16u32), t15, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t17 = n32(live, 3);
					let t18 = if any_n(&t17) { Some(i0f7d46afe00846ee(l, lid0.wrapping_add(24u32), t17, arg0, t7, t8, x3, t9, t10)) } else { None };
					t6 = t12.or(t14).or(t16).or(t18).unwrap();
				} else {
					t6 = 0u32;
				}
				let t19 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t19);
				let t20 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `own_hash`.
pub(super) unsafe fn i3b5ea51dbe24a1f6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<4>, x4: R<2>) -> R<4> {
	let mut x6: u32 = 0;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	x5 = splat64_n(2611923443488327891u64);
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat_n(x6);
		let t2 = clt_r(t1, x4);
		t0 = t0 & t2;
		if !any_n(&t0) { break; }
		let t3 = x3 + splat64_n((x6 as u64).wrapping_mul(4u64));
		let t4 = addrs_w_n(t3, t0);
		let t5 = ldj_u32_n(|j| (t4[j] as *const u8) as *const u8);
		let t6 = i3003d336025dee1a(l, lid0, t0, x0, x1, x2, t5);
		let t7 = i5e51a38aae4e5a59(l, lid0, t0, x0, 0u64, x5, t6);
		x5 = bsl_w_n(t0, t7, x5);
		let t8 = t0 & live;
		let t9 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `sk_clear_form`.
pub(super) unsafe fn i3b6795fd19491958(l: &Launch, lid0: u32, x0: R<16>, x1: R<16>, x2: R<8>, x3: R<8>, x4: u32, x5: u32) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x6 = Z8;
	let mut live = splat(u32::MAX);
	let t0 = x3 - x2;
	let t1 = splat(2u32);
	let t2 = cge_r(t0, t1);
	let mut t3 = Z8;
	let t4 = !t2;
	{
		let t5 = splat(1u32);
		let t6 = x2 + t5;
		let t7: R<8> = lo(t6);
		let t8 = x1 + cat_w(t7, Z8);
		let t9 = lda_u8(t8, t2);
		t3 = bsl_r(t2, t9, t3);
	}
	{
		let t10 = splat(4294967295u32);
		t3 = bsl_r(t4, t10, t3);
	}
	x6 = t3;
	let t11 = splat(1u32);
	let t12 = ceq_r(x6, t11);
	if any(&t12) {
		x7 = x4;
		loop {
			let t13 = iota(x7);
			let t14 = splat(4096u32);
			let t15 = clt_r(t13, t14);
			if !all(&t15) { break; }
			let t16 = x0 + splat64(2384u64);
			let t17: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t13[r])));
			let t18: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t13[r])));
			let t19 = cat_w(t17, t18);
			let t20 = t16 + t19;
			let t21 = Z8;
			staf_u32(t20, t21);
			x7 = x7.wrapping_add(x5);
		}
		let mut t22 = live;
		loop {
			let t23 = iota(x7);
			let t24 = splat(4096u32);
			let t25 = clt_r(t23, t24);
			t22 = t22 & t25;
			if !any(&t22) { break; }
			let t26 = x0 + splat64(2384u64);
			let t27: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t23[r])));
			let t28: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t23[r])));
			let t29 = cat_w(t27, t28);
			let t30 = t26 + t29;
			let t31 = Z8;
			sta_u32(t30, t22, t31);
			let t32 = t22 & live;
			x7 = x7.wrapping_add(x5);
		}
	}
	let t33 = splat(3u32);
	let t34 = ceq_r(x6, t33);
	if any(&t34) {
		x8 = x4;
		loop {
			let t35 = iota(x8);
			let t36 = splat(8192u32);
			let t37 = clt_r(t35, t36);
			if !all(&t37) { break; }
			let t38 = x0 + splat64(51536u64);
			let t39: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t35[r])));
			let t40: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t35[r])));
			let t41 = cat_w(t39, t40);
			let t42 = t38 + t41;
			let t43 = Z8;
			staf_u32(t42, t43);
			x8 = x8.wrapping_add(x5);
		}
		let mut t44 = live;
		loop {
			let t45 = iota(x8);
			let t46 = splat(8192u32);
			let t47 = clt_r(t45, t46);
			t44 = t44 & t47;
			if !any(&t44) { break; }
			let t48 = x0 + splat64(51536u64);
			let t49: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t45[r])));
			let t50: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t45[r])));
			let t51 = cat_w(t49, t50);
			let t52 = t48 + t51;
			let t53 = Z8;
			sta_u32(t52, t44, t53);
			let t54 = t44 & live;
			x8 = x8.wrapping_add(x5);
		}
	}
}

/// `clif_f16_start`.
pub(super) unsafe fn i3b9fa9138b276598(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = i1962cd5b0546f09d(l, lid0, live, x0, x1, x2);
	let t1 = x1 + splat64_n((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t2 = addrs_w_n(t1, live);
	let t3 = ldj_u32_n(|j| (t2[j] as *const u8) as *const u8);
	res = if09668606600aa7b(l, lid0, live, t0, t3);
	return res;
}

/// `change_rows_change_items_n`.
#[inline]
pub(super) unsafe fn i3beb80533c0f0d14(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `clif_t_hop`.
pub(super) unsafe fn i3c1851df4247acf3(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: &mut [R<16>; 21], x2: R<8>, x3: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x2 + x3;
	let t1 = splat(1u32);
	let t2 = x2 + t1;
	let t3 = n32(live, 0);
	let t4 = if any_n(&t3) { i5e81ecd502428075(l, lid0, t3, n32(t0, 0), n32(t2, 0)) } else { Z2 };
	let t5 = n32(live, 1);
	let t6 = if any_n(&t5) { i5e81ecd502428075(l, lid0.wrapping_add(8u32), t5, n32(t0, 1), n32(t2, 1)) } else { Z2 };
	let t7 = n32(live, 2);
	let t8 = if any_n(&t7) { i5e81ecd502428075(l, lid0.wrapping_add(16u32), t7, n32(t0, 2), n32(t2, 2)) } else { Z2 };
	let t9 = n32(live, 3);
	let t10 = if any_n(&t9) { i5e81ecd502428075(l, lid0.wrapping_add(24u32), t9, n32(t0, 3), n32(t2, 3)) } else { Z2 };
	let t11 = j32([t4, t6, t8, t10]);
	let t12 = (4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	let t13 = *((*x1)[t12 / 8].as_mut_ptr().add((t12 % 8 / 4) * 8) as *mut R<8>);
	let t14 = n32(live, 0);
	let t15 = if any_n(&t14) { if09668606600aa7b(l, lid0, t14, n32(t11, 0), n32(t13, 0)) } else { Z2 };
	let t16 = n32(live, 1);
	let t17 = if any_n(&t16) { if09668606600aa7b(l, lid0.wrapping_add(8u32), t16, n32(t11, 1), n32(t13, 1)) } else { Z2 };
	let t18 = n32(live, 2);
	let t19 = if any_n(&t18) { if09668606600aa7b(l, lid0.wrapping_add(16u32), t18, n32(t11, 2), n32(t13, 2)) } else { Z2 };
	let t20 = n32(live, 3);
	let t21 = if any_n(&t20) { if09668606600aa7b(l, lid0.wrapping_add(24u32), t20, n32(t11, 3), n32(t13, 3)) } else { Z2 };
	let t22 = j32([t15, t17, t19, t21]);
	let t23 = x2 + t1;
	let t24 = n32(live, 0);
	let t25 = if any_n(&t24) { i5e81ecd502428075(l, lid0, t24, n32(t22, 0), n32(t23, 0)) } else { Z2 };
	let t26 = n32(live, 1);
	let t27 = if any_n(&t26) { i5e81ecd502428075(l, lid0.wrapping_add(8u32), t26, n32(t22, 1), n32(t23, 1)) } else { Z2 };
	let t28 = n32(live, 2);
	let t29 = if any_n(&t28) { i5e81ecd502428075(l, lid0.wrapping_add(16u32), t28, n32(t22, 2), n32(t23, 2)) } else { Z2 };
	let t30 = n32(live, 3);
	let t31 = if any_n(&t30) { i5e81ecd502428075(l, lid0.wrapping_add(24u32), t30, n32(t22, 3), n32(t23, 3)) } else { Z2 };
	res = j32([t25, t27, t29, t31]);
	return res;
}

/// `k0_item`.
pub(super) unsafe fn i3c557f997ce35a28(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: R<8>, x4: &mut [R<16>; 25], x5: &mut R<8>) -> R<8> {
	let mut x9 = Z8;
	let [mut x6, mut x7, mut x8] = [Z16; 3];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x6 = i14dcb7a8e787edf1(l, lid0, live, t0, t1);
	let t2 = addrs_w(x6, live);
	x7 = i6faf95624718c2a6(l, lid0, live, arg0, arg2);
	let t3 = addrs_w(x7, live);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat((arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t4, t5);
	let t6 = addrs_w(x8, live);
	x9 = i5666b9a2c516bdc8(l, lid0, live, x7);
	let t7 = i2e6e3deea1f06701(l, lid0, live, x9);
	let t8 = i59e26fd0a64bf471(l, lid0, live, x6, x9);
	let t9 = splat(32u32);
	let t10 = t9 * t8;
	let t11 = t7 + t10;
	let t12 = splat(2u32);
	let t13 = t12 * x3;
	let t14 = Z8;
	let t15 = t13 + t14;
	let t16 = splat(4u32);
	let t17 = t16 * t15;
	let t18 = t11 + t17;
	let t19: R<8> = lo(t18);
	let t20 = x6 + cat_w(t19, Z8);
	let t21 = lda_u32(t20, live);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<8>; 1]))[0] = bsl_r(live, t21, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<8>; 1]))[0]);
	let t22 = i33de5162e36263d2(l, lid0, live, arg0, x7, x8, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<8>; 1]))[0]);
	let t23 = iota(0u32);
	let t24 = ix_on(live, t23);
	let t25 = ld_u64((t22.as_ptr() as *const u8) as *const u8, t24, 168);
	(*x4)[0] = bsl_w(live, t25, (*x4)[0]);
	let t26 = ix_on(live, t23);
	let t27 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(8) as *const u8, t26, 168);
	(*x4)[1] = bsl_w(live, t27, (*x4)[1]);
	let t28 = ix_on(live, t23);
	let t29 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(16) as *const u8, t28, 168);
	(*x4)[2] = bsl_w(live, t29, (*x4)[2]);
	let t30 = ix_on(live, t23);
	let t31 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(24) as *const u8, t30, 168);
	(*x4)[3] = bsl_w(live, t31, (*x4)[3]);
	let t32 = ix_on(live, t23);
	let t33 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(32) as *const u8, t32, 168);
	(*x4)[4] = bsl_w(live, t33, (*x4)[4]);
	let t34 = ix_on(live, t23);
	let t35 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(40) as *const u8, t34, 168);
	(*x4)[5] = bsl_w(live, t35, (*x4)[5]);
	let t36 = ix_on(live, t23);
	let t37 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(48) as *const u8, t36, 168);
	(*x4)[6] = bsl_w(live, t37, (*x4)[6]);
	let t38 = ix_on(live, t23);
	let t39 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(56) as *const u8, t38, 168);
	(*x4)[7] = bsl_w(live, t39, (*x4)[7]);
	let t40 = ix_on(live, t23);
	let t41 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(64) as *const u8, t40, 168);
	(*x4)[8] = bsl_w(live, t41, (*x4)[8]);
	let t42 = ix_on(live, t23);
	let t43 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(72) as *const u8, t42, 168);
	(*x4)[9] = bsl_w(live, t43, (*x4)[9]);
	let t44 = ix_on(live, t23);
	let t45 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(80) as *const u8, t44, 168);
	(*x4)[10] = bsl_w(live, t45, (*x4)[10]);
	let t46 = ix_on(live, t23);
	let t47 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(88) as *const u8, t46, 168);
	(*x4)[11] = bsl_w(live, t47, (*x4)[11]);
	let t48 = ix_on(live, t23);
	let t49 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(96) as *const u8, t48, 168);
	(*x4)[12] = bsl_w(live, t49, (*x4)[12]);
	let t50 = ix_on(live, t23);
	let t51 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(104) as *const u8, t50, 168);
	(*x4)[13] = bsl_w(live, t51, (*x4)[13]);
	let t52 = ix_on(live, t23);
	let t53 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(112) as *const u8, t52, 168);
	(*x4)[14] = bsl_w(live, t53, (*x4)[14]);
	let t54 = ix_on(live, t23);
	let t55 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(120) as *const u8, t54, 168);
	(*x4)[15] = bsl_w(live, t55, (*x4)[15]);
	let t56 = ix_on(live, t23);
	let t57 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(128) as *const u8, t56, 168);
	(*x4)[16] = bsl_w(live, t57, (*x4)[16]);
	let t58 = ix_on(live, t23);
	let t59 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(136) as *const u8, t58, 168);
	(*x4)[17] = bsl_w(live, t59, (*x4)[17]);
	let t60 = ix_on(live, t23);
	let t61 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(144) as *const u8, t60, 168);
	(*x4)[18] = bsl_w(live, t61, (*x4)[18]);
	let t62 = ix_on(live, t23);
	let t63 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(152) as *const u8, t62, 168);
	(*x4)[19] = bsl_w(live, t63, (*x4)[19]);
	let t64 = ix_on(live, t23);
	let t65 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(160) as *const u8, t64, 168);
	(*x4)[20] = bsl_w(live, t65, (*x4)[20]);
	let t66 = i7ef0feefc5d3b337(l, lid0, live, x7, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<8>; 1]))[0]);
	(*x4)[21] = bsl_w(live, t66, (*x4)[21]);
	let t67 = x6 + splat64(384u64);
	let t68: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(384u64 as u64 as usize));
	let t69 = ldj_u32(|j| (t68[j] as *const u8) as *const u8);
	let t70 = cat_w(lo(t69), Z8);
	(*x4)[22] = bsl_w(live, t70, (*x4)[22]);
	let t71 = x6 + splat64(388u64);
	let t72: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(388u64 as u64 as usize));
	let t73 = ldj_u32(|j| (t72[j] as *const u8) as *const u8);
	let t74 = cat_w(lo(t73), Z8);
	(*x4)[23] = bsl_w(live, t74, (*x4)[23]);
	let t75 = x6 + splat64(392u64);
	let t76: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(392u64 as u64 as usize));
	let t77 = ldj_u32(|j| (t76[j] as *const u8) as *const u8);
	let t78 = cat_w(lo(t77), Z8);
	(*x4)[24] = bsl_w(live, t78, (*x4)[24]);
	let t79 = i2e6e3deea1f06701(l, lid0, live, x9);
	let t80 = i59e26fd0a64bf471(l, lid0, live, x6, x9);
	let t81 = t9 * t80;
	let t82 = t79 + t81;
	let t83 = t12 * x3;
	let t84 = splat(1u32);
	let t85 = t83 + t84;
	let t86 = t16 * t85;
	let t87 = t82 + t86;
	let t88: R<8> = lo(t87);
	let t89 = x6 + cat_w(t88, Z8);
	res = lda_u32(t89, live);
	return res;
}

/// `ukl_sg_sum_native`.
#[inline]
pub(super) unsafe fn i3c8129a70acec6d3(l: &Launch, lid0: u32, k: R<8>, x0: R<8>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = bits(&live);
	let t1 = words8(x0);
	let mut t2: u32 = 0;
	for j in 0..32 { if (t0 >> j) & 1 != 0 { let (r, x) = (t2, t1[j] as u32); t2 = r.wrapping_add(x); } }
	res = t2 as u32;
	return res;
}

/// `rows_init`.
pub(super) unsafe fn i3ce27ca4b857c9dd(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>, x3: &mut [R<8>; 16], x4: R<8>, x5: u32) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		let t0 = splat(x6);
		let t1 = clt_r(t0, x4);
		let t2 = t1 & live;
		if !any(&t2) { break; }
		let t3 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t4 = splat(255u32);
		let t5 = (*x3)[t3] & t4;
		let t6 = splat(x6.wrapping_mul(776u32));
		let t7 = x2 + t6;
		let t8 = Z8;
		let t9 = t7 + t8;
		let t10: R<8> = lo(t9);
		let t11 = x0 + cat_w(t10, Z8);
		sta_u32(t11, live, t5);
		let t12 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t13 = splat(65540u32);
		let t14 = ceq_r((*x3)[t12], t13);
		let mut t15 = Z8;
		let t16 = live & t14;
		let t17 = live & !t14;
		{
			let t18 = splat((-2147483648i32) as u32);
			t15 = bsl_r(t16, t18, t15);
		}
		{
			let t19 = splat(0i32 as u32);
			t15 = bsl_r(t17, t19, t15);
		}
		let t20 = splat(x6.wrapping_mul(776u32));
		let t21 = x2 + t20;
		let t22 = splat(4u32);
		let t23 = t21 + t22;
		let t24: R<8> = lo(t23);
		let t25 = x0 + cat_w(t24, Z8);
		sta_u32(t25, live, t15);
		let t26 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t27 = splat(8u32);
	let t28 = x1 + t27;
	let t29: R<8> = lo(t28);
	let t30 = x0 + cat_w(t29, Z8);
	let t31 = splat(x5);
	sta_u32(t30, live, t31);
	let t32 = splat(20u32);
	let t33 = x1 + t32;
	let t34: R<8> = lo(t33);
	let t35 = x0 + cat_w(t34, Z8);
	sta_u32(t35, live, x4);
	let t36 = splat(24u32);
	let t37 = x1 + t36;
	let t38 = n32(live, 0);
	if any_n(&t38) { i6501d1d3d2655951(l, lid0, t38, n64(x0, 0), n32(t37, 0), n32(x2, 0), n32(x4, 0), 8u32); }
	let t39 = n32(live, 1);
	if any_n(&t39) { i6501d1d3d2655951(l, lid0.wrapping_add(8u32), t39, n64(x0, 1), n32(t37, 1), n32(x2, 1), n32(x4, 1), 8u32); }
	let t40 = n32(live, 2);
	if any_n(&t40) { i6501d1d3d2655951(l, lid0.wrapping_add(16u32), t40, n64(x0, 2), n32(t37, 2), n32(x2, 2), n32(x4, 2), 8u32); }
	let t41 = n32(live, 3);
	if any_n(&t41) { i6501d1d3d2655951(l, lid0.wrapping_add(24u32), t41, n64(x0, 3), n32(t37, 3), n32(x2, 3), n32(x4, 3), 8u32); }
}

/// `sk_vput`.
pub(super) unsafe fn i3d04a19cad9993a6(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, mut x1: R<8>, mut x2: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	loop {
		let t0 = ge64(x2, splat64(128u64));
		let t1 = t0 & live;
		if !any(&t1) { break; }
		let t2 = x2 | splat64(128u64);
		let t3: R<8> = lo(t2);
		let t4: R<8> = R(core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(255))));
		let t5 = splat(1u32);
		let t6 = x1 + t5;
		let t7 = x1;
		x1 = t6;
		let t8: R<8> = lo(t7);
		let t9 = x0 + cat_w(t8, Z8);
		sta_u8(t9, live, t4);
		x2 = shr64(x2, 7u64 as u32);
	}
	let t10: R<8> = lo(x2);
	let t11: R<8> = R(core::array::from_fn(|r| vandq_u32(t10[r], vdupq_n_u32(255))));
	let t12 = splat(1u32);
	let t13 = x1 + t12;
	let t14 = x1;
	x1 = t13;
	let t15: R<8> = lo(t14);
	let t16 = x0 + cat_w(t15, Z8);
	sta_u8(t16, live, t11);
	res = x1;
	return res;
}

/// `row_is`.
pub(super) unsafe fn i3d1e59c2a5394c84(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	x4 = 0u32;
	x5 = if42ccfb65eb1e3be(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		let t1 = splat_n(x4);
		let t2 = clt_r(t1, x5);
		t0 = t0 & t2;
		if !any_n(&t0) { break; }
		let t3 = splat_n(x4);
		let t4 = i78532fe597dd0a72(l, lid0, t0, x1b, x1i, x2, t3);
		let t5 = splat_n(x4);
		let t6 = i7bc93112cbea6d76(l, lid0, t0, x0b, x0i, x3, t5);
		let t7 = ne64_n(t4, t6);
		let t8 = t0 & t7;
		{
			let t9 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t8, t9, res);
			live = live & !t8;
		}
		let t10 = t0 & live;
		let t11 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any_n(&live) {
		let t12 = splat_n(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t12, res);
		live = live & !live;
	}
	res
}

/// `text_unicode`.
pub(super) unsafe fn i3d2a7a8f78acc55d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: &mut R<2>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
	let t0 = splat_n(a0);
	let t1 = clt_r(x2, t0);
	let t2 = ix_on_n(live, x2);
	let t3 = ld_u8_n(a1 as *const u8, t2, 1);
	let t4 = splat_n(123i32 as u32);
	let t5 = ceq_r(t3, t4);
	let t6 = t1 & t5;
	let t7 = live & t6;
	if any_n(&t7) {
		let t8 = splat_n(1u32);
		let t9 = x2 + t8;
		x3 = bsl_r(t7, t9, x3);
		x4 = bsl_r(t7, x3, x4);
		let mut t10 = t7;
		loop {
			let t11 = bits_n(&t10);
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
			let t18 = ix_on_n(t10, x4);
			let t19 = ld_u8_n(a1 as *const u8, t18, 1);
			let t20 = splat_n(125i32 as u32);
			let t21 = cne_r(t19, t20);
			let t22 = t17 & t21;
			t10 = t10 & t22;
			if !any_n(&t10) { break; }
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
	if any_n(&t30) {
		x3 = bsl_r(t30, x2, x3);
		let t31 = splat64_n(a1 as usize as u64);
		let t32 = i678da9e51b2a9f71(l, lid0, t30, t31, x2, t0, 4u32);
		x5 = bsl_r(t30, t32, x5);
		x4 = bsl_r(t30, t32, x4);
		let t33 = splat_n(4294967295u32);
		let t34 = ceq_r(x4, t33);
		let t35 = t30 & t34;
		{
			res = bsl_r(t35, t33, res);
			live = live & !t35;
		}
	}
	if any_n(&live) {
		let t36 = splat64_n(a1 as usize as u64);
		x6 = ia541472ef2e68ac1(l, lid0, live, t36, x3, x4);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t37 = splat_n(4294967295u32);
		let t38 = ceq_r(x6, t37);
		let t39 = live & t38;
		{
			res = bsl_r(t39, t37, res);
			live = live & !t39;
		}
		if any_n(&live) {
			let t40 = splat_n(55296u32);
			let t41 = cge_r(x6, t40);
			let t42 = splat_n(56320u32);
			let t43 = clt_r(x6, t42);
			let t44 = t41 & t43;
			let t45 = splat_n(1u32);
			let t46 = x5 + t45;
			let t47 = clt_r(t46, t0);
			let t48 = t44 & t47;
			let t49 = ix_on_n(live, x5);
			let t50 = ld_u8_n(a1 as *const u8, t49, 1);
			let t51 = splat_n(92i32 as u32);
			let t52 = ceq_r(t50, t51);
			let t53 = t48 & t52;
			let t54 = x5 + t45;
			let t55 = ix_on_n(live, t54);
			let t56 = ld_u8_n(a1 as *const u8, t55, 1);
			let t57 = splat_n(117i32 as u32);
			let t58 = ceq_r(t56, t57);
			let t59 = t53 & t58;
			let t60 = live & t59;
			if any_n(&t60) {
				let t61 = splat_n(2u32);
				let t62 = x5 + t61;
				x7 = i678da9e51b2a9f71(l, lid0, t60, t36, t62, t0, 4u32);
				let t63 = ceq_r(x7, t37);
				let mut t64 = Z2;
				let t65 = t60 & t63;
				let t66 = t60 & !t63;
				{
					t64 = bsl_r(t65, t37, t64);
				}
				if any_n(&t66) {
					let t67 = x5 + t61;
					let t68: R<2>;
					let t69 = bits_n(&t66);
					if t69.count_ones() <= 2 {
						let t70 = words2(t67);
						let t71 = words2(x7);
						let mut t72 = [0u32; 8];
						let mut t73 = t69;
						while t73 != 0 {
							let j = t73.trailing_zeros() as usize;
							t73 &= t73 - 1;
							let t74 = splat_n(t70[j]);
							let t75 = splat_n(t71[j]);
							let t76 = ia541472ef2e68ac1(l, lid0, splat_n(u32::MAX), t36, t74, t75);
							t72[j] = vgetq_lane_u32::<0>(t76[0]);
						}
						t68 = regs2(t72);
					} else {
						t68 = ia541472ef2e68ac1(l, lid0, t66, t36, t67, x7);
					}
					t64 = bsl_r(t66, t68, t64);
				}
				x8 = t64;
				let t77 = cge_r(x8, t42);
				let t78 = splat_n(57344u32);
				let t79 = clt_r(x8, t78);
				let t80 = t77 & t79;
				let t81 = t60 & t80;
				if any_n(&t81) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t81, x7, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
					let t82 = x6 - t40;
					let t83: R<2> = R(core::array::from_fn(|r| vshlq_u32(t82[r], vdupq_n_s32((10u32 & 31) as i32))));
					let t84 = splat_n(65536u32);
					let t85 = t84 + t83;
					let t86 = x8 - t42;
					let t87 = t85 + t86;
					res = bsl_r(t81, t87, res);
					live = live & !t81;
				}
			}
			if any_n(&live) {
				let t88 = i87c4c6a6821a6a4b(l, lid0, live, x6);
				let mut t89 = Z2;
				let t90 = live & t88;
				let t91 = live & !t88;
				{
					t89 = bsl_r(t90, x6, t89);
				}
				{
					t89 = bsl_r(t91, t37, t89);
				}
				res = bsl_r(live, t89, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `parts_get`.
pub(super) unsafe fn i3d52d7b9f6db0196(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	let t0 = splat_n(8u32);
	let t1 = t0 * x1;
	let t2 = splat_n(336u32);
	let t3 = t2 + t1;
	let t4: R<2> = lo_n(t3);
	let t5 = x0 + cat_w_n(t4, Z2);
	let t6 = addrs_w_n(t5, live);
	res = ldj_u64_n(|j| (t6[j] as *const u8) as *const u8);
	return res;
}

/// `k0_pass_stmts_items_inner`.
pub(super) unsafe fn i3d5a9d41c87c553f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z8;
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
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = i04afffa580980fd5(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `clif_t_mask`.
pub(super) unsafe fn i3da65023e93e3119(l: &Launch, lid0: u32, k: R<8>, x0: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	let t0 = splat(8u32);
	let t1 = cge_r(x0, t0);
	let mut t2 = Z16;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = splat64(!0u64);
		t2 = bsl_w(t3, t5, t2);
	}
	{
		let t6 = x0 * t0;
		let t7: R<8> = lo(t6);
		let t8 = shlv64(splat64(1u64), t7);
		let t9 = t8 - splat64(1u64);
		t2 = bsl_w(t4, t9, t2);
	}
	res = t2;
	return res;
}

/// `rr_sym_at`.
pub(super) unsafe fn i3e68c44dcc5da065(l: &Launch, lid0: u32, k: R<8>, x0: &mut [R<16>; 25], x1: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = (*x0)[2] + splat64(344u64);
	let t1 = lda_u32(t0, live);
	let t2 = (*x0)[2] + splat64(348u64);
	let t3 = lda_u32(t2, live);
	let t4 = t1 + t3;
	let t5 = splat(7u32);
	let t6 = t4 + t5;
	let t7 = splat(!7u32);
	let t8 = t6 & t7;
	let t9 = splat(488u32);
	let t10 = t9 + t8;
	let t11 = splat(8u32);
	let t12 = t11 * x1;
	let t13 = t10 + t12;
	res = cat_w(lo(t13), Z8);
	return res;
}

/// `parts_seal`.
pub(super) unsafe fn i3ea48c9849dcaf3c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut x2: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x2 = 1u32;
	let mut t0 = live;
	loop {
		let t1 = splat_n(x2);
		let t2 = clt_r(t1, x1);
		t0 = t0 & t2;
		if !any_n(&t0) { break; }
		let t3 = x0 + splat64_n(336u32.wrapping_add(8u32.wrapping_mul(x2)) as u64);
		let t4 = addrs_w_n(t3, t0);
		x3 = ldj_u64_n(|j| (t4[j] as *const u8) as *const u8);
		x4 = splat_n(x2);
		let mut t5 = t0;
		loop {
			let t6 = Z2;
			let t7 = cgt_r(x4, t6);
			let t8 = splat_n(1u32);
			let t9 = x4 - t8;
			let t10 = splat_n(8u32);
			let t11 = t10 * t9;
			let t12 = splat_n(336u32);
			let t13 = t12 + t11;
			let t14: R<2> = lo_n(t13);
			let t15 = x0 + cat_w_n(t14, Z2);
			let t16 = addrs_w_n(t15, t5);
			let t17 = ldj_u64_n(|j| (t16[j] as *const u8) as *const u8);
			let t18 = lt64s_n(x3, t17);
			let t19 = t7 & t18;
			t5 = t5 & t19;
			if !any_n(&t5) { break; }
			let t20 = x4 - t8;
			let t21 = t10 * t20;
			let t22 = t12 + t21;
			let t23: R<2> = lo_n(t22);
			let t24 = x0 + cat_w_n(t23, Z2);
			let t25 = addrs_w_n(t24, t5);
			let t26 = ldj_u64_n(|j| (t25[j] as *const u8) as *const u8);
			let t27 = t10 * x4;
			let t28 = t12 + t27;
			let t29: R<2> = lo_n(t28);
			let t30 = x0 + cat_w_n(t29, Z2);
			sta_u64_n(t30, t5, t26);
			let t31 = t5 & live;
			let t32 = x4;
			x4 = x4 + t31;
		}
		let t33 = splat_n(8u32);
		let t34 = t33 * x4;
		let t35 = splat_n(336u32);
		let t36 = t35 + t34;
		let t37: R<2> = lo_n(t36);
		let t38 = x0 + cat_w_n(t37, Z2);
		sta_u64_n(t38, t0, x3);
		let t39 = t0 & live;
		let t40 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	let t41 = Z2;
	x5 = t41;
	x6 = 0u32;
	let mut t42 = live;
	loop {
		let t43 = splat_n(x6);
		let t44 = clt_r(t43, x1);
		t42 = t42 & t44;
		if !any_n(&t42) { break; }
		let t45 = ceq_r(x5, t41);
		let t46 = x0 + splat64_n(336u32.wrapping_add(8u32.wrapping_mul(x6)) as u64);
		let t47 = addrs_w_n(t46, t42);
		let t48 = ldj_u64_n(|j| (t47[j] as *const u8) as *const u8);
		let t49 = splat_n(1u32);
		let t50 = x5 - t49;
		let t51 = splat_n(8u32);
		let t52 = t51 * t50;
		let t53 = splat_n(336u32);
		let t54 = t53 + t52;
		let t55: R<2> = lo_n(t54);
		let t56 = x0 + cat_w_n(t55, Z2);
		let t57 = addrs_w_n(t56, t42);
		let t58 = ldj_u64_n(|j| (t57[j] as *const u8) as *const u8);
		let t59 = ne64_n(t48, t58);
		let t60 = t45 | t59;
		let t61 = t42 & t60;
		{
			let t62 = x0 + splat64_n(336u32.wrapping_add(8u32.wrapping_mul(x6)) as u64);
			let t63 = addrs_w_n(t62, t61);
			let t64 = ldj_u64_n(|j| (t63[j] as *const u8) as *const u8);
			let t65 = x5;
			x5 = x5 - t61;
			let t66 = t51 * t65;
			let t67 = t53 + t66;
			let t68: R<2> = lo_n(t67);
			let t69 = x0 + cat_w_n(t68, Z2);
			sta_u64_n(t69, t61, t64);
		}
		let t70 = t42 & live;
		let t71 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t72 = splat_n(8u32);
	let t73 = t72 * x5;
	let t74 = splat_n(16u32);
	let t75 = t74 + t73;
	let t76 = x0 + splat64_n(320u64);
	let t77 = cat_w_n(lo_n(t75), Z2);
	sta_u64_n(t76, live, t77);
	let t78 = x0 + splat64_n(328u64);
	let t79 = cat_w_n(lo_n(x5), Z2);
	sta_u64_n(t78, live, t79);
	res = x5;
	return res;
}

/// `delta_work`.
pub(super) unsafe fn i3ea4c05cfd1f4bd7(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<4> {
	let [mut x1, mut x2] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	let t0 = addrs_w_n(x0, live);
	x1 = ldj_u64_n(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64_n(8u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	let t3 = x1 - splat64_n(1u64);
	let t4 = t3 * splat64_n(32u64);
	x2 = t1 + t4;
	let t5 = addrs_w_n(x2, live);
	let t6 = ne64_n(x1, splat64_n(0u64));
	let t7 = ldj_u32_n(|j| (t5[j] as *const u8) as *const u8);
	let t8 = splat_n(4294967295u32);
	let t9 = ceq_r(t7, t8);
	let t10 = t6 & t9;
	let mut t11 = Z4;
	let t12 = live & t10;
	let t13 = live & !t10;
	{
		let t14 = x2 + splat64_n(16u64);
		let t15: [usize; 8] = core::array::from_fn(|j| t5[j].wrapping_add(16u64 as u64 as usize));
		let t16 = ldj_u64_n(|j| (t15[j] as *const u8) as *const u8);
		let t17 = t16 + splat64_n(320u64);
		t11 = bsl_w_n(t12, t17, t11);
	}
	{
		let t18 = splat64_n(0u64);
		t11 = bsl_w_n(t13, t18, t11);
	}
	res = t11;
	return res;
}

/// `phase_ixoffs`.
pub(super) unsafe fn i3ea78fc24a20253d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<2>, x4: R<2>) {
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z2; 7];
	let mut live = k;
	if !any_n(&live) { return; }
	let t0 = iota_n(x2i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u32_n(x2b.wrapping_add(196u64 as usize) as *const u8, t1, 200);
	let t3 = splat_n(1u32);
	let t4 = t2 + t3;
	let mut t5x = [0u32; 8];
	let mut t5y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t5x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t5y.as_mut_ptr().add(4 * r), t4[r]); }
	for j in 0..8 { t5x[j] = (t5x[j] as u32).checked_div(t5y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t5x.as_ptr().add(0)), vld1q_u32(t5x.as_ptr().add(4))]);
	let t6 = ix_on_n(live, t0);
	let t7 = ld_u32_n(x2b.wrapping_add(196u64 as usize) as *const u8, t6, 200);
	let t8 = t7 + t3;
	let mut t9x = [0u32; 8];
	let mut t9y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t9x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t9y.as_mut_ptr().add(4 * r), t8[r]); }
	for j in 0..8 { t9x[j] = (t9x[j] as u32).checked_rem(t9y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t9x.as_ptr().add(0)), vld1q_u32(t9x.as_ptr().add(4))]);
	x7 = i5933340d865e3407(l, lid0, live, x0, x2b, x2i, x5);
	let t10 = id524327782914069(l, lid0, live, x0, x2b, x2i, x5);
	let t11 = live & t10;
	{
		live = live & !t11;
	}
	if any_n(&live) {
		x8 = Z2;
		let t12 = ix_on_n(live, t0);
		x9 = ld_u32_n(x2b.wrapping_add(188u64 as usize) as *const u8, t12, 200);
		let mut t13 = live;
		loop {
			let t14 = bits_n(&t13);
			if t14.count_ones() <= 2 {
				let mut t15 = t14;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16 = words2(x3);
					let mut x3_j: u32 = t16[j];
					let t17 = words2(x5);
					let mut x5_j: u32 = t17[j];
					let t18 = words2(x6);
					let mut x6_j: u32 = t18[j];
					let t19 = words2(x8);
					let mut x8_j: u32 = t19[j];
					let t20 = words2(x9);
					let mut x9_j: u32 = t20[j];
					let t21 = words2(x10);
					let mut x10_j: u32 = t21[j];
					let t22 = words2(x11);
					let mut x11_j: u32 = t22[j];
					loop {
						if !(x8_j < x9_j) { break; }
						x10_j = x8_j.wrapping_add(x9_j).checked_div(2u32).unwrap_or(0);
						x11_j = ((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x3_j.wrapping_add(4u32.wrapping_mul(x5_j.wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as usize as u64) as u64).wrapping_add(188u64) as *const u32).read_unaligned()).wrapping_add(x10_j))) as u64) as usize) as *const u32).read_unaligned();
						if (((((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(40))) as usize as u64) as *const *const u8).read_unaligned().wrapping_add(((((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(40))) as usize as u64)) as u64)).wrapping_add(20u64) as *const u32).read_unaligned()).wrapping_add((8u32).wrapping_mul(x11_j))) as u64) as usize) as *const u64).read_unaligned()) as u32)) & (((((((((x2b as *const u8).wrapping_add((((x2i).wrapping_add(j as u32)) as usize).wrapping_mul(200))) as usize as u64)) as u64)).wrapping_add(196u64) as *const u32).read_unaligned()).wrapping_sub(1u32)))) < (x6_j)) {
							x8_j = x10_j.wrapping_add(1u32);
						} else {
							x9_j = x10_j;
						}
					}
					let mut t23 = words2(x8);
					t23[j] = x8_j as u32;
					x8 = regs2(t23);
					let mut t24 = words2(x9);
					t24[j] = x9_j as u32;
					x9 = regs2(t24);
					let mut t25 = words2(x10);
					t25[j] = x10_j as u32;
					x10 = regs2(t25);
					let mut t26 = words2(x11);
					t26[j] = x11_j as u32;
					x11 = regs2(t26);
				}
				break;
			}
			let t27 = clt_r(x8, x9);
			t13 = t13 & t27;
			if !any_n(&t13) { break; }
			let t28 = x8 + x9;
			x10 = R(core::array::from_fn(|r| vshlq_u32(t28[r], vdupq_n_s32(-1))));
			let t29 = iota_n(x1i);
			let t30 = ix_on_n(t13, t29);
			let t31 = ld_u64_n(x1b as *const u8, t30, 40);
			let t32 = ix_on_n(t13, t0);
			let t33 = ld_u32_n(x2b.wrapping_add(188u64 as usize) as *const u8, t32, 200);
			let t34 = x5 * t33;
			let t35 = t34 + x10;
			let t36 = splat_n(4u32);
			let t37 = t36 * t35;
			let t38 = x3 + t37;
			let t39: R<2> = lo_n(t38);
			let t40 = t31 + cat_w_n(t39, Z2);
			let t41 = addrs_w_n(t40, t13);
			x11 = ldj_u32_n(|j| (t41[j] as *const u8) as *const u8);
			let t42 = ix_on_n(t13, t29);
			let t43 = ld_u64_n(x1b as *const u8, t42, 40);
			let t44 = ix_on_n(t13, t29);
			let t45 = ld_u32_n(x1b.wrapping_add(20u64 as usize) as *const u8, t44, 40);
			let t46 = splat_n(8u32);
			let t47 = t46 * x11;
			let t48 = t45 + t47;
			let t49: R<2> = lo_n(t48);
			let t50 = t43 + cat_w_n(t49, Z2);
			let t51 = addrs_w_n(t50, t13);
			let t52 = ldj_u64_n(|j| (t51[j] as *const u8) as *const u8);
			let t53: R<2> = lo_n(t52);
			let t54 = ix_on_n(t13, t0);
			let t55 = ld_u32_n(x2b.wrapping_add(196u64 as usize) as *const u8, t54, 200);
			let t56 = t55 - t3;
			let t57 = t53 & t56;
			let t58 = clt_r(t57, x6);
			let t59 = t13 & t58;
			{
				let t60 = x10 + t3;
				x8 = bsl_r(t59, t60, x8);
			}
			let t61 = t13 & !t58;
			{
				x9 = bsl_r(t61, x10, x9);
			}
		}
		let t62 = splat_n(32u32);
		let t63 = x7 + t62;
		let t64 = ie7218ad1dca5d62b(l, lid0, live, x0, t63, 4u32);
		let t65 = splat_n(4u32);
		let t66 = t65 * x6;
		let t67 = t64 + t66;
		let t68: R<2> = lo_n(t67);
		let t69 = x0 + cat_w_n(t68, Z2);
		sta_u32_n(t69, live, x8);
	}
}

/// `ukl_tg_exclusive_sum`.
pub(super) unsafe fn i3ebf1609fc7aaec5(l: &Launch, lid0: u32, k: R<8>, x0: R<8>, x1: u32, x2: u32, arg8: *const u8) -> [[u8; 8]; 32] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x8, mut x9, mut x10, mut x11, mut x12, mut x7_0, mut x7_4] = [Z8; 7];
	let mut live = k;
	let mut res: [[u8; 8]; 32] = [[0u8; 8]; 32];
	if !any(&live) { return res; }
	x4 = x1 & 31u32;
	x5 = x1 >> 5;
	x6 = x2.checked_div(32u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		x8 = Z8;
		let t0 = iota(x4);
		x9 = i17f6d0e8ae24033d(l, lid0, live, x0, t0, &mut x8);
		x7_0 = x9 - x0;
		x7_4 = x8;
		let mut t1 = [[0u8; 8]; 32];
		let t2 = words8(x7_0);
		let t3 = words8(x7_4);
		for j in 0..32 { (t1[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t2[j]); (t1[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t3[j]); }
		for j in 0..32 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		return res;
	}
	let t4 = iota(x4);
	x10 = i8e3e002bb8e55d99(l, lid0, live, x0, t4);
	let t5 = splat(31u32);
	let t6 = ceq_r(t4, t5);
	let t7 = live & t6;
	{
		let t8 = bits(&t7);
		if t8 != 0 {
		    let j = 31 - t8.leading_zeros() as usize;
		    (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(x10)[j]);
		}
	}
	i69f5de72baf24582(l, lid0, live);
	if ((x6) <= (32u32)) {
		let t9 = splat(x6);
		let t10 = clt_r(t4, t9);
		let mut t11 = Z8;
		let t12 = live & t10;
		let t13 = live & !t10;
		if any(&t12) {
			let mut t14: R<8>;
			if all(&t12) {
				let t15 = (arg8 as *const u32).add(x4 as usize);
				t14 = R([vld1q_u32(t15.add(0)), vld1q_u32(t15.add(4)), vld1q_u32(t15.add(8)), vld1q_u32(t15.add(12)), vld1q_u32(t15.add(16)), vld1q_u32(t15.add(20)), vld1q_u32(t15.add(24)), vld1q_u32(t15.add(28))]);
			} else {
				let t16 = ix_on(t12, t4);
				let t17 = arg8 as *const u32;
				let mut t18 = Z8;
				let t19 = words8(t16);
				t18 = ldj_u32(|j| t17.add(t19[j] as usize) as *const u8);
				t14 = t18;
			}
			t11 = bsl_r(t12, t14, t11);
		}
		{
			let t20 = Z8;
			t11 = bsl_r(t13, t20, t11);
		}
		x11 = t11;
		x12 = i8e3e002bb8e55d99(l, lid0, live, x11, t4);
		let t21 = x12 - x11;
		let t22 = splat(x5);
		let t23 = i8576257fb07856a1(l, lid0, live, t21, t22);
		let t24 = t23 + x10;
		x7_0 = t24 - x0;
		x7_4 = i8576257fb07856a1(l, lid0, live, x12, t5);
	} else {
		let t25 = iota(x1);
		let t26 = Z8;
		let t27 = ceq_r(t25, t26);
		let t28 = live & t27;
		{
			x13 = 0u32;
			x14 = 0u32;
			loop {
				if !(x14 < x6) { break; }
				x15 = (arg8.wrapping_add((x14 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				if any(&t28) { (arg8.wrapping_add((x14 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x13); }
				x13 = x13.wrapping_add(x15);
				let t29 = x14;
				x14 = x14.wrapping_add(1u32);
			}
			if any(&t28) { (arg8.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x13); }
		}
		i69f5de72baf24582(l, lid0, live);
		let t30 = splat((arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t31 = t30 + x10;
		x7_0 = t31 - x0;
		x7_4 = splat((arg8.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	}
	i69f5de72baf24582(l, lid0, live);
	let mut t32 = [[0u8; 8]; 32];
	let t33 = words8(x7_0);
	let t34 = words8(x7_4);
	for j in 0..32 { (t32[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t33[j]); (t32[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t34[j]); }
	for j in 0..32 { { res[j] = (((t32.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `blob_find`.
pub(super) unsafe fn i3f870b79ad2710da(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: &mut [R<4>; 4], x3b: *const u8, x3i: u32) -> R<2> {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = if12dd258eb9f1f5e(l, lid0, live, arg0, x1, 0u32, (*x2)[t0]);
	let t2 = iota_n(0u32);
	let t3: R<2> = R(core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(112))));
	let t4: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(112))));
	let t5 = cat_w_n(lo_n(t3), lo_n(t4));
	let t6 = splat64_n((t1.as_ptr() as *const u8) as usize as u64) + t5;
	let t7 = cat_w_n(lo_n(t6), hi_n(t6));
	x5 = i33183f364c123fd5(l, lid0, live, t7);
	let mut t8 = live;
	loop {
		let t9 = splat_n(4294967295u32);
		let t10 = cne_r(x5, t9);
		t8 = t8 & t10;
		if !any_n(&t8) { break; }
		let mut t11 = Z2;
		x6 = splat_n(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t12 = t8;
		loop {
			let t13: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[r])));
			t12 = t12 & t13;
			if !any_n(&t12) { break; }
			let t14 = splat64_n(arg0 as usize as u64);
			let t15 = splat_n(x1);
			let t16 = splat_n(x7);
			let t17 = if0e0c479d421a846(l, lid0, t12, t14, t15, x5, t16);
			let t18 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t19 = eq64_n(t17, (*x2)[t18]);
			x6 = bsl_r(t12, t19, x6);
			let t20 = t12 & live;
			let t21 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t22 = !x6;
		let t23 = t8 & t22;
		if any_n(&t23) {
			t11 = t11 | t23;
		}
		let t24: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t8[r], live[r]), t11[r])));
		if any_n(&t24) {
			let t25 = splat64_n(arg0 as usize as u64);
			let t26 = splat_n(x1);
			let t27 = splat_n(4u32);
			let t28 = if0e0c479d421a846(l, lid0, t24, t25, t26, x5, t27);
			let t29: R<2> = lo_n(t28);
			let t30 = iota_n(x3i);
			let t31 = words2(t30);
			stj_u32_n(t24, t29, |j| (x3b as *mut u8).add(t31[j] as usize * 24));
			let t32 = splat64_n(arg0 as usize as u64);
			let t33 = splat_n(x1);
			let t34 = splat_n(5u32);
			let t35 = if0e0c479d421a846(l, lid0, t24, t32, t33, x5, t34);
			let t36 = words2(t30);
			stj_u64_n(t24, t35, |j| (x3b.wrapping_add(8u64 as usize) as *mut u8).add(t36[j] as usize * 24));
			let t37 = splat64_n(arg0 as usize as u64);
			let t38 = splat_n(x1);
			let t39 = splat_n(6u32);
			let t40 = if0e0c479d421a846(l, lid0, t24, t37, t38, x5, t39);
			let t41 = words2(t30);
			stj_u64_n(t24, t40, |j| (x3b.wrapping_add(16u64 as usize) as *mut u8).add(t41[j] as usize * 24));
			let t42 = splat_n(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t24, t42, res);
			live = live & !t24;
		}
		let t43 = t8 & live;
		let t44: R<2> = R(core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(112))));
		let t45: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(112))));
		let t46 = cat_w_n(lo_n(t44), lo_n(t45));
		let t47 = splat64_n((t1.as_ptr() as *const u8) as usize as u64) + t46;
		let t48 = cat_w_n(lo_n(t47), hi_n(t47));
		let t49 = i33183f364c123fd5(l, lid0, t43, t48);
		x5 = bsl_r(t43, t49, x5);
		t8 = t8 & live;
	}
	if any_n(&live) {
		let t50 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t50, res);
		live = live & !live;
	}
	res
}


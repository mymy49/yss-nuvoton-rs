// Copyright (c) 2026 Yoon-Ki Hong
//
// This file is subject to the terms and conditions of the MIT License.
// See the file "LICENSE" in the main directory of this archive for more details.

//! Nuvoton System Manager (`SYS`) register block definition.
//!
//! Layout verified against `M251_v1.svd` (`SYS_GPA_MFPL`..`SYS_GPF_MFOS`).
//!
//! # Notes
//!
//! - Author: Yoon-Ki Hong

use volatile_register::RW;

/// Memory-mapped register block for the Nuvoton System Manager (`SYS`).
#[allow(dead_code)]
#[repr(C)]
pub struct SysRegs
{
	/// `0x00..0x2C`: System identification, reset, and control registers (reserved for future expansion).
	_reserved0: [u32; 12],
	/// `0x30..0x5C`: Multi-function pin control registers (`gp_mfp[port][0]` = MFPL, `gp_mfp[port][1]` = MFPH).
	pub gp_mfp: [[RW<u32>; 2]; 6],
	/// `0x60..0x7C`: Reserved gap between `SYS_GPF_MFPH` and `SYS_GPA_MFOS`.
	_reserved1: [u32; 8],
	/// `0x80..0x94`: Multi-function output select registers (`SYS_GPA_MFOS`..`SYS_GPF_MFOS`).
	pub gp_mfos: [RW<u32>; 6],
}

// Compile-time offset verification against M251_v1.svd.
const _: () = assert!(core::mem::offset_of!(SysRegs, gp_mfp) == 0x30);
const _: () = assert!(core::mem::offset_of!(SysRegs, gp_mfos) == 0x80);

// Copyright (c) 2026 Yoon-Ki Hong
//
// This file is subject to the terms and conditions of the MIT License.
// See the file "LICENSE" in the main directory of this archive for more details.

//! Nuvoton System Clock Controller (`CLK`) register block definition.
//!
//! Layout verified against `M251_v1.svd` (`CLK_PWRCTL`..`CLK_HXTFSEL`).
//!
//! # Notes
//!
//! - Author: Yoon-Ki Hong

use volatile_register::{RO, RW};

/// `CLK_AHBCLK` bit positions for GPIO port clock gating (`PA`..`PF`).
#[allow(dead_code)]
pub mod ahbclk_bit
{
	/// GPIO Port A clock enable bit (`GPACKEN`, bit 24).
	pub const GPA: u32 = 24;
	/// GPIO Port B clock enable bit (`GPBCKEN`, bit 25).
	pub const GPB: u32 = 25;
	/// GPIO Port C clock enable bit (`GPCCKEN`, bit 26).
	pub const GPC: u32 = 26;
	/// GPIO Port D clock enable bit (`GPDCKEN`, bit 27).
	pub const GPD: u32 = 27;
	/// GPIO Port E clock enable bit (`GPECKEN`, bit 28).
	pub const GPE: u32 = 28;
	/// GPIO Port F clock enable bit (`GPFCKEN`, bit 29).
	pub const GPF: u32 = 29;
}

/// Memory-mapped register block for the Nuvoton Clock Controller (`CLK`).
#[allow(dead_code)]
#[repr(C)]
pub struct ClkRegs
{
	/// `0x00`: System Power-down Control (`CLK_PWRCTL`).
	pub pwrctl: RW<u32>,
	/// `0x04`: AHB Devices Clock Enable Control (`CLK_AHBCLK`).
	pub ahbclk: RW<u32>,
	/// `0x08`: APB Devices Clock Enable Control 0 (`CLK_APBCLK0`).
	pub apbclk0: RW<u32>,
	/// `0x0C`: APB Devices Clock Enable Control 1 (`CLK_APBCLK1`).
	pub apbclk1: RW<u32>,
	/// `0x10`: Clock Source Select Control 0 (`CLK_CLKSEL0`).
	pub clksel0: RW<u32>,
	/// `0x14`: Clock Source Select Control 1 (`CLK_CLKSEL1`).
	pub clksel1: RW<u32>,
	/// `0x18`: Clock Source Select Control 2 (`CLK_CLKSEL2`).
	pub clksel2: RW<u32>,
	/// `0x1C`: Clock Source Select Control 3 (`CLK_CLKSEL3`).
	pub clksel3: RW<u32>,
	/// `0x20`: Clock Divider Number 0 (`CLK_CLKDIV0`).
	pub clkdiv0: RW<u32>,
	/// `0x24`: Clock Divider Number 1 (`CLK_CLKDIV1`).
	pub clkdiv1: RW<u32>,
	/// `0x28..0x2C`: Reserved padding.
	_reserved0: [u32; 2],
	/// `0x30`: Clock Divider Number 4 (`CLK_CLKDIV4`).
	pub clkdiv4: RW<u32>,
	/// `0x34`: APB Clock Divider (`CLK_PCLKDIV`).
	pub pclkdiv: RW<u32>,
	/// `0x38..0x3C`: Reserved padding.
	_reserved1: [u32; 2],
	/// `0x40`: PLL Control (`CLK_PLLCTL`).
	pub pllctl: RW<u32>,
	/// `0x44..0x4C`: Reserved padding.
	_reserved2: [u32; 3],
	/// `0x50`: Clock Status Monitor (`CLK_STATUS`, read-only).
	pub status: RO<u32>,
	/// `0x54..0x5C`: Reserved padding.
	_reserved3: [u32; 3],
	/// `0x60`: Clock Output Control (`CLK_CLKOCTL`).
	pub clkoctl: RW<u32>,
	/// `0x64..0x6C`: Reserved padding.
	_reserved4: [u32; 3],
	/// `0x70`: Clock Fail Detector Control (`CLK_CLKDCTL`).
	pub clkdctl: RW<u32>,
	/// `0x74`: Clock Fail Detector Status (`CLK_CLKDSTS`).
	pub clkdsts: RW<u32>,
	/// `0x78`: Clock Frequency Detector Upper Boundary (`CLK_CDUPB`).
	pub cdupb: RW<u32>,
	/// `0x7C`: Clock Frequency Detector Lower Boundary (`CLK_CDLOWB`).
	pub cdlowb: RW<u32>,
	/// `0x80..0x8C`: Reserved padding.
	_reserved5: [u32; 4],
	/// `0x90`: Power Manager Control (`CLK_PMUCTL`).
	pub pmuctl: RW<u32>,
	/// `0x94`: Power Manager Status (`CLK_PMUSTS`).
	pub pmusts: RW<u32>,
	/// `0x98..0xB0`: Reserved padding.
	_reserved6: [u32; 7],
	/// `0xB4`: HXT Filter Select (`CLK_HXTFSEL`).
	pub hxtfsel: RW<u32>,
}

// Compile-time offset verification against M251_v1.svd.
const _: () = assert!(core::mem::offset_of!(ClkRegs, pwrctl) == 0x00);
const _: () = assert!(core::mem::offset_of!(ClkRegs, ahbclk) == 0x04);
const _: () = assert!(core::mem::offset_of!(ClkRegs, clkdiv4) == 0x30);
const _: () = assert!(core::mem::offset_of!(ClkRegs, pllctl) == 0x40);
const _: () = assert!(core::mem::offset_of!(ClkRegs, status) == 0x50);
const _: () = assert!(core::mem::offset_of!(ClkRegs, clkoctl) == 0x60);
const _: () = assert!(core::mem::offset_of!(ClkRegs, clkdctl) == 0x70);
const _: () = assert!(core::mem::offset_of!(ClkRegs, pmuctl) == 0x90);
const _: () = assert!(core::mem::offset_of!(ClkRegs, hxtfsel) == 0xB4);

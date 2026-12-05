// Copyright (c) 2026 Yoon-Ki Hong
//
// This file is subject to the terms and conditions of the MIT License.
// See the file "LICENSE" in the main directory of this archive for more details.

//! Nuvoton GPIO port and atomic Pin Data I/O (PDIO) register block definitions.
//!
//! Layout verified against `M251_v1.svd` (`PA_MODE`..`PA_PUSEL`).
//!
//! # Notes
//!
//! - Author: Yoon-Ki Hong

use volatile_register::{RO, RW};

/// Memory-mapped register block for a single Nuvoton GPIO port (`PA`..`PF`).
#[allow(dead_code)]
#[repr(C)]
pub struct GpioPortRegs
{
	/// `0x00`: I/O Mode Control (`Px_MODE`, 2 bits per pin).
	pub mode: RW<u32>,
	/// `0x04`: Digital Input Path Disable Control (`Px_DINOFF`).
	pub dinoff: RW<u32>,
	/// `0x08`: Data Output Value (`Px_DOUT`).
	pub dout: RW<u32>,
	/// `0x0C`: Data Output Write Mask (`Px_DATMSK`).
	pub datmsk: RW<u32>,
	/// `0x10`: Pin Value (`Px_PIN`, read-only).
	pub pin: RO<u32>,
	/// `0x14`: De-Bounce Enable Control (`Px_DBEN`).
	pub dben: RW<u32>,
	/// `0x18`: Interrupt Trigger Type Control (`Px_INTTYPE`).
	pub inttype: RW<u32>,
	/// `0x1C`: Interrupt Enable Control (`Px_INTEN`).
	pub inten: RW<u32>,
	/// `0x20`: Interrupt Source Flag (`Px_INTSRC`).
	pub intsrc: RW<u32>,
	/// `0x24`: Input Schmitt Trigger Enable (`Px_SMTEN`).
	pub smten: RW<u32>,
	/// `0x28`: High Slew Rate Control (`Px_SLEWCTL`, 2 bits per pin).
	pub slewctl: RW<u32>,
	/// `0x2C`: Reserved padding.
	_reserved0: u32,
	/// `0x30`: Pull-up and Pull-down Selection (`Px_PUSEL`, 2 bits per pin).
	pub pusel: RW<u32>,
}

/// Atomic single-pin Data I/O register array (`Px0_PDIO`..`Px15_PDIO`) at `port_base + 0x800`.
#[repr(C)]
pub struct GpioPdioRegs
{
	/// Single-pin data I/O registers (`pdio[pin]` maps to pin `0..=15`).
	pub pdio: [RW<u32>; 16],
}

// Compile-time offset verification against M251_v1.svd.
const _: () = assert!(core::mem::offset_of!(GpioPortRegs, mode) == 0x00);
const _: () = assert!(core::mem::offset_of!(GpioPortRegs, dout) == 0x08);
const _: () = assert!(core::mem::offset_of!(GpioPortRegs, pin) == 0x10);
const _: () = assert!(core::mem::offset_of!(GpioPortRegs, slewctl) == 0x28);
const _: () = assert!(core::mem::offset_of!(GpioPortRegs, pusel) == 0x30);

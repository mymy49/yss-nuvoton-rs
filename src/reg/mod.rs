// Copyright (c) 2026 Yoon-Ki Hong
//
// This file is subject to the terms and conditions of the MIT License.
// See the file "LICENSE" in the main directory of this archive for more details.

//! Hardware register block definitions and peripheral base addresses for Nuvoton MCUs.
//!
//! # Notes
//!
//! - Author: Yoon-Ki Hong

/// System Clock Controller (CLK) register block definitions.
pub mod clk;

/// GPIO port and atomic PDIO register block definitions.
pub mod gpio;

/// System Manager (SYS) register block definitions (MFP, MFOS, etc.).
pub mod sys;

/// Base address of the M251 System Manager (SYS) register block.
#[cfg(feature = "m251")]
pub const SYS_BASE: usize = 0x4000_0000;

/// Base address of the M251 Clock Controller (CLK) register block.
#[cfg(feature = "m251")]
pub const CLK_BASE: usize = 0x4000_0200;

/// Base address of the M251 GPIO register block (`0x40` bytes per port).
#[cfg(feature = "m251")]
pub const GPIO_BASE: usize = 0x4000_4000;

/// Address stride between consecutive GPIO port blocks (`PA`..`PF`).
#[cfg(feature = "m251")]
pub const GPIO_PORT_STRIDE: usize = 0x40;

/// Offset from a GPIO port base to its atomic Pin Data I/O (`Pxn_PDIO`) block.
#[cfg(feature = "m251")]
pub const GPIO_PDIO_OFFSET: usize = 0x800;

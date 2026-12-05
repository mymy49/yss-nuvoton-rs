// Copyright (c) 2026 Yoon-Ki Hong
//
// This file is subject to the terms and conditions of the MIT License.
// See the file "LICENSE" in the main directory of this archive for more details.

//! Global peripheral instances for Nuvoton NuMicro MCUs.
//!
//! # Notes
//!
//! - Author: Yoon-Ki Hong

/// Global GPIO port instances (`GPIO_A`..`GPIO_F`).
pub mod gpio;

/// Re-exported GPIO port instances.
#[cfg(feature = "m251")]
pub use gpio::{GPIO_A, GPIO_B, GPIO_C, GPIO_D, GPIO_E, GPIO_F};

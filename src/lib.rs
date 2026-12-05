// Copyright (c) 2026 Yoon-Ki Hong
//
// This file is subject to the terms and conditions of the MIT License.
// See the file "LICENSE" in the main directory of this archive for more details.

//! Nuvoton NuMicro MCU peripheral drivers for the YSS RTOS kernel.
//!
//! Implements the abstract driver traits defined in `yss::drv` for Nuvoton
//! NuMicro families (such as M251).
//!
//! # Notes
//!
//! - Author: Yoon-Ki Hong

#![no_std]

/// Nuvoton GPIO peripheral driver implementation.
pub mod gpio;

/// Re-exported GPIO driver types.
pub use gpio::{GpioError, NuvotonGpio, OutputConfig, OutputType, Port, SlewRate};

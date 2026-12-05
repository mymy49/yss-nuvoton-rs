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

/// Hardware MMIO register block definitions.
pub(crate) mod reg;

/// Peripheral driver implementations (`driver::gpio`, etc.).
pub mod driver;

/// Global peripheral driver instances (`instance::GPIO_A`, etc.).
pub mod instance;

/// Re-exported GPIO driver types.
pub use driver::gpio::{GpioError, NuvotonGpio, OutputConfig, OutputType, Port, SlewRate};

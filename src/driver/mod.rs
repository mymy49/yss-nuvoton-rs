// Copyright (c) 2026 Yoon-Ki Hong
//
// This file is subject to the terms and conditions of the MIT License.
// See the file "LICENSE" in the main directory of this archive for more details.

//! Nuvoton NuMicro peripheral driver implementations.
//!
//! # Notes
//!
//! - Author: Yoon-Ki Hong

/// Nuvoton GPIO peripheral driver implementation.
pub mod gpio;

/// Re-exported GPIO driver types.
pub use gpio::{GpioError, NuvotonGpio, OutputConfig, OutputType, Port, SlewRate};

// Copyright (c) 2026 Yoon-Ki Hong
//
// This file is subject to the terms and conditions of the MIT License.
// See the file "LICENSE" in the main directory of this archive for more details.

//! Global Nuvoton GPIO peripheral instances (`GPIO_A`..`GPIO_F`).
//!
//! Unreferenced `static` instances are automatically discarded by the linker
//! (`--gc-sections`), incurring zero RAM/Flash overhead when unused.
//!
//! # Notes
//!
//! - Author: Yoon-Ki Hong

#[cfg(feature = "m251")]
use yss::drv::DrvSetup;

#[cfg(feature = "m251")]
use crate::driver::gpio::{NuvotonGpio, Port};
#[cfg(feature = "m251")]
use crate::reg::CLK_BASE;
#[cfg(feature = "m251")]
use crate::reg::clk::{ClkRegs, ahbclk_bit};

/// Enables or disables the AHB clock gate for a GPIO port in `CLK_AHBCLK`.
#[cfg(feature = "m251")]
fn set_gpio_clock<const BIT: u32>(en: bool)
{
	critical_section::with(|_|
	{
		unsafe
		{
			let clk = &*(CLK_BASE as *const ClkRegs);
			clk.ahbclk.modify(|v|
			{
				if en { v | (1 << BIT) } else { v & !(1 << BIT) }
			});
		}
	});
}

/// Helper building a [`DrvSetup`] with the given `CLK_AHBCLK` enable bit.
#[cfg(feature = "m251")]
const fn gpio_drv_setup<const BIT: u32>() -> DrvSetup
{
	DrvSetup
	{
		clock_func: Some(set_gpio_clock::<BIT>),
		nvic_func: None,
		reset_func: None,
		get_clock_func: None,
	}
}

/// Global GPIO Port A driver instance (`0x4000_4000`).
#[cfg(feature = "m251")]
pub static GPIO_A: NuvotonGpio = NuvotonGpio::with_setup(Port::PA, gpio_drv_setup::<{ ahbclk_bit::GPA }>());

/// Global GPIO Port B driver instance (`0x4000_4040`).
#[cfg(feature = "m251")]
pub static GPIO_B: NuvotonGpio = NuvotonGpio::with_setup(Port::PB, gpio_drv_setup::<{ ahbclk_bit::GPB }>());

/// Global GPIO Port C driver instance (`0x4000_4080`).
#[cfg(feature = "m251")]
pub static GPIO_C: NuvotonGpio = NuvotonGpio::with_setup(Port::PC, gpio_drv_setup::<{ ahbclk_bit::GPC }>());

/// Global GPIO Port D driver instance (`0x4000_40C0`).
#[cfg(feature = "m251")]
pub static GPIO_D: NuvotonGpio = NuvotonGpio::with_setup(Port::PD, gpio_drv_setup::<{ ahbclk_bit::GPD }>());

/// Global GPIO Port E driver instance (`0x4000_4100`).
#[cfg(feature = "m251")]
pub static GPIO_E: NuvotonGpio = NuvotonGpio::with_setup(Port::PE, gpio_drv_setup::<{ ahbclk_bit::GPE }>());

/// Global GPIO Port F driver instance (`0x4000_4140`).
#[cfg(feature = "m251")]
pub static GPIO_F: NuvotonGpio = NuvotonGpio::with_setup(Port::PF, gpio_drv_setup::<{ ahbclk_bit::GPF }>());

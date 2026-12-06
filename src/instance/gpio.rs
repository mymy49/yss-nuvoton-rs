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

/// M251 NVIC external IRQ numbers for GPIO ports (`PA`..`PF`).
#[cfg(feature = "m251")]
pub mod irq
{
	/// GPIO Port A interrupt number (`GPA_IRQn`).
	pub const GPA: u16 = 16;
	/// GPIO Port B interrupt number (`GPB_IRQn`).
	pub const GPB: u16 = 17;
	/// GPIO Port C interrupt number (`GPC_IRQn`).
	pub const GPC: u16 = 18;
	/// GPIO Port D interrupt number (`GPD_IRQn`).
	pub const GPD: u16 = 19;
	/// GPIO Port E interrupt number (`GPE_IRQn`).
	pub const GPE: u16 = 20;
	/// GPIO Port F interrupt number (`GPF_IRQn`).
	pub const GPF: u16 = 21;
}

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

/// Enables or disables the NVIC interrupt line for a GPIO port.
#[cfg(feature = "m251")]
fn set_gpio_nvic<const IRQ: u16>(en: bool)
{
	yss::nvic::enable_irq(IRQ, en);
}

/// Helper building a [`DrvSetup`] with the given `CLK_AHBCLK` enable bit and NVIC IRQ number.
#[cfg(feature = "m251")]
const fn gpio_drv_setup<const CLK_BIT: u32, const IRQ: u16>() -> DrvSetup
{
	DrvSetup
	{
		clock_func: Some(set_gpio_clock::<CLK_BIT>),
		nvic_func: Some(set_gpio_nvic::<IRQ>),
		reset_func: None,
		get_clock_func: None,
	}
}

/// Global GPIO Port A driver instance (`0x4000_4000`, `GPA_IRQn = 16`).
#[cfg(feature = "m251")]
pub static GPIO_A: NuvotonGpio = NuvotonGpio::with_setup(
	Port::PA,
	gpio_drv_setup::<{ ahbclk_bit::GPA }, { irq::GPA }>(),
);

/// Global GPIO Port B driver instance (`0x4000_4040`, `GPB_IRQn = 17`).
#[cfg(feature = "m251")]
pub static GPIO_B: NuvotonGpio = NuvotonGpio::with_setup(
	Port::PB,
	gpio_drv_setup::<{ ahbclk_bit::GPB }, { irq::GPB }>(),
);

/// Global GPIO Port C driver instance (`0x4000_4080`, `GPC_IRQn = 18`).
#[cfg(feature = "m251")]
pub static GPIO_C: NuvotonGpio = NuvotonGpio::with_setup(
	Port::PC,
	gpio_drv_setup::<{ ahbclk_bit::GPC }, { irq::GPC }>(),
);

/// Global GPIO Port D driver instance (`0x4000_40C0`, `GPD_IRQn = 19`).
#[cfg(feature = "m251")]
pub static GPIO_D: NuvotonGpio = NuvotonGpio::with_setup(
	Port::PD,
	gpio_drv_setup::<{ ahbclk_bit::GPD }, { irq::GPD }>(),
);

/// Global GPIO Port E driver instance (`0x4000_4100`, `GPE_IRQn = 20`).
#[cfg(feature = "m251")]
pub static GPIO_E: NuvotonGpio = NuvotonGpio::with_setup(
	Port::PE,
	gpio_drv_setup::<{ ahbclk_bit::GPE }, { irq::GPE }>(),
);

/// Global GPIO Port F driver instance (`0x4000_4140`, `GPF_IRQn = 21`).
#[cfg(feature = "m251")]
pub static GPIO_F: NuvotonGpio = NuvotonGpio::with_setup(
	Port::PF,
	gpio_drv_setup::<{ ahbclk_bit::GPF }, { irq::GPF }>(),
);

// Copyright (c) 2026 Yoon-Ki Hong
//
// This file is subject to the terms and conditions of the MIT License.
// See the file "LICENSE" in the main directory of this archive for more details.

//! Nuvoton NuMicro GPIO peripheral driver implementing [`yss::drv::Gpio`].
//!
//! Provides hardware-specific output configuration ([`OutputType`], [`SlewRate`],
//! [`OutputConfig`]) and atomic pin output control via the M251 PDIO register block.
//!
//! # Notes
//!
//! - Author: Yoon-Ki Hong

use yss::drv::{Drv, DrvBase, DrvSetup, Gpio};

use crate::reg::gpio::{GpioPdioRegs, GpioPortRegs};
use crate::reg::sys::SysRegs;
#[cfg(feature = "m251")]
use crate::reg::{GPIO_BASE, GPIO_PDIO_OFFSET, GPIO_PORT_STRIDE, SYS_BASE};

/// Error type returned by [`NuvotonGpio`] operations.
///
/// # Notes
///
/// - Author: Yoon-Ki Hong
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum GpioError
{
	/// Pin index is out of the valid `0..=15` range for a Nuvoton GPIO port.
	InvalidPinIndex,
}

/// Nuvoton GPIO port identifier.
///
/// # Notes
///
/// - Author: Yoon-Ki Hong
#[repr(u8)]
#[allow(non_camel_case_types)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Port
{
	/// GPIO Port A (`0x4000_4000`).
	PA = 0,
	/// GPIO Port B (`0x4000_4040`).
	PB = 1,
	/// GPIO Port C (`0x4000_4080`).
	PC = 2,
	/// GPIO Port D (`0x4000_40C0`).
	PD = 3,
	/// GPIO Port E (`0x4000_4100`).
	PE = 4,
	/// GPIO Port F (`0x4000_4140`).
	PF = 5,
}

/// Nuvoton GPIO output drive type matching `Px_MODE` 2-bit field encoding.
///
/// # Notes
///
/// - Author: Yoon-Ki Hong
#[repr(u8)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum OutputType
{
	/// Push-pull output mode (`0b01`).
	PushPull = 1,
	/// Open-drain output mode (`0b10`).
	OpenDrain = 2,
	/// Quasi-bidirectional mode (`0b11`).
	QuasiBidir = 3,
}

/// Nuvoton GPIO output slew rate matching `Px_SLEWCTL` 2-bit field encoding.
///
/// # Notes
///
/// - Author: Yoon-Ki Hong
#[repr(u8)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SlewRate
{
	/// Normal slew rate (`0b00`).
	Normal = 0,
	/// High slew rate (`0b01`).
	High = 1,
	/// Fast slew rate (`0b10`).
	Fast = 2,
}

/// Nuvoton-specific GPIO output pin configuration passed to [`yss::drv::DrvGuard::set_as_output`].
///
/// Defaults to [`OutputType::PushPull`] and [`SlewRate::Normal`].
///
/// # Examples
///
/// ```no_run
/// use yss::drv::{Drv, Gpio};
/// use yss_nuvoton::driver::gpio::{NuvotonGpio, OutputConfig, Port, SlewRate};
///
/// let pb = NuvotonGpio::new(Port::PB);
/// let _ = pb.lock().set_as_output(
///     14,
///     OutputConfig { slewrate: SlewRate::Fast, ..Default::default() },
/// );
/// pb.set_output(14, true);
/// ```
///
/// # Notes
///
/// - Author: Yoon-Ki Hong
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct OutputConfig
{
	/// Output drive mode (`PushPull`, `OpenDrain`, or `QuasiBidir`).
	pub otype: OutputType,
	/// Output edge slew rate (`Normal`, `High`, or `Fast`).
	pub slewrate: SlewRate,
}

impl Default for OutputConfig
{
	#[inline]
	fn default() -> Self
	{
		Self
		{
			otype: OutputType::PushPull,
			slewrate: SlewRate::Normal,
		}
	}
}

/// Concrete GPIO port driver for Nuvoton NuMicro MCUs.
///
/// Implements [`yss::drv::Drv`] and [`yss::drv::Gpio`] using typed MMIO register
/// blocks (`GpioPortRegs`, `GpioPdioRegs`, `SysRegs`).
///
/// # Notes
///
/// - Author: Yoon-Ki Hong
pub struct NuvotonGpio
{
	/// Embedded base driver providing mutex locking and hardware hooks.
	drv: DrvBase,
	/// Zero-based port index (`0..=5` for `PA`..`PF`).
	port_idx: usize,
	/// Base address of this port's [`GpioPortRegs`] block.
	port_base: usize,
	/// Base address of this port's [`GpioPdioRegs`] block.
	pdio_base: usize,
}

impl NuvotonGpio
{
	/// Creates a new [`NuvotonGpio`] instance bound to the specified hardware [`Port`].
	///
	/// # Arguments
	///
	/// * `port` - Target Nuvoton GPIO port (`PA`..`PF`).
	///
	/// # Returns
	///
	/// A [`NuvotonGpio`] handle configured for `port`.
	///
	/// # Notes
	///
	/// - Author: Yoon-Ki Hong
	#[cfg(feature = "m251")]
	#[inline]
	pub const fn new(port: Port) -> Self
	{
		Self::with_setup(port, DrvSetup::EMPTY)
	}

	/// Creates a new [`NuvotonGpio`] instance with custom [`DrvSetup`] callbacks.
	///
	/// # Arguments
	///
	/// * `port` - Target Nuvoton GPIO port (`PA`..`PF`).
	/// * `setup` - Hardware clock/interrupt/reset callback table.
	///
	/// # Returns
	///
	/// A [`NuvotonGpio`] handle configured for `port`.
	///
	/// # Notes
	///
	/// - Author: Yoon-Ki Hong
	#[cfg(feature = "m251")]
	#[inline]
	pub const fn with_setup(port: Port, setup: DrvSetup) -> Self
	{
		let port_idx = port as usize;
		let port_base = GPIO_BASE + (port_idx * GPIO_PORT_STRIDE);
		Self
		{
			drv: DrvBase::new(setup),
			port_idx,
			port_base,
			pdio_base: port_base + GPIO_PDIO_OFFSET,
		}
	}

	/// Returns a reference to this port's memory-mapped [`GpioPortRegs`].
	#[inline]
	unsafe fn port_regs(&self) -> &GpioPortRegs
	{
		unsafe { &*(self.port_base as *const GpioPortRegs) }
	}

	/// Returns a reference to this port's memory-mapped [`GpioPdioRegs`].
	#[inline]
	unsafe fn pdio_regs(&self) -> &GpioPdioRegs
	{
		unsafe { &*(self.pdio_base as *const GpioPdioRegs) }
	}

	/// Returns a reference to the global [`SysRegs`] block.
	#[cfg(feature = "m251")]
	#[inline]
	unsafe fn sys_regs() -> &'static SysRegs
	{
		unsafe { &*(SYS_BASE as *const SysRegs) }
	}
}

impl Drv for NuvotonGpio
{
	#[inline]
	fn drv(&self) -> &DrvBase
	{
		&self.drv
	}
}

impl Gpio for NuvotonGpio
{
	type OutputConfig = OutputConfig;
	type Error = GpioError;

	/// Sets the logic output level of the specified pin via the atomic `PDIO` register.
	///
	/// # Arguments
	///
	/// * `pin` - Zero-based pin index (`0..=15`). Out-of-range indices are ignored.
	/// * `data` - Logic output level (`true` for High, `false` for Low).
	///
	/// # Notes
	///
	/// - Hardware atomic; safe to call without acquiring `Drv::lock()`.
	/// - Author: Yoon-Ki Hong
	#[inline]
	fn set_output(&self, pin: u8, data: bool)
	{
		if pin <= 15
		{
			unsafe
			{
				self.pdio_regs().pdio[pin as usize].write(data as u32);
			}
		}
	}

	/// Configures the specified pin as a GPIO output with the given [`OutputConfig`].
	///
	/// Invoked by `DrvGuard::set_as_output` while the port mutex is held.
	/// Resets the pin's multi-function selector (`SYS_GPx_MFPL/H`) to GPIO (`0`),
	/// clears `SYS_GPx_MFOS`, programs `Px_SLEWCTL`, and writes the output mode
	/// into `Px_MODE` inside a critical section.
	///
	/// # Arguments
	///
	/// * `pin` - Zero-based pin index (`0..=15`).
	/// * `config` - Nuvoton output configuration (`otype` and `slewrate`).
	///
	/// # Returns
	///
	/// `Ok(())` on success, or [`GpioError::InvalidPinIndex`] if `pin > 15`.
	///
	/// # Notes
	///
	/// - Author: Yoon-Ki Hong
	fn set_as_output_locked(&self, pin: u8, config: Self::OutputConfig) -> Result<(), Self::Error>
	{
		if pin > 15
		{
			return Err(GpioError::InvalidPinIndex);
		}

		let pin_u32 = pin as u32;
		let mode_shift = pin_u32 << 1;
		let mfp_half = (pin >> 3) as usize;
		let mfp_shift = (pin_u32 & 0x07) << 2;

		critical_section::with(|_|
		{
			unsafe
			{
				let port = self.port_regs();
				let sys = Self::sys_regs();

				// 1. Clear MFOS bit to push-pull default for the pin.
				sys.gp_mfos[self.port_idx].modify(|v| v & !(1 << pin_u32));

				// 2. Configure output slew rate in Px_SLEWCTL.
				port.slewctl.modify(|v|
				{
					(v & !(0x03 << mode_shift)) | ((config.slewrate as u32) << mode_shift)
				});

				// 3. Select GPIO alternate function (0x0) in SYS_GPx_MFPL/H.
				sys.gp_mfp[self.port_idx][mfp_half].modify(|v| v & !(0x0F << mfp_shift));

				// 4. Program output drive mode in Px_MODE.
				port.mode.modify(|v|
				{
					(v & !(0x03 << mode_shift)) | ((config.otype as u32) << mode_shift)
				});
			}
		});

		Ok(())
	}
}

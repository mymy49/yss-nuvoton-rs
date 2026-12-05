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

use core::ptr;
use yss::drv::{Drv, DrvBase, DrvSetup, Gpio, modify_field, set_bit};

/// Base address of the M251 System Manager (SYS) register block.
#[cfg(feature = "m251")]
const SYS_BASE: usize = 0x4000_0000;

/// Address of `SYS_GPA_MFPL` (8 bytes per port: `MFPL` at `+0x00`, `MFPH` at `+0x04`).
#[cfg(feature = "m251")]
const SYS_GPA_MFPL: usize = SYS_BASE + 0x0030;

/// Address of `SYS_GPA_MFOS` (4 bytes per port).
#[cfg(feature = "m251")]
const SYS_GPA_MFOS: usize = SYS_BASE + 0x0080;

/// Base address of the M251 GPIO register block (`0x40` bytes per port).
#[cfg(feature = "m251")]
const GPIO_BASE: usize = 0x4000_4000;

/// Register offset of `Px_MODE` within a GPIO port block.
const GPIO_MODE_OFFSET: usize = 0x00;

/// Register offset of `Px_SLEWCTL` within a GPIO port block.
const GPIO_SLEWCTL_OFFSET: usize = 0x28;

/// Offset from a GPIO port base to its atomic Pin Data I/O (`Pxn_PDIO`) array.
const GPIO_PDIO_OFFSET: usize = 0x800;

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
/// use yss_nuvoton::gpio::{NuvotonGpio, OutputConfig, Port, SlewRate};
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
/// Implements [`yss::drv::Gpio`] using direct MMIO register access for `MODE`,
/// `SLEWCTL`, `SYS_GPx_MFPL/H`, `SYS_GPx_MFOS`, and atomic `PDIO` writes.
///
/// # Notes
///
/// - Author: Yoon-Ki Hong
pub struct NuvotonGpio
{
	/// Embedded base driver providing mutex locking and hardware hooks.
	drv: DrvBase,
	/// Base address of the GPIO port register block (`Px_MODE`).
	port_base: usize,
	/// Base address of the atomic pin data I/O register array (`Px0_PDIO`).
	pdio_base: usize,
	/// Address of `SYS_GPx_MFPL` for this port (`MFPH` is at `mfp_base + 4`).
	mfp_base: usize,
	/// Address of `SYS_GPx_MFOS` for this port.
	mfos_addr: usize,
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
		let idx = port as usize;
		let port_base = GPIO_BASE + (idx * 0x40);
		Self
		{
			drv: DrvBase::new(setup),
			port_base,
			pdio_base: port_base + GPIO_PDIO_OFFSET,
			mfp_base: SYS_GPA_MFPL + (idx * 0x08),
			mfos_addr: SYS_GPA_MFOS + (idx * 0x04),
		}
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
			let pdio_addr = (self.pdio_base + ((pin as usize) * 4)) as *mut u32;
			unsafe
			{
				ptr::write_volatile(pdio_addr, data as u32);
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
		let mfp_reg_addr = self.mfp_base + (((pin >> 3) as usize) * 4);
		let mfp_shift = (pin_u32 & 0x07) << 2;

		critical_section::with(|_|
		{
			unsafe
			{
				// 1. Clear MFOS bit to push-pull default for the pin.
				set_bit(self.mfos_addr, false, pin_u32);

				// 2. Configure output slew rate in Px_SLEWCTL.
				modify_field(
					self.port_base + GPIO_SLEWCTL_OFFSET,
					0x03 << mode_shift,
					config.slewrate as u32,
					mode_shift,
				);

				// 3. Select GPIO alternate function (0x0) in SYS_GPx_MFPL/H.
				modify_field(mfp_reg_addr, 0x0F << mfp_shift, 0, mfp_shift);

				// 4. Program output drive mode in Px_MODE.
				modify_field(
					self.port_base + GPIO_MODE_OFFSET,
					0x03 << mode_shift,
					config.otype as u32,
					mode_shift,
				);
			}
		});

		Ok(())
	}
}

//! Connecting Bluetooth devices that make no sound: controllers, keyboards, mice, phones. It works on the link itself, and only with
//! classic Bluetooth. With low energy Windows keeps the link to itself and connects as soon as the device is there.
use std::ffi::c_void;
use windows::core::*;
use windows::Devices::Bluetooth::{BluetoothCacheMode, BluetoothDevice};
use windows::Win32::Devices::Bluetooth::*;
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::IO::DeviceIoControl;

/// From `bthioctl.h`, which the bindings leave out.
const IOCTL_BTH_DISCONNECT_DEVICE: u32 = 0x41000C;

/// Ask a paired device to connect or to let go. Connecting waits for the device, for several seconds if it does not answer.
/// Only the list of devices tells whether it has worked.
pub fn ask(address: u64, on: bool) -> bool {
    if on {
        connect(address).is_ok()
    } else {
        disconnect(address)
    }
}

/// There is no call for this either. But Windows has to connect to ask a device what it can do.
fn connect(address: u64) -> Result<()> {
    BluetoothDevice::FromBluetoothAddressAsync(address)?.join()?.GetRfcommServicesWithCacheModeAsync(BluetoothCacheMode::Uncached)?.join()?;
    Ok(())
}

fn disconnect(address: u64) -> bool {
    let p = BLUETOOTH_FIND_RADIO_PARAMS { dwSize: size_of::<BLUETOOTH_FIND_RADIO_PARAMS>() as u32 };
    let mut radio = HANDLE::default();
    let mut done = false;
    unsafe {
        let Ok(find) = BluetoothFindFirstRadio(&p, &mut radio) else { return false };
        loop {
            // A radio that does not have this device refuses.
            done |= DeviceIoControl(radio, IOCTL_BTH_DISCONNECT_DEVICE, Some(&raw const address as *const c_void), size_of_val(&address) as u32, None, 0, Some(&mut 0), None).is_ok();
            let _ = CloseHandle(radio);
            if BluetoothFindNextRadio(find, &mut radio).is_err() {
                break;
            }
        }
        let _ = BluetoothFindRadioClose(find);
    }
    done
}

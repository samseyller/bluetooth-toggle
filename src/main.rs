use windows::core::Result;
use windows::Devices::Radios::{Radio, RadioKind, RadioState};

fn main() -> Result<()> {
    // Get all radios (Bluetooth, Wi-Fi, etc.)
    let radios = Radio::GetRadiosAsync()?.get()?;

    for radio in &radios {
        if radio.Kind()? == RadioKind::Bluetooth {
            println!("Found Bluetooth radio: {}", radio.Name()?);

            // Turn Bluetooth OFF
            radio.SetStateAsync(RadioState::Off)?.get()?; 
            println!("Bluetooth turned off");

            // Turn Bluetooth ON
            radio.SetStateAsync(RadioState::On)?.get()?; 
            println!("Bluetooth turned on");
        }
    }

    Ok(())
}
use clap::Parser;
use windows::core::Result;
use windows::Devices::Radios::{Radio, RadioKind, RadioState};

#[derive(Parser, Debug)]
#[command(author, version, about = "Toggle Bluetooth ON or OFF", long_about = None)]
struct Args {
    #[arg(value_parser = ["ON", "OFF"])]
    state: String,
}

fn main() -> Result<()> {
    let args = Args::parse();

    let radios = Radio::GetRadiosAsync()?.get()?;

    for radio in &radios {
        if radio.Kind()? == RadioKind::Bluetooth {
            println!("Found Bluetooth radio: {}", radio.Name()?);

            match args.state.as_str() {
                "ON" => {
                    radio.SetStateAsync(RadioState::On)?.get()?;
                    println!("Bluetooth turned ON");
                }
                "OFF" => {
                    radio.SetStateAsync(RadioState::Off)?.get()?;
                    println!("Bluetooth turned OFF");
                }
                _ => unreachable!(),
            }
        }
    }

    Ok(())
}
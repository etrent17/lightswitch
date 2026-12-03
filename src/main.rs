use hidapi::{DeviceInfo, HidApi, HidDevice};
use std::{env, error::Error, fmt::Write as _};

const STEELSERIES_VID: u16 = 0x1038;
const APEX3_PID: u16 = 0x161a;
const APEX3_USAGE_PAGE: u16 = 0xffc0;
const APEX3_INTERFACE: i32 = 3;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let api = HidApi::new()?;
    let matches: Vec<_> = api
        .device_list()
        .filter(|info| info.vendor_id() == STEELSERIES_VID && info.product_id() == APEX3_PID)
        .collect();

    println!("SteelSeries Apex 3 diagnostic");
    println!("  vendor/product: {:04X}:{:04X}", STEELSERIES_VID, APEX3_PID);
    println!("  network access: none");
    println!("  matching HID interfaces: {}", matches.len());

    if matches.is_empty() {
        println!("\nNo Apex 3 interface was found.");
        println!("Confirm the keyboard is connected directly by USB and that GG is closed.");
        return Ok(());
    }

    for (index, info) in matches.iter().enumerate() {
        print_device(index, info);
    }

    let Some(color_arg) = args.first() else {
        println!("\nDetection succeeded. No command was sent.");
        println!("To apply a test color, run: apex3-led.exe --color FF0000");
        return Ok(());
    };

    if color_arg != "--color" {
        return Err(format!("unknown argument '{color_arg}'; use --color RRGGBB").into());
    }
    let Some(hex) = args.get(1) else {
        return Err("missing color; use --color RRGGBB, for example --color FF0000".into());
    };
    let rgb = parse_rgb(hex)?;

    let target = matches
        .iter()
        .find(|info| info.usage_page() == APEX3_USAGE_PAGE)
        .or_else(|| matches.iter().find(|info| info.interface_number() == APEX3_INTERFACE))
        .ok_or("matching Apex 3 found, but no vendor control interface was identified")?;

    println!("\nOpening control interface:");
    print_device(0, target);
    let device = target.open_device(&api)?;
    let packet = color_packet(rgb);
    send_color(&device, &packet)?;
    println!("Sent {} to all ten Apex 3 lighting zones.", hex.to_uppercase());
    Ok(())
}

fn print_device(index: usize, info: &DeviceInfo) {
    println!("\n[{}]", index + 1);
    println!("  path:          {}", info.path().to_string_lossy());
    println!("  interface:     {}", info.interface_number());
    println!("  usage page:    0x{:04X}", info.usage_page());
    println!("  usage:         0x{:04X}", info.usage());
    println!("  manufacturer:  {}", info.manufacturer_string().unwrap_or("<unknown>"));
    println!("  product:       {}", info.product_string().unwrap_or("<unknown>"));
    println!("  serial:        {}", info.serial_number().unwrap_or("<unknown>"));
    println!("  release:       {}", info.release_number());
}

fn parse_rgb(input: &str) -> Result<[u8; 3], Box<dyn Error>> {
    let value = input.strip_prefix('#').unwrap_or(input);
    if value.len() != 6 || !value.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!("invalid color '{input}'; expected six hex digits such as FF0000").into());
    }
    Ok([
        u8::from_str_radix(&value[0..2], 16)?,
        u8::from_str_radix(&value[2..4], 16)?,
        u8::from_str_radix(&value[4..6], 16)?,
    ])
}

fn color_packet(rgb: [u8; 3]) -> [u8; 32] {
    let mut packet = [0u8; 32];
    packet[1] = 0x0b;
    for zone in 0..10 {
        let offset = 2 + zone * 3;
        packet[offset..offset + 3].copy_from_slice(&rgb);
    }
    packet
}

fn send_color(device: &HidDevice, packet: &[u8; 32]) -> Result<(), Box<dyn Error>> {
    let output_written = device.write(packet)?;

    if output_written != packet.len() && output_written != packet.len() + 1 {
        return Err(format!(
            "unexpected HID output length: sent {output_written} bytes"
        )
        .into());
    }

    device.send_feature_report(packet)?;

    Ok(())
}

#[allow(dead_code)]
fn packet_hex(packet: &[u8]) -> String {
    let mut output = String::new();
    for (i, byte) in packet.iter().enumerate() {
        if i > 0 {
            output.push(' ');
        }
        let _ = write!(output, "{byte:02X}");
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_rgb() {
        assert_eq!(parse_rgb("#aB12ff").unwrap(), [0xab, 0x12, 0xff]);
    }

    #[test]
    fn rejects_bad_rgb() {
        assert!(parse_rgb("red").is_err());
        assert!(parse_rgb("12345").is_err());
    }

    #[test]
    fn builds_ten_zone_packet() {
        let packet = color_packet([0x12, 0x34, 0x56]);
        assert_eq!(packet[0], 0);
        assert_eq!(packet[1], 0x0b);
        assert_eq!(&packet[2..32], &[0x12, 0x34, 0x56].repeat(10));
    }
}

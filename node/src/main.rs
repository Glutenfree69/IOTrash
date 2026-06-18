mod dht;
mod packet;

use std::time::Duration;

use dht::{Dht11Reader, SensorReader};
use packet::{SensorPacket, MSG_TYPE_SENSOR_DATA};

const READ_INTERVAL: Duration = Duration::from_secs(5);
const DEFAULT_NODE_ID: u8 = 1;
const PM10_RAW_DEFAULT: u16 = 0;
const PM25_RAW_DEFAULT: u16 = 0;

fn parse_node_id() -> anyhow::Result<u8> {
    let raw = option_env!("NODE_ID");
    let value = match raw {
        Some(s) => s
            .parse::<u8>()
            .map_err(|_| anyhow::anyhow!("NODE_ID must be 0..=255"))?,
        None => DEFAULT_NODE_ID,
    };

    Ok(value)
}

fn temp_to_raw_c(temp_c: f32) -> i16 {
    (temp_c * 100.0).round() as i16
}

fn humidity_to_raw_pct(humidity_pct: f32) -> u16 {
    (humidity_pct * 100.0).round() as u16
}

fn build_packet(node_id: u8, reading: dht::DhtReading, battery_mv: u16) -> SensorPacket {
    SensorPacket {
        msg_type: MSG_TYPE_SENSOR_DATA,
        node_id,
        pm10_raw: PM10_RAW_DEFAULT,
        pm25_raw: PM25_RAW_DEFAULT,
        temp_raw: temp_to_raw_c(reading.temperature_c),
        humidity_raw: humidity_to_raw_pct(reading.humidity_pct),
        battery_mv,
    }
}

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    log::info!("Sensor Sensei node starting...");

    let node_id = parse_node_id()?;

    let peripherals = esp_idf_svc::hal::peripherals::Peripherals::take()?;
    let mut reader = Dht11Reader::new(peripherals.pins.gpio13)?;

    log::info!(
        "DHT11 reader ready on GPIO 13. Reading every {:?}.",
        READ_INTERVAL
    );

    loop {
        match reader.read() {
            Ok(r) => {
                log::info!("DHT11: {:.1}°C  {:.0}%RH", r.temperature_c, r.humidity_pct);

                let packet = build_packet(node_id, r, 0);
                let _payload = packet.encode();
            }
            Err(e) => log::warn!("DHT11 read failed: {e}"),
        }
        std::thread::sleep(READ_INTERVAL);
    }
}

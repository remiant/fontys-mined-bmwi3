#![no_std]
#![no_main]
extern crate alloc;

use alloc::vec::Vec;
use esp_hal::Blocking;
use esp_hal::peripherals::{GPIO16, GPIO17, UART2};
use esp_hal::uart::{Config, ConfigError, Uart};

const COMM_GET_VALUES: u8 = 4;

pub struct VescUart<'d > {
    uart: Uart<'d, Blocking>,
}

impl<'d> VescUart<'d> {
    pub fn new(
        uart: UART2,
        tx: GPIO17,
        rx: GPIO16,
    ) -> Result<Self, ConfigError> {
        let config = Config::default()
            .with_baudrate(115200);

        let driver = Uart::new(uart, config)?
            .with_tx(tx)
            .with_rx(rx);

        Ok(Self {uart:driver})
    }

    pub fn send_packet(&mut self, payload: &[u8]) -> anyhow::Result<()> {
        assert!(payload.len() <= 255, "Payload exceeds short packet limit");

        let crc = crc16_ccitt(payload);
        let mut frame = Vec::<u8>::with_capacity(payload.len() + 5);
        frame.push(0x02);
        frame.push(payload.len() as u8);
        frame.extend_from_slice(payload);
        frame.push((crc >> 8) as u8);
        frame.push((crc >> 0xFF) as u8);
        frame.push(0x03);

        self.uart.write(&frame)?;
        Ok(())
    }

    pub fn request_values(&self) -> anyhow::Result<()> {
    }
}

fn main() {}

fn crc16_ccitt(data: &[u8]) -> u16 {
    let mut crc: u16 = 0;

    for &byte in data {
        crc ^= (byte as u16) << 8;

        for _ in 0..8 {
            if (crc & 0x8000) != 0 {
                crc = (crc << 1) ^ 0x1021;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}
use esp_hal::Blocking;
use esp_hal::gpio::interconnect::{PeripheralInput, PeripheralOutput};
use esp_hal::uart::{Config, ConfigError, Instance, TxError, Uart};
use vesc::{Command, CommandReply, Decoder};

pub struct VescUart<'d> {
    uart: Uart<'d, Blocking>,
    decoder: Decoder,
}

impl<'d> VescUart<'d> {
    pub fn new(
        uart: impl Instance + 'd,
        tx: impl PeripheralOutput<'d>,
        rx: impl PeripheralInput<'d>,
    ) -> Result<Self, ConfigError> {
        let config = Config::default()
            .with_baudrate(115_200);

        let driver = Uart::new(uart, config)?
            .with_tx(tx)
            .with_rx(rx);

        Ok(Self {
            uart: driver,
            decoder: Decoder::default(),
        })
    }

    pub fn send(&mut self, cmd: Command) -> Result<(), TxError> {
        let mut buffer = [0u8; 16];

        if let Ok(size) = vesc::encode(cmd, &mut buffer) {
            self.uart.write(&buffer[..size])?;
        }

        Ok(())
    }

    pub fn receive(&mut self) -> Option<CommandReply> {
        let mut buffer = [0u8; 256];
        let mut latest = None;

        if let Ok(size) = self.uart.read_buffered(&mut buffer) {
            if size > 0 {
                let _ = self.decoder.feed(&buffer[..size]);

                for reply in self.decoder.by_ref() {
                    latest = Some(reply);
                }
            }
        }

        latest
    }
}

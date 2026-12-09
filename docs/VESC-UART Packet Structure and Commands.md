## Packet frame structure

| Part         | Length | Value                                      |
|--------------|--------|--------------------------------------------|
| Start Byte   | 1      | 0x02                                       |
| Length       | 1      | Payload length (Command ID + Payload Data) |
| Command ID   | 1      | -                                          |
| Payload Data | 0-254  | -                                          |
| CRC Low      | 2      | CRC-16/CCITT                               |
| Stop Byte    | 1      | 0x03                                       |

The payload length includes both the Command ID (1 byte) and the Payload Data (0 to 254 bytes). All fields are always present, including the payload.

## Command ID
The full VESC firmware defines over 150 `COMM_PACKET_ID` values (covering firmware flashing, LispBM uploads, IMU calibration, and CAN forwarding). For an external controller driving a steering motor, you only need the core actuation, telemetry, and safety commands.

### Motor Actuation and Safety Commands

| Command ID | Name                   | Payload Bytes | Function                                            |
|------------|------------------------|---------------|-----------------------------------------------------|
| 0x05       | COMM_SET_DUTY          | 4 bytes (i32) | Target PWM Duty Cycle (Duty * Frequency)            |
| 0x06       | COMM_SET_CURRENT       | 4 bytes (i32) | Target motor torque current (in milliamps)          |
| 0x07       | COMM_SET_CURRENT_BRAKE | 4 bytes (i32) | Electromagnetic braking current (in milliamps)      |
| 0x08       | COMM_SET_RPM           | 4 bytes (i32) | Target electrical RPM                               |
| 0x09       | COMM_SET_POS           | 4 bytes (i32) | Target rotor position (Degrees * 1,000,000)         |
| 0x0A       | COMM_SET_HANDBRAKE     | 4 bytes (i32) | Locks the rotor with holding current (in milliamps) |
| 0x2A       | COMM_ALIVE             | 0 bytes       | Heartbeat ping that resets the VESC timeout timer   |
| 0x28       | COMM_REBOOT            | 0 bytes       | Reboots the VESC (RPM = 0)                          |

### Telemtry and Diagnostics Commands

| Command ID | Name                      | Payload Bytes | Function                                               |
|------------|---------------------------|---------------|--------------------------------------------------------|
| 0x00       | COMM_FW_VERSION           | 0 bytes       | Returns firmware version, hardware name and STM32 UUID |
| 0x04       | COMM_GET_VALUES           | 0 bytes       | Returns full telemetry values                          |
| 0x32       | COMM_GET_VALUES_SELECTIVE | 4 bytes (u32) | Returns telemetry values based on a 32-bit bitmask     |
| 0x33       | COMM_GET_VALUES_SETUP     | 0 bytes       | Returns pre-scaled system values and configuration     |
| 0x14       | COMM_TERMINAL_CMD         | ASCII String  | Executes a VESC Tool terminal command                  |
| 0x15       | COMM_TERMINAL_PRINT       | 0 bytes       | Returns a VESC Tool log                                |


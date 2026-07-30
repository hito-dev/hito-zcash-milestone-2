# Communication Protocol

## Overview
Simple text-based command/response protocol for device communication over multiple transports (USB Serial, Socket, Bluetooth).

## Transport Layer
All transports provide a uniform interface:
- `is_available()` → bool - Check if transport is ready
- `send_command(command, timeout=60.0)` → response - Send command, wait for response

**Note:** Bluetooth uses HandshakeStream underneath to handle small packet sizes, but this is transparent to the application.

### Timeouts
- Default timeout: 60 seconds
- Timeout can be specified per command
- On timeout, transport raises/returns timeout error
- Timeout handling is implemented at the transport layer

## Command Format
Commands are sent as text lines (newline or null-terminated strings).

```
<command_name> [arguments]\n
```

## Response Format
Three possible response types:

### 1. Success Response
```
ok [optional reason/message]
```

### 2. Error Response
```
err [optional reason/message]
```

### 3. JSON Response
```json
{
  "key": "value",
  ...
}
```

## Example Exchange
```
→ get_status
← ok ready

→ read_sensor
← {"temperature": 23.5, "humidity": 45}

→ invalid_command
← err unknown command
```

## Notes
- Responses are line-based (terminated by newline)
- JSON responses are single-line (no pretty printing)
- Timeouts are handled at the transport layer

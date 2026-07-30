# passkeys_spike

## Local experiment for WebAuthn / passkeys with hito devices

Components:
- extension/chrome           - browser extension for chrome (webauth hook)
- device_proxy.{sh,py}       - http server to proxy requests to hito device
- device_socket_simulator.py - simulates hito device over socket
- passkeys_spike             - rust simulator for desktop and device 
                               firmware with simple passkeys flow
## Build & Run:

### Sample requests

```
webauthn.create webauthn.io i1htjMaHct3-8-RBKWjzgbMebrw7cDJXEUZwlQBy_U9PkAdoPVGQp1rUa2-SECHnl7zFK8_F0XnFU8dK8EqLAQ
```

```
webauthn.get webauthn.io ljQBHuPaescrlWRSrKFzRgX9UsbZQl2Y48NtknOTcyjqPOl4Su3nLQYATwUWCMUI2OW1LQd2VrhYNXhB4fxocQ uWHdImZOVBBWC4ho6c1W9_LBKcfp1qRIPSs_oGy8bWQ
```

### Rust simulator - using socket

```bash
echo -n "webauthn.get webauthn.io ljQBHuPaescrlWRSrKFzRgX9UsbZQl2Y48NtknOTcyjqPOl4Su3nLQYATwUWCMUI2OW1LQd2VrhYNXhB4fxocQ uWHdImZOVBBWC4ho6c1W9_LBKcfp1qRIPSs_oGy8bWQ" | nc -U /tmp/hito_simulator_transport.sock

echo -n "webauthn.create␟webauthn.io␟i1htjMaHct3-8-RBKWjzgbMebrw7cDJXEUZwlQBy_U9PkAdoPVGQp1rUa2-SECHnl7zFK8_F0XnFU8dK8EqLAQ" | nc -U /tmp/hito_simulator_transport.sock
```

### Rust simulator or device - usint http proxy

```bash
# start hito_http_proxy
python hito_http_proxy.py

# run simulator 
cargo run -p passkeys_spike

# send webauthn get request
curl -v 'localhost:8787/hito/v1/send/?command=hito.webauthn.get+webauthn.io+lZxRRUcDjMaXXN3EyOZ3oXL5vVsv23ZJ63BhinxENgon6ffMmH63T9JKjVpUR26wFibyAH4yB7tUg26PVVcSVw'

# send webauthn create requests
curl -v 'localhost:8787/hito/v1/send/?command=hito.webauthn.create+webauthn.io+ixF9rwnDdKlDZCCXG_6XDPRBoi3of30omFcjS6ZoqAMnld8eePJg-gJiButG1_3cafytrgOPxgJvUMZJARj9Dg'
```

### Device - using ble console

```bash
cd ../ble-console && python3 -m http.server 8083 # start ble console
open http://localhost:8083                       # open browser
```

Then you can send commands to the device using the web interface, for example:

```
webauthn.create webauthn.io i1htjMaHct3-8-RBKWjzgbMebrw7cDJXEUZwlQBy_U9PkAdoPVGQp1rUa2-SECHnl7zFK8_F0XnFU8dK8EqLAQ
```

```
webauthn.get webauthn.io ljQBHuPaescrlWRSrKFzRgX9UsbZQl2Y48NtknOTcyjqPOl4Su3nLQYATwUWCMUI2OW1LQd2VrhYNXhB4fxocQ uWHdImZOVBBWC4ho6c1W9_LBKcfp1qRIPSs_oGy8bWQ
```

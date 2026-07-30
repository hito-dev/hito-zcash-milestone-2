#!/bin/sh
uvicorn device_proxy_usb_first:app --host 127.0.0.1 --port 8787 --reload

#!/usr/bin/env bash
"$1" "$2" daemon start --dev --port 0 --tls-cert <(cat "$3") --tls-key <(cat "$4")

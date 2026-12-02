#!/usr/bin/env bash
#
# Prepare this host to act as the test wss server ("Mini" stand-in).
#
# - Detects the host's IP and asks for confirmation (or another IP).
# - Creates 'tmp/certs/server.{crt,key}', signed by the test CA ('test/ca.{crt,key}'); SAN = that IP.
# - Writes 'tmp/server.url', which the firmware 'include!'s.
#
# OS:
#   - macOS (LibreSSL, bash 3.2)
#   - Linux (OpenSSL 3)
#
# Usage (no parameters):
#   tools/prep-host.sh
#
set -euo pipefail

PORT=5678
DAYS=825

cd "$(dirname "$0")/.."

CA_CRT=test/ca.crt
CA_KEY=test/ca.key
OUT=tmp/certs
URL_FILE=tmp/server.url

[[ -f $CA_CRT && -f $CA_KEY ]] || { echo "❗️ Missing '$CA_CRT' / '$CA_KEY'. See 'test/README.md'." >&2; exit 1; }
command -v openssl >/dev/null || { echo "❗️ 'openssl' not found." >&2; exit 1; }

is_ipv4() {
  local ip=$1 n
  [[ $ip =~ ^([0-9]{1,3})\.([0-9]{1,3})\.([0-9]{1,3})\.([0-9]{1,3})$ ]] || return 1
  for n in "${BASH_REMATCH[@]:1}"; do (( 10#$n <= 255 )) || return 1; done
}

detect_ip() {
  case "$(uname -s)" in
    Darwin)
      local ifc
      ifc=$(route -n get default 2>/dev/null | awk '/interface:/{print $2}')
      [[ -n $ifc ]] && ipconfig getifaddr "$ifc" 2>/dev/null || true
      ;;
    Linux)
      ip -4 route get 1.1.1.1 2>/dev/null | sed -n 's/.* src \([0-9.]*\).*/\1/p' || true
      ;;
  esac
}

# Running inside the Lima VM gives the VM's NAT address, which the ESP32-* device cannot reach.
if [[ $(uname -s) == Linux && $(cat /etc/hostname 2>/dev/null) == lima-* ]]; then
  echo "⚠️  This looks like a Lima VM. Run this on the host (e.g. macOS) instead, unless you know better."
fi

if [[ -f $URL_FILE ]]; then
  echo "Current: $(grep -o '"[^"]*"' "$URL_FILE" | tr -d '"')"
fi

IP=$(detect_ip)
if [[ -n $IP ]]; then
  read -r -p "Host IP: $IP  Use it? [Y/n/<other IP>] " ans
  case "$ans" in
    ""|y|Y) ;;
    n|N) echo "Aborted."; exit 1 ;;
    *) IP=$ans ;;
  esac
else
  read -r -p "Could not detect the host IP. Enter it: " IP
fi
is_ipv4 "$IP" || { echo "❗️ Not an IPv4 address: '$IP'" >&2; exit 1; }

mkdir -p "$OUT"
CSR=$(mktemp tmp/server.csr.XXXXXX)
trap 'rm -f "$CSR"' EXIT

# Key. 'named_curve' is essential: LibreSSL (macOS) otherwise writes explicit curve parameters,
# which mbedTLS (on the ESP32-* device) rejects (-0x3D00).
( umask 077
  openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -pkeyopt ec_param_enc:named_curve \
    -out "$OUT/server.key" )
openssl pkey -in "$OUT/server.key" -noout -text | grep -q "ASN1 OID: prime256v1" \
  || { echo "❗️ Not a named-curve P-256 key; mbedTLS would reject it." >&2; exit 1; }

# Cert. Random serial, so nothing gets written into 'test/' (no 'ca.srl').
openssl req -new -key "$OUT/server.key" -subj "/CN=$IP" -out "$CSR"
openssl x509 -req -in "$CSR" -CA "$CA_CRT" -CAkey "$CA_KEY" -set_serial "0x$(openssl rand -hex 15)" \
  -days $DAYS -sha256 \
  -extfile <(printf "subjectAltName=IP:%s\nextendedKeyUsage=serverAuth\nkeyUsage=critical,digitalSignature\nbasicConstraints=CA:FALSE\n" "$IP") \
  -out "$OUT/server.crt" 2>/dev/null
chmod 644 "$OUT/server.crt"

openssl verify -CAfile "$CA_CRT" "$OUT/server.crt" >/dev/null \
  || { echo "❗️ '$OUT/server.crt' does not verify against '$CA_CRT'." >&2; exit 1; }

# The firmware 'include!'s this as a Rust expression.
printf '// automatically generated\n"wss://%s:%d"\n' "$IP" "$PORT" > "$URL_FILE"

echo "✅ $OUT/server.{crt,key}  (SAN: IP:$IP)"
echo "✅ $URL_FILE  (wss://$IP:$PORT)"
echo
#echo "Next: start the test server on this host, and rebuild the firmware (the URL is compiled in)."

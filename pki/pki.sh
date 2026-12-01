#!/usr/bin/env bash
#
# Private PKI for Edge <-> "Mini" mutual TLS (development).
#
# All keys are ECDSA P-256.
#
# Usage:
#   pki/pki.sh ca                          # Creates: CA key + cert (once; valid for 10 years)
#   pki/pki.sh server <IP|DNS> [...]       # Creates: "Mini" / test server key + cert
#   pki/pki.sh device <id>                 # Creates: device (Edge) client key + cert; CN = <id>
#
# Examples:
#   pki/pki.sh ca
#   pki/pki.sh server 192.168.1.100
#   pki/pki.sh device edge-dev
#
set -euo pipefail

cd "$(dirname "$0")"
OUT=out
DAYS_CA=3650
DAYS_LEAF=825

mkdir -p "$OUT" "$OUT/devices"
umask 077   # keys readable by owner only

new_key() {   # $1: key file
  # 'named_curve' is essential: LibreSSL (macOS 'openssl') otherwise writes explicit curve parameters,
  #   which mbedTLS rejects (-0x3D00, MBEDTLS_ERR_PK_KEY_INVALID_FORMAT).
  #
  # This command should work on both macOS (27) and Linux (Ubuntu 26.04).
  #
  openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -pkeyopt ec_param_enc:named_curve -out "$1"

  if ! openssl pkey -in "$1" -noout -text | grep -q "ASN1 OID: prime256v1"; then
    echo "❗️ $1: not a named-curve P-256 key (explicit parameters?); mbedTLS would reject it." >&2
    exit 1
  fi
}

require_ca() {
  [[ -f $OUT/ca.key && -f $OUT/ca.crt ]] || { echo "❗️ No CA. Run: $0 ca" >&2; exit 1; }
}

case "${1:-}" in
  ca)
    [[ -f $OUT/ca.key ]] && { echo "❗️ $OUT/ca.key exists; remove it first to recreate (invalidates all certs)." >&2; exit 1; }
    new_key "$OUT/ca.key"
    openssl req -x509 -new -key "$OUT/ca.key" -sha256 -days $DAYS_CA \
      -subj "/CN=Demo.edge dev CA" \
      -addext "basicConstraints=critical,CA:TRUE,pathlen:0" \
      -addext "keyUsage=critical,keyCertSign,cRLSign" \
      -out "$OUT/ca.crt"
    chmod 644 "$OUT/ca.crt"
    echo "✅ $OUT/ca.crt"
    ;;

  server)
    shift
    [[ $# -ge 1 ]] || { echo "Usage: $0 server <IP|DNS> [...]" >&2; exit 1; }
    require_ca
    SAN=""
    for n in "$@"; do
      if [[ $n =~ ^[0-9]+\.[0-9]+\.[0-9]+\.[0-9]+$ ]]; then SAN+="IP:$n,"; else SAN+="DNS:$n,"; fi
    done
    SAN=${SAN%,}

    new_key "$OUT/server.key"
    openssl req -new -key "$OUT/server.key" -subj "/CN=$1" -out "$OUT/server.csr"
    openssl x509 -req -in "$OUT/server.csr" -CA "$OUT/ca.crt" -CAkey "$OUT/ca.key" -CAcreateserial \
      -days $DAYS_LEAF -sha256 \
      -extfile <(printf "subjectAltName=%s\nextendedKeyUsage=serverAuth\nkeyUsage=critical,digitalSignature\nbasicConstraints=CA:FALSE\n" "$SAN") \
      -out "$OUT/server.crt"
    rm "$OUT/server.csr"
    chmod 644 "$OUT/server.crt"
    echo "✅ $OUT/server.crt  ($SAN)"
    ;;

  device)
    shift
    ID=${1:?Usage: $0 device <id>}
    [[ $ID =~ ^[A-Za-z0-9._-]+$ ]] || { echo "❗️ Device id: use [A-Za-z0-9._-] only" >&2; exit 1; }
    require_ca
    D=$OUT/devices/$ID

    new_key "$D.key"
    openssl req -new -key "$D.key" -subj "/CN=$ID" -out "$D.csr"
    openssl x509 -req -in "$D.csr" -CA "$OUT/ca.crt" -CAkey "$OUT/ca.key" -CAcreateserial \
      -days $DAYS_LEAF -sha256 \
      -extfile <(printf "extendedKeyUsage=clientAuth\nkeyUsage=critical,digitalSignature\nbasicConstraints=CA:FALSE\n") \
      -out "$D.crt"
    rm "$D.csr"
    chmod 644 "$D.crt"
    echo "✅ $D.crt"
    ;;

  *)
    sed -n '2,16p' "$0" | sed 's/^# \{0,1\}//'
    exit 1
    ;;
esac

# Test credentials

This folder contains pre-created certificates and keys for testing purposes.


|file|what|
|---|---|
|`ca.{crt,key}`|Test CA ("Demo.edge dev CA"). Signs everything below.|
|`dev.{crt,key}`|Device (Edge) identity, CN `edge2-dev`, for client authentication. Embedded in the firmware by `src/ws_test_client.rs`.|

>⚠️ The keys are **public** (in git). Use them only for development and tests. Never trust this CA anywhere else.

The test server's certificate is *not* here: it depends on the host's IP. `tools/prep-host.sh` creates it into `tmp/certs/server.{crt,key}`, signed by this CA.

All keys are ECDSA P-256. Certificates are PEM files, stored without a trailing NUL. The firmware adds the NUL when it embeds them.


## Regenerating

**You don't normally need to do anything.** These instructions are only here to *document* how the files *can* be recreated, if needed. The commands work on both macOS (LibreSSL) and Linux (OpenSSL 3), in `bash` and `zsh`. Run them from the repo root.

**CA** (valid for 10 years):

```
$ openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -pkeyopt ec_param_enc:named_curve -out test/ca.key
$ openssl req -x509 -new -key test/ca.key -sha256 -days 3650 \
    -subj "/CN=Demo.edge dev CA" \
    -addext "basicConstraints=critical,CA:TRUE,pathlen:0" \
    -addext "keyUsage=critical,keyCertSign,cRLSign" \
    -out test/ca.crt
```

**Device** (valid for 825 days):

```
$ openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -pkeyopt ec_param_enc:named_curve -out test/dev.key
$ openssl req -new -key test/dev.key -subj "/CN=edge2-dev" \
  | openssl x509 -req -CA test/ca.crt -CAkey test/ca.key -set_serial "0x$(openssl rand -hex 15)" \
    -days 825 -sha256 \
    -extfile <(printf "extendedKeyUsage=clientAuth\nkeyUsage=critical,digitalSignature\nbasicConstraints=CA:FALSE\n") \
    -out test/dev.crt
```

**Check**:

```
$ openssl verify -CAfile test/ca.crt test/dev.crt
test/dev.crt: OK
```

### Notes

- **`ec_param_enc:named_curve` is essential.** Without it, LibreSSL (macOS) writes the curve as explicit parameters, which mbedTLS rejects with `-0x3D00` (`MBEDTLS_ERR_PK_KEY_INVALID_FORMAT`). OpenSSL 3 rejects such certificates as well.
- `-set_serial` with a random value is used instead of `-CAcreateserial`, which would leave a `ca.srl` file behind.
- **Recreating the CA invalidates** `dev.crt` *and* the host's `tmp/certs/server.crt`. Recreate the device cert as above, and rerun `tools/prep-host.sh`.
- The firmware embeds the credentials at compile time, so rebuild and reflash after any change.

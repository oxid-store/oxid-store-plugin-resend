#!/bin/sh
# Gera dist/resend.oxid usando só o Docker.
set -eu
cd "$(dirname "$0")"
docker build --output type=local,dest=dist .
echo "Pacote: dist/resend.oxid"

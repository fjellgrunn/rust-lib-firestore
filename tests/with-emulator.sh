#!/bin/bash
# Exercise only a new loopback emulator container. Never use host credentials.
set -euo pipefail
tmp=$(mktemp -d)
container=
finish() {
  if [[ -n $container ]]; then docker stop "$container" >/dev/null || true; fi
  rm -rf -- "$tmp"
}
trap finish EXIT
export FIRESTORE_EMULATOR_HOST="127.0.0.1:8787"
curl -fsSL --retry 3 -o "$tmp/firestore.jar" \
  https://storage.googleapis.com/firebase-preview-drop/emulator/cloud-firestore-emulator-v1.23.0.jar
echo "05fc86a1b77fd2c2cb145b54a23755a48fdd990699aff2916b8d560bff55867a  $tmp/firestore.jar" | sha256sum -c -
container=$(docker run --rm -d -p 127.0.0.1:8787:8787 -v "$tmp/firestore.jar:/firestore.jar:ro" \
  eclipse-temurin@sha256:daac5882d913911e9e6a8636545b89fa774963a97a2f18f57825d288246ff15a \
  java -Xmx512m -jar /firestore.jar --host 0.0.0.0 --port 8787 --project_id demo-fjell)
address="http://$FIRESTORE_EMULATOR_HOST"
for attempt in $(seq 1 90); do
  if curl --noproxy '*' --max-time 2 -s -o /dev/null "$address/"; then
    "$@"
    exit 0
  fi
  sleep 1
done
docker logs "$container"
exit 1

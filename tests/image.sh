#!/usr/bin/env bash
# Starts the image `phonon-native-en` of this computer with the files of `voices/`, and speaks one sentence.
set -euo pipefail
cd "$(dirname "$0")/.."

mkdir -p voices
container=$(docker run --detach --publish 127.0.0.1::8080 --user "$(id -u):$(id -g)" \
  --volume "$PWD/voices:/voices" phonon-native-en)
speech=$(mktemp)
trap 'docker logs "$container"; docker rm --force "$container" > /dev/null; rm "$speech"' EXIT

# The log ends when the server stops: then `grep` fails.
grep --max-count=1 "^listening on " < <(timeout 120 docker logs --follow "$container" 2>&1)
address=$(docker port "$container" 8080)

[ "$(curl --silent --show-error --fail "http://$address/health")" = ok ]
curl --silent --show-error --fail --output "$speech" \
  --data-raw "The derivative is the slope of the curve." "http://$address/speech?voice=phonon/hugh"
# More than one second of audio: 24,000 samples of 2 bytes.
[ "$(head --bytes=4 "$speech")" = RIFF ] && [ "$(stat --format=%s "$speech")" -gt 48000 ]
echo "The image speaks: $(stat --format=%s "$speech") bytes"

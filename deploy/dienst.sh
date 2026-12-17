#!/usr/bin/env bash
# Web-Oberfläche von mAIgrate als Docker-Container einrichten oder aktualisieren.
#
#   deploy/dienst.sh          Release bauen, Image bauen (falls nötig), Container neu starten
#   deploy/dienst.sh stop     Container anhalten und entfernen
#   deploy/dienst.sh log      Ausgabe des Containers zeigen
#
# Der Container läuft mit restart=unless-stopped und Netzwerk «host»: er erreicht den
# MCP-Server wie die CLI (z. B. localhost:8002) und hört auf [server] port.
# Das Repo-Verzeichnis ist unter demselben Pfad eingebunden; die Ordner aus
# [server] quellen_ordner (maigrate.local.toml) nur lesend.
set -euo pipefail

# ---------------------------------------------------------------- DEF
NAME="maigrate"            # Name des Containers
IMAGE="maigrate-laufzeit"  # Name des Images
# ---------------------------------------------------------------- Ende DEF

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO"

case "${1:-start}" in
  stop)
    docker rm -f "$NAME" >/dev/null 2>&1 && echo "Container $NAME entfernt" || echo "Container $NAME lief nicht"
    exit 0 ;;
  log)
    exec docker logs --tail 100 -f "$NAME" ;;
  start) ;;
  *) echo "Aufruf: $0 [start|stop|log]"; exit 1 ;;
esac

# Release bauen (cargo aus der Umgebung des Benutzers)
if [ -f "$HOME/.cargo/env" ]; then . "$HOME/.cargo/env"; fi
cargo build --release -q
echo "Binary: $REPO/target/release/maigrate"

# Image bauen; ohne Änderung am Dockerfile nimmt Docker den Cache
docker build -q -t "$IMAGE" -f deploy/Dockerfile deploy >/dev/null
echo "Image: $IMAGE"

# Quell-Ordner aus maigrate.local.toml lesen: quellen_ordner = ["a", "b"]
MOUNTS=(-v "$REPO:$REPO")
if [ -f maigrate.local.toml ]; then
  while IFS= read -r d; do
    [ -n "$d" ] && [ -d "$d" ] && MOUNTS+=(-v "$d:$d:ro") && echo "Quell-Ordner (nur lesen): $d"
  done < <(sed -n 's/^quellen_ordner *= *\[\(.*\)\]/\1/p' maigrate.local.toml | tr ',' '\n' | sed 's/^ *"//; s/" *$//')
fi

docker rm -f "$NAME" >/dev/null 2>&1 || true
docker run -d --name "$NAME" --restart unless-stopped --network host \
  "${MOUNTS[@]}" -w "$REPO" "$IMAGE" "$REPO/target/release/maigrate" serve >/dev/null
sleep 2
docker logs "$NAME" 2>&1 | tail -5
docker ps --filter "name=^${NAME}$" --format '{{.Names}}: {{.Status}}'

# Laufzeit für `maigrate serve`. Das Binary kommt nicht ins Image: der Container nutzt das
# Repo-Verzeichnis (Konfiguration, Regeln, Läufe, target/release/maigrate) unter demselben Pfad.
# Bauen und starten: deploy/dienst.sh
FROM debian:bookworm-slim
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates tzdata \
 && rm -rf /var/lib/apt/lists/*
ENV TZ=Europe/Zurich

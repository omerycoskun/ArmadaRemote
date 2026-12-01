#!/usr/bin/env bash
# ArmadaRemote — servis saglik kontrolu + otomatik kurtarma + uyari.
# cron ile 2 dakikada bir calistirin:
#   */2 * * * * /opt/armada/selfhost/scripts/healthcheck.sh >> /var/log/armada-health.log 2>&1
set -uo pipefail

DOMAIN_API="api.KENDI-DOMAININIZ.com"
DOMAIN_SIGNAL="signal.KENDI-DOMAININIZ.com"
ALERT_EMAIL="destek@armadayazilim.com"   # mail komutu kuruluysa

ts() { date '+%Y-%m-%d %H:%M:%S'; }
alert() {
  echo "$(ts) ALARM: $1"
  command -v mail >/dev/null 2>&1 && echo "$1" | mail -s "ArmadaRemote ALARM" "$ALERT_EMAIL" || true
}
restart() {
  echo "$(ts) yeniden baslatiliyor: $1"
  systemctl restart "$1"
}

# 1) Sinyal sunucusu (yerel saglik ucu)
if ! curl -fsS --max-time 5 http://127.0.0.1:21118/healthz >/dev/null; then
  alert "Sinyal sunucusu (armada-signal) yanit vermiyor"
  restart armada-signal
fi

# 2) coturn ayakta mi
if ! systemctl is-active --quiet coturn; then
  alert "coturn calismiyor"
  restart coturn
fi

# 3) nginx ayakta mi
if ! systemctl is-active --quiet nginx; then
  alert "nginx calismiyor"
  restart nginx
fi

# 4) Disaridan TLS sinyal erisimi (wss handshake yerine 443 TLS testi)
if ! curl -fsS --max-time 8 "https://${DOMAIN_SIGNAL}/healthz" >/dev/null; then
  alert "Sinyal sunucusuna disaridan HTTPS erisilemiyor (${DOMAIN_SIGNAL})"
fi

# 5) api.json disaridan okunabiliyor mu
if ! curl -fsS --max-time 8 "https://${DOMAIN_API}/api.json" >/dev/null; then
  alert "api.json disaridan okunamiyor (${DOMAIN_API})"
fi

# 6) Disk doluluk
USE=$(df -P / | awk 'NR==2{gsub("%","",$5); print $5}')
[ "${USE:-0}" -ge 90 ] && alert "Disk doluluk %${USE}"

echo "$(ts) healthcheck tamam"

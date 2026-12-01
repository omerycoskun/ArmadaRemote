#!/usr/bin/env bash
# ArmadaRemote — sunucu firewall (ufw) kurulumu
# Sadece gerekli portlari acar. root ile calistirin: sudo bash ufw-setup.sh
set -euo pipefail

# Varsayilan: gelen kapali, giden acik
ufw default deny incoming
ufw default allow outgoing

# SSH (yonetim) — kendi IP'nizle sinirlamaniz onerilir:
#   ufw allow from <SIZIN_OFIS_IP> to any port 22 proto tcp
ufw allow 22/tcp comment 'SSH yonetim'

# HTTP/HTTPS (nginx: api.json + wss sinyal + Let's Encrypt)
ufw allow 80/tcp  comment 'HTTP (ACME + yonlendirme)'
ufw allow 443/tcp comment 'HTTPS (api.json + wss sinyal)'

# TURN/STUN relay (coturn)
ufw allow 3478/tcp comment 'TURN TCP'
ufw allow 3478/udp comment 'STUN/TURN UDP'
ufw allow 5349/tcp comment 'TURN over TLS'
ufw allow 5349/udp comment 'TURN over DTLS'

# TURN relay port araligi (turnserver.conf min-port/max-port ile AYNI)
ufw allow 49152:65535/udp comment 'TURN relay UDP araligi'
ufw allow 49152:65535/tcp comment 'TURN relay TCP araligi'

ufw --force enable
ufw status verbose
echo ">> Firewall kuruldu. SSH portunu (22) kendi IP'nizle sinirlamayi unutmayin."

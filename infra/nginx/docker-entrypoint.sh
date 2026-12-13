#!/bin/sh
set -eu
if [ "${NGINX_TLS:-0}" = "1" ]; then
  cp /opt/nginx/tls.conf /etc/nginx/conf.d/default.conf
else
  cp /opt/nginx/http.conf /etc/nginx/conf.d/default.conf
fi
exec nginx -g 'daemon off;'

#!/bin/sh

### BEGIN INIT INFO
# Provides:          web-service-uptime-axum
# Required-Start:    $local_fs $network
# Required-Stop:     $local_fs
# Default-Start:     2 3 4 5
# Default-Stop:      0 1 6
# Short-Description: Web service uptime axum
# Description:       Web service example that provides a uptime function that is implemented via Rust Axum
### END INIT INFO

case "$1" in
  start)
    echo "Start web-service-uptime-axum"
    PORT=10002 /opt/web-service-uptime-axum/target/release/web-service-uptime-axum
    ;;
  stop)
    echo "Stop web-service-uptime-axum"
    pgrep '[w]eb-service-uptime-axum' | xargs kill
    ;;
  *)
    echo "Usage: /etc/init.d/web-service-uptime-axum {start|stop}"
    exit 1
    ;;
esac

exit 0

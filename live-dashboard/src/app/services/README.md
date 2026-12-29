# 🔌 `live-dashboard/src/app/services`

Servicios reactivos de comunicación y gestión de estado para el dashboard.

## Archivos

* `pulse-stream.service.ts`: Servicio `PulseStreamService` que gestiona la conexión WebSocket con reconexión automática (`rxjs/webSocket` + `retry`) y expone estado derivado mediante Angular `signal` y `computed`.

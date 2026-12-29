# 🧩 `live-dashboard/src/app`

Módulo principal de componentes, estado reactivo y servicios del dashboard.

## Contenido

* `app.config.ts`: Configuración de proveedores de Angular (`provideZoneChangeDetection`).
* `app.component.{ts,html,css}`: Vista principal con KPIs en vivo (eventos, ingreso neto, anomalías) y tabla reactiva alimentada por Signals.
* [`models/`](./models/README.md): Interfaces TypeScript del modelo analítico.
* [`services/`](./services/README.md): Servicios de conexión WebSocket y estado compartido.

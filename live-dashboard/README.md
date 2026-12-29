# 📊 `live-dashboard` — Dashboard Reactivo en Vivo (Angular 18+)

Aplicación web construida con **Angular 18+** utilizando **Signals** y **RxJS (`webSocket`)** para visualizar en tiempo real las órdenes enriquecidas, ingresos netos acumulados y alertas de anomalías emitidas por `stream-core`.

## Estructura

```text
live-dashboard/
├── angular.json         # Configuración de Angular CLI
├── package.json         # Dependencias y scripts npm
├── tsconfig.json        # Configuración TypeScript
├── config.yml           # Configuración YAML de WebSocket y UI
├── docker-compose.yml   # Ejecución standalone con Nginx
├── Dockerfile           # Build multi-stage Node 20 -> Nginx
├── nginx.conf           # Configuración SPA para Nginx
└── src/                 # Código fuente Angular
```

## Scripts YML incluidos

* [`config.yml`](./config.yml): Define la URL del WebSocket (`ws://localhost:3000/ws/events`), intervalo de reconexión y tamaño máximo del buffer en pantalla.
* [`docker-compose.yml`](./docker-compose.yml): Despliegue standalone en el puerto `4200`.
* [`../.github/workflows/live-dashboard.yml`](../.github/workflows/live-dashboard.yml): Pipeline CI (`npm install`, `tsc --noEmit`, `npm run build`).

## Ejecución local

```bash
npm install
npm start
```

Abrir en el navegador: `http://localhost:4200`.

#!/usr/bin/env bash
set -euo pipefail

# ==============================================================================
# AdventureWorks Live Pulse — Script de Compilación, Pruebas y Despliegue (Bash)
# Uso:
#   ./scripts/pipeline.sh [build|test|deploy|stop|all] [all|data-generator|stream-core|live-dashboard]
# ==============================================================================

ACTION="${1:-all}"
TARGET="${2:-all}"

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"

log() {
  printf "\n\033[1;36m[AW-PULSE]\033[0m %s\n" "$1"
}

err() {
  printf "\n\033[1;31m[ERROR]\033[0m %s\n" "$1" >&2
  exit 1
}

require_cmd() {
  command -v "$1" >/dev/null 2>&1 || err "Comando requerido no encontrado: $1"
}

# ------------------------------------------------------------------------------
# BUILD
# ------------------------------------------------------------------------------
build_data_generator() {
  log "Compilando / preparando data-generator (Python)..."
  require_cmd python3
  cd "${ROOT_DIR}/data-generator"
  if [ ! -d ".venv" ]; then
    python3 -m venv .venv
  fi
  # shellcheck disable=SC1091
  source .venv/bin/activate
  python -m pip install --upgrade pip
  pip install -e ".[dev]"
  python -m py_compile src/*.py tests/*.py
  deactivate
}

build_stream_core() {
  log "Compilando stream-core (Rust --release)..."
  require_cmd cargo
  cd "${ROOT_DIR}/stream-core"
  cargo build --release
}

build_live_dashboard() {
  log "Compilando live-dashboard (Angular)..."
  require_cmd npm
  cd "${ROOT_DIR}/live-dashboard"
  npm install
  npm run build
}

run_build() {
  case "${TARGET}" in
    all)
      build_data_generator
      build_stream_core
      build_live_dashboard
      ;;
    data-generator) build_data_generator ;;
    stream-core)    build_stream_core ;;
    live-dashboard) build_live_dashboard ;;
    *) err "Target inválido: ${TARGET}. Usa: all | data-generator | stream-core | live-dashboard" ;;
  esac
}

# ------------------------------------------------------------------------------
# TEST
# ------------------------------------------------------------------------------
test_data_generator() {
  log "Ejecutando pruebas y lint en data-generator (Python)..."
  cd "${ROOT_DIR}/data-generator"
  if [ ! -d ".venv" ]; then
    build_data_generator
  fi
  # shellcheck disable=SC1091
  source .venv/bin/activate
  ruff check src tests
  pytest -v
  deactivate
}

test_stream_core() {
  log "Ejecutando pruebas, formato y Clippy en stream-core (Rust)..."
  require_cmd cargo
  cd "${ROOT_DIR}/stream-core"
  cargo fmt --all -- --check
  cargo clippy --all-targets -- -D warnings
  cargo test --verbose
}

test_live_dashboard() {
  log "Ejecutando verificación de tipos y build en live-dashboard (Angular)..."
  require_cmd npm
  cd "${ROOT_DIR}/live-dashboard"
  if [ ! -d "node_modules" ]; then
    npm install
  fi
  npx tsc --noEmit
  npm run build
}

run_test() {
  case "${TARGET}" in
    all)
      test_data_generator
      test_stream_core
      test_live_dashboard
      ;;
    data-generator) test_data_generator ;;
    stream-core)    test_stream_core ;;
    live-dashboard) test_live_dashboard ;;
    *) err "Target inválido: ${TARGET}. Usa: all | data-generator | stream-core | live-dashboard" ;;
  esac
}

# ------------------------------------------------------------------------------
# DEPLOY / STOP
# ------------------------------------------------------------------------------
run_deploy() {
  log "Desplegando stack con Docker Compose (target=${TARGET})..."
  require_cmd docker
  cd "${ROOT_DIR}"

  if [ "${TARGET}" = "all" ]; then
    docker compose up -d --build
  else
    docker compose up -d --build "${TARGET}"
  fi

  docker compose ps

  if [ "${TARGET}" = "all" ] || [ "${TARGET}" = "stream-core" ]; then
    log "Verificando salud de stream-core (http://localhost:3000/health)..."
    for i in $(seq 1 15); do
      if curl -fsS http://localhost:3000/health >/dev/null 2>&1; then
        log "stream-core operativo en http://localhost:3000/health"
        break
      fi
      sleep 2
      if [ "$i" -eq 15 ]; then
        log "Aviso: stream-core aún no responde en http://localhost:3000/health (revisa 'docker compose logs stream-core')."
      fi
    done
  fi
}

run_stop() {
  log "Deteniendo contenedores de AdventureWorks Live Pulse..."
  require_cmd docker
  cd "${ROOT_DIR}"
  docker compose down
}

# ------------------------------------------------------------------------------
# MAIN
# ------------------------------------------------------------------------------
case "${ACTION}" in
  build)  run_build ;;
  test)   run_test ;;
  deploy) run_deploy ;;
  stop)   run_stop ;;
  all)
    run_build
    run_test
    run_deploy
    ;;
  -h|--help|help)
    cat <<EOF
Uso: ./scripts/pipeline.sh [ACTION] [TARGET]

ACTIONS:
  build   Compila e instala dependencias de los proyectos
  test    Ejecuta linters, verificación de tipos y pruebas unitarias
  deploy  Construye imágenes y despliega con docker compose
  stop    Detiene los contenedores con docker compose down
  all     Ejecuta build -> test -> deploy (por defecto)

TARGETS:
  all             Todos los proyectos (por defecto)
  data-generator  Proyecto Python
  stream-core     Proyecto Rust
  live-dashboard  Proyecto Angular
EOF
    ;;
  *)
    err "Acción inválida: ${ACTION}. Usa --help para ver opciones."
    ;;
esac

log "Operación '${ACTION}' (target='${TARGET}') finalizada."

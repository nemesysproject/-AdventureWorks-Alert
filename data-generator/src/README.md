# 📦 `data-generator/src`

Código fuente del productor CDC y motor de inyección de caos.

## Módulos

| Archivo | Responsabilidad |
| :--- | :--- |
| `__init__.py` | Inicialización del paquete `src`. |
| `config.py` | Carga `config.yml` y aplica sobrescrituras desde variables de entorno. |
| `models.py` | Modelos Pydantic (`OrderEvent`, `OrderItem`) alineados al esquema JSON de Kafka. |
| `chaos.py` | Inyección controlada de registros corruptos (cantidades negativas, JSON truncado, ítems vacíos, productos desconocidos). |
| `producer.py` | Punto de entrada (`main`): soporta modo `synthetic` y modo `sqlserver` (SQLAlchemy + pyodbc) publicando vía `confluent-kafka`. |

# Otimizações de Performance

## Configurações do SQLite

### WAL Mode (Write-Ahead Logging)
```sql
PRAGMA journal_mode=WAL;
PRAGMA synchronous=NORMAL;
```

**Benefícios:**
- Escritas paralelas mais eficientes
- Menos content ão no banco
- Sincronização de disco otimizada

### Outras otimizações possíveis:

```sql
-- Aumentar cache para operações mais rápidas
PRAGMA cache_size=10000;

-- Desabilitar indexação automática (manual é melhor)
PRAGMA automatic_index=OFF;

-- Usar memory-mapped I/O para acesso mais rápido
PRAGMA mmap_size=30000000;
```

## Recomendações de Deploy

### 1. **Single Instance** (Desenvolvimento/Teste)
- Configure conforme o template atual
- SQLite é perfeito para até ~100-500 RPS

### 2. **Multi-Instance com Load Balancer**
```
                 ┌──────────┐
                 │  Nginx   │
                 │  (LB)    │
                 └────┬─────┘
        ┌────────┬────┴────┬────────┐
        │        │         │        │
    ┌───▼──┐ ┌──▼──┐ ┌──▼──┐ ┌──▼──┐
    │API 1 │ │API 2│ │API 3│ │API 4│
    │SQLite│ │SQLite│ │SQLite│ │SQLite│
    └──────┘ └─────┘ └─────┘ └─────┘
```

**Problema:** Sincronização entre múltiplas instâncias SQLite

**Solução:** Migrar para PostgreSQL

### 3. **Production Ready (Recomendado)**
```
           ┌──────────────┐
           │ Nginx (LB)   │
           └──────┬───────┘
                  │
    ┌─────────────┼─────────────┐
    │             │             │
┌───▼───┐    ┌───▼───┐    ┌───▼───┐
│API RS1│    │API RS2│    │API RS3│
│Axum   │    │Axum   │    │Axum   │
└───┬───┘    └───┬───┘    └───┬───┘
    │            │            │
    └────────────┼────────────┘
                 │
            ┌────▼─────┐
            │PostgreSQL │ (com replicação)
            └──────────┘
```

## Benchmarks Esperados

### Hardware: AWS t3.medium (2 vCPU, 4GB RAM)
- **Throughput**: ~3,500-5,000 RPS
- **Latência P50**: ~5-10ms
- **Latência P99**: ~50-100ms
- **Memória usada**: ~20-30MB por instância

### Usando Apache Bench
```bash
ab -n 10000 -c 100 http://localhost:3000/api/produtos
```

### Usando wrk
```bash
wrk -t4 -c100 -d30s http://localhost:3000/api/produtos
```

## Monitoramento

### Logs
```bash
RUST_LOG=debug cargo run
```

### Métricas Recomendadas
1. Request latency (P50, P95, P99)
2. Error rate
3. Throughput (RPS)
4. Memory usage
5. CPU usage
6. Database connection pool stats

## Possíveis Gargalos e Soluções

| Gargalo | Sintoma | Solução |
|---------|---------|--------|
| CPU | 100% em todas cores | Scale horizontalmente |
| Memória | OOM kills | Aumentar heap ou cache |
| Disco | I/O wait alto | Usar SSD, batch writes |
| BD | Slow queries | Adicionar índices, migrate para PG |
| Rede | Dropped packets | Aumentar TCP backlog, MTU |

## Índices de Banco de Dados

Se precisar melhorar buscas por nome ou criação:

```sql
CREATE INDEX idx_produtos_nome ON produtos(nome);
CREATE INDEX idx_produtos_criado_em ON produtos(criado_em DESC);
```

Atualize [db.rs](../src/db.rs#L17) para adicionar esses índices no método `Database::new()`.

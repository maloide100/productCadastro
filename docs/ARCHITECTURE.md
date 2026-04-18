# Arquitetura da Solução

## Diagrama da API

```
┌─────────────────────────────────────────────────────┐
│           HTTP Requests (Port 3000)                 │
└────────────────────┬────────────────────────────────┘
                     │
                     ▼
        ┌──────────────────────────┐
        │   Axum Web Framework     │
        │  (async, high-performance)│
        └────────────┬─────────────┘
                     │
        ┌────────────┴────────────┐
        │                         │
        ▼                         ▼
    ┌────────────┐          ┌─────────────┐
    │  Handlers  │          │Error Handler│
    │ (GET/POST/ │          │  (ApiError) │
    │ PUT/DELETE)│          └─────────────┘
    └────────────┘
        │
        ▼
    ┌─────────────────┐
    │  Models Layer   │
    │ (Produto)       │
    └────────┬────────┘
             │
             ▼
    ┌──────────────────────┐
    │ Database Layer       │
    │ (SQLite with WAL)    │
    │ - Mutex<Connection>  │
    │ - PRAGMA optimized   │
    └──────────┬───────────┘
               │
               ▼
        ┌────────────────┐
        │ SQLite Database│
        │ (produtos.db)  │
        └────────────────┘
```

## Stack Tecnológico

| Camada | Tecnologia | Por quê |
|--------|-----------|--------|
| **Web Framework** | Axum | Async, minimal overhead, super rápido |
| **Async Runtime** | Tokio | Padrão ouro em Rust, muito eficiente |
| **Banco de Dados** | SQLite | Leve, zero configuração, ACID completo |
| **Serialização** | Serde | Performático, zero-copy quando possível |
| **Logging** | Tracing | Estruturado, baixo overhead |

## Otimizações Implementadas

### 1. **Banco de Dados**
- ✅ WAL Mode (Write-Ahead Logging)
- ✅ PRAGMA synchronous=NORMAL (balanço entre segurança e performance)
- ✅ Mutex compartilhado (evita overhead de pool)
- ✅ Prepared statements (evita parsing SQL repetido)

### 2. **Compilação**
- ✅ LTO (Link-Time Optimization)
- ✅ Single codegen unit (melhor otimização)
- ✅ Strip de símbolos (binary ~10MB)
- ✅ opt-level 3 em release

### 3. **Runtime**
- ✅ Async/await (zero threads overhead)
- ✅ Minimal allocations
- ✅ CORS layer leve
- ✅ Tracing com filtros

## Performance Esperada

### Cenário 1: Desenvolvimento Local
```
Hardware: MacBook Pro M1
- CPU: ~5-10% em carga normal
- Memória: ~15MB idle, ~40MB em pico
- Latência P50: ~1-2ms
- Throughput: ~8,000+ RPS
```

### Cenário 2: AWS t3.medium (2vCPU, 4GB)
```
- CPU: ~30-40% em 5,000 RPS
- Memória: ~25MB
- Latência P50: ~5-10ms
- Latência P99: ~50-100ms
- Throughput: ~3,500-5,000 RPS
```

## Como Escalar

### Fase 1: Single Server
- Atual: SQLite funciona bem até ~500 RPS
- Limite: I/O disco, Mutex contention

### Fase 2: Multiple Instances + Load Balancer
```
Nginx → [API-1, API-2, API-3, API-4]
        ↓
    PostgreSQL (shared)
```

**Mudanças necessárias:**
- Replace rusqlite com `sqlx` ou `tokio-postgres`
- Pool de conexões
- Replicação/backup do PostgreSQL

### Fase 3: Microserviços (se necessário)
- Separar em serviços menores
- Event-driven com Kafka/RabbitMQ
- Cache distribuído (Redis)

## Segurança

⚠️ **Importante:** Este é um template base. Para produção, adicione:

- [ ] Autenticação (JWT, OAuth2)
- [ ] Validação de inputs mais rigorosa
- [ ] Rate limiting
- [ ] CORS específico (não permissive)
- [ ] Sanitização de queries (SQL injection prevention)
- [ ] Logging de auditoria
- [ ] TLS/HTTPS
- [ ] CSRF protection

## Estrutura de Código

```
src/
├── main.rs          # Setup: router, DB, server listen
├── models.rs        # Structs: Produto, Requests
├── db.rs            # Database operations (CRUD)
├── handlers.rs      # HTTP handlers
└── error.rs         # ApiError enum + conversão
```

**Princípios:**
- Separação de concerns clara
- Error handling explícito
- Async/await em todo lado
- Zero runtime globals

## Métricas de Sucesso

Para validar se o template está bom:

```bash
# Teste básico
wrk -t4 -c100 -d30s http://localhost:3000/api/produtos

# Deve atingir:
# - Throughput: > 3,000 RPS
# - Latência média: < 15ms
# - Latência P99: < 100ms
# - CPU: < 50% em uma core
# - Memória: < 50MB
```

## Próximas Melhorias

1. **Caching:**
   - Redis para produtos frequentes
   - In-memory cache com TTL

2. **Observabilidade:**
   - Prometheus metrics
   - Jaeger tracing
   - Structured logging (JSON)

3. **Resiliência:**
   - Circuit breaker
   - Retry logic
   - Bulkhead pattern

4. **Features:**
   - Paginação
   - Filtros avançados
   - Full-text search
   - Webhooks

5. **CI/CD:**
   - GitHub Actions
   - Automated tests
   - Security scanning
   - Performance benchmarks

## Referências

- [Axum Documentation](https://docs.rs/axum/)
- [Tokio Tutorial](https://tokio.rs/)
- [SQLite Performance](https://www.sqlite.org/bestpractice.html)
- [Rust Performance Book](https://nnethercote.github.io/perf-book/)

# Guia de Segurança - API Cadastro Produto

## 🔒 Vulnerabilidades Mitigadas

### 1. SQL Injection
- ✅ **Prepared Statements**: Todos queries usam parameterized queries com `?1, ?2...`
- ✅ **Input Validation**: Validação de padrões perigosos (--,  /\*, sp_, xp_)
- ✅ **Type Safety**: Rust garante type safety em compile time

```rust
// ✅ SEGURO - Prepared statement
conn.execute(
    "INSERT INTO produtos (id, nome) VALUES (?1, ?2)",
    params![id, nome],
)?;

// ❌ INSEGURO - Nunca faça isso!
// let query = format!("SELECT * FROM produtos WHERE id = '{}'", user_input);
```

### 2. Cross-Site Scripting (XSS)
- ✅ **JSON Output**: Respostas como JSON (não HTML)
- ✅ **Security Headers**: Content-Security-Policy configurado
- ✅ **Input Encoding**: Serde serializa automaticamente

Header CSP:
```
Content-Security-Policy: default-src 'self'; script-src 'self'
```

### 3. Authentication & Authorization
- ✅ **JWT Tokens**: Assinados com HS256
- ✅ **Token Expiration**: 24 horas (configurável)
- ✅ **Claims Validation**: Sub, exp, iat verificados

```rust
let token = crear_token("user123", "admin")?;
let claims = validar_token(&token)?;
// Claims automatically validated for expiry
```

### 4. Sensitive Data Exposure
- ✅ **Error Masking**: Erros internos não são expostos ao cliente
- ✅ **HSTS Header**: Força HTTPS
- ✅ **No Server Header**: Remove informações do servidor
- ✅ **Logging Separado**: Erros logados internamente, respostas genéricas ao cliente

```rust
// Erro real
ApiError::DatabaseError("Connection pool exhausted at 192.168.1.100:3306")

// Resposta ao cliente
{ "error": "Database error occurred", "timestamp": "2026-04-18T10:00:00Z" }
```

### 5. Rate Limiting
- ⚠️ **TODO**: Implementar com `tower-governor`
- Recomendação: 100 requisições/minuto por IP

### 6. CORS (Cross-Origin Resource Sharing)
- ⚠️ **ATENÇÃO**: Config atual é permissiva (development only!)

```rust
// ATUAL (Desenvolvimento)
.layer(CorsLayer::permissive())

// PRODUCTION
.layer(
    CorsLayer::new()
        .allow_origin("https://trusted-domain.com".parse()?)
        .allow_methods([GET, POST, PUT, DELETE])
        .allow_headers([CONTENT_TYPE, AUTHORIZATION])
        .max_age(Duration::from_secs(3600))
)
```

### 7. Path Traversal
- ✅ **UUID Validation**: IDs são validados como UUID
- ✅ **No File Access**: Sem acesso direto ao sistema de arquivos

```rust
// ✅ SEGURO
validar_uuid(&id)?; // Rejeita: "../../etc/passwd"

// Aceita: "123e4567-e89b-12d3-a456-426614174000"
```

### 8. Sensitive Headers Removidos
- ✅ Server header removido
- ✅ X-Powered-By não enviado
- ✅ Stack traces não expostos

```
❌ Server: Axum 0.7
❌ X-Powered-By: Rust
✅ (header removido)
```

## 🔐 Implementações de Segurança

### Validação de Inputs

```rust
#[derive(Validate, Deserialize)]
pub struct CriarProdutoRequest {
    #[validate(length(min = 3, max = 255))]
    pub nome: String,
    
    #[validate(range(min = 0.01))]
    pub preco: f64,
}
```

Validações:
- Nome: 3-255 caracteres
- Descrição: 0-1000 caracteres
- Preço: > 0.01
- Quantidade: 0-1.000.000

### Auditoria Completa

Todos os eventos são registrados:

```rust
AuditLog::log_success(
    Some(claims.sub),      // User ID
    "CREATE_PRODUTO",      // Action
    "/api/produtos/123",   // Resource
    "POST",                // Method
    Some("192.168.1.1"),   // IP Address
);
```

Logs incluem:
- Timestamp
- User ID
- Action performed
- Resource accessed
- HTTP Method
- Client IP
- Response status
- Details (se erro)

### JWT Authentication

```bash
# Criar token
curl -X POST http://localhost:3000/login \
  -H "Content-Type: application/json" \
  -d '{"email": "user@example.com", "password": "senha123"}'

# Response
{ "token": "eyJ..." }

# Usar em requests subsequentes
curl -X GET http://localhost:3000/api/produtos \
  -H "Authorization: Bearer eyJ..."
```

Token claims:
```json
{
  "sub": "user_id",
  "exp": 1713484800,
  "iat": 1713398400,
  "rol": "admin"
}
```

## 🧪 Testes de Segurança

### 1. Validação de Entrada

```bash
# ✅ Válido
curl -X POST http://localhost:3000/api/produtos \
  -H "Content-Type: application/json" \
  -d '{
    "nome": "Notebook Dell",
    "descricao": "Laptop profissional",
    "preco": 4999.99,
    "quantidade": 5
  }'

# ❌ Rejeita - nome muito curto
curl -X POST http://localhost:3000/api/produtos \
  -d '{"nome": "A", ...}'
# Response: 400 Bad Request - "Validation failed"

# ❌ Rejeita - preço inválido
curl -X POST http://localhost:3000/api/produtos \
  -d '{"preco": -100, ...}'
# Response: 400 Bad Request - "Price must be greater than 0"

# ❌ Rejeita - SQL injection
curl -X POST http://localhost:3000/api/produtos \
  -d '{"nome": "test -- DROP TABLE produtos;", ...}'
# Response: 400 Bad Request - "Suspicious input detected"
```

### 2. SQL Injection Prevention

```bash
# ✅ Seguro - Prepared statement automaticamente
curl -X GET "http://localhost:3000/api/produtos/123' OR '1'='1"
# Response: 404 Not Found (ID não é UUID válido)

# ✅ Seguro - Unicode/special chars tratados
curl -X POST http://localhost:3000/api/produtos \
  -d '{"nome": "Produto; DROP TABLE--", ...}'
# Detecta padrão suspeito, rejeita com 400
```

### 3. Path Traversal Prevention

```bash
# ✅ Rejeita - não é UUID válido
curl -X GET "http://localhost:3000/api/produtos/../../etc/passwd"
# Response: 400 Bad Request - "Invalid UUID format"

# ✅ Rejeita - caracteres inválidos
curl -X GET "http://localhost:3000/api/produtos/../admin"
# Response: 400 Bad Request - "Invalid UUID format"
```

### 4. Authentication/Authorization

```bash
# ❌ Sem token
curl -X POST http://localhost:3000/api/produtos \
  -H "Content-Type: application/json" \
  -d '{...}'
# Response: 401 Unauthorized

# ❌ Token expirado/inválido
curl -X POST http://localhost:3000/api/produtos \
  -H "Authorization: Bearer invalid-token" \
  -d '{...}'
# Response: 401 Unauthorized

# ✅ Com token válido
curl -X POST http://localhost:3000/api/produtos \
  -H "Authorization: Bearer eyJ0eXAiOiJKV1QiLCJhbGc..." \
  -H "Content-Type: application/json" \
  -d '{...}'
# Response: 201 Created
```

### 5. Security Headers

```bash
curl -i http://localhost:3000/api/produtos

# Verify headers presentes:
✅ X-Frame-Options: DENY
✅ X-XSS-Protection: 1; mode=block
✅ X-Content-Type-Options: nosniff
✅ Content-Security-Policy: default-src 'self'...
✅ Strict-Transport-Security: max-age=31536000...
✅ Referrer-Policy: strict-origin-when-cross-origin
❌ Server: (removido)
❌ X-Powered-By: (removido)
```

### 6. Teste de Auditoria

```bash
# Listar logs
tail -f /var/log/api/audit.log

# Devem conter:
{
  "timestamp": "2026-04-18T10:00:00Z",
  "user_id": "user123",
  "action": "CREATE_PRODUTO",
  "resource": "/api/produtos/abc-123",
  "method": "POST",
  "status": 201,
  "ip_address": "192.168.1.100"
}
```

## 📋 Checklist de Segurança

### Antes de Produção

- [ ] **Secrets Management**
  - [ ] JWT_SECRET definido em env var
  - [ ] Não usar defaults
  - [ ] Min 32 caracteres aleatórios

- [ ] **Database**
  - [ ] Backup automático configurado
  - [ ] Encryption at rest habilitado
  - [ ] WAL mode verificado
  - [ ] Permissões do arquivo db restritas (600)

- [ ] **Network**
  - [ ] HTTPS/TLS configurado
  - [ ] Certificado válido
  - [ ] CORS restritivo (não permissive)
  - [ ] Firewall restringindo acesso

- [ ] **Logging**
  - [ ] Audit logs habilitados
  - [ ] Logs persistidos
  - [ ] Rotação de logs configurada
  - [ ] Acesso aos logs restrito

- [ ] **Dependencies**
  ```bash
  cargo audit  # Verificar vulnerabilidades
  cargo tree   # Ver dependências
  ```

- [ ] **Code Review**
  - [ ] Reviewed por outro dev
  - [ ] Validação de inputs 100%
  - [ ] Sem secrets hardcoded
  - [ ] Sem unwrap() em handlers

- [ ] **Monitoring**
  - [ ] Alertas configurados
  - [ ] Rate limiting implementado
  - [ ] DDoS protection
  - [ ] Logs centralizados

### Após Deploy

- [ ] **Verificação**
  ```bash
  # Health check
  curl -X GET https://api.example.com/health
  
  # Test auth
  curl -X GET https://api.example.com/api/produtos \
    -H "Authorization: Bearer <token>"
  
  # Verificar headers
  curl -i https://api.example.com/api/produtos | grep -E "(X-|Content-Security|Strict-Transport)"
  ```

- [ ] **Penetration Testing**
  - SQL injection attempts
  - XSS payloads
  - CORS bypass
  - Authentication bypass
  - Rate limiting

## 🚨 Vulnerabilidades Conhecidas & Mitigações

| Vulnerabilidade | Status | Mitigação |
|-----------------|--------|-----------|
| SQL Injection | ✅ Mitigado | Prepared statements, input validation |
| XSS | ✅ Mitigado | JSON responses, CSP header |
| CSRF | ⚠️ Parcial | SameSite cookies (não implementado) |
| XXE | ✅ Seguro | Sem XML parsing |
| Deserialization | ✅ Seguro | Serde com validação |
| SSRF | ✅ Seguro | Sem outbound requests |
| Broken Auth | ✅ Mitigado | JWT com validação |
| Sensitive Data | ✅ Mitigado | Error masking, HTTPS |
| Rate Limiting | ❌ TODO | Implementar tower-governor |

## 📚 Referências

- [OWASP Top 10 2021](https://owasp.org/Top10/)
- [Rust Security Guidelines](https://anssi-fr.github.io/rust-guide/)
- [Axum Security](https://docs.rs/axum/latest/axum/)
- [JWT Best Practices](https://tools.ietf.org/html/rfc8949)

## 🔗 Comandos Úteis

### Verificar vulnerabilidades
```bash
cargo audit
cargo audit fetch
cargo tree --duplicates
```

### Análise estática
```bash
cargo clippy
cargo fmt --check
```

### Testes de segurança
```bash
# OWASP ZAP
docker run -t owasp/zap2docker-stable zap-baseline.py -t http://localhost:3000

# SQLMap
sqlmap -u "http://localhost:3000/api/produtos" --data="..." --dbs
```

## ⚠️ Configuração Crítica para Produção

```bash
# .env.production
JWT_SECRET="$(openssl rand -base64 32)"
DATABASE_PATH="/data/produtos.db"
RUST_LOG="info,api=debug"
SERVER_HOST="0.0.0.0"
SERVER_PORT="3000"
CORS_ORIGINS="https://app.example.com,https://www.example.com"
```

## Support

Para relatar vulnerabilidades: security@example.com
NÃO publicar vulnerabilidades antes de 90 dias após notificação.

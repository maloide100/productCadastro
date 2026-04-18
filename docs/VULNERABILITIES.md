# Verificação de Vulnerabilidades

## Dependências de Segurança do Projeto

### Scan de Vulnerabilidades

```bash
# Instalar cargo-audit
cargo install cargo-audit

# Verificar vulnerabilidades conhecidas
cargo audit

# Buscar as vulnerabilidades mais recentes
cargo audit fetch

# Gerar relatório de vulnerabilidades
cargo audit --json > audit_report.json
```

### Análise de Dependências

```bash
# Ver todas as dependências
cargo tree

# Encontrar dependências duplicadas
cargo tree --duplicates

# Ver licenças de dependências
cargo tree --depth 1
```

### Dependências Críticas de Segurança

| Crate | Versão | Propósito | Risco |
|-------|--------|----------|-------|
| `jsonwebtoken` | ^9.2 | JWT authentication | Baixo - mantido ativamente |
| `argon2` | ^0.5 | Password hashing | Baixo - padrão de segurança |
| `validator` | ^0.16 | Input validation | Baixo - bem mantido |
| `axum` | ^0.7 | Web framework | Baixo - tornado.rs |
| `rusqlite` | ^0.31 | SQLite | Baixo - prepared statements |

### Verificação de Dependências Inseguras

❌ **NÃO USAR** (vulnerabilidades conhecidas):
- `uuid` < 0.9 (fixo)
- `chrono` com CVE-2020-26235 (fixo)
- `serde` < 1.0.130
- `tokio` < 0.2.22

✅ **USANDO VERSÕES SEGURAS**:
- jsonwebtoken 9.2+ (seguro)
- argon2 0.5+ (seguro)
- rusqlite 0.31+ (seguro)

## Testes de Segurança

### 1. Unit Tests
```bash
# Rodar todos os testes
cargo test

# Rodar apenas testes de segurança
cargo test security_tests --test security_tests

# Com output detalhado
cargo test security_tests -- --nocapture
```

### 2. Integration Tests
```bash
# Rodar testes de integração
cargo test --test '*' integration

# Com saída verbosa
cargo test --test '*' -- --nocapture
```

### 3. Testes de Validação
```bash
# Verificar que validações estão funcionando
cargo test validation_tests

# Verificar que SQL injection é prevenido
cargo test sql_injection_patterns_rejected

# Verificar que path traversal é prevenido
cargo test path_traversal
```

### 4. Security Tests Bash
```bash
# Certifique-se que a API está rodando
cargo run &

# Executar testes de segurança
chmod +x examples/security_tests.sh
./examples/security_tests.sh http://localhost:3000

# Com token JWT (se implementado)
./examples/security_tests.sh http://localhost:3000 "seu-token-jwt"
```

## Análise Estática

### Clippy (Linter)
```bash
# Verificar com recomendações de lint
cargo clippy

# Verificar com strictness pedantic
cargo clippy -- -W clippy::all

# Gerar relatório
cargo clippy -- -D warnings
```

### Fmt (Code Formatting)
```bash
# Verificar formatação
cargo fmt -- --check

# Auto-formatar
cargo fmt
```

### Análise de Segurança Adicional

```bash
# Usar cargo-security
cargo install cargo-security
cargo security audit

# Usar Kani (formal verification - se disponível)
cargo install --locked kani-verifier
cargo kani
```

## Monitoramento Contínuo

### GitHub Security Features (se usando GitHub)
```yaml
# .github/workflows/security.yml
name: Security Audit

on: [push, pull_request]

jobs:
  audit:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      - run: cargo audit
      
  clippy:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      - run: cargo clippy -- -D warnings
      
  fmt:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      - run: cargo fmt -- --check
```

## Relatório de Segurança

Gerar relatório completo:
```bash
#!/bin/bash
echo "=== Security Report ===" > security_report.txt
echo "Date: $(date)" >> security_report.txt
echo "" >> security_report.txt

echo "=== Cargo Audit ===" >> security_report.txt
cargo audit >> security_report.txt 2>&1

echo "" >> security_report.txt
echo "=== Clippy Warnings ===" >> security_report.txt
cargo clippy --all-targets --all-features -- -D warnings >> security_report.txt 2>&1

echo "" >> security_report.txt
echo "=== Dependency Tree ===" >> security_report.txt
cargo tree --duplicates >> security_report.txt 2>&1

echo "" >> security_report.txt
echo "=== Test Results ===" >> security_report.txt
cargo test --test security_tests -- --nocapture >> security_report.txt 2>&1

cat security_report.txt
```

## Configurações de Segurança Importantes

### Variáveis de Ambiente

```bash
# JWT Secret (OBRIGATÓRIO em produção)
export JWT_SECRET=$(openssl rand -base64 32)

# Logging
export RUST_LOG=info,api=debug

# Database
export DATABASE_PATH=/data/produtos.db

# Server
export SERVER_PORT=3000
export SERVER_HOST=0.0.0.0
```

### Permissões de Arquivo

```bash
# Database should be readable/writable only by app
chmod 600 produtos.db

# Logs should be readable only by app
chmod 600 /var/log/api/audit.log

# Config files should not be world-readable
chmod 600 .env
chmod 600 .env.production
```

## Resposta a Vulnerabilidades

Se encontrar vulnerabilidade:

1. **Não publique a vulnerabilidade**
2. **Notifique os maintainers**
3. **Aguarde 90 dias para patch**
4. **Depois que patcheado, publique disclosure**

Email: security@example.com

## Referências

- [Rust Security Guidelines](https://anssi-fr.github.io/rust-guide/)
- [OWASP Security Testing](https://owasp.org/www-project-web-security-testing-guide/)
- [CWE Top 25](https://cwe.mitre.org/top25/)
- [Cargo Security](https://doc.rust-lang.org/cargo/)

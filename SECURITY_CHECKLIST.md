# 🔒 Checklist de Segurança - API Cadastro Produto

## Antes de Deployar em Produção

### Segurança de Credenciais
- [ ] JWT_SECRET gerado com `openssl rand -base64 32` (min 32 chars)
- [ ] JWT_SECRET nunca hardcoded no código
- [ ] JWT_SECRET em secret manager (HashiCorp Vault, AWS Secrets Manager)
- [ ] Arquivo .env.production não commitado no git
- [ ] .gitignore contém *.env e .env.production

### Banco de Dados
- [ ] SQLite permissions set to 600 (rw-------)
- [ ] WAL mode habilitado (PRAGMA journal_mode=WAL)
- [ ] PRAGMA synchronous=NORMAL para performance
- [ ] Backup automático configurado (daily minimum)
- [ ] Backups testados (restore procedures)
- [ ] Encryption at rest habilitado (se suportado)
- [ ] Access logs habilitados
- [ ] Limite de conexões configurado

### Validação de Inputs
- [ ] Todos os campos têm min/max length
- [ ] Todos os numéricos têm range validation
- [ ] UUID validation para IDs
- [ ] Nenhum campo aceita SQL patterns perigosos
- [ ] Nenhum campo aceita XSS patterns
- [ ] Descrições de erro não expõem detalhes internos
- [ ] Rate limiting por IP configurado

### Autenticação & Autorização
- [ ] JWT tokens com expiração (24h padrão)
- [ ] Refresh token mechanism (se necessário)
- [ ] Claims validation (sub, exp, iat, rol)
- [ ] Senha hashing com Argon2 (se login)
- [ ] CORS restritivo (não permissive)
- [ ] CORS whitelist inclui apenas domínios trusted
- [ ] CORS não expõe Authorization header desnecessariamente

### Headers de Segurança
- [ ] X-Frame-Options: DENY
- [ ] X-Content-Type-Options: nosniff
- [ ] X-XSS-Protection: 1; mode=block
- [ ] Content-Security-Policy: default-src 'self'
- [ ] Strict-Transport-Security: max-age=31536000
- [ ] Referrer-Policy: strict-origin-when-cross-origin
- [ ] Server header removido (não expor versão)
- [ ] X-Powered-By header removido

### Logging & Auditoria
- [ ] Audit logs de todas as operações
- [ ] Logs persistidos (não em memória)
- [ ] Logs rotacionados (e.g., daily, max 100MB)
- [ ] Logs não contêm senhas/tokens
- [ ] Logs estruturados (JSON format)
- [ ] Acesso aos logs restrito (chmod 600)
- [ ] Centralized logging (ELK, Splunk, etc)
- [ ] Alertas para anomalias configurados

### Error Handling
- [ ] Database errors mascarados ao cliente
- [ ] Stack traces não expostos ao usuário
- [ ] Erros genéricos ("Internal Server Error")
- [ ] Detalhes de erro logados internamente
- [ ] HTTP status codes corretos (400, 401, 403, 404, 500)
- [ ] Sem informação técnica em mensagens de erro

### Dependências
- [ ] `cargo audit` passou sem vulnerabilidades críticas
- [ ] Todas as dependências atualizadas (mas testadas)
- [ ] Nenhuma dependência com CVE ativo
- [ ] Processo de atualização de deps definido
- [ ] Pinned versions em Cargo.toml (ou ranges seguras)

### Testes
- [ ] Unit tests rodaram com sucesso
- [ ] Security tests rodaram com sucesso
- [ ] SQL injection tests passaram
- [ ] Path traversal tests passaram
- [ ] XSS prevention tests passaram
- [ ] Authentication tests passaram
- [ ] Integration tests em produção-like env

### HTTPS/TLS
- [ ] SSL/TLS configurado
- [ ] Certificado válido e não expirado
- [ ] TLS 1.2+ obrigatório (não SSL 3.0, TLS 1.0, 1.1)
- [ ] Ciphers fortes configurados
- [ ] HSTS header com max-age >= 31536000
- [ ] Redirect de HTTP -> HTTPS

### Network & Firewall
- [ ] Firewall restringindo acesso
- [ ] Apenas portas necessárias abertas (80, 443)
- [ ] SSH acesso restrito a IPs conhecidos
- [ ] VPN para acesso administrativo
- [ ] DDoS protection (CloudFlare, AWS Shield)
- [ ] Rate limiting por IP/user
- [ ] Connection timeouts configurados

### Monitoring & Alertas
- [ ] Health check endpoint configurado
- [ ] Uptime monitoring (Datadog, New Relic)
- [ ] Error rate alertas
- [ ] Latency alertas
- [ ] CPU/Memory alertas
- [ ] Database connection alertas
- [ ] Failed login alertas
- [ ] Unusual activity alertas
- [ ] Logs agregados e pesquisáveis

### Deployment
- [ ] Blue-green deployment ou canary
- [ ] Rollback plan definido
- [ ] Database migration strategy
- [ ] Zero-downtime deployment
- [ ] Health checks validam antes de ativar
- [ ] Secrets não commitadas no VCS
- [ ] CI/CD pipeline seguro
- [ ] Code review obrigatório

### Backup & Disaster Recovery
- [ ] Backup diário automático
- [ ] Retenção de backups (30 dias minimum)
- [ ] Backups testados mensalmente
- [ ] Restauração testada
- [ ] RTO (Recovery Time Objective) definido
- [ ] RPO (Recovery Point Objective) definido
- [ ] Disaster recovery plan documentado

### Conformidade & Documentação
- [ ] GDPR compliance (se aplicável)
- [ ] Data classification definida
- [ ] Privacy policy atualizada
- [ ] Terms of service incluem security clause
- [ ] Vulnerability disclosure policy
- [ ] Security documentation completa
- [ ] Runbooks para operação
- [ ] Incident response plan

### Pós-Deploy
- [ ] Health check respondendo
- [ ] JWT tokens gerando corretamente
- [ ] Audit logs sendo gerados
- [ ] Security headers presentes
- [ ] CORS funcionando conforme esperado
- [ ] Error handling funcionando (teste 500 error)
- [ ] Rate limiting funcionando (se implementado)
- [ ] Monitoring alertas e métricas chegando

### Testes Contínuos
- [ ] OWASP ZAP scan rodando
- [ ] Dependency updates monitoradas
- [ ] Security advisories subscritos
- [ ] Penetration testing agendado (quarterly)
- [ ] Code review pull requests
- [ ] Static analysis em CI/CD

---

## Assinatura

**Reviewado por:** ________________  
**Data:** ________________  
**Status:** [ ] Aprovado [ ] Reprovado  

Todos os checkboxes devem estar marcados antes de deployar em produção!

---

## Recursos

- [SECURITY.md](docs/SECURITY.md) - Detalhes técnicos
- [VULNERABILITIES.md](docs/VULNERABILITIES.md) - Verificações de segurança
- [OWASP Top 10](https://owasp.org/Top10/)
- [CWE Top 25](https://cwe.mitre.org/top25/)

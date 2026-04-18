# API de Cadastro de Produto - Rust

Template minimalista de uma API REST para cadastro de produtos em Rust, otimizado para mínimo consumo de memória e CPU.

## 🚀 Características

- **Framework**: Axum (async, super leve)
- **Banco de dados**: SQLite com WAL mode (otimizado para escrita)
- **Autenticação**: JWT com expiração configurável
- **Segurança**: Headers de segurança, validação de entrada, auditoria
- **Async Runtime**: Tokio
- **Serialização**: Serde (JSON)
- **Otimizações de compilação**:
  - Link-time optimization (LTO)
  - Strip de símbolos
  - Single codegen unit (melhor otimização)

## 📋 Pré-requisitos

- Rust 1.70+
- Cargo

## 🔧 Configuração

1. **Clone o repositório**
```bash
git clone https://github.com/seu-usuario/api-cadastro-produto.git
cd api-cadastro-produto
```

2. **Configure as variáveis de ambiente**
```bash
# Copie o arquivo de exemplo
cp .env.example .env

# Edite o .env e configure o JWT_SECRET
# IMPORTANTE: Use uma chave secreta forte em produção
export JWT_SECRET="sua-chave-secreta-muito-forte-aqui"
```

3. **Execute**
```bash
cargo run
```

## 📚 Endpoints

### Health Check
```
GET /health
```

### Criar Produto (Requer Auth)
```
POST /api/produtos
Authorization: Bearer <jwt-token>
Content-Type: application/json

{
  "nome": "Produto A",
  "descricao": "Descrição do produto",
  "preco": 99.99,
  "quantidade": 10
}
```

### Listar Produtos (Requer Auth)
```
GET /api/produtos
Authorization: Bearer <jwt-token>
```

### Obter Produto (Requer Auth)
```
GET /api/produtos/{id}
Authorization: Bearer <jwt-token>
```

### Atualizar Produto (Requer Auth)
```
PUT /api/produtos/{id}
Authorization: Bearer <jwt-token>
Content-Type: application/json

{
  "nome": "Novo nome",
  "preco": 150.00
}
```

### Deletar Produto (Requer Auth)
```
DELETE /api/produtos/{id}
Authorization: Bearer <jwt-token>
```

## 🔐 Autenticação

A API usa JWT (JSON Web Tokens) para autenticação. Endpoints protegidos requerem um header `Authorization: Bearer <token>`.

Para obter um token (implementação depende do seu sistema de usuários), use as funções em `src/auth.rs`.

## 🧪 Testes

```bash
# Executar todos os testes
cargo test

# Executar apenas testes de segurança
cargo test security

# Executar apenas testes de integração
cargo test --test integration_tests
```

## 🏗️ Build e Execução

### Desenvolvimento
```bash
cargo run
```

### Release (Otimizado)
```bash
cargo build --release
./target/release/api-cadastro-produto
```

## ⚡ Performance

### Otimizações incluídas:
1. **WAL Mode**: Write-Ahead Logging no SQLite para melhor concorrência
2. **PRAGMA synchronous=NORMAL**: Reduz sincronização de disco sem perder integridade
3. **Mutex em Pool**: Conexão única compartilhada com Mutex (evita overhead de pool)
4. **Axum**: Framework async com overhead mínimo
5. **LTO**: Otimização de linker para código final mais eficiente

### Consumo esperado:
- **Memória**: ~10-15MB em idle
- **CPU**: < 1% sem requisições
- **Throughput**: ~5000+ requisições/segundo (dependendo do hardware)

## 🔒 Segurança

Este projeto implementa várias camadas de segurança:

- **Autenticação JWT** obrigatória
- **Validação de entrada** com sanitização
- **Prepared statements** contra SQL injection
- **Headers de segurança** (CSP, X-Frame-Options, etc.)
- **Auditoria completa** de operações
- **Rate limiting** (TODO)
- **CORS** configurado

Para mais detalhes, veja `docs/SECURITY.md`.

## 🐳 Docker

```bash
# Build
docker build -t api-cadastro-produto .

# Run
docker run -p 3000:3000 -e JWT_SECRET="sua-chave" api-cadastro-produto
```

## 📈 Desenvolvimento Futuro

Para escalar além de um único servidor:
- Migrar para PostgreSQL com pool de conexões (PgBouncer)
- Usar Redis para cache de produtos
- Implementar circuit breaker para resiliência
- Adicionar rate limiting
- Suporte a múltiplos tenants

## 🤝 Contribuição

1. Fork o projeto
2. Crie uma branch para sua feature (`git checkout -b feature/AmazingFeature`)
3. Commit suas mudanças (`git commit -m 'Add some AmazingFeature'`)
4. Push para a branch (`git push origin feature/AmazingFeature`)
5. Abra um Pull Request

## 📄 Licença

Este projeto está sob a licença MIT. Veja o arquivo `LICENSE` para mais detalhes.

## ⚠️ Aviso

Este é um template educacional. Para uso em produção:
- Configure JWT_SECRET forte
- Use HTTPS
- Configure CORS adequadamente
- Implemente rate limiting
- Monitore logs de auditoria
- Faça backup regular do banco

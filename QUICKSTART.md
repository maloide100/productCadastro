# Quick Start Guide

## Pré-requisitos
- Rust 1.70+ (instalação: https://rustup.rs)
- cargo (vem com Rust)

## Instalação Rápida

### 1. Clonar e navegar para pasta
```bash
cd /Volumes/DEV/produc\ cadastro
```

### 2. Compilar e rodar
```bash
cargo run
```

Ou usando make:
```bash
make run
```

A API estará disponível em `http://localhost:3000`

## Primeiro Teste

### Terminal 1 - Rodar a API
```bash
cargo run
```

### Terminal 2 - Fazer requisições

```bash
# Health check
curl http://localhost:3000/health

# Criar produto
curl -X POST http://localhost:3000/api/produtos \
  -H "Content-Type: application/json" \
  -d '{
    "nome": "Mouse Logitech MX Master 3",
    "descricao": "Mouse profissional sem fio",
    "preco": 299.90,
    "quantidade": 25
  }'

# Listar produtos
curl http://localhost:3000/api/produtos | jq .

# Obter produto específico (substitua ID)
curl http://localhost:3000/api/produtos/{ID}

# Atualizar produto
curl -X PUT http://localhost:3000/api/produtos/{ID} \
  -H "Content-Type: application/json" \
  -d '{"preco": 249.90}'

# Deletar produto
curl -X DELETE http://localhost:3000/api/produtos/{ID}
```

## Build para Produção

```bash
cargo build --release
```

Binary final estará em: `target/release/api-cadastro-produto`

Tamanho: ~10-15MB (altamente otimizado)

## Com Docker

```bash
# Build e rodar
docker-compose up --build

# Só rodar se já tiver build
docker-compose up

# Parar
docker-compose down
```

## Estrutura de Arquivos

```
.
├── src/
│   ├── main.rs          # Entry point, setup da API
│   ├── models.rs        # Structs de Produto
│   ├── db.rs            # Camada de banco de dados
│   ├── handlers.rs      # Handlers HTTP
│   └── error.rs         # Tratamento de erros
├── Cargo.toml           # Dependências
├── Dockerfile           # Build em container
├── docker-compose.yml   # Orchestração
├── Makefile             # Comandos úteis
├── README.md            # Documentação completa
└── docs/
    └── OPTIMIZATION.md  # Guia de otimizações
```

## Dica de Performance

Para debug com logs:
```bash
RUST_LOG=debug cargo run
```

Para release otimizado:
```bash
cargo build --release
./target/release/api-cadastro-produto
```

## Troubleshooting

### "Error: listen tcp 0.0.0.0:3000"
Porta 3000 já está em uso. Mude para outra porta editando `main.rs` ou use:
```bash
lsof -i :3000  # Ver o que está usando
kill -9 <PID>  # Matar processo
```

### "database is locked"
Reinicie a aplicação. O SQLite está sincronizando escrita.

### Memória alta
SQLite com WAL mode cria arquivos adicionais. Limpe com:
```bash
rm -f produtos.db*
```

## Próximos Passos

1. Adicionar autenticação (JWT)
2. Implementar paginação em listagens
3. Adicionar busca/filtros
4. Setup de CI/CD
5. Monitoramento com Prometheus
6. Logs estruturados com JSON

Veja [OPTIMIZATION.md](docs/OPTIMIZATION.md) para melhorias de performance.

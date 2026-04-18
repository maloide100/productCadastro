default: help

.PHONY: help setup build run release test clean docker docker-run security-audit security-test format clippy

help:
	@echo "Comandos disponíveis:"
	@echo "  make setup         - Instalar dependências (Rust)"
	@echo "  make build         - Compilar em modo debug"
	@echo "  make run           - Executar em desenvolvimento"
	@echo "  make release       - Compilar para produção"
	@echo "  make test          - Executar testes (scripts de exemplo)"
	@echo "  make security-test - Executar testes de segurança"
	@echo "  make security-audit- Verificar vulnerabilidades com cargo-audit"
	@echo "  make clippy        - Análise estática com clippy"
	@echo "  make format        - Formatar código"
	@echo "  make clean         - Limpar build artifacts"
	@echo "  make docker        - Construir imagem Docker"
	@echo "  make docker-run    - Executar com Docker Compose"
	@echo "  make bench         - Rodar benchmark simples"

setup:
	@echo "✓ Instalando Rust toolchain..."
	curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

build:
	cargo build

run:
	RUST_LOG=debug cargo run

release:
	cargo build --release
	@echo "✓ Binary pronto em target/release/api-cadastro-produto"

test:
	@echo "✓ Executando testes de API..."
	@chmod +x examples/test_api.sh
	@examples/test_api.sh

security-test:
	@echo "✓ Executando testes de segurança..."
	@cargo test --test security_tests -- --nocapture
	@chmod +x examples/security_tests.sh
	@echo "\nExecutando testes bash de segurança..."
	@examples/security_tests.sh http://localhost:3000 || true

security-audit:
	@echo "✓ Verificando vulnerabilidades..."
	@command -v cargo-audit >/dev/null 2>&1 || cargo install cargo-audit
	@cargo audit
	@echo "\n✓ Verificando dependências duplicadas..."
	@cargo tree --duplicates || true

format:
	@echo "✓ Formatando código..."
	@cargo fmt

clippy:
	@echo "✓ Executando clippy..."
	@cargo clippy -- -D warnings

clean:
	cargo clean
	rm -f produtos.db*

docker:
	docker build -t api-cadastro-produto:latest .

docker-run:
	docker-compose up -d
	@echo "✓ API rodando em http://localhost:3000"
	@echo "✓ Banco de dados: ./data/produtos.db"

docker-stop:
	docker-compose down

bench:
	@echo "Você precisa instalar wrk primeiro:"
	@echo "  brew install wrk"
	@echo ""
	@echo "Depois execute:"
	@echo "  wrk -t4 -c100 -d30s http://localhost:3000/api/produtos"

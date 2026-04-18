#!/bin/bash

BASE_URL="http://localhost:3000"

echo "=== Health Check ==="
curl -X GET $BASE_URL/health
echo -e "\n"

echo "=== Criar Produto ==="
RESPONSE=$(curl -X POST $BASE_URL/api/produtos \
  -H "Content-Type: application/json" \
  -d '{
    "nome": "Notebook Dell XPS 13",
    "descricao": "Laptop ultraportátil com processador Intel i7",
    "preco": 4999.99,
    "quantidade": 5
  }')
echo $RESPONSE | jq .
PRODUTO_ID=$(echo $RESPONSE | jq -r '.id')
echo -e "\nProduto ID: $PRODUTO_ID\n"

echo "=== Listar Produtos ==="
curl -X GET $BASE_URL/api/produtos | jq .
echo -e "\n"

echo "=== Obter Produto Específico ==="
curl -X GET $BASE_URL/api/produtos/$PRODUTO_ID | jq .
echo -e "\n"

echo "=== Atualizar Produto ==="
curl -X PUT $BASE_URL/api/produtos/$PRODUTO_ID \
  -H "Content-Type: application/json" \
  -d '{
    "preco": 4500.00,
    "quantidade": 8
  }' | jq .
echo -e "\n"

echo "=== Deletar Produto ==="
curl -X DELETE $BASE_URL/api/produtos/$PRODUTO_ID -v
echo -e "\n"

echo "=== Listar Produtos (Verificar Deletion) ==="
curl -X GET $BASE_URL/api/produtos | jq .

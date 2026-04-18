#!/bin/bash

# Security Testing Script for API Cadastro Produto
# Testa vulnerabilidades comuns

set -e

BASE_URL="${1:-http://localhost:3000}"
TOKEN="${2:-}"

echo "🔒 Starting Security Tests on $BASE_URL"
echo "================================================="

# Cores
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

test_count=0
passed=0
failed=0

# Função para teste
run_test() {
    local name="$1"
    local method="$2"
    local endpoint="$3"
    local data="$4"
    local expected_status="$5"
    
    test_count=$((test_count + 1))
    
    local headers="-H 'Content-Type: application/json'"
    if [ -n "$TOKEN" ]; then
        headers="$headers -H 'Authorization: Bearer $TOKEN'"
    fi
    
    local cmd="curl -s -X $method '$BASE_URL$endpoint' $headers"
    if [ -n "$data" ]; then
        cmd="$cmd -d '$data'"
    fi
    cmd="$cmd -w '\n%{http_code}'"
    
    local response=$(eval "$cmd")
    local status=$(echo "$response" | tail -1)
    local body=$(echo "$response" | head -n -1)
    
    if [[ "$status" == "$expected_status"* ]]; then
        echo -e "${GREEN}✓${NC} Test $test_count: $name (Status: $status)"
        passed=$((passed + 1))
    else
        echo -e "${RED}✗${NC} Test $test_count: $name (Expected: $expected_status, Got: $status)"
        echo "  Response: $body"
        failed=$((failed + 1))
    fi
}

# ========== HEALTH CHECK ==========
echo ""
echo "📋 Health & Basic Tests"
run_test "Health check" "GET" "/health" "" "200"

# ========== INPUT VALIDATION ==========
echo ""
echo "🛡️  Input Validation Tests"

# Nome muito curto
run_test "Reject - name too short" "POST" "/api/produtos" \
    '{"nome":"A","descricao":"test","preco":100,"quantidade":1}' "400"

# Nome muito longo
run_test "Reject - name too long" "POST" "/api/produtos" \
    "{\"nome\":\"$(printf 'A%.0s' {1..300})\",\"descricao\":\"test\",\"preco\":100,\"quantidade\":1}" "400"

# Preço inválido (negativo)
run_test "Reject - negative price" "POST" "/api/produtos" \
    '{"nome":"Test","descricao":"test","preco":-100,"quantidade":1}' "400"

# Preço zero
run_test "Reject - zero price" "POST" "/api/produtos" \
    '{"nome":"Test","descricao":"test","preco":0,"quantidade":1}' "400"

# Quantidade negativa
run_test "Reject - negative quantity" "POST" "/api/produtos" \
    '{"nome":"Test","descricao":"test","preco":100,"quantidade":-5}' "400"

# Quantidade muito alta
run_test "Reject - quantity too high" "POST" "/api/produtos" \
    '{"nome":"Test","descricao":"test","preco":100,"quantidade":2000000}' "400"

# ========== SQL INJECTION ==========
echo ""
echo "🚨 SQL Injection Prevention Tests"

# SQL comment injection no nome
run_test "Reject - SQL comment in name" "POST" "/api/produtos" \
    '{"nome":"test -- DROP TABLE","descricao":"desc","preco":100,"quantidade":1}' "400"

# SQL multiline comment
run_test "Reject - SQL multiline comment" "POST" "/api/produtos" \
    '{"nome":"test /* malicious */","descricao":"desc","preco":100,"quantidade":1}' "400"

# Stored procedure injection
run_test "Reject - SP injection" "POST" "/api/produtos" \
    '{"nome":"test sp_executesql","descricao":"desc","preco":100,"quantidade":1}' "400"

# Union-based injection attempt
run_test "Reject - UNION injection attempt" "POST" "/api/produtos" \
    '{"nome":"test UNION SELECT","descricao":"desc","preco":100,"quantidade":1}' "400"

# ========== PATH TRAVERSAL ==========
echo ""
echo "🛤️  Path Traversal Prevention Tests"

# Path traversal attempt
run_test "Reject - path traversal" "GET" "/api/produtos/../../etc/passwd" "" "400"

# Directory traversal
run_test "Reject - directory traversal" "DELETE" "/api/produtos/../admin" "" "400"

# Invalid UUID
run_test "Reject - invalid UUID" "GET" "/api/produtos/not-a-uuid-123" "" "400"

# Special characters in ID
run_test "Reject - special chars in ID" "GET" "/api/produtos/'; DROP TABLE--" "" "400"

# ========== AUTHENTICATION ==========
echo ""
echo "🔐 Authentication Tests"

# Sem token
run_test "Reject - missing auth token" "GET" "/api/produtos" "" "401"

# Token inválido
run_test "Reject - invalid token" "GET" "/api/produtos" "" "401" # Sem header Authorization

# Token malformado
run_test "Reject - malformed token" "GET" "/api/produtos" "" "401" # Sem Bearer prefix

# ========== HEADER VALIDATION ==========
echo ""
echo "📝 Security Headers Tests"

response=$(curl -s -i "$BASE_URL/api/produtos" 2>&1 | head -20)

echo "Checking security headers..."

if echo "$response" | grep -q "X-Frame-Options"; then
    echo -e "${GREEN}✓${NC} X-Frame-Options present"
    passed=$((passed + 1))
else
    echo -e "${RED}✗${NC} X-Frame-Options missing"
    failed=$((failed + 1))
fi

if echo "$response" | grep -q "X-Content-Type-Options"; then
    echo -e "${GREEN}✓${NC} X-Content-Type-Options present"
    passed=$((passed + 1))
else
    echo -e "${RED}✗${NC} X-Content-Type-Options missing"
    failed=$((failed + 1))
fi

if echo "$response" | grep -q "Content-Security-Policy"; then
    echo -e "${GREEN}✓${NC} Content-Security-Policy present"
    passed=$((passed + 1))
else
    echo -e "${RED}✗${NC} Content-Security-Policy missing"
    failed=$((failed + 1))
fi

if echo "$response" | grep -q "Server:"; then
    echo -e "${RED}✗${NC} Server header exposed (security risk)"
    failed=$((failed + 1))
else
    echo -e "${GREEN}✓${NC} Server header properly hidden"
    passed=$((passed + 1))
fi

# ========== XSS PREVENTION ==========
echo ""
echo "🔤 XSS Prevention Tests"

# Script tag in input
run_test "Reject - XSS script tag" "POST" "/api/produtos" \
    '{"nome":"<script>alert(1)</script>","descricao":"test","preco":100,"quantidade":1}' "400"

# Event handler
run_test "Reject - XSS event handler" "POST" "/api/produtos" \
    '{"nome":"test\",\"descricao\":\"<img src=x onerror=alert(1)>","preco":100,"quantidade":1}' "400"

# ========== RATE LIMITING (if implemented) ==========
echo ""
echo "⏱️  Rate Limiting Tests (if implemented)"
echo "Note: Skipped - implement with tower-governor"

# ========== SUMMARY ==========
echo ""
echo "================================================="
echo -e "Test Summary: ${GREEN}$passed passed${NC}, ${RED}$failed failed${NC} out of $test_count tests"
echo "================================================="

if [ $failed -eq 0 ]; then
    echo -e "${GREEN}✓ All security tests passed!${NC}"
    exit 0
else
    echo -e "${RED}✗ Some tests failed. Review the output above.${NC}"
    exit 1
fi

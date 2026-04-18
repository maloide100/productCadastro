// Security Tests
#[cfg(test)]
mod security_tests {
    use api_cadastro_produto::validation::validar_uuid;
    use api_cadastro_produto::models::CriarProdutoRequest;
    use api_cadastro_produto::auth::{criar_token, validar_token, init_jwt_secret};

    #[test]
    fn test_uuid_validation() {
        assert!(validar_uuid("123e4567-e89b-12d3-a456-426614174000").is_ok());
        assert!(validar_uuid("invalid-uuid").is_err());
        assert!(validar_uuid("../../etc/passwd").is_err());
    }

    #[test]
    fn test_input_validation() {
        let request = CriarProdutoRequest {
            nome: "".to_string(), // Too short
            descricao: "Test".to_string(),
            preco: 10.0,
            quantidade: 5,
        };

        assert!(request.validar().is_err());
    }

    #[test]
    fn test_jwt_token() {
        init_jwt_secret("test-secret".to_string());

        let token = criar_token("user123", "admin").unwrap();
        let claims = validar_token(&token).unwrap();

        assert_eq!(claims.claims.sub, "user123");
        assert_eq!(claims.claims.rol, "admin");
    }

    #[test]
    fn test_sql_injection_prevention() {
        // Since we use prepared statements, this should be safe
        // But test that UUID validation prevents bad IDs
        assert!(validar_uuid("'; DROP TABLE produtos; --").is_err());
    }
}// Security and Vulnerability Tests

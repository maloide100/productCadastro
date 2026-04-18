// Integration Tests
#[cfg(test)]
mod integration_tests {
    use api_cadastro_produto::models::{CriarProdutoRequest, Produto};
    use api_cadastro_produto::db::Database;
    use std::sync::Arc;

    #[tokio::test]
    async fn test_create_and_get_product() {
        let db = Arc::new(Database::new(":memory:").unwrap());

        let request = CriarProdutoRequest {
            nome: "Test Product".to_string(),
            descricao: "Test Description".to_string(),
            preco: 10.0,
            quantidade: 5,
        };

        let produto = Produto::novo(
            request.nome,
            request.descricao,
            request.preco,
            request.quantidade,
        );

        db.criar(&produto).unwrap();

        let retrieved = db.obter_por_id(&produto.id).unwrap().unwrap();

        assert_eq!(retrieved.nome, produto.nome);
        assert_eq!(retrieved.preco, produto.preco);
    }

    #[tokio::test]
    async fn test_list_products() {
        let db = Arc::new(Database::new(":memory:").unwrap());

        let produtos = db.listar().unwrap();
        assert!(produtos.is_empty());
    }
}
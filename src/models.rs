use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Produto {
    pub id: String,
    pub nome: String,
    pub descricao: String,
    pub preco: f64,
    pub quantidade: i32,
    pub criado_em: DateTime<Utc>,
    pub atualizado_em: DateTime<Utc>,
}

#[derive(Debug, Validate, Deserialize)]
pub struct CriarProdutoRequest {
    #[validate(length(min = 3, max = 255, message = "Nome deve ter entre 3 e 255 caracteres"))]
    pub nome: String,

    #[validate(length(min = 0, max = 1000, message = "Descrição não pode exceder 1000 caracteres"))]
    pub descricao: String,

    #[validate(range(min = 0.01, message = "Preço deve ser maior que 0"))]
    pub preco: f64,

    #[validate(range(min = 0, max = 1000000, message = "Quantidade deve estar entre 0 e 1.000.000"))]
    pub quantidade: i32,
}

#[derive(Debug, Validate, Deserialize)]
pub struct AtualizarProdutoRequest {
    #[validate(length(min = 3, max = 255, message = "Nome deve ter entre 3 e 255 caracteres"))]
    pub nome: Option<String>,

    #[validate(length(min = 0, max = 1000, message = "Descrição não pode exceder 1000 caracteres"))]
    pub descricao: Option<String>,

    #[validate(range(min = 0.01, message = "Preço deve ser maior que 0"))]
    pub preco: Option<f64>,

    #[validate(range(min = 0, max = 1000000, message = "Quantidade deve estar entre 0 e 1.000.000"))]
    pub quantidade: Option<i32>,
}

impl Produto {
    pub fn novo(nome: String, descricao: String, preco: f64, quantidade: i32) -> Self {
        let agora = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            nome,
            descricao,
            preco,
            quantidade,
            criado_em: agora,
            atualizado_em: agora,
        }
    }
}

impl CriarProdutoRequest {
    pub fn validar(&self) -> Result<(), validator::ValidationErrors> {
        self.validate()
    }
}

impl AtualizarProdutoRequest {
    pub fn validar(&self) -> Result<(), validator::ValidationErrors> {
        self.validate()
    }
}
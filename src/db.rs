use crate::models::Produto;
use chrono::Utc;
use rusqlite::{Connection, params, OptionalExtension};
use std::sync::Mutex;
use crate::error::ApiError;

pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    pub fn new(db_path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let conn = Connection::open(db_path)?;

        // Optimize for low memory (skip for :memory:)
        if db_path != ":memory:" {
            conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL;")?;
        }

        // Create table
        conn.execute(
            "CREATE TABLE IF NOT EXISTS produtos (
                id TEXT PRIMARY KEY,
                nome TEXT NOT NULL,
                descricao TEXT NOT NULL,
                preco REAL NOT NULL,
                quantidade INTEGER NOT NULL,
                criado_em TEXT NOT NULL,
                atualizado_em TEXT NOT NULL
            )",
            [],
        )?;

        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    pub fn criar(&self, produto: &Produto) -> Result<(), ApiError> {
        let conn = self.conn.lock().map_err(|_| ApiError::LockError)?;

        conn.execute(
            "INSERT INTO produtos (id, nome, descricao, preco, quantidade, criado_em, atualizado_em)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                &produto.id,
                &produto.nome,
                &produto.descricao,
                produto.preco,
                produto.quantidade,
                produto.criado_em.to_rfc3339(),
                produto.atualizado_em.to_rfc3339(),
            ],
        ).map_err(|e| ApiError::DatabaseError(e.to_string()))?;

        Ok(())
    }

    pub fn obter_por_id(&self, id: &str) -> Result<Option<Produto>, ApiError> {
        let conn = self.conn.lock().map_err(|_| ApiError::LockError)?;

        let mut stmt = conn
            .prepare("SELECT id, nome, descricao, preco, quantidade, criado_em, atualizado_em FROM produtos WHERE id = ?1")
            .map_err(|e| ApiError::DatabaseError(e.to_string()))?;

        let produto = stmt
            .query_row(params![id], |row| {
                Ok(Produto {
                    id: row.get(0)?,
                    nome: row.get(1)?,
                    descricao: row.get(2)?,
                    preco: row.get(3)?,
                    quantidade: row.get(4)?,
                    criado_em: chrono::DateTime::parse_from_rfc3339(&row.get::<_, String>(5)?)
                        .map(|dt| dt.with_timezone(&Utc))
                        .unwrap_or_else(|_| Utc::now()),
                    atualizado_em: chrono::DateTime::parse_from_rfc3339(&row.get::<_, String>(6)?)
                        .map(|dt| dt.with_timezone(&Utc))
                        .unwrap_or_else(|_| Utc::now()),
                })
            })
            .optional()
            .map_err(|e| ApiError::DatabaseError(e.to_string()))?;

        Ok(produto)
    }

    pub fn listar(&self) -> Result<Vec<Produto>, ApiError> {
        let conn = self.conn.lock().map_err(|_| ApiError::LockError)?;

        let mut stmt = conn
            .prepare("SELECT id, nome, descricao, preco, quantidade, criado_em, atualizado_em FROM produtos")
            .map_err(|e| ApiError::DatabaseError(e.to_string()))?;

        let produtos = stmt
            .query_map([], |row| {
                Ok(Produto {
                    id: row.get(0)?,
                    nome: row.get(1)?,
                    descricao: row.get(2)?,
                    preco: row.get(3)?,
                    quantidade: row.get(4)?,
                    criado_em: chrono::DateTime::parse_from_rfc3339(&row.get::<_, String>(5)?)
                        .map(|dt| dt.with_timezone(&Utc))
                        .unwrap_or_else(|_| Utc::now()),
                    atualizado_em: chrono::DateTime::parse_from_rfc3339(&row.get::<_, String>(6)?)
                        .map(|dt| dt.with_timezone(&Utc))
                        .unwrap_or_else(|_| Utc::now()),
                })
            })
            .map_err(|e| ApiError::DatabaseError(e.to_string()))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| ApiError::DatabaseError(e.to_string()))?;

        Ok(produtos)
    }

    pub fn atualizar(&self, id: &str, nome: Option<String>, descricao: Option<String>, preco: Option<f64>, quantidade: Option<i32>) -> Result<(), ApiError> {
        let conn = self.conn.lock().map_err(|_| ApiError::LockError)?;
        let agora = Utc::now().to_rfc3339();

        // Build update query safely
        let mut updates = vec!["atualizado_em = ?1".to_string()];
        let mut params_vec = vec![rusqlite::types::Value::Text(agora)];

        if let Some(n) = nome {
            updates.push("nome = ?".to_string());
            params_vec.push(rusqlite::types::Value::Text(n));
        }
        if let Some(d) = descricao {
            updates.push("descricao = ?".to_string());
            params_vec.push(rusqlite::types::Value::Text(d));
        }
        if let Some(p) = preco {
            updates.push("preco = ?".to_string());
            params_vec.push(rusqlite::types::Value::Real(p));
        }
        if let Some(q) = quantidade {
            updates.push("quantidade = ?".to_string());
            params_vec.push(rusqlite::types::Value::Integer(q as i64));
        }

        params_vec.push(rusqlite::types::Value::Text(id.to_string()));

        let sql = format!("UPDATE produtos SET {} WHERE id = ?", updates.join(", "));

        let mut stmt = conn.prepare(&sql)
            .map_err(|e| ApiError::DatabaseError(e.to_string()))?;

        for (i, param) in params_vec.iter().enumerate() {
            stmt.raw_bind_parameter(i + 1, param)
                .map_err(|e| ApiError::DatabaseError(e.to_string()))?;
        }

        stmt.execute([])
            .map_err(|e| ApiError::DatabaseError(e.to_string()))?;

        Ok(())
    }

    pub fn deletar(&self, id: &str) -> Result<(), ApiError> {
        let conn = self.conn.lock().map_err(|_| ApiError::LockError)?;

        conn.execute("DELETE FROM produtos WHERE id = ?1", params![id])
            .map_err(|e| ApiError::DatabaseError(e.to_string()))?;

        Ok(())
    }
}
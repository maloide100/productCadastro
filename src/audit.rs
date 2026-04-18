use chrono::Utc;
use serde::{Deserialize, Serialize};
use tracing::info;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLog {
    pub timestamp: String,
    pub user_id: Option<String>,
    pub action: String,
    pub resource: String,
    pub method: String,
    pub status: u16,
    pub ip_address: Option<String>,
    pub details: Option<String>,
}

impl AuditLog {
    pub fn new(
        user_id: Option<String>,
        action: String,
        resource: String,
        method: String,
        status: u16,
        ip_address: Option<String>,
        details: Option<String>,
    ) -> Self {
        Self {
            timestamp: Utc::now().to_rfc3339(),
            user_id,
            action,
            resource,
            method,
            status,
            ip_address,
            details,
        }
    }

    pub fn log(&self) {
        info!(
            target: "audit",
            user_id = ?self.user_id,
            action = %self.action,
            resource = %self.resource,
            method = %self.method,
            status = self.status,
            ip = ?self.ip_address,
            details = ?self.details,
            "{} - {} - {}",
            self.method,
            self.resource,
            self.action
        );
    }

    pub fn log_validation_error(
        resource: &str,
        method: &str,
        errors: &str,
        ip_address: Option<String>,
    ) {
        let log = Self::new(
            None,
            "VALIDATION_ERROR".to_string(),
            resource.to_string(),
            method.to_string(),
            400,
            ip_address,
            Some(errors.to_string()),
        );
        log.log();
    }

    pub fn log_success(
        user_id: Option<String>,
        action: &str,
        resource: &str,
        method: &str,
        ip_address: Option<String>,
    ) {
        let log = Self::new(
            user_id,
            action.to_string(),
            resource.to_string(),
            method.to_string(),
            200,
            ip_address,
            None,
        );
        log.log();
    }

    pub fn log_unauthorized(resource: &str, ip_address: Option<String>) {
        let log = Self::new(
            None,
            "UNAUTHORIZED_ACCESS_ATTEMPT".to_string(),
            resource.to_string(),
            "ALL".to_string(),
            401,
            ip_address,
            None,
        );
        log.log();
    }

    pub fn log_server_error(
        resource: &str,
        error: &str,
        ip_address: Option<String>,
    ) {
        let log = Self::new(
            None,
            "SERVER_ERROR".to_string(),
            resource.to_string(),
            "ALL".to_string(),
            500,
            ip_address,
            Some(error.to_string()),
        );
        log.log();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audit_log_creation() {
        let log = AuditLog::new(
            Some("user123".to_string()),
            "CREATE".to_string(),
            "/api/produtos".to_string(),
            "POST".to_string(),
            201,
            Some("192.168.1.1".to_string()),
            None,
        );

        assert_eq!(log.user_id, Some("user123".to_string()));
        assert_eq!(log.action, "CREATE");
        assert_eq!(log.status, 201);
    }
}
use std::sync::Arc;

use common::AppError;
use uuid::Uuid;

use crate::models::{ListQuery, ListResponse, UpdateProfileRequest, UserResponse};
use crate::repository::UsersRepository;

/// Business logic for the users domain. Locale-agnostic; errors should be
/// localized by handlers before returning.
pub struct UsersService {
    repo: Arc<dyn UsersRepository>,
}

impl UsersService {
    /// Construct the users service with an injected repository.
    pub fn new(repo: Arc<dyn UsersRepository>) -> Self {
        Self { repo }
    }

    /// Fetch a paginated page of users plus the total count.
    pub async fn list(&self, query: ListQuery) -> Result<ListResponse, AppError> {
        let items = self.repo.list(&query).await.map_err(sqlx_err)?;
        let total = self.repo.count().await.map_err(sqlx_err)?;
        Ok(ListResponse {
            items,
            page: query.page(),
            page_size: query.page_size(),
            total,
        })
    }

    /// Fetch a single user by ID. Returns `AppError::NotFound` when absent.
    pub async fn get(&self, id: Uuid) -> Result<UserResponse, AppError> {
        self.repo
            .find_by_id(id)
            .await
            .map_err(sqlx_err)?
            .ok_or_else(|| AppError::not_found("User"))
    }

    /// Apply profile changes. Currently only `display_name` is mutable.
    pub async fn update_profile(
        &self,
        id: Uuid,
        update: UpdateProfileRequest,
    ) -> Result<UserResponse, AppError> {
        self.repo
            .update_display_name(id, update.display_name.as_deref())
            .await
            .map_err(sqlx_err)?
            .ok_or_else(|| AppError::not_found("User"))
    }

    /// Permanently delete the user. Cascades per the FK definitions.
    pub async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let deleted = self.repo.delete(id).await.map_err(sqlx_err)?;
        if !deleted {
            return Err(AppError::not_found("User"));
        }
        Ok(())
    }
}

fn sqlx_err(e: sqlx::Error) -> AppError {
    tracing::error!(error = %e, "users sqlx error");
    AppError::internal()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::UserResponse;
    use async_trait::async_trait;
    use chrono::Utc;
    use common::ErrorKind;
    use std::collections::HashMap;
    use std::sync::Mutex;
    use uuid::Uuid;

    #[derive(Default)]
    struct MockUsersRepo {
        rows: Mutex<HashMap<Uuid, UserResponse>>,
    }

    impl MockUsersRepo {
        fn with_user(id: Uuid, email: &str) -> Self {
            let mut map = HashMap::new();
            map.insert(
                id,
                UserResponse {
                    id,
                    email: email.into(),
                    role: "user".into(),
                    display_name: None,
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                },
            );
            Self {
                rows: Mutex::new(map),
            }
        }
    }

    #[async_trait]
    impl UsersRepository for MockUsersRepo {
        async fn list(&self, _q: &ListQuery) -> sqlx::Result<Vec<UserResponse>> {
            Ok(self.rows.lock().unwrap().values().cloned().collect())
        }

        async fn count(&self) -> sqlx::Result<i64> {
            Ok(self.rows.lock().unwrap().len() as i64)
        }

        async fn find_by_id(&self, id: Uuid) -> sqlx::Result<Option<UserResponse>> {
            Ok(self.rows.lock().unwrap().get(&id).cloned())
        }

        async fn update_display_name(
            &self,
            id: Uuid,
            display_name: Option<&str>,
        ) -> sqlx::Result<Option<UserResponse>> {
            let mut rows = self.rows.lock().unwrap();
            if let Some(u) = rows.get_mut(&id) {
                u.display_name = display_name.map(str::to_string);
                return Ok(Some(u.clone()));
            }
            Ok(None)
        }

        async fn delete(&self, id: Uuid) -> sqlx::Result<bool> {
            Ok(self.rows.lock().unwrap().remove(&id).is_some())
        }
    }

    #[tokio::test]
    async fn get_returns_not_found_when_missing() {
        let svc = UsersService::new(Arc::new(MockUsersRepo::default()));
        let err = svc.get(Uuid::new_v4()).await.expect_err("should be 404");
        assert!(matches!(err.kind(), ErrorKind::NotFound { .. }));
    }

    #[tokio::test]
    async fn get_returns_user_when_present() {
        let id = Uuid::new_v4();
        let svc = UsersService::new(Arc::new(MockUsersRepo::with_user(id, "ada@example.com")));
        let user = svc.get(id).await.expect("should find user");
        assert_eq!(user.id, id);
        assert_eq!(user.email, "ada@example.com");
    }

    #[tokio::test]
    async fn delete_returns_not_found_when_missing() {
        let svc = UsersService::new(Arc::new(MockUsersRepo::default()));
        let err = svc.delete(Uuid::new_v4()).await.expect_err("should be 404");
        assert!(matches!(err.kind(), ErrorKind::NotFound { .. }));
    }

    #[tokio::test]
    async fn update_profile_changes_display_name() {
        let id = Uuid::new_v4();
        let svc = UsersService::new(Arc::new(MockUsersRepo::with_user(id, "ada@example.com")));
        let updated = svc
            .update_profile(
                id,
                UpdateProfileRequest {
                    display_name: Some("Ada Lovelace".into()),
                },
            )
            .await
            .expect("should update");
        assert_eq!(updated.display_name.as_deref(), Some("Ada Lovelace"));
    }

    #[tokio::test]
    async fn list_returns_paginated_response() {
        let id = Uuid::new_v4();
        let svc = UsersService::new(Arc::new(MockUsersRepo::with_user(id, "ada@example.com")));
        let resp = svc
            .list(ListQuery {
                page: Some(1),
                page_size: Some(10),
            })
            .await
            .expect("should list");
        assert_eq!(resp.total, 1);
        assert_eq!(resp.page, 1);
        assert_eq!(resp.page_size, 10);
    }
}

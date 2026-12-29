//! The wire formats that clients depend on, asserted over HTTP.

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::header::{AUTHORIZATION, CONTENT_TYPE};
use axum::http::{Method, Request, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

use opentracker::auth::Claims;
use opentracker::endpoints::{self, AppState};
use opentracker::persistence;

use crate::utils::*;

struct Client {
    router: Router,
    user_id: Uuid,
    authorization: String,
}

impl Client {
    async fn new(pool: PgPool) -> sqlx::Result<Self> {
        let user_id = some_user(&pool).await?;
        let token = Claims::create_token(user_id).expect("Failed to create a token");

        Ok(Self {
            router: endpoints::router(AppState { pool }),
            user_id,
            authorization: format!("Bearer {token}"),
        })
    }

    async fn send(&self, method: Method, uri: &str, body: Option<Value>) -> Value {
        let request = Request::builder()
            .method(method)
            .uri(uri)
            .header(AUTHORIZATION, &self.authorization);

        let request = match body {
            Some(body) => request
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string())),
            None => request.body(Body::empty()),
        };

        let response = self
            .router
            .clone()
            .oneshot(request.expect("Failed to build a request"))
            .await
            .expect("Failed to send a request");

        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("Failed to read the response body");

        assert_eq!(
            status,
            StatusCode::OK,
            "{uri}: {}",
            String::from_utf8_lossy(&bytes)
        );

        if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes).expect("Response was not JSON")
        }
    }

    async fn get(&self, uri: &str) -> Value {
        self.send(Method::GET, uri, None).await
    }

    async fn put(&self, uri: &str, body: Value) -> Value {
        self.send(Method::PUT, uri, Some(body)).await
    }

    async fn post(&self, uri: &str, body: Value) -> Value {
        self.send(Method::POST, uri, Some(body)).await
    }
}

fn squat() -> Value {
    json!({
        "variant": "Squat",
        "description": "Competition",
        "weight": 150.0,
        "reps": 1,
        "sets": 1,
        "rpe": 8.0,
    })
}

#[sqlx::test]
async fn bodyweight_dates_are_formatted_as_year_month_day(pool: PgPool) -> sqlx::Result<()> {
    let client = Client::new(pool).await?;

    client
        .put("/bodyweights/2022-01-05", json!({ "bodyweight": 82.5 }))
        .await;

    let all = client.get("/bodyweights").await;
    let most_recent = client.get("/bodyweights/most-recent").await;
    let specific = client.get("/bodyweights/2022-01-05").await;

    assert_eq!(all["labels"], json!(["2022-01-05"]));
    assert_eq!(most_recent["recorded"], "2022-01-05");
    assert_eq!(specific["bodyweight"], 82.5);

    Ok(())
}

#[sqlx::test]
async fn workouts_can_be_queried_with_the_timestamps_the_frontend_sends(
    pool: PgPool,
) -> sqlx::Result<()> {
    let client = Client::new(pool).await?;

    client
        .put("/workouts/2022-01-05", json!({ "exercises": [squat()] }))
        .await;

    let workouts = client
        .get("/workouts?start=2022-01-01T00:00:00.000Z&end=2022-01-08T12:34:56.789Z")
        .await;

    assert_eq!(
        workouts,
        json!([{ "recorded": "2022-01-05", "exercises": [squat()] }])
    );

    client
        .get("/workouts/statistics?end=2022-01-08T12:34:56.789Z")
        .await;

    Ok(())
}

#[sqlx::test]
async fn exercise_history_dates_are_formatted_as_year_month_day(pool: PgPool) -> sqlx::Result<()> {
    let client = Client::new(pool).await?;

    client
        .put("/workouts/2022-01-05", json!({ "exercises": [squat()] }))
        .await;

    let lookup = json!({ "variant": "Squat", "description": "Competition" });
    let statistics = client.post("/exercises/statistics", lookup).await;

    assert_eq!(statistics["estimatedMaxes"][0]["recorded"], "2022-01-05");
    assert_eq!(statistics["repPersonalBests"][0]["recorded"], "2022-01-05");

    let before = json!({
        "variant": "Squat",
        "description": "Competition",
        "currentDate": "2022-01-06",
    });

    for uri in ["/exercises/last-session", "/exercises/best-session"] {
        let session = client.post(uri, before.clone()).await;

        assert_eq!(session["recorded"], "2022-01-05", "{uri}");
    }

    Ok(())
}

#[sqlx::test]
async fn email_verification_time_is_formatted_as_rfc_3339(pool: PgPool) -> sqlx::Result<()> {
    let client = Client::new(pool.clone()).await?;

    let unverified = client.get("/email/status").await;
    assert_eq!(unverified["verifiedAt"], Value::Null);

    let status =
        persistence::account::fetch_email_verification_status(client.user_id, &pool).await?;
    persistence::account::verify_email(status.email_address_uid, &pool).await?;

    let verified = client.get("/email/status").await;
    let verified_at = verified["verifiedAt"].as_str().expect("Not a string");

    // Such as `2022-01-05T12:34:56.789012Z`
    assert_eq!(verified_at.find('T'), Some(10), "{verified_at}");
    assert!(verified_at.ends_with('Z'), "{verified_at}");

    Ok(())
}

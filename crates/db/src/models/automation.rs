use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{FromRow, Sqlite, SqlitePool, Transaction};
use thiserror::Error;
use ts_rs::TS;

#[derive(Debug, Error)]
pub enum AutomationError {
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error("Invalid native workflow export: {0}")]
    InvalidExport(String),
    #[error("Workflow run not found")]
    NotFound,
    #[error("Invalid workflow transition from {from} using {action}")]
    InvalidTransition { from: String, action: String },
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NativeWorkflowImportSummary {
    pub workflow_runs: usize,
    pub workflow_steps: usize,
    pub verification_runs: usize,
    pub automation_profiles: usize,
    pub audit_events: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowRunRecord {
    pub id: String,
    pub source_run_id: String,
    pub project_id: Option<String>,
    pub repo_id: Option<String>,
    pub target_branch: Option<String>,
    pub status: String,
    pub started_at: Option<String>,
    pub updated_at: Option<String>,
    pub completed_at: Option<String>,
    pub parent_issue_id: Option<String>,
    pub parent_simple_id: Option<String>,
    pub config_path: Option<String>,
    pub payload: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowStepRecord {
    pub id: String,
    pub workflow_run_id: String,
    pub issue_index: Option<i64>,
    pub issue_title: Option<String>,
    pub step_key: String,
    pub label: Option<String>,
    pub status: String,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
    pub error: Option<String>,
    pub idempotency_key: Option<String>,
    pub resource_issue_id: Option<String>,
    pub resource_workspace_id: Option<String>,
    pub resource_session_id: Option<String>,
    pub resource_pr_url: Option<String>,
    pub resources: Value,
    pub payload: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VerificationRunRecord {
    pub id: String,
    pub workflow_run_id: String,
    pub issue_index: Option<i64>,
    pub issue_title: Option<String>,
    pub kind: String,
    pub provider: Option<String>,
    pub status: String,
    pub profile_kind: Option<String>,
    pub profile_name: Option<String>,
    pub pr_url: Option<String>,
    pub failure_category: Option<String>,
    pub failure_reason: Option<String>,
    pub log_path: Option<String>,
    pub summary_path: Option<String>,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
    pub artifacts: Value,
    pub payload: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AutomationProfileRecord {
    pub id: String,
    pub version: i64,
    pub project_id: Option<String>,
    pub repo_id: Option<String>,
    pub source_run_id: Option<String>,
    pub exported_at: Option<String>,
    pub payload: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowAuditEventRecord {
    pub id: String,
    pub workflow_run_id: String,
    pub source_run_id: Option<String>,
    pub actor: Option<String>,
    pub action: String,
    pub event_created_at: Option<String>,
    pub details: Value,
    pub payload: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowRunDetail {
    pub run: WorkflowRunRecord,
    pub steps: Vec<WorkflowStepRecord>,
    pub verification_runs: Vec<VerificationRunRecord>,
    pub automation_profiles: Vec<AutomationProfileRecord>,
    pub audit_events: Vec<WorkflowAuditEventRecord>,
}

#[derive(Debug, FromRow)]
struct WorkflowRunRow {
    id: String,
    source_run_id: String,
    project_id: Option<String>,
    repo_id: Option<String>,
    target_branch: Option<String>,
    status: String,
    started_at: Option<String>,
    updated_at: Option<String>,
    completed_at: Option<String>,
    parent_issue_id: Option<String>,
    parent_simple_id: Option<String>,
    config_path: Option<String>,
    payload_json: String,
}

#[derive(Debug, FromRow)]
struct WorkflowStepRow {
    id: String,
    workflow_run_id: String,
    issue_index: Option<i64>,
    issue_title: Option<String>,
    step_key: String,
    label: Option<String>,
    status: String,
    started_at: Option<String>,
    completed_at: Option<String>,
    error: Option<String>,
    idempotency_key: Option<String>,
    resource_issue_id: Option<String>,
    resource_workspace_id: Option<String>,
    resource_session_id: Option<String>,
    resource_pr_url: Option<String>,
    resources_json: Option<String>,
    payload_json: String,
}

#[derive(Debug, FromRow)]
struct VerificationRunRow {
    id: String,
    workflow_run_id: String,
    issue_index: Option<i64>,
    issue_title: Option<String>,
    kind: String,
    provider: Option<String>,
    status: String,
    profile_kind: Option<String>,
    profile_name: Option<String>,
    pr_url: Option<String>,
    failure_category: Option<String>,
    failure_reason: Option<String>,
    log_path: Option<String>,
    summary_path: Option<String>,
    started_at: Option<String>,
    completed_at: Option<String>,
    artifacts_json: Option<String>,
    payload_json: String,
}

#[derive(Debug, FromRow)]
struct AutomationProfileRow {
    id: String,
    version: i64,
    project_id: Option<String>,
    repo_id: Option<String>,
    source_run_id: Option<String>,
    exported_at: Option<String>,
    payload_json: String,
}

#[derive(Debug, FromRow)]
struct WorkflowAuditEventRow {
    id: String,
    workflow_run_id: String,
    source_run_id: Option<String>,
    actor: Option<String>,
    action: String,
    event_created_at: Option<String>,
    details_json: Option<String>,
    payload_json: String,
}

pub struct NativeWorkflowStore;

impl NativeWorkflowStore {
    pub async fn import_export(
        pool: &SqlitePool,
        export: &Value,
    ) -> Result<NativeWorkflowImportSummary, AutomationError> {
        validate_export(export)?;

        let workflow_runs = required_array(export, "workflowRuns")?;
        let workflow_steps = required_array(export, "workflowSteps")?;
        let verification_runs = required_array(export, "verificationRuns")?;
        let automation_profiles = required_array(export, "automationProfiles")?;
        let audit_events = required_array(export, "auditEvents")?;

        let mut tx = pool.begin().await?;

        for run in workflow_runs {
            upsert_workflow_run(&mut tx, run).await?;
        }
        for step in workflow_steps {
            upsert_workflow_step(&mut tx, step).await?;
        }
        for verification in verification_runs {
            upsert_verification_run(&mut tx, verification).await?;
        }
        for profile in automation_profiles {
            upsert_automation_profile(&mut tx, profile).await?;
        }
        for event in audit_events {
            upsert_audit_event(&mut tx, event).await?;
        }

        tx.commit().await?;

        Ok(NativeWorkflowImportSummary {
            workflow_runs: workflow_runs.len(),
            workflow_steps: workflow_steps.len(),
            verification_runs: verification_runs.len(),
            automation_profiles: automation_profiles.len(),
            audit_events: audit_events.len(),
        })
    }

    pub async fn list_runs(pool: &SqlitePool) -> Result<Vec<WorkflowRunRecord>, AutomationError> {
        let rows = sqlx::query_as::<_, WorkflowRunRow>(
            r#"SELECT id,
                      source_run_id,
                      project_id,
                      repo_id,
                      target_branch,
                      status,
                      started_at,
                      updated_at,
                      completed_at,
                      parent_issue_id,
                      parent_simple_id,
                      config_path,
                      payload_json
               FROM workflow_runs
               ORDER BY COALESCE(updated_at, completed_at, started_at, imported_at) DESC"#,
        )
        .fetch_all(pool)
        .await?;

        rows.into_iter().map(TryInto::try_into).collect()
    }

    pub async fn get_run_detail(
        pool: &SqlitePool,
        workflow_run_id: &str,
    ) -> Result<Option<WorkflowRunDetail>, AutomationError> {
        let Some(run) = find_run(pool, workflow_run_id).await? else {
            return Ok(None);
        };

        Ok(Some(WorkflowRunDetail {
            steps: find_steps(pool, workflow_run_id).await?,
            verification_runs: find_verification_runs(pool, workflow_run_id).await?,
            automation_profiles: find_profiles(pool, &run.source_run_id).await?,
            audit_events: find_audit_events(pool, workflow_run_id).await?,
            run,
        }))
    }

    pub async fn find_by_issue_id(
        pool: &SqlitePool,
        issue_id: &str,
    ) -> Result<Vec<WorkflowRunDetail>, AutomationError> {
        let run_ids = sqlx::query_scalar::<_, String>(
            r#"SELECT DISTINCT workflow_run_id
               FROM workflow_steps
               WHERE resource_issue_id = ?
               ORDER BY workflow_run_id DESC"#,
        )
        .bind(issue_id)
        .fetch_all(pool)
        .await?;

        details_for_run_ids(pool, run_ids).await
    }

    pub async fn find_by_workspace_id(
        pool: &SqlitePool,
        workspace_id: &str,
    ) -> Result<Vec<WorkflowRunDetail>, AutomationError> {
        let run_ids = sqlx::query_scalar::<_, String>(
            r#"SELECT DISTINCT workflow_run_id
               FROM workflow_steps
               WHERE resource_workspace_id = ?
               ORDER BY workflow_run_id DESC"#,
        )
        .bind(workspace_id)
        .fetch_all(pool)
        .await?;

        details_for_run_ids(pool, run_ids).await
    }

    pub async fn pause_run(
        pool: &SqlitePool,
        workflow_run_id: &str,
    ) -> Result<WorkflowRunDetail, AutomationError> {
        transition_run(pool, workflow_run_id, "pause", "paused").await
    }

    pub async fn resume_run(
        pool: &SqlitePool,
        workflow_run_id: &str,
    ) -> Result<WorkflowRunDetail, AutomationError> {
        transition_run(pool, workflow_run_id, "resume", "running").await
    }

    pub async fn cancel_run(
        pool: &SqlitePool,
        workflow_run_id: &str,
    ) -> Result<WorkflowRunDetail, AutomationError> {
        transition_run(pool, workflow_run_id, "cancel", "cancelled").await
    }
}

async fn details_for_run_ids(
    pool: &SqlitePool,
    run_ids: Vec<String>,
) -> Result<Vec<WorkflowRunDetail>, AutomationError> {
    let mut details = Vec::new();
    for run_id in run_ids {
        if let Some(detail) = NativeWorkflowStore::get_run_detail(pool, &run_id).await? {
            details.push(detail);
        }
    }
    Ok(details)
}

async fn transition_run(
    pool: &SqlitePool,
    workflow_run_id: &str,
    action: &str,
    next_status: &str,
) -> Result<WorkflowRunDetail, AutomationError> {
    let Some(run) = find_run(pool, workflow_run_id).await? else {
        return Err(AutomationError::NotFound);
    };

    if !can_transition(&run.status, action) {
        return Err(AutomationError::InvalidTransition {
            from: run.status,
            action: action.to_string(),
        });
    }

    let mut tx = pool.begin().await?;

    sqlx::query(
        r#"UPDATE workflow_runs
           SET status = ?, updated_at = datetime('now', 'subsec')
           WHERE id = ?"#,
    )
    .bind(next_status)
    .bind(workflow_run_id)
    .execute(&mut *tx)
    .await?;

    let audit_payload = serde_json::json!({
        "id": format!(
            "audit-event:{workflow_run_id}:{action}:{}",
            uuid::Uuid::new_v4()
        ),
        "workflowRunId": workflow_run_id,
        "sourceRunId": run.source_run_id,
        "actor": "vibe-kanban",
        "action": format!("workflow_{action}_requested"),
        "details": {
            "previousStatus": run.status,
            "nextStatus": next_status
        }
    });
    upsert_audit_event(&mut tx, &audit_payload).await?;

    tx.commit().await?;

    NativeWorkflowStore::get_run_detail(pool, workflow_run_id)
        .await?
        .ok_or(AutomationError::NotFound)
}

fn can_transition(current_status: &str, action: &str) -> bool {
    match action {
        "pause" => matches!(
            current_status,
            "running" | "in_progress" | "pending" | "queued"
        ),
        "resume" => current_status == "paused",
        "cancel" => !matches!(
            current_status,
            "completed" | "passed" | "ready_to_merge" | "cancelled"
        ),
        _ => false,
    }
}

async fn upsert_workflow_run(
    tx: &mut Transaction<'_, Sqlite>,
    run: &Value,
) -> Result<(), AutomationError> {
    let id = required_str(run, "id")?;
    let source_run_id = required_str(run, "sourceRunId")?;
    let plan_json = optional_json_string(run.get("plan"))?;
    let payload_json = serde_json::to_string(run)?;

    sqlx::query(
        r#"INSERT INTO workflow_runs (
             id, source_run_id, project_id, repo_id, target_branch, status,
             started_at, updated_at, completed_at, parent_issue_id, parent_simple_id,
             plan_json, config_path, payload_json, imported_at
           )
           VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, datetime('now', 'subsec'))
           ON CONFLICT(id) DO UPDATE SET
             source_run_id = excluded.source_run_id,
             project_id = excluded.project_id,
             repo_id = excluded.repo_id,
             target_branch = excluded.target_branch,
             status = excluded.status,
             started_at = excluded.started_at,
             updated_at = excluded.updated_at,
             completed_at = excluded.completed_at,
             parent_issue_id = excluded.parent_issue_id,
             parent_simple_id = excluded.parent_simple_id,
             plan_json = excluded.plan_json,
             config_path = excluded.config_path,
             payload_json = excluded.payload_json,
             imported_at = excluded.imported_at"#,
    )
    .bind(id)
    .bind(source_run_id)
    .bind(optional_str(run, "projectId"))
    .bind(optional_str(run, "repoId"))
    .bind(optional_str(run, "targetBranch"))
    .bind(required_str(run, "status")?)
    .bind(optional_str(run, "startedAt"))
    .bind(optional_str(run, "updatedAt"))
    .bind(optional_str(run, "completedAt"))
    .bind(optional_str(run, "parentIssueId"))
    .bind(optional_str(run, "parentSimpleId"))
    .bind(plan_json)
    .bind(optional_str(run, "configPath"))
    .bind(payload_json)
    .execute(&mut **tx)
    .await?;

    Ok(())
}

async fn upsert_workflow_step(
    tx: &mut Transaction<'_, Sqlite>,
    step: &Value,
) -> Result<(), AutomationError> {
    let id = required_str(step, "id")?;
    let resources = step.get("resources").cloned().unwrap_or(Value::Null);
    let resources_json = optional_json_string(Some(&resources))?;
    let payload_json = serde_json::to_string(step)?;

    sqlx::query(
        r#"INSERT INTO workflow_steps (
             id, workflow_run_id, issue_index, issue_title, step_key, label, status,
             started_at, completed_at, error, idempotency_key, resource_issue_id,
             resource_workspace_id, resource_session_id, resource_pr_url, resources_json,
             payload_json, imported_at
           )
           VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, datetime('now', 'subsec'))
           ON CONFLICT(id) DO UPDATE SET
             workflow_run_id = excluded.workflow_run_id,
             issue_index = excluded.issue_index,
             issue_title = excluded.issue_title,
             step_key = excluded.step_key,
             label = excluded.label,
             status = excluded.status,
             started_at = excluded.started_at,
             completed_at = excluded.completed_at,
             error = excluded.error,
             idempotency_key = excluded.idempotency_key,
             resource_issue_id = excluded.resource_issue_id,
             resource_workspace_id = excluded.resource_workspace_id,
             resource_session_id = excluded.resource_session_id,
             resource_pr_url = excluded.resource_pr_url,
             resources_json = excluded.resources_json,
             payload_json = excluded.payload_json,
             imported_at = excluded.imported_at"#,
    )
    .bind(id)
    .bind(required_str(step, "workflowRunId")?)
    .bind(optional_i64(step, "issueIndex"))
    .bind(optional_str(step, "issueTitle"))
    .bind(required_str(step, "key")?)
    .bind(optional_str(step, "label"))
    .bind(required_str(step, "status")?)
    .bind(optional_str(step, "startedAt"))
    .bind(optional_str(step, "completedAt"))
    .bind(optional_str(step, "error"))
    .bind(optional_str(step, "idempotencyKey"))
    .bind(optional_str(&resources, "issueId"))
    .bind(optional_str(&resources, "workspaceId"))
    .bind(optional_str(&resources, "sessionId"))
    .bind(optional_str(&resources, "prUrl"))
    .bind(resources_json)
    .bind(payload_json)
    .execute(&mut **tx)
    .await?;

    Ok(())
}

async fn upsert_verification_run(
    tx: &mut Transaction<'_, Sqlite>,
    verification: &Value,
) -> Result<(), AutomationError> {
    let failure = verification
        .get("failureClassification")
        .cloned()
        .unwrap_or(Value::Null);
    let artifacts = verification
        .get("artifacts")
        .cloned()
        .unwrap_or(Value::Array(vec![]));
    let payload_json = serde_json::to_string(verification)?;

    sqlx::query(
        r#"INSERT INTO verification_runs (
             id, workflow_run_id, issue_index, issue_title, kind, provider, status,
             profile_kind, profile_name, pr_url, failure_category, failure_reason,
             log_path, summary_path, started_at, completed_at, artifacts_json,
             payload_json, imported_at
           )
           VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, datetime('now', 'subsec'))
           ON CONFLICT(id) DO UPDATE SET
             workflow_run_id = excluded.workflow_run_id,
             issue_index = excluded.issue_index,
             issue_title = excluded.issue_title,
             kind = excluded.kind,
             provider = excluded.provider,
             status = excluded.status,
             profile_kind = excluded.profile_kind,
             profile_name = excluded.profile_name,
             pr_url = excluded.pr_url,
             failure_category = excluded.failure_category,
             failure_reason = excluded.failure_reason,
             log_path = excluded.log_path,
             summary_path = excluded.summary_path,
             started_at = excluded.started_at,
             completed_at = excluded.completed_at,
             artifacts_json = excluded.artifacts_json,
             payload_json = excluded.payload_json,
             imported_at = excluded.imported_at"#,
    )
    .bind(required_str(verification, "id")?)
    .bind(required_str(verification, "workflowRunId")?)
    .bind(optional_i64(verification, "issueIndex"))
    .bind(optional_str(verification, "issueTitle"))
    .bind(required_str(verification, "kind")?)
    .bind(optional_str(verification, "provider"))
    .bind(required_str(verification, "status")?)
    .bind(optional_str(verification, "profileKind"))
    .bind(optional_str(verification, "profileName"))
    .bind(optional_str(verification, "prUrl"))
    .bind(optional_str(&failure, "category"))
    .bind(optional_str(&failure, "reason"))
    .bind(optional_str(verification, "logPath"))
    .bind(optional_str(verification, "summaryPath"))
    .bind(optional_str(verification, "startedAt"))
    .bind(optional_str(verification, "completedAt"))
    .bind(serde_json::to_string(&artifacts)?)
    .bind(payload_json)
    .execute(&mut **tx)
    .await?;

    Ok(())
}

async fn upsert_automation_profile(
    tx: &mut Transaction<'_, Sqlite>,
    profile: &Value,
) -> Result<(), AutomationError> {
    sqlx::query(
        r#"INSERT INTO automation_profiles (
             id, version, project_id, repo_id, source_run_id, exported_at,
             payload_json, imported_at
           )
           VALUES (?, ?, ?, ?, ?, ?, ?, datetime('now', 'subsec'))
           ON CONFLICT(id) DO UPDATE SET
             version = excluded.version,
             project_id = excluded.project_id,
             repo_id = excluded.repo_id,
             source_run_id = excluded.source_run_id,
             exported_at = excluded.exported_at,
             payload_json = excluded.payload_json,
             imported_at = excluded.imported_at"#,
    )
    .bind(required_str(profile, "id")?)
    .bind(optional_i64(profile, "version").unwrap_or(1))
    .bind(optional_str(profile, "projectId"))
    .bind(optional_str(profile, "repoId"))
    .bind(optional_str(profile, "sourceRunId"))
    .bind(optional_str(profile, "exportedAt"))
    .bind(serde_json::to_string(profile)?)
    .execute(&mut **tx)
    .await?;

    Ok(())
}

async fn upsert_audit_event(
    tx: &mut Transaction<'_, Sqlite>,
    event: &Value,
) -> Result<(), AutomationError> {
    let details = event.get("details").cloned().unwrap_or(Value::Null);
    sqlx::query(
        r#"INSERT INTO workflow_audit_events (
             id, workflow_run_id, source_run_id, actor, action, event_created_at,
             details_json, payload_json, imported_at
           )
           VALUES (?, ?, ?, ?, ?, ?, ?, ?, datetime('now', 'subsec'))
           ON CONFLICT(id) DO UPDATE SET
             workflow_run_id = excluded.workflow_run_id,
             source_run_id = excluded.source_run_id,
             actor = excluded.actor,
             action = excluded.action,
             event_created_at = excluded.event_created_at,
             details_json = excluded.details_json,
             payload_json = excluded.payload_json,
             imported_at = excluded.imported_at"#,
    )
    .bind(required_str(event, "id")?)
    .bind(required_str(event, "workflowRunId")?)
    .bind(optional_str(event, "sourceRunId"))
    .bind(optional_str(event, "actor"))
    .bind(required_str(event, "action")?)
    .bind(optional_str(event, "createdAt"))
    .bind(serde_json::to_string(&details)?)
    .bind(serde_json::to_string(event)?)
    .execute(&mut **tx)
    .await?;

    Ok(())
}

async fn find_run(
    pool: &SqlitePool,
    workflow_run_id: &str,
) -> Result<Option<WorkflowRunRecord>, AutomationError> {
    let row = sqlx::query_as::<_, WorkflowRunRow>(
        r#"SELECT id,
                  source_run_id,
                  project_id,
                  repo_id,
                  target_branch,
                  status,
                  started_at,
                  updated_at,
                  completed_at,
                  parent_issue_id,
                  parent_simple_id,
                  config_path,
                  payload_json
           FROM workflow_runs
           WHERE id = ?"#,
    )
    .bind(workflow_run_id)
    .fetch_optional(pool)
    .await?;

    row.map(TryInto::try_into).transpose()
}

async fn find_steps(
    pool: &SqlitePool,
    workflow_run_id: &str,
) -> Result<Vec<WorkflowStepRecord>, AutomationError> {
    let rows = sqlx::query_as::<_, WorkflowStepRow>(
        r#"SELECT id,
                  workflow_run_id,
                  issue_index,
                  issue_title,
                  step_key,
                  label,
                  status,
                  started_at,
                  completed_at,
                  error,
                  idempotency_key,
                  resource_issue_id,
                  resource_workspace_id,
                  resource_session_id,
                  resource_pr_url,
                  resources_json,
                  payload_json
           FROM workflow_steps
           WHERE workflow_run_id = ?
           ORDER BY COALESCE(issue_index, -1), started_at, id"#,
    )
    .bind(workflow_run_id)
    .fetch_all(pool)
    .await?;

    rows.into_iter().map(TryInto::try_into).collect()
}

async fn find_verification_runs(
    pool: &SqlitePool,
    workflow_run_id: &str,
) -> Result<Vec<VerificationRunRecord>, AutomationError> {
    let rows = sqlx::query_as::<_, VerificationRunRow>(
        r#"SELECT id,
                  workflow_run_id,
                  issue_index,
                  issue_title,
                  kind,
                  provider,
                  status,
                  profile_kind,
                  profile_name,
                  pr_url,
                  failure_category,
                  failure_reason,
                  log_path,
                  summary_path,
                  started_at,
                  completed_at,
                  artifacts_json,
                  payload_json
           FROM verification_runs
           WHERE workflow_run_id = ?
           ORDER BY COALESCE(issue_index, -1), started_at, id"#,
    )
    .bind(workflow_run_id)
    .fetch_all(pool)
    .await?;

    rows.into_iter().map(TryInto::try_into).collect()
}

async fn find_profiles(
    pool: &SqlitePool,
    source_run_id: &str,
) -> Result<Vec<AutomationProfileRecord>, AutomationError> {
    let rows = sqlx::query_as::<_, AutomationProfileRow>(
        r#"SELECT id,
                  version,
                  project_id,
                  repo_id,
                  source_run_id,
                  exported_at,
                  payload_json
           FROM automation_profiles
           WHERE source_run_id = ?
           ORDER BY version DESC, imported_at DESC"#,
    )
    .bind(source_run_id)
    .fetch_all(pool)
    .await?;

    rows.into_iter().map(TryInto::try_into).collect()
}

async fn find_audit_events(
    pool: &SqlitePool,
    workflow_run_id: &str,
) -> Result<Vec<WorkflowAuditEventRecord>, AutomationError> {
    let rows = sqlx::query_as::<_, WorkflowAuditEventRow>(
        r#"SELECT id,
                  workflow_run_id,
                  source_run_id,
                  actor,
                  action,
                  event_created_at,
                  details_json,
                  payload_json
           FROM workflow_audit_events
           WHERE workflow_run_id = ?
           ORDER BY event_created_at, id"#,
    )
    .bind(workflow_run_id)
    .fetch_all(pool)
    .await?;

    rows.into_iter().map(TryInto::try_into).collect()
}

impl TryFrom<WorkflowRunRow> for WorkflowRunRecord {
    type Error = AutomationError;

    fn try_from(row: WorkflowRunRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            source_run_id: row.source_run_id,
            project_id: row.project_id,
            repo_id: row.repo_id,
            target_branch: row.target_branch,
            status: row.status,
            started_at: row.started_at,
            updated_at: row.updated_at,
            completed_at: row.completed_at,
            parent_issue_id: row.parent_issue_id,
            parent_simple_id: row.parent_simple_id,
            config_path: row.config_path,
            payload: parse_json(&row.payload_json)?,
        })
    }
}

impl TryFrom<WorkflowStepRow> for WorkflowStepRecord {
    type Error = AutomationError;

    fn try_from(row: WorkflowStepRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            workflow_run_id: row.workflow_run_id,
            issue_index: row.issue_index,
            issue_title: row.issue_title,
            step_key: row.step_key,
            label: row.label,
            status: row.status,
            started_at: row.started_at,
            completed_at: row.completed_at,
            error: row.error,
            idempotency_key: row.idempotency_key,
            resource_issue_id: row.resource_issue_id,
            resource_workspace_id: row.resource_workspace_id,
            resource_session_id: row.resource_session_id,
            resource_pr_url: row.resource_pr_url,
            resources: parse_optional_json(row.resources_json.as_deref())?,
            payload: parse_json(&row.payload_json)?,
        })
    }
}

impl TryFrom<VerificationRunRow> for VerificationRunRecord {
    type Error = AutomationError;

    fn try_from(row: VerificationRunRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            workflow_run_id: row.workflow_run_id,
            issue_index: row.issue_index,
            issue_title: row.issue_title,
            kind: row.kind,
            provider: row.provider,
            status: row.status,
            profile_kind: row.profile_kind,
            profile_name: row.profile_name,
            pr_url: row.pr_url,
            failure_category: row.failure_category,
            failure_reason: row.failure_reason,
            log_path: row.log_path,
            summary_path: row.summary_path,
            started_at: row.started_at,
            completed_at: row.completed_at,
            artifacts: parse_optional_json(row.artifacts_json.as_deref())?,
            payload: parse_json(&row.payload_json)?,
        })
    }
}

impl TryFrom<AutomationProfileRow> for AutomationProfileRecord {
    type Error = AutomationError;

    fn try_from(row: AutomationProfileRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            version: row.version,
            project_id: row.project_id,
            repo_id: row.repo_id,
            source_run_id: row.source_run_id,
            exported_at: row.exported_at,
            payload: parse_json(&row.payload_json)?,
        })
    }
}

impl TryFrom<WorkflowAuditEventRow> for WorkflowAuditEventRecord {
    type Error = AutomationError;

    fn try_from(row: WorkflowAuditEventRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            workflow_run_id: row.workflow_run_id,
            source_run_id: row.source_run_id,
            actor: row.actor,
            action: row.action,
            event_created_at: row.event_created_at,
            details: parse_optional_json(row.details_json.as_deref())?,
            payload: parse_json(&row.payload_json)?,
        })
    }
}

fn validate_export(export: &Value) -> Result<(), AutomationError> {
    if export.get("kind").and_then(Value::as_str) != Some("vk-native-workflow-export") {
        return Err(AutomationError::InvalidExport(
            "kind must be vk-native-workflow-export".to_string(),
        ));
    }

    for collection in [
        "workflowRuns",
        "workflowSteps",
        "verificationRuns",
        "automationProfiles",
        "auditEvents",
    ] {
        required_array(export, collection)?;
    }

    Ok(())
}

fn required_array<'a>(value: &'a Value, field: &str) -> Result<&'a Vec<Value>, AutomationError> {
    value.get(field).and_then(Value::as_array).ok_or_else(|| {
        AutomationError::InvalidExport(format!("{field} must be present and must be an array"))
    })
}

fn required_str<'a>(value: &'a Value, field: &str) -> Result<&'a str, AutomationError> {
    value.get(field).and_then(Value::as_str).ok_or_else(|| {
        AutomationError::InvalidExport(format!("{field} must be present and must be a string"))
    })
}

fn optional_str<'a>(value: &'a Value, field: &str) -> Option<&'a str> {
    value.get(field).and_then(Value::as_str)
}

fn optional_i64(value: &Value, field: &str) -> Option<i64> {
    value.get(field).and_then(Value::as_i64)
}

fn optional_json_string(value: Option<&Value>) -> Result<Option<String>, AutomationError> {
    match value {
        Some(Value::Null) | None => Ok(None),
        Some(value) => Ok(Some(serde_json::to_string(value)?)),
    }
}

fn parse_json(value: &str) -> Result<Value, AutomationError> {
    Ok(serde_json::from_str(value)?)
}

fn parse_optional_json(value: Option<&str>) -> Result<Value, AutomationError> {
    match value {
        Some(value) => parse_json(value),
        None => Ok(Value::Null),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use sqlx::{Executor, SqlitePool};

    use super::NativeWorkflowStore;

    async fn setup_pool() -> SqlitePool {
        let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
        for statement in
            include_str!("../../migrations/20260609000000_create_native_workflow_tables.sql")
                .split(';')
                .map(str::trim)
                .filter(|statement| !statement.is_empty())
        {
            pool.execute(statement).await.unwrap();
        }
        pool
    }

    fn export_fixture() -> serde_json::Value {
        json!({
          "kind": "vk-native-workflow-export",
          "schemaVersion": 1,
          "workflowRuns": [{
            "id": "workflow-run:phase5",
            "sourceRunId": "phase5",
            "projectId": "project-1",
            "repoId": "repo-1",
            "targetBranch": "origin/main",
            "status": "ready_to_merge",
            "startedAt": "2026-06-09T00:00:00Z",
            "updatedAt": "2026-06-09T00:01:00Z",
            "completedAt": "2026-06-09T00:02:00Z"
          }],
          "workflowSteps": [{
            "id": "workflow-step:phase5:issue-0:issueCreation",
            "workflowRunId": "workflow-run:phase5",
            "issueIndex": 0,
            "issueTitle": "Phase 5 issue",
            "key": "issueCreation",
            "label": "Issue creation",
            "status": "passed",
            "idempotencyKey": "request-1",
            "resources": {
              "issueId": "issue-1",
              "workspaceId": "workspace-1",
              "sessionId": "session-1",
              "prUrl": "https://github.com/example/repo/pull/1"
            }
          }],
          "verificationRuns": [{
            "id": "verification-run:phase5:issue-0:validation:1",
            "workflowRunId": "workflow-run:phase5",
            "issueIndex": 0,
            "issueTitle": "Phase 5 issue",
            "kind": "command_validation",
            "status": "failed",
            "profileKind": "app",
            "profileName": "app-smoke",
            "failedCommand": "maestro test ./flows",
            "exitCode": 1,
            "failureClassification": {
              "category": "app_device_readiness",
              "reason": "mobile_device_or_runtime_not_ready"
            },
            "logPath": "/tmp/validation.log",
            "summaryPath": "/tmp/summary.json",
            "artifacts": [{ "path": "/tmp/screenshot.png", "exists": true }]
          }, {
            "id": "verification-run:phase5:issue-0:pr-checks:1",
            "workflowRunId": "workflow-run:phase5",
            "issueIndex": 0,
            "kind": "pr_checks",
            "provider": "gh",
            "status": "passed",
            "prUrl": "https://github.com/example/repo/pull/1"
          }, {
            "id": "verification-run:phase5:issue-0:pr-review:1",
            "workflowRunId": "workflow-run:phase5",
            "issueIndex": 0,
            "kind": "pr_review",
            "provider": "gh",
            "status": "passed",
            "reviewDecision": "APPROVED",
            "prUrl": "https://github.com/example/repo/pull/1"
          }],
          "automationProfiles": [{
            "id": "automation-profile:project-1:repo-1",
            "version": 1,
            "projectId": "project-1",
            "repoId": "repo-1",
            "sourceRunId": "phase5",
            "classificationPolicy": {
              "categories": ["app_device_readiness"]
            },
            "mergePolicy": { "autoMergeEnabled": false }
          }],
          "auditEvents": [{
            "id": "audit-event:phase5:native-export",
            "workflowRunId": "workflow-run:phase5",
            "sourceRunId": "phase5",
            "actor": "vk-auto-mvp",
            "action": "native_export_created",
            "createdAt": "2026-06-09T00:03:00Z",
            "details": { "runStatus": "ready_to_merge" }
          }, {
            "id": "audit-event:phase5:ready-to-merge",
            "workflowRunId": "workflow-run:phase5",
            "sourceRunId": "phase5",
            "actor": "vk-auto-mvp",
            "action": "ready_to_merge_reached",
            "createdAt": "2026-06-09T00:04:00Z",
            "details": { "humanApprovalRequired": true }
          }]
        })
    }

    #[tokio::test]
    async fn imports_and_queries_native_workflow_export() {
        let pool = setup_pool().await;
        let summary = NativeWorkflowStore::import_export(&pool, &export_fixture())
            .await
            .unwrap();

        assert_eq!(summary.workflow_runs, 1);
        assert_eq!(summary.workflow_steps, 1);
        assert_eq!(summary.verification_runs, 3);
        assert_eq!(summary.audit_events, 2);

        let detail = NativeWorkflowStore::get_run_detail(&pool, "workflow-run:phase5")
            .await
            .unwrap()
            .unwrap();
        assert_eq!(detail.run.status, "ready_to_merge");
        assert_eq!(
            detail.steps[0].resource_workspace_id.as_deref(),
            Some("workspace-1")
        );
        assert!(
            detail
                .verification_runs
                .iter()
                .any(|run| run.failure_category.as_deref() == Some("app_device_readiness"))
        );
        assert_eq!(detail.automation_profiles[0].version, 1);
        assert_eq!(detail.audit_events.len(), 2);

        let by_issue = NativeWorkflowStore::find_by_issue_id(&pool, "issue-1")
            .await
            .unwrap();
        assert_eq!(by_issue.len(), 1);

        let by_workspace = NativeWorkflowStore::find_by_workspace_id(&pool, "workspace-1")
            .await
            .unwrap();
        assert_eq!(by_workspace.len(), 1);
    }

    #[tokio::test]
    async fn controls_imported_workflow_run_status() {
        let pool = setup_pool().await;
        NativeWorkflowStore::import_export(&pool, &export_fixture())
            .await
            .unwrap();

        sqlx::query("UPDATE workflow_runs SET status = 'running' WHERE id = ?")
            .bind("workflow-run:phase5")
            .execute(&pool)
            .await
            .unwrap();

        let paused = NativeWorkflowStore::pause_run(&pool, "workflow-run:phase5")
            .await
            .unwrap();
        assert_eq!(paused.run.status, "paused");
        assert!(
            paused
                .audit_events
                .iter()
                .any(|event| event.action == "workflow_pause_requested")
        );

        let resumed = NativeWorkflowStore::resume_run(&pool, "workflow-run:phase5")
            .await
            .unwrap();
        assert_eq!(resumed.run.status, "running");

        let cancelled = NativeWorkflowStore::cancel_run(&pool, "workflow-run:phase5")
            .await
            .unwrap();
        assert_eq!(cancelled.run.status, "cancelled");
        assert!(
            cancelled
                .audit_events
                .iter()
                .any(|event| event.action == "workflow_cancel_requested")
        );
    }

    #[tokio::test]
    async fn rejects_invalid_export_contract() {
        let pool = setup_pool().await;
        let err = NativeWorkflowStore::import_export(&pool, &json!({"kind": "wrong"}))
            .await
            .unwrap_err();
        assert!(err.to_string().contains("kind must be"));
    }
}

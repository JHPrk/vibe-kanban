use axum::{
    Json, Router,
    extract::{Path, State},
    response::Json as ResponseJson,
    routing::{get, post},
};
use db::models::automation::{
    NativeWorkflowImportSummary, NativeWorkflowStore, WorkflowRunDetail, WorkflowRunRecord,
};
use deployment::Deployment;
use serde_json::Value;
use utils::response::ApiResponse;

use crate::{DeploymentImpl, error::ApiError};

async fn import_native_workflow_export(
    State(deployment): State<DeploymentImpl>,
    Json(payload): Json<Value>,
) -> Result<ResponseJson<ApiResponse<NativeWorkflowImportSummary>>, ApiError> {
    let summary = NativeWorkflowStore::import_export(&deployment.db().pool, &payload).await?;

    Ok(ResponseJson(ApiResponse::success(summary)))
}

async fn list_automation_runs(
    State(deployment): State<DeploymentImpl>,
) -> Result<ResponseJson<ApiResponse<Vec<WorkflowRunRecord>>>, ApiError> {
    let runs = NativeWorkflowStore::list_runs(&deployment.db().pool).await?;

    Ok(ResponseJson(ApiResponse::success(runs)))
}

async fn get_automation_run(
    State(deployment): State<DeploymentImpl>,
    Path(workflow_run_id): Path<String>,
) -> Result<ResponseJson<ApiResponse<WorkflowRunDetail>>, ApiError> {
    let Some(run) =
        NativeWorkflowStore::get_run_detail(&deployment.db().pool, &workflow_run_id).await?
    else {
        return Err(ApiError::NotFound(format!(
            "Workflow run '{}' was not found.",
            workflow_run_id
        )));
    };

    Ok(ResponseJson(ApiResponse::success(run)))
}

async fn pause_automation_run(
    State(deployment): State<DeploymentImpl>,
    Path(workflow_run_id): Path<String>,
) -> Result<ResponseJson<ApiResponse<WorkflowRunDetail>>, ApiError> {
    let run = NativeWorkflowStore::pause_run(&deployment.db().pool, &workflow_run_id).await?;

    Ok(ResponseJson(ApiResponse::success(run)))
}

async fn resume_automation_run(
    State(deployment): State<DeploymentImpl>,
    Path(workflow_run_id): Path<String>,
) -> Result<ResponseJson<ApiResponse<WorkflowRunDetail>>, ApiError> {
    let run = NativeWorkflowStore::resume_run(&deployment.db().pool, &workflow_run_id).await?;

    Ok(ResponseJson(ApiResponse::success(run)))
}

async fn cancel_automation_run(
    State(deployment): State<DeploymentImpl>,
    Path(workflow_run_id): Path<String>,
) -> Result<ResponseJson<ApiResponse<WorkflowRunDetail>>, ApiError> {
    let run = NativeWorkflowStore::cancel_run(&deployment.db().pool, &workflow_run_id).await?;

    Ok(ResponseJson(ApiResponse::success(run)))
}

async fn get_automation_runs_by_issue(
    State(deployment): State<DeploymentImpl>,
    Path(issue_id): Path<String>,
) -> Result<ResponseJson<ApiResponse<Vec<WorkflowRunDetail>>>, ApiError> {
    let runs = NativeWorkflowStore::find_by_issue_id(&deployment.db().pool, &issue_id).await?;

    Ok(ResponseJson(ApiResponse::success(runs)))
}

async fn get_automation_runs_by_workspace(
    State(deployment): State<DeploymentImpl>,
    Path(workspace_id): Path<String>,
) -> Result<ResponseJson<ApiResponse<Vec<WorkflowRunDetail>>>, ApiError> {
    let runs =
        NativeWorkflowStore::find_by_workspace_id(&deployment.db().pool, &workspace_id).await?;

    Ok(ResponseJson(ApiResponse::success(runs)))
}

pub fn router() -> Router<DeploymentImpl> {
    Router::new()
        .route(
            "/automation-runs",
            get(list_automation_runs).post(import_native_workflow_export),
        )
        .route(
            "/automation-runs/import",
            post(import_native_workflow_export),
        )
        .route(
            "/automation-runs/by-issue/{issue_id}",
            get(get_automation_runs_by_issue),
        )
        .route(
            "/automation-runs/by-workspace/{workspace_id}",
            get(get_automation_runs_by_workspace),
        )
        .route(
            "/automation-runs/{workflow_run_id}/pause",
            post(pause_automation_run),
        )
        .route(
            "/automation-runs/{workflow_run_id}/resume",
            post(resume_automation_run),
        )
        .route(
            "/automation-runs/{workflow_run_id}/cancel",
            post(cancel_automation_run),
        )
        .route(
            "/automation-runs/{workflow_run_id}",
            get(get_automation_run),
        )
}

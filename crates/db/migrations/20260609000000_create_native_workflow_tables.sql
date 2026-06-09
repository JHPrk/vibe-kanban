CREATE TABLE workflow_runs (
  id TEXT PRIMARY KEY,
  source_run_id TEXT NOT NULL UNIQUE,
  project_id TEXT,
  repo_id TEXT,
  target_branch TEXT,
  status TEXT NOT NULL,
  started_at TEXT,
  updated_at TEXT,
  completed_at TEXT,
  parent_issue_id TEXT,
  parent_simple_id TEXT,
  plan_json TEXT,
  config_path TEXT,
  payload_json TEXT NOT NULL,
  created_at TEXT NOT NULL DEFAULT (datetime('now', 'subsec')),
  imported_at TEXT NOT NULL DEFAULT (datetime('now', 'subsec'))
);

CREATE INDEX idx_workflow_runs_project_id ON workflow_runs(project_id);
CREATE INDEX idx_workflow_runs_repo_id ON workflow_runs(repo_id);
CREATE INDEX idx_workflow_runs_status ON workflow_runs(status);

CREATE TABLE workflow_steps (
  id TEXT PRIMARY KEY,
  workflow_run_id TEXT NOT NULL,
  issue_index INTEGER,
  issue_title TEXT,
  step_key TEXT NOT NULL,
  label TEXT,
  status TEXT NOT NULL,
  started_at TEXT,
  completed_at TEXT,
  error TEXT,
  idempotency_key TEXT,
  resource_issue_id TEXT,
  resource_workspace_id TEXT,
  resource_session_id TEXT,
  resource_pr_url TEXT,
  resources_json TEXT,
  payload_json TEXT NOT NULL,
  created_at TEXT NOT NULL DEFAULT (datetime('now', 'subsec')),
  imported_at TEXT NOT NULL DEFAULT (datetime('now', 'subsec')),
  FOREIGN KEY(workflow_run_id) REFERENCES workflow_runs(id) ON DELETE CASCADE
);

CREATE INDEX idx_workflow_steps_workflow_run_id ON workflow_steps(workflow_run_id);
CREATE INDEX idx_workflow_steps_resource_issue_id ON workflow_steps(resource_issue_id);
CREATE INDEX idx_workflow_steps_resource_workspace_id ON workflow_steps(resource_workspace_id);
CREATE INDEX idx_workflow_steps_status ON workflow_steps(status);

CREATE TABLE verification_runs (
  id TEXT PRIMARY KEY,
  workflow_run_id TEXT NOT NULL,
  issue_index INTEGER,
  issue_title TEXT,
  kind TEXT NOT NULL,
  provider TEXT,
  status TEXT NOT NULL,
  profile_kind TEXT,
  profile_name TEXT,
  pr_url TEXT,
  failure_category TEXT,
  failure_reason TEXT,
  log_path TEXT,
  summary_path TEXT,
  started_at TEXT,
  completed_at TEXT,
  artifacts_json TEXT,
  payload_json TEXT NOT NULL,
  created_at TEXT NOT NULL DEFAULT (datetime('now', 'subsec')),
  imported_at TEXT NOT NULL DEFAULT (datetime('now', 'subsec')),
  FOREIGN KEY(workflow_run_id) REFERENCES workflow_runs(id) ON DELETE CASCADE
);

CREATE INDEX idx_verification_runs_workflow_run_id ON verification_runs(workflow_run_id);
CREATE INDEX idx_verification_runs_kind ON verification_runs(kind);
CREATE INDEX idx_verification_runs_status ON verification_runs(status);
CREATE INDEX idx_verification_runs_failure_category ON verification_runs(failure_category);

CREATE TABLE automation_profiles (
  id TEXT PRIMARY KEY,
  version INTEGER NOT NULL,
  project_id TEXT,
  repo_id TEXT,
  source_run_id TEXT,
  exported_at TEXT,
  payload_json TEXT NOT NULL,
  created_at TEXT NOT NULL DEFAULT (datetime('now', 'subsec')),
  imported_at TEXT NOT NULL DEFAULT (datetime('now', 'subsec'))
);

CREATE INDEX idx_automation_profiles_project_repo ON automation_profiles(project_id, repo_id);

CREATE TABLE workflow_audit_events (
  id TEXT PRIMARY KEY,
  workflow_run_id TEXT NOT NULL,
  source_run_id TEXT,
  actor TEXT,
  action TEXT NOT NULL,
  event_created_at TEXT,
  details_json TEXT,
  payload_json TEXT NOT NULL,
  created_at TEXT NOT NULL DEFAULT (datetime('now', 'subsec')),
  imported_at TEXT NOT NULL DEFAULT (datetime('now', 'subsec')),
  FOREIGN KEY(workflow_run_id) REFERENCES workflow_runs(id) ON DELETE CASCADE
);

CREATE INDEX idx_workflow_audit_events_workflow_run_id ON workflow_audit_events(workflow_run_id);
CREATE INDEX idx_workflow_audit_events_action ON workflow_audit_events(action);

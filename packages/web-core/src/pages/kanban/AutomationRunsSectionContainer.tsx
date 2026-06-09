import { useMemo } from 'react';
import { PauseIcon, PlayIcon, XCircleIcon } from '@phosphor-icons/react';
import {
  useAutomationRunControl,
  useAutomationRunsByIssue,
  useAutomationRunsByWorkspace,
} from '@/shared/hooks/useAutomationRuns';
import type {
  VerificationRunRecord,
  WorkflowRunDetail,
} from '@/shared/lib/api';

interface AutomationRunsSectionContainerProps {
  issueId?: string;
  workspaceId?: string;
  compact?: boolean;
}

type RunSummary = {
  totalSteps: number;
  completedSteps: number;
  failedSteps: number;
  totalVerifications: number;
  passedVerifications: number;
  failedVerifications: number;
  latestFailure: VerificationRunRecord | null;
  latestArtifactRun: VerificationRunRecord | null;
};

function summarizeRun(detail: WorkflowRunDetail): RunSummary {
  const failedVerifications = detail.verificationRuns.filter(
    (run) => run.status === 'failed' || run.status === 'error'
  );

  return {
    totalSteps: detail.steps.length,
    completedSteps: detail.steps.filter((step) => step.status === 'completed')
      .length,
    failedSteps: detail.steps.filter(
      (step) => step.status === 'failed' || step.status === 'error'
    ).length,
    totalVerifications: detail.verificationRuns.length,
    passedVerifications: detail.verificationRuns.filter(
      (run) => run.status === 'passed' || run.status === 'success'
    ).length,
    failedVerifications: failedVerifications.length,
    latestFailure: failedVerifications[0] ?? null,
    latestArtifactRun:
      detail.verificationRuns.find(
        (run) =>
          run.prUrl ||
          run.logPath ||
          run.summaryPath ||
          extractArtifactRefs(run.artifacts).length > 0
      ) ?? null,
  };
}

function formatTimestamp(value: string | null): string {
  if (!value) {
    return 'not recorded';
  }

  const date = new Date(value);
  if (Number.isNaN(date.getTime())) {
    return value;
  }

  return date.toLocaleString();
}

function statusClassName(status: string): string {
  if (['completed', 'passed', 'success'].includes(status)) {
    return 'bg-success/10 text-success border-success/20';
  }

  if (['failed', 'error', 'cancelled'].includes(status)) {
    return 'bg-danger/10 text-danger border-danger/20';
  }

  if (['running', 'in_progress', 'pending'].includes(status)) {
    return 'bg-warning/10 text-warning border-warning/20';
  }

  return 'bg-secondary text-low border-secondary';
}

function canPause(status: string): boolean {
  return ['running', 'in_progress', 'pending', 'queued'].includes(status);
}

function canResume(status: string): boolean {
  return status === 'paused';
}

function canCancel(status: string): boolean {
  return !['completed', 'passed', 'ready_to_merge', 'cancelled'].includes(
    status
  );
}

function hrefFor(value: string): string | null {
  return /^https?:\/\//.test(value) ? value : null;
}

function extractArtifactRefs(
  value: unknown
): { label: string; value: string }[] {
  if (!Array.isArray(value)) {
    return [];
  }

  return value
    .flatMap((artifact, index) => {
      if (typeof artifact === 'string') {
        return [{ label: `Artifact ${index + 1}`, value: artifact }];
      }

      if (!artifact || typeof artifact !== 'object') {
        return [];
      }

      const record = artifact as Record<string, unknown>;
      const rawValue = record.url ?? record.path ?? record.file;
      if (typeof rawValue !== 'string') {
        return [];
      }

      const rawLabel = record.label ?? record.name ?? record.kind;
      return [
        {
          label:
            typeof rawLabel === 'string' ? rawLabel : `Artifact ${index + 1}`,
          value: rawValue,
        },
      ];
    })
    .slice(0, 3);
}

function ArtifactRef({
  label,
  value,
}: {
  label: string;
  value: string | null;
}) {
  if (!value) {
    return null;
  }

  const href = hrefFor(value);

  if (href) {
    return (
      <a
        href={href}
        target="_blank"
        rel="noreferrer"
        className="truncate text-xs text-brand hover:underline"
        title={value}
      >
        {label}
      </a>
    );
  }

  return (
    <span className="truncate text-xs text-low" title={value}>
      {label}: {value}
    </span>
  );
}

export function AutomationRunsSectionContainer({
  issueId,
  workspaceId,
  compact = false,
}: AutomationRunsSectionContainerProps) {
  const issueQuery = useAutomationRunsByIssue(issueId, { enabled: !!issueId });
  const workspaceQuery = useAutomationRunsByWorkspace(workspaceId, {
    enabled: !issueId && !!workspaceId,
  });

  const query = issueId ? issueQuery : workspaceQuery;
  const runs = query.data ?? [];
  const isLoading = query.isLoading;
  const isError = query.isError;
  const controlMutation = useAutomationRunControl();

  const runSummaries = useMemo(
    () => runs.map((run) => ({ detail: run, summary: summarizeRun(run) })),
    [runs]
  );

  if (!issueId && !workspaceId) {
    return null;
  }

  return (
    <section
      className={
        compact
          ? 'border-b px-base py-half bg-primary'
          : 'border-t px-base py-base bg-primary'
      }
    >
      <div className="flex items-center justify-between gap-base">
        <h3 className="text-sm font-medium text-normal">Automation Runs</h3>
        <span className="text-xs text-low">{runs.length}</span>
      </div>

      {isLoading && (
        <p className="mt-half text-xs text-low">Loading automation status...</p>
      )}

      {isError && (
        <p className="mt-half text-xs text-danger">
          Failed to load automation status.
        </p>
      )}

      {!isLoading && !isError && runs.length === 0 && (
        <p className="mt-half text-xs text-low">
          No native workflow runs have been imported yet.
        </p>
      )}

      {runSummaries.length > 0 && (
        <div className="mt-half flex flex-col gap-half">
          {runSummaries.map(({ detail, summary }) => (
            <div
              key={detail.run.id}
              className="rounded-sm border bg-secondary/40 px-small py-half"
            >
              <div className="flex items-start justify-between gap-base">
                <div className="min-w-0">
                  <div className="truncate font-ibm-plex-mono text-xs text-normal">
                    {detail.run.sourceRunId}
                  </div>
                  <div className="mt-0.5 text-xs text-low">
                    {formatTimestamp(
                      detail.run.updatedAt ??
                        detail.run.completedAt ??
                        detail.run.startedAt
                    )}
                  </div>
                </div>
                <span
                  className={`shrink-0 rounded-sm border px-half py-0.5 text-xs ${statusClassName(
                    detail.run.status
                  )}`}
                >
                  {detail.run.status}
                </span>
              </div>

              <div className="mt-half grid grid-cols-2 gap-half text-xs text-low">
                <span>
                  Steps {summary.completedSteps}/{summary.totalSteps}
                  {summary.failedSteps > 0
                    ? `, ${summary.failedSteps} failed`
                    : ''}
                </span>
                <span>
                  Checks {summary.passedVerifications}/
                  {summary.totalVerifications}
                  {summary.failedVerifications > 0
                    ? `, ${summary.failedVerifications} failed`
                    : ''}
                </span>
              </div>

              {summary.latestFailure && (
                <div className="mt-half rounded-sm bg-danger/10 px-half py-0.5 text-xs text-danger">
                  {summary.latestFailure.failureCategory ??
                    'Verification failed'}
                  {summary.latestFailure.failureReason
                    ? `: ${summary.latestFailure.failureReason}`
                    : ''}
                </div>
              )}

              {summary.latestArtifactRun && (
                <div className="mt-half flex flex-col gap-0.5 border-t pt-half">
                  <ArtifactRef
                    label="PR"
                    value={summary.latestArtifactRun.prUrl}
                  />
                  <ArtifactRef
                    label="Log"
                    value={summary.latestArtifactRun.logPath}
                  />
                  <ArtifactRef
                    label="Summary"
                    value={summary.latestArtifactRun.summaryPath}
                  />
                  {extractArtifactRefs(summary.latestArtifactRun.artifacts).map(
                    (artifact) => (
                      <ArtifactRef
                        key={`${artifact.label}:${artifact.value}`}
                        label={artifact.label}
                        value={artifact.value}
                      />
                    )
                  )}
                </div>
              )}

              <div className="mt-half flex items-center justify-between gap-half border-t pt-half text-xs text-low">
                <span className="truncate">
                  Profiles {detail.automationProfiles.length}, Audit{' '}
                  {detail.auditEvents.length}
                  {detail.auditEvents[detail.auditEvents.length - 1]
                    ? `, ${
                        detail.auditEvents[detail.auditEvents.length - 1].action
                      }`
                    : ''}
                </span>
                <div className="flex shrink-0 items-center gap-half">
                  {canPause(detail.run.status) && (
                    <button
                      type="button"
                      className="rounded-sm border p-0.5 text-low hover:text-normal disabled:opacity-50"
                      disabled={controlMutation.isPending}
                      aria-label="Pause automation run"
                      title="Pause automation run"
                      onClick={() =>
                        controlMutation.mutate({
                          workflowRunId: detail.run.id,
                          action: 'pause',
                        })
                      }
                    >
                      <PauseIcon className="size-icon-xs" weight="bold" />
                    </button>
                  )}
                  {canResume(detail.run.status) && (
                    <button
                      type="button"
                      className="rounded-sm border p-0.5 text-low hover:text-normal disabled:opacity-50"
                      disabled={controlMutation.isPending}
                      aria-label="Resume automation run"
                      title="Resume automation run"
                      onClick={() =>
                        controlMutation.mutate({
                          workflowRunId: detail.run.id,
                          action: 'resume',
                        })
                      }
                    >
                      <PlayIcon className="size-icon-xs" weight="bold" />
                    </button>
                  )}
                  {canCancel(detail.run.status) && (
                    <button
                      type="button"
                      className="rounded-sm border p-0.5 text-danger hover:bg-danger/10 disabled:opacity-50"
                      disabled={controlMutation.isPending}
                      aria-label="Cancel automation run"
                      title="Cancel automation run"
                      onClick={() =>
                        controlMutation.mutate({
                          workflowRunId: detail.run.id,
                          action: 'cancel',
                        })
                      }
                    >
                      <XCircleIcon className="size-icon-xs" weight="bold" />
                    </button>
                  )}
                </div>
              </div>
            </div>
          ))}
        </div>
      )}
    </section>
  );
}

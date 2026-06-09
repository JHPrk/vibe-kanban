import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { automationRunsApi, type WorkflowRunDetail } from '@/shared/lib/api';

export const automationRunKeys = {
  all: ['automationRuns'] as const,
  byIssue: (issueId: string | undefined) =>
    [...automationRunKeys.all, 'issue', issueId] as const,
  byWorkspace: (workspaceId: string | undefined) =>
    [...automationRunKeys.all, 'workspace', workspaceId] as const,
};

type Options = {
  enabled?: boolean;
};

export function useAutomationRunsByIssue(issueId?: string, opts?: Options) {
  const enabled = (opts?.enabled ?? true) && !!issueId;

  return useQuery<WorkflowRunDetail[]>({
    queryKey: automationRunKeys.byIssue(issueId),
    queryFn: () => automationRunsApi.getByIssue(issueId!),
    enabled,
    refetchInterval: enabled ? 5000 : false,
  });
}

export function useAutomationRunsByWorkspace(
  workspaceId?: string,
  opts?: Options
) {
  const enabled = (opts?.enabled ?? true) && !!workspaceId;

  return useQuery<WorkflowRunDetail[]>({
    queryKey: automationRunKeys.byWorkspace(workspaceId),
    queryFn: () => automationRunsApi.getByWorkspace(workspaceId!),
    enabled,
    refetchInterval: enabled ? 5000 : false,
  });
}

type RunControlAction = 'pause' | 'resume' | 'cancel';

export function useAutomationRunControl() {
  const queryClient = useQueryClient();

  return useMutation<
    WorkflowRunDetail,
    unknown,
    { workflowRunId: string; action: RunControlAction }
  >({
    mutationFn: ({ workflowRunId, action }) => {
      switch (action) {
        case 'pause':
          return automationRunsApi.pause(workflowRunId);
        case 'resume':
          return automationRunsApi.resume(workflowRunId);
        case 'cancel':
          return automationRunsApi.cancel(workflowRunId);
      }
    },
    onSuccess: (detail) => {
      queryClient.invalidateQueries({ queryKey: automationRunKeys.all });
      queryClient.setQueryData(
        [...automationRunKeys.all, 'detail', detail.run.id],
        detail
      );
    },
  });
}

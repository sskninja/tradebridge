"use client";

import { useCallback, useEffect, useState } from "react";
import { apiFetch } from "@/lib/api";
import { getAccessToken, useActiveOrg } from "@/lib/use-active-org";
import { PageHeader } from "@/components/patterns/page-header";
import { StatusBadge } from "@/components/patterns/status-badge";
import { EmptyState } from "@/components/patterns/empty-state";
import { Card } from "@/components/ui/card";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";

interface ChangeRow {
  id: string;
  config_type: string;
  config_key: string;
  previous_version: number | null;
  new_version: number;
  approval_status: string;
  reason: string | null;
  created_at: string;
}

export default function ConfigurationHistoryPage() {
  const { activeOrgId } = useActiveOrg();
  const [rows, setRows] = useState<ChangeRow[]>([]);

  const loadHistory = useCallback(async () => {
    if (!activeOrgId) return;
    try {
      const token = await getAccessToken();
      const data = await apiFetch<ChangeRow[]>(
        `/v1/organisations/${activeOrgId}/configuration-history`,
        { accessToken: token }
      );
      setRows(data);
    } catch {
      // ignore
    }
  }, [activeOrgId]);

  useEffect(() => {
    void loadHistory();
  }, [loadHistory]);

  return (
    <div className="space-y-6">
      <PageHeader
        title="Versions & Change History"
        description="Immutable audit log of all organisation formula and business rule versions."
      />

      {rows.length === 0 ? (
        <EmptyState
          title="No configuration changes recorded yet"
          description="Formula drafts, approvals, publications, and business rule updates will appear here."
        />
      ) : (
        <Card>
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead>Type</TableHead>
                <TableHead>Key</TableHead>
                <TableHead>Version</TableHead>
                <TableHead>Status</TableHead>
                <TableHead>Reason</TableHead>
                <TableHead>Timestamp</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {rows.map((r) => (
                <TableRow key={r.id}>
                  <TableCell className="text-xs font-medium">
                    {r.config_type}
                  </TableCell>
                  <TableCell className="font-mono text-xs">
                    {r.config_key}
                  </TableCell>
                  <TableCell className="tabular-nums text-xs">
                    {r.previous_version ? `v${r.previous_version} → ` : ""}v
                    {r.new_version}
                  </TableCell>
                  <TableCell>
                    <StatusBadge status={r.approval_status} />
                  </TableCell>
                  <TableCell className="text-xs text-[var(--muted-foreground)]">
                    {r.reason ?? "—"}
                  </TableCell>
                  <TableCell className="text-xs tabular-nums text-[var(--muted-foreground)]">
                    {r.created_at.slice(0, 19).replace("T", " ")}
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        </Card>
      )}
    </div>
  );
}
